#!/usr/bin/env python3
"""Verify the exact public SDK snapshots used to build this crate."""

import hashlib
import json
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
LOCK = ROOT / "contracts" / "public-sdk-snapshots.json"


def main() -> None:
    lock = json.loads(LOCK.read_bytes())
    if lock["version"] != 1 or not lock["snapshots"]:
        raise SystemExit("Missing or unsupported public SDK snapshot lock")
    seen: set[str] = set()
    for entry in lock["snapshots"]:
        relative = PurePosixPath(entry["path"])
        if (
            relative.is_absolute()
            or ".." in relative.parts
            or len(relative.parts) < 2
            or relative.parts[0] not in {"contracts", "tests"}
            or str(relative) in seen
        ):
            raise SystemExit(f"Invalid or duplicate snapshot path: {relative}")
        seen.add(str(relative))
        data = (ROOT / relative).read_bytes()
        if hashlib.sha256(data).hexdigest() != entry["sha256"]:
            raise SystemExit(f"Manifest checksum mismatch: {relative}")
    print(f"Verified {len(seen)} public SDK snapshots")


if __name__ == "__main__":
    main()
