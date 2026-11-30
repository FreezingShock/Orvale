@echo off
rem Pull the latest main, build the launcher and the game, then open the launcher.
rem Double-click Orvale.vbs instead: it runs this file with no window and shows a message if it fails.
rem Run this file directly to see the messages here.
cd /d "%~dp0"
git switch main
if errorlevel 1 (
  echo Could not switch to main. Commit or stash local changes first.
  exit /b 1
)
git pull --ff-only
if errorlevel 1 (
  echo git pull failed. Local main has diverged from GitHub; ask Claude to sort it out.
  exit /b 1
)
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Install it from https://rustup.rs and run this again.
  exit /b 1
)
echo Building Orvale. The first build downloads crates and takes a few minutes...
cargo build --release -p orvale_launcher -p terrane_app > build_log.txt 2>&1
if errorlevel 1 (
  echo BUILD FAILED. The errors are in build_log.txt.
  exit /b 1
)
start "" "target\release\orvale_launcher.exe"
