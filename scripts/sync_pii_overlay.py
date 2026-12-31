"""Build the scoped PII overlay from a pinned Teams OpenAPI YAML.
The historical 150-operation base and all unrelated routes remain unchanged.
Run with: python scripts/sync_pii_overlay.py /path/to/teams/openapi.yaml <source-commit>.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("source", type=Path)
parser.add_argument("commit")
args = parser.parse_args()
if not re.fullmatch(r"[a-f0-9]{40}", args.commit):
    parser.error("commit must be the exact source SHA")
raw = args.source.read_bytes()
source = yaml.safe_load(raw)
# Read baseline rather than generated effective JSON.
base = json.loads((ROOT / "contracts/openapi.json").read_text())
names = (
    "ProtectedContextMessage", "ProtectedContextInput", "ProtectedContextResponse",
    "ToolPIIFieldMode", "ToolPIIFieldMap", "ToolPIIPolicy", "ToolPIISelection",
    "ToolOutputRequest", "ProjectTool", "ProjectToolCreateRequest", "ProjectToolUpdateRequest",
)
source_schemas = source["components"]["schemas"]
schemas = {n: source_schemas[n] for n in names}
chat = base["components"]["schemas"]["ChatMessageRequest"]
# Deliberately retain the old request's unrelated surface. Copy the two new
# properties and applicable conditions, excluding unrelated import-only fields.
chat = dict(chat, properties=dict(chat["properties"], **{
    key: source_schemas["ChatMessageRequest"]["properties"][key]
    for key in ("protected_context", "tool_pii_fields", "resume_after_seq")
}))
chat["allOf"] = [
    {"if": {"required": [key]}, "then": {
        "required": ["anonymize"], "properties": {"anonymize": {"const": True}}}}
    for key in ("protected_context", "resume_after_seq")
]
schemas["ChatMessageRequest"] = chat
internal = base["components"]["schemas"]["InternalAttachmentResolveRequest"]
digests = ("protected_context_digest","tool_pii_digest")
internal["properties"].update({key:source_schemas["InternalAttachmentResolveRequest"]["properties"][key] for key in digests})
# The existing content lookup mode must not accept admission-only digests.
internal["oneOf"][1]["not"]["anyOf"].extend({"required":[key]} for key in digests)
schemas["InternalAttachmentResolveRequest"] = internal

path = "/atp/v3/chats/{chat_id}/protected-context"
assert source["paths"][path]["get"]["operationId"] == "recoverProtectedContext"
overlay = {
    "description": "PII-only SDK overlay on reviewed 150-operation base; no unrelated Teams operations.",
    "source_sha256": hashlib.sha256(raw).hexdigest(),
    "source_commit": args.commit,
    "schemas": schemas,
    "paths": {path: source["paths"][path]},
}
(ROOT / "contracts/pii-overlay.json").write_text(json.dumps(overlay, indent=2, ensure_ascii=False) + "\n")
