#!/usr/bin/env python3
"""Fail if rules/desktop-jungle-v2.json is not the canonical bytes."""
import hashlib, pathlib, sys
EXPECTED = "a457bbc009e975a9eafe5ff1f8fa40ca2548f2a689b121c8c4ed99dd0f3fdc57"
p = pathlib.Path(__file__).resolve().parent.parent / "rules" / "desktop-jungle-v2.json"
data = p.read_bytes()
got = hashlib.sha256(data).hexdigest()
if got != EXPECTED:
    print(f"rules digest mismatch: got {got}, expected {EXPECTED}", file=sys.stderr)
    sys.exit(1)
print(f"rules digest ok: {got}")
