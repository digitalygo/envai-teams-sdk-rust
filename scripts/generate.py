import argparse
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OPERATIONS = json.loads((ROOT / "contracts/operations.json").read_text())
# Extend the historical operation inventory only in the effective public method surface.
_base_send = next(op for op in OPERATIONS if op["id"] == "sendChatMessage")
OPERATIONS = [*OPERATIONS, dict(_base_send, id="sendChatMessageWithModel", path=_base_send["path"]+"-with-model")]
API = json.loads((ROOT / "contracts/openapi.json").read_text())
OVERLAY = json.loads((ROOT / "contracts/pii-overlay.json").read_text())
API["components"]["schemas"].update(OVERLAY["schemas"])
API["paths"].update(OVERLAY["paths"])
TURN_OVERLAY = json.loads((ROOT / "contracts/client-turn-context-overlay.json").read_text())
API["components"]["schemas"].update(TURN_OVERLAY["schemas"])
API["paths"].update(TURN_OVERLAY["paths"])
SCHEMAS = API["components"]["schemas"]
EVENT_DEFS = json.loads((ROOT / "contracts/events.json").read_text())["$defs"]
KEYWORDS = set("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while abstract become box do final macro override priv try typeof unsized virtual yield union".split())


GUEST = {"getAuthCsrf", "registerUser", "registerFromInvitation", "login", "forgotPassword", "resetPassword", "resolveInvitation", "verifyEmail"}
RAW_CALLBACKS = {"handleProviderWebhook", "receiveStripeBillingWebhook", "receiveElevenLabsCallback"}


def resolve_parameter(parameter):
    if "$ref" in parameter:
        prefix = "#/components/parameters/"
        assert parameter["$ref"].startswith(prefix)
        return API["components"]["parameters"][parameter["$ref"].removeprefix(prefix)]
    return parameter


def full_operations():
    # Keep the checksum-pinned operations file as historical project inventory.
    # The same pinned OpenAPI already describes the complete server surface.
    project = {op["id"]: op for op in OPERATIONS}
    result = []
    for path, path_item in API["paths"].items():
        for method, doc in path_item.items():
            if not isinstance(doc, dict) or "operationId" not in doc:
                continue
            ident = doc["operationId"]
            security = doc.get("security", API.get("security", []))
            schemes = {scheme for alternative in security for scheme in alternative}
            assert all(len(alternative) == 1 for alternative in security)
            assert schemes <= {"bearerAuth", "session", "internalServiceBearer", "billingServiceSignature"}
            success = [(int(status), response) for status, response in doc["responses"].items() if status.startswith("2")]
            assert success or ident in project
            contents = doc.get("requestBody", {}).get("content", {})
            if ident in project:
                original = project[ident]
                assert original["method"] == method.upper() and original["path"] == path
                op = dict(original)
            else:
                params = {}
                for parameter in path_item.get("parameters", []) + doc.get("parameters", []):
                    resolved = resolve_parameter(parameter)
                    params[(resolved["in"], resolved["name"])] = {
                        "name": resolved["name"], "in": resolved["in"], "required": bool(resolved.get("required")),
                        "repeated": resolved.get("schema", {}).get("type") == "array",
                    }
                body = "json" if "application/json" in contents else "raw" if "application/octet-stream" in contents else ""
                assert not contents or body
                kind = "json" if any("application/json" in response.get("content", {}) for _, response in success) else "empty"
                op = dict(id=ident, method=method.upper(), path=path, authenticated=bool(security), kind=kind, body=body,
                          unwrap=False, parameters=list(params.values()))
            op.update(project_inventory=ident in project, project_auth="bearerAuth" in schemes, human="session" in schemes,
                      guest=ident in GUEST, public=not security and ident not in GUEST,
                      internal="internalServiceBearer" in schemes, billing="billingServiceSignature" in schemes,
                      statuses=[status for status, _ in success], raw_callback=ident in RAW_CALLBACKS)
            result.append(op)
    assert len(result) == 152 and len({op["id"] for op in result}) == 152
    by_id = {op["id"]: op for op in result}
    return [by_id[op["id"]] for op in OPERATIONS] + [op for op in result if not op["project_inventory"]]


FULL_OPERATIONS = full_operations()

def ident(name):
    value = re.sub(r"[^a-zA-Z0-9_]", "_", name)
    if value[0].isdigit():
        value = "_" + value
    return value + "_" if value in KEYWORDS else value


