#!/usr/bin/env python3
"""Fail if rules/desktop-jungle-v1.json is not the canonical bytes."""
import hashlib, pathlib, sys
EXPECTED = "a0936f1eee833dd11107ed581dc7c5c2f72f0612d9fc7055c93a1d2fbb0c3d63"
p = pathlib.Path(__file__).resolve().parent.parent / "rules" / "desktop-jungle-v1.json"
data = p.read_bytes()
got = hashlib.sha256(data).hexdigest()
if got != EXPECTED:
    print(f"rules digest mismatch: got {got}, expected {EXPECTED}", file=sys.stderr)
    sys.exit(1)
print(f"rules digest ok: {got}")
