"""Make the repo root importable (for tools.*) under bare `pytest` as well as
`python -m pytest` (which already puts CWD on sys.path)."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
