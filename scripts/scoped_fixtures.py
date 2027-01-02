"""Generate deterministic synthetic wire samples from the pinned OpenAPI."""
import argparse
import json
import subprocess
from pathlib import Path
from urllib.parse import quote
from generate import API, FULL_OPERATIONS, NEW_NULLABLE_FIELDS, resolve_parameter, snake, enum_name, null_variant

ROOT = Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser()
parser.add_argument("--check", action="store_true")
options=parser.parse_args()

def output(path, content):
    if options.check:
        if not path.exists() or path.read_text()!=content:
            raise SystemExit(f"{path.name} is stale; run scripts/scoped_fixtures.py")
    else:
        path.write_text(content)
SCHEMAS = API["components"]["schemas"]

def sample(s, depth=0):
    if depth > 30:
        raise ValueError("recursive required sample")
    if "$ref" in s:
        return sample(SCHEMAS[s["$ref"].split("/")[-1]], depth+1)
    if "const" in s: return s["const"]
    if "enum" in s: return s["enum"][0]
    if "allOf" in s and s.get("properties") and all("if" in branch for branch in s["allOf"]):
        return sample({key: value for key, value in s.items() if key != "allOf"}, depth+1)
    if "allOf" in s:
        values = [sample(n, depth+1) for n in s["allOf"]]
        if all(isinstance(v,dict) for v in values):
            return {k:v for v in values for k,v in v.items()}
        return values[0]
    for key in ("oneOf","anyOf"):
        if key in s:
            branch=s[key][0]
            if "$ref" in branch: return sample(branch,depth+1)
            merged={k:v for k,v in s.items() if k not in ("oneOf","anyOf")}
            merged.update(branch)
            merged["properties"]={**s.get("properties",{}),**branch.get("properties",{})}
            merged["required"]=list(dict.fromkeys(s.get("required",[])+branch.get("required",[])))
            return sample(merged,depth+1)
    typ=s.get("type","object")
    if isinstance(typ,list):
        typ=next((v for v in typ if v!="null"),"null")
    if typ=="null":return None
    if typ=="object":
        return {name: sample(s.get("properties",{}).get(name,{}), depth+1) for name in s.get("required",[])}
    if typ=="array":return [sample(s.get("items",{}),depth+1) for _ in range(s.get("minItems",0))]
    if typ=="boolean":return False
    if typ in ("integer","number"):
        return s.get("minimum",1)
    if typ=="string":
        if "example" in s and isinstance(s["example"],str):return s["example"]
        fmt=s.get("format")
        if fmt in ("date-time","date","uri","email","uuid"):
            return {"date-time":"2026-01-01T00:00:00Z","date":"2026-01-01","uri":"https://example.invalid/fixture","email":"fixture@example.test","uuid":"00000000-0000-4000-8000-000000000001"}[fmt]
        pattern=s.get("pattern","")
        if pattern:
            if "bres_" in pattern:return "bres_"+"0"*26
            if "evt_" in pattern:return "evt_"+"0"*26
            if "[iI][gG][rR]" in pattern:return "igr_"+"0"*26
            if "{64}" in pattern:return "a"*64
            if "[A-Z]{3}" in pattern:return "EUR"
            if "{12}" in pattern:return "0.000000000000"
            if "\\d" in pattern or "[0-9]" in pattern:return "1"
        return "fixture"+"x"*max(0,s.get("minLength",1)-7)
    return None

