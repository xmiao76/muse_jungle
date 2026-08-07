PY ?= python
PIP ?= pip

.PHONY: run test test-cov lint package smoke clean

run:
	$(PY) -m jungle

test:
	QT_QPA_PLATFORM=offscreen $(PY) -m pytest -q

test-cov:
	QT_QPA_PLATFORM=offscreen $(PY) -m pytest --cov=jungle --cov-report=term-missing -q

lint:
	ruff check jungle tests || true

package:
	pyinstaller packaging/jungle.spec --noconfirm

smoke:
	QT_QPA_PLATFORM=offscreen $(PY) -m pytest tests/test_smoke.py -v

clean:
	rm -rf build dist __pycache__ .pytest_cache htmlcov .coverage
	find . -type d -name "__pycache__" -exec rm -rf {} +
