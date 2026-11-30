@echo off
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Install it from https://rustup.rs and run this again.
  if not defined TERRANE_NOPAUSE pause
  exit /b 1
)
rem The frames are local-only (not in git); a fresh clone simply has no zip to extract.
if not exist reference\frames if exist reference\frames.zip (
  echo Extracting reference frames...
  tar -xf reference\frames.zip -C reference
)
echo Building Orvale on the Terrane engine. The first build downloads crates and takes a few minutes...
cargo build --release -p terrane_app > build_log.txt 2>&1
if errorlevel 1 (
  echo.
  echo BUILD FAILED. The errors are in build_log.txt.
  echo Tell Claude "build failed" and it will read the log and fix them.
  if not defined TERRANE_NOPAUSE pause
  exit /b 1
)
echo Build OK. Starting Orvale...
cargo run --release -p terrane_app -- %1
if not defined TERRANE_NOPAUSE pause