def snake(name):
    return ident(re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name).lower())


def enum_name(name):
    return name[0].upper() + name[1:]


def quote(value):
    return json.dumps(value, ensure_ascii=False)


def true(value):
    return str(value).lower()


def rust_type(schema=None, indirection=False, module="models"):
    if not schema:
        return "serde_json::Value"
    if "$ref" in schema:
        ref = schema["$ref"].split("/")[-1]
        converted = event_name(ref) if module == "event_models" else ident(ref)
        name = f"crate::{module}::{converted}"
        return f"Box<{name}>" if indirection else name
    all_of = schema.get("allOf", [])
    if len(all_of) == 1:
        return rust_type(all_of[0], indirection, module)
    kind = schema.get("type")
    if isinstance(kind, list):
        kind = next((v for v in kind if v != "null"), None)
    if kind == "object" and isinstance(schema.get("additionalProperties"), dict) and "$ref" in schema["additionalProperties"]:
        return f"std::collections::BTreeMap<String, {rust_type(schema['additionalProperties'], module=module)}>"
    if kind == "array":
        return f"Vec<{rust_type(schema.get('items'), module=module)}>"
    return {"integer": "i64", "number": "f64", "boolean": "bool", "string": "String"}.get(
        kind, "serde_json::Value"
    )


def event_name(name):
    if "." in name or name == "ping":
        return "".join(part[:1].upper() + part[1:] for part in re.split(r"[._]", name))
    return ident(name)


def generated_models(schemas=SCHEMAS, module="models"):

    parts = ['#![allow(non_camel_case_types, non_snake_case)]\nuse serde::{Deserialize, Serialize};']
    if module == "models":
        parts.append('fn deserialize_nonnull_optional<\'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>\nwhere D: serde::Deserializer<\'de>, T: Deserialize<\'de> {\n    Option::<T>::deserialize(deserializer)?.map(Some).ok_or_else(|| serde::de::Error::custom("explicit null is not permitted"))\n}\n')

    for name, schema in schemas.items():
        name = event_name(name) if module == "event_models" else ident(name)
        properties = schema.get("properties")
        if name == "ProtectedContextMessage":
            parts.append('#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n#[serde(deny_unknown_fields)]\npub struct ProtectedContextToolCall {\n    pub id: String,\n    pub name: String,\n    pub arguments: String,\n}\n')
        if name == "ToolPIIFieldMode":
            parts.append('#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = "lowercase")]\npub enum ToolPIIFieldMode { None, Optional, Required }')
            continue
        if properties is None or ("allOf" in schema and name not in {"ChatMessageRequest", "ChatMessageWithModelRequest", "AgentCreateRequest"}) or "oneOf" in schema:
            parts.append(f"pub type {name} = {rust_type(schema, module=module)};")
            continue
        lines = ["#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]"]
        if name in {"ProtectedContextInput", "ProtectedContextResponse"}:
            lines = ["#[derive(Clone, PartialEq, Serialize, Deserialize)]", "#[serde(deny_unknown_fields)]"]

        if schema.get("additionalProperties") is False and (name.endswith("Request") or name in {"ProtectedContextMessage", "ToolPIIPolicy", "ToolPIISelection"}):
            lines.append("#[serde(deny_unknown_fields)]")
        lines.append(f"pub struct {name} {{")
        used = set()
        for wire, field_schema in properties.items():
            field = ident(wire)
            while field in used:
                field += "_"
            used.add(field)
            kind = field_schema.get("type")
            required = wire in schema.get("required", [])
            nullable = field_schema.get("nullable") or isinstance(kind, list) and "null" in kind
            typ = rust_type(field_schema, indirection=True, module=module)
            if name == "ProtectedContextMessage" and wire == "tool_calls":
                typ = "Vec<ProtectedContextToolCall>"
            serde = [f"rename = {quote(wire)}"] if field != wire else []
            # The deployed model catalog explicitly emits null for an unconfigured
            # default. Keep the pinned public snapshot intact and apply this narrow
            # wire compatibility correction to the two required role fields only.
            if module == "models" and name == "ModelDefaults" and wire in {"orchestrator", "subagent"}:
                if not required or typ != "String":
                    raise ValueError(f"Unexpected ModelDefaults.{wire} contract; review compatibility override")
                nullable = True
                # Serde's ordinary Option treats missing as None. A custom field
                # deserializer still accepts null but requires the key to exist.
                serde.append('deserialize_with = "Option::deserialize"')
            if not required or nullable:
                typ = f"Option<{typ}>"
            if not required:
                serde.extend(["default", 'skip_serializing_if = "Option::is_none"'])
                if module == "models" and (
                    (name == "ChatMessageRequest" and wire in {"protected_context", "tool_pii_fields", "resume_after_seq"})
                    or (name in {"ToolPIIPolicy", "ToolPIISelection"} and wire in {"input", "output"})
                    or (name in {"ProjectToolCreateRequest", "ProjectToolUpdateRequest"} and wire == "pii")
                    or (name == "ToolOutputRequest" and wire == "pii_fields")
                    or name == "ProtectedContextMessage"
                ):
                    serde.append('deserialize_with = "deserialize_nonnull_optional"')

            if serde:
                lines.append("    #[serde(" + ", ".join(serde) + ")]")
            lines.append(f"    pub {field}: {typ},")
        lines.append("}")
        parts.append("\n".join(lines))
        if name in {"ProtectedContextInput", "ProtectedContextResponse"}:
            parts.append("impl std::fmt::Debug for "+name+" { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(\""+name+"([redacted])\") } }")
    return "\n\n".join(parts)