cases=[]
for op in FULL_OPERATIONS:
    # Every newly exposed operation, including the three existing key-management
    # entries previously visible but deliberately rejected by project clients.
    scope = "human" if op["human"] or op["guest"] else "public" if op["public"] else "internal" if op["internal"] else "billing" if op["billing"] else None
    if scope is None:continue
    if op["id"] in {"createImageGeneration","uploadImage"}:continue
    doc=API["paths"][op["path"]][op["method"].lower()]
    path={};query={};headers={}
    for raw in API["paths"][op["path"]].get("parameters",[])+doc.get("parameters",[]):
        p=resolve_parameter(raw)
        if not p.get("required") or p["name"].lower().startswith("x-envai-billing-"):continue
        value=sample(p.get("schema",{}))
        if p["in"]=="path":path[p["name"]]=str(value)
        elif p["in"]=="query":query[p["name"]]=[str(value)]
        elif p["in"]=="header":headers[p["name"]]=str(value)
    req=doc.get("requestBody",{}).get("content",{}).get("application/json",{}).get("schema")
    body=sample(req) if req else None
    if op["id"] == "internalChatAttachmentResolve":
        body.update(protected_context_digest="a"*64, tool_pii_digest="b"*64)
    if op["id"]=="getAuthCsrf":pass
    if op["id"]=="receiveStripeBillingWebhook":headers["Stripe-Signature"]="fixture-signature"
    if op["id"]=="receiveElevenLabsCallback":headers["ElevenLabs-Signature"]="fixture-signature"
    # Provider-specific proof is opaque to this SDK; it is not fabricated as a valid provider signature.
    if op["id"]=="handleProviderWebhook":
        for p in op["parameters"]:
            if p["in"]=="header" and "signature" in p["name"].lower():
                headers[p["name"]]="fixture-signature"; break
    status=op["statuses"][0]
    resp=doc["responses"][str(status)].get("content",{}).get("application/json",{}).get("schema")
    response=sample(resp) if resp else None
    if op["id"]=="getAuthCsrf":response={"data":{"csrf_token":"fixture-csrf-token"}}
    if op["id"]=="healthCheck":response={"data":{"status":"up","timestamp":"2026-01-01T00:00:00Z","app":"fixture","env":"test"}}
    p=op["path"]
    for k,v in path.items():p=p.replace("{"+k+"}",quote(v,safe=""))
    prefix="" if op["billing"] or op["id"] in {"getJwks","getWikiWebhookJwks"} else "/api/v1"
    cases.append(dict(id=op["id"],scope=scope,method=op["method"],path=prefix+p,params={"path":path,"query":query,"headers":headers},body=body,response=response,status=status,kind=op["kind"],body_kind=op["body"],raw=op["raw_callback"],null_fields=NEW_NULLABLE_FIELDS.get(op["id"],[])))
output(ROOT/"tests/fixtures/scoped-http.json",json.dumps(cases,indent=2,ensure_ascii=False)+"\n")
lines=["async fn invoke(case: &Value, human: &HumanSessionClient, public: &PublicCallbackClient, internal: &InternalServiceClient, billing: &BillingServiceClient) -> Result<(), Error> {",
       "    let params = fixture_params(case);", "    match case[\"id\"].as_str().unwrap() {"]
for case in cases:
    client=case["scope"]
    args="params"
    if case["raw"]:
        args+=", raw_fixture(case)"
    elif case["body_kind"]=="json":
        args+=", serde_json::from_value(case[\"body\"].clone())?"
    elif case["body_kind"]=="multipart":
        args+=', envai_teams_sdk::multipart::Form::new().text("prompt", "fixture").text("model_code", "fixture")'
    lines.append(f'        "{case["id"]}" => {client}.{snake(case["id"])}({args}).await.map(|_| ()),')
lines.extend(['        _ => panic!("missing scoped fixture"),','    }','}'])
lines.extend(["async fn invoke_nulls(case: &Value, human: &HumanSessionClient, billing: &BillingServiceClient) -> Result<(), Error> {", "    let params = fixture_params(case);", '    match case["id"].as_str().unwrap() {'])
for case in cases:
    if case["id"] not in NEW_NULLABLE_FIELDS:continue
    field_type = "envai_teams_sdk::" + enum_name(case["id"]) + "NullField"
    nulls = ", ".join(field_type + "::" + null_variant(field) for field in NEW_NULLABLE_FIELDS[case["id"]])
    lines.append(f'        "{case["id"]}" => {case["scope"]}.{snake(case["id"])}_with_nulls(params, serde_json::from_value(case["body"].clone())?, &[{nulls}]).await.map(|_| ()),')
lines.extend(['        _ => panic!("missing scoped nullable fixture"),','    }','}'])
formatted=subprocess.run(["rustfmt","--edition","2021"],input="\n".join(lines)+"\n",check=True,text=True,capture_output=True).stdout
output(ROOT/"tests/fixtures/scoped_calls.rs",formatted)
