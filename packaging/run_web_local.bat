@echo off
REM Run the web build (byte-identical to what `wrangler pages deploy public`
REM publishes) as a local app: serves public\ over localhost and opens it.
REM Usage: double-click, or: packaging\run_web_local.bat [port]
REM Stop the server with Ctrl+C in this window.
setlocal
cd /d "%~dp0.."
if not exist "public\index.html" (
  echo public\ is not built. Ask the sandbox to run: sh tools/build_web.sh
  exit /b 1
)
where python >nul 2>nul
if errorlevel 1 (
  echo Python 3 was not found on PATH. Install it or run: py -3 packaging\run_web_local.bat
  exit /b 1
)
set PORT=%1
if "%PORT%"=="" set PORT=8000
start "" "http://localhost:%PORT%/"
python -m http.server %PORT% --directory public
