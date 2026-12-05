@echo off
cd /d "%~dp0.."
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
rem A running copy keeps terrane_app.exe locked, so the build cannot replace it. Stop before building.
%SystemRoot%\System32\tasklist.exe /FI "IMAGENAME eq terrane_app.exe" 2>nul | %SystemRoot%\System32\find.exe /I "terrane_app.exe" >nul
if not errorlevel 1 (
  echo Orvale is still open. Close its window, then run this again.
  echo The build cannot replace the program while it is running.
  if not defined TERRANE_NOPAUSE pause
  exit /b 1
)
echo Building Orvale on the Terrane engine. The first build downloads crates and takes a few minutes...
cargo build --release -p orvale_game > build_log.txt 2>&1
if errorlevel 1 (
  echo.
  echo BUILD FAILED. The errors are in build_log.txt.
  echo If Orvale is still open, close it and run this again.
  echo Otherwise tell Claude "build failed" and it will read the log and fix them.
  if not defined TERRANE_NOPAUSE pause
  exit /b 1
)
echo Build OK. Starting Orvale...
cargo run --release -p orvale_game -- %1
if not defined TERRANE_NOPAUSE pause
