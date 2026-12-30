import argparse
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OPERATIONS = json.loads((ROOT / "contracts/operations.json").read_text())
API = json.loads((ROOT / "contracts/openapi.json").read_text())
SCHEMAS = API["components"]["schemas"]
EVENT_DEFS = json.loads((ROOT / "contracts/events.json").read_text())["$defs"]
KEYWORDS = set("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while abstract become box do final macro override priv try typeof unsized virtual yield union".split())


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
    for name, schema in schemas.items():
        name = event_name(name) if module == "event_models" else ident(name)
        properties = schema.get("properties")
        if properties is None or "allOf" in schema or "oneOf" in schema:
            parts.append(f"pub type {name} = {rust_type(schema, module=module)};")
            continue
        lines = ["#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]"]
        if schema.get("additionalProperties") is False and name.endswith("Request"):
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
            if serde:
                lines.append("    #[serde(" + ", ".join(serde) + ")]")
            lines.append(f"    pub {field}: {typ},")
        lines.append("}")
        parts.append("\n".join(lines))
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
    pub(crate) kind: &'static str,
    pub(crate) body: &'static str,
    pub(crate) unwrap: bool,
    pub(crate) parameters: &'static [Parameter],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Operation {"""]
    lines += [f"    {enum_name(o['id'])}," for o in OPERATIONS]
    lines += ["}", "impl Operation {", "    pub const ALL: &'static [Self] = &["]
    lines += [f"        Self::{enum_name(o['id'])}," for o in OPERATIONS]
    lines += ["    ];", "    pub fn id(self) -> &'static str { self.spec().id }",
              "    pub(crate) fn spec(self) -> &'static Spec {", "        match self {"]
    for op in OPERATIONS:
        params = ", ".join(
            f"Parameter {{ name: {quote(p['name'])}, location: {quote(p['in'])}, required: {true(p['required'])}, repeated: {true(p['repeated'])} }}"
            for p in op["parameters"]
        )
        lines.append(
            f"            Self::{enum_name(op['id'])} => &Spec {{ id: {quote(op['id'])}, method: {quote(op['method'])}, path: {quote(op['path'])}, authenticated: {true(op['authenticated'])}, kind: {quote(op['kind'])}, body: {quote(op['body'])}, unwrap: {true(op['unwrap'])}, parameters: &[{params}] }},"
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


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, data in {
        "models.rs": generated_models(),
        "event_models.rs": generated_event_models(),
        "operations.rs": generated_operations(),
        "methods.rs": generated_methods(),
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