def generated_event_models():
    parts = [generated_models(EVENT_DEFS, "event_models")]
    types = {name: event_name(name) for name in EVENT_DEFS if "." in name or name == "ping"}
    parts += ["#[derive(Clone, Debug, PartialEq)]", "#[non_exhaustive]", "pub enum TypedPayload {"]
    parts += [f"    {typ}({typ})," for typ in types.values()]
    parts += ["    Unknown(serde_json::Value),", "}", "impl TypedPayload {",
        "    pub(crate) fn decode(kind: &str, data: &serde_json::Value) -> Result<Self, serde_json::Error> {",
        "        Ok(match kind {"
    ]
    parts += [f'            {quote(name)} => Self::{typ}(serde_json::from_value(data.clone())?),' for name, typ in types.items()]
    parts += ["            _ => Self::Unknown(data.clone()),", "        })", "    }", "}"]
    return "\n".join(parts)


def generated_operations():
    lines = ["""pub(crate) struct Parameter {
    pub(crate) name: &'static str,
    pub(crate) location: &'static str,
    pub(crate) required: bool,
    pub(crate) repeated: bool,
}
pub(crate) struct Spec {
    pub(crate) id: &'static str,
    pub(crate) method: &'static str,
    pub(crate) path: &'static str,
    pub(crate) authenticated: bool,
    pub(crate) project_inventory: bool,
    pub(crate) project_auth: bool,
    pub(crate) human: bool,
    pub(crate) guest: bool,
    pub(crate) public: bool,
    pub(crate) internal: bool,
    pub(crate) billing: bool,
    pub(crate) statuses: &'static [u16],
    pub(crate) raw_callback: bool,
    pub(crate) kind: &'static str,
    pub(crate) body: &'static str,
    pub(crate) unwrap: bool,
    pub(crate) parameters: &'static [Parameter],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Operation {"""]
    lines += [f"    {enum_name(o['id'])}," for o in FULL_OPERATIONS]
    lines += ["}", "impl Operation {", "    pub const ALL: &'static [Self] = &["]
    lines += [f"        Self::{enum_name(o['id'])}," for o in FULL_OPERATIONS]
    lines += ["    ];", "    pub const PROJECT_INVENTORY: &'static [Self] = &["]
    lines += [f"        Self::{enum_name(o['id'])}," for o in OPERATIONS]
    lines += ["    ];", "    pub fn id(self) -> &'static str { self.spec().id }",
              "    pub(crate) fn spec(self) -> &'static Spec {", "        match self {"]
    for op in FULL_OPERATIONS:
        params = ", ".join(
            f"Parameter {{ name: {quote(p['name'])}, location: {quote(p['in'])}, required: {true(p['required'])}, repeated: {true(p['repeated'])} }}"
            for p in op["parameters"]
        )
        lines.append(
            f"            Self::{enum_name(op['id'])} => &Spec {{ id: {quote(op['id'])}, method: {quote(op['method'])}, path: {quote(op['path'])}, authenticated: {true(op['authenticated'])}, project_inventory: {true(op['project_inventory'])}, project_auth: {true(op['project_auth'])}, human: {true(op['human'])}, guest: {true(op['guest'])}, public: {true(op['public'])}, internal: {true(op['internal'])}, billing: {true(op['billing'])}, statuses: &[{', '.join(map(str, op['statuses']))}], raw_callback: {true(op['raw_callback'])}, kind: {quote(op['kind'])}, body: {quote(op['body'])}, unwrap: {true(op['unwrap'])}, parameters: &[{params}] }},"
        )
    lines += ["        }", "    }", "}"]
    return "\n".join(lines)


