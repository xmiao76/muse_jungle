PY ?= python
PIP ?= pip

# Oracle + harness checks. The legacy PySide app and its exe pipeline are
# gone (staged removal); the shared core is built via tools/build_rust.sh,
# tools/build_wasm.sh, tools/build_web.sh, tested with node --test.
.PHONY: test test-cov lint clean release

# One-command release: release/<identity-derived>.wasm + release/index.html
# (see tools/build_release.sh; needs wasm-tools + tools/arena npm install).
release:
	sh tools/build_release.sh

test:
	$(PY) -m pytest -q

test-cov:
	$(PY) -m pytest --cov=jungle --cov-report=term-missing -q

lint:
	ruff check jungle tests tools || true

clean:
	rm -rf build dist __pycache__ .pytest_cache htmlcov .coverage
	find . -type d -name "__pycache__" -exec rm -rf {} +