def deref(schema):
    if "$ref" in schema:
        return SCHEMAS.get(schema["$ref"].split("/")[-1], schema)
    return schema


def request_schema(openapi):
    obj = openapi.get("requestBody", {})
    return obj.get("content", {}).get("application/json", {}).get("schema", {})


def response_schema(openapi, unwrap):
    for status, response in openapi.get("responses", {}).items():
        if status[:1] == "2":
            schema = response.get("content", {}).get("application/json", {}).get("schema", {})
            if unwrap:
                schema = deref(schema).get("properties", {}).get("data", {})
            return schema
    return {}


def generated_methods():
    lines = ["use crate::{Client, Error, EventStream, Operation, Params, Payload};", "impl Client {"]
    for op in OPERATIONS:
        if op["id"] == "getImageGeneration":
            continue
        doc = API["paths"][op["path"]][op["method"].lower()]
        name = snake(op["id"])
        variant = "Operation::" + enum_name(op["id"])
        params = "params: Params"
        body = "Payload::None"
        if op["body"] == "json":
            params += f", body: {rust_type(request_schema(doc))}"
            body = "Payload::json(body)?"
        elif op["body"] == "multipart":
            params += ", form: reqwest::multipart::Form"
            body = "Payload::Multipart(form)"
        if op["kind"] == "json":
            output = rust_type(response_schema(doc, op["unwrap"]))
            call = f"self.json({variant}, params, {body}).await"
        elif op["kind"] == "empty":
            output = "()"
            call = f"self.empty({variant}, params, {body}).await"
        elif op["kind"] == "binary":
            output = "reqwest::Response"
            call = f"self.download({variant}, params, {body}).await"
        elif op["kind"] == "sse":
            output = "EventStream"
            call = f"self.events({variant}, params).await"
        lines += [
            f"    pub async fn {name}(&self, {params}) -> Result<{output}, Error> {{",
            f"        {call}",
            "    }",
        ]
    lines += ["}"]
    return "\n".join(lines)


def new_nullable_fields():
    result = {}
    for op in FULL_OPERATIONS:
        if op["project_inventory"] or op["body"] != "json":
            continue
        doc = API["paths"][op["path"]][op["method"].lower()]
        ref = request_schema(doc).get("$ref")
        if not ref:
            continue
        schema = SCHEMAS[ref.split("/")[-1]]
        fields = [name for name, field in schema.get("properties", {}).items()
                  if name not in schema.get("required", [])
                  and (field.get("nullable") or isinstance(field.get("type"), list) and "null" in field["type"])]
        if fields:
            result[op["id"]] = fields
    assert len(result) == 7
    return result


NEW_NULLABLE_FIELDS = new_nullable_fields()


def null_variant(wire):
    return "".join(part.capitalize() for part in wire.split("_"))


def generated_scoped_methods():
    lines = ["use crate::{BillingServiceClient, Error, HumanSessionClient, InternalServiceClient, Operation, Params, Payload, PublicCallbackClient};"]
    for op_id, fields in NEW_NULLABLE_FIELDS.items():
        name = enum_name(op_id) + "NullField"
        lines += ["#[derive(Clone, Copy, Debug, Eq, PartialEq)]", f"pub enum {name} {{"]
        lines += [f"    {null_variant(field)}," for field in fields]
        lines += ["}", f"impl {name} {{", "    fn wire_name(self) -> &'static str {", "        match self {"]
        lines += [f"            Self::{null_variant(field)} => {quote(field)}," for field in fields]
        lines += ["        }", "    }", "}"]
    for client, predicate in [("HumanSessionClient", lambda op: op["human"] or op["guest"]),
                              ("PublicCallbackClient", lambda op: op["public"]),
                              ("InternalServiceClient", lambda op: op["internal"]),
                              ("BillingServiceClient", lambda op: op["billing"])]:
        lines.append(f"impl {client} {{")
        for op in FULL_OPERATIONS:
            if not predicate(op) or op["id"] == "getAuthCsrf":
                continue
            doc = API["paths"][op["path"]][op["method"].lower()]
            name = snake(op["id"])
            variant = "Operation::" + enum_name(op["id"])
            params = "params: Params"
            body = "Payload::None"
            if op["raw_callback"]:
                params += ", raw_body: Vec<u8>"
                media = "application/octet-stream" if op["id"] == "receiveElevenLabsCallback" else "application/json"
                body = f"Payload::Raw(raw_body, {quote(media)})"
            elif op["body"] == "json":
                params += f", body: {rust_type(request_schema(doc))}"
                body = "Payload::json(body)?"
            elif op["body"] == "multipart":
                params += ", form: reqwest::multipart::Form"
                body = "Payload::Multipart(form)"
            if op["kind"] == "json":
                output = rust_type(response_schema(doc, op["unwrap"]))
                if op["id"] == "getImageGeneration":
                    output = "crate::models::ImageGenerationStatusRecord"
                call = f"self.inner.json({variant}, params, {body}).await"
            elif op["kind"] == "empty":
                output = "()"
                call = f"self.inner.empty({variant}, params, {body}).await"
            elif op["kind"] == "binary":
                output = "reqwest::Response"
                call = f"self.inner.download({variant}, params, {body}).await"
            elif op["kind"] == "sse":
                output = "EventStream"
                call = f"self.inner.events({variant}, params).await"
            else:
                raise ValueError(f"Unsupported scoped operation kind: {op['id']}")
            if client == "HumanSessionClient" and op["id"] in {"createImageGeneration", "uploadImage"}:
                # The deployed paid-boundary middleware requires a project API key.
                # Preserve the typed method but never create a human request.
                params = params.replace("params: Params", "_params: Params").replace(", body:", ", _body:").replace(", form:", ", _form:")
                lines += [f"    pub async fn {name}(&self, {params}) -> Result<{output}, Error> {{",
                          f"        Err(Error::Unsupported({quote(op['id'])}))", "    }"]
                continue
            lines.append(f"    pub async fn {name}(&self, {params}) -> Result<{output}, Error> {{")
            if client == "HumanSessionClient" and op["method"] not in {"GET", "HEAD", "OPTIONS"}:
                lines.append("        let _guard = self.lifecycle.lock().await;")
            lines += [f"        {call}", "    }"]
            if op["id"] in NEW_NULLABLE_FIELDS:
                field_type = enum_name(op["id"]) + "NullField"
                lines += [f"    /// Explicit nulls for optional nullable fields; ordinary None means omission.",
                          f"    pub async fn {name}_with_nulls(&self, {params}, nulls: &[{field_type}]) -> Result<{output}, Error> {{"]
                if client == "HumanSessionClient":
                    lines.append("        let _guard = self.lifecycle.lock().await;")
                lines += ["        let payload = crate::scoped::explicit_null_payload(body, nulls.iter().map(|field| field.wire_name()))?;",
                          f"        self.inner.json({variant}, params, payload).await", "    }"]
        lines.append("}")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    effective = ROOT / "contracts/openapi-effective.json"
    document = json.dumps(API, indent=2, ensure_ascii=False) + "\n"
    if args.check:
        if effective.read_text() != document:
            raise SystemExit("effective OpenAPI is stale")
    else:
        effective.write_text(document)
    for name, data in {
        "models.rs": generated_models(),
        "event_models.rs": generated_event_models(),
        "operations.rs": generated_operations(),
        "methods.rs": generated_methods(),
        "scoped_methods.rs": generated_scoped_methods(),
    }.items():
        target = ROOT / "src" / name
        formatted = subprocess.run(
            ["rustfmt", "--edition", "2021"],
            input=data,
            check=True,
            text=True,
            capture_output=True,
        ).stdout
        if args.check:
            if not target.exists() or target.read_text() != formatted:
                raise SystemExit(f"{target.name} is stale; run scripts/generate.py")
        else:
            target.write_text(formatted)


if __name__ == "__main__":
    main()
