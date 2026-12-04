@echo off
rem Pull the latest main, build the launcher and the game, then open the launcher.
rem Orvale.vbs runs this with no window and shows a message box if it fails.
rem Run this file directly to see the messages here. Details of a failed build go to build_log.txt.
cd /d "%~dp0"
rem When the launcher restarts itself after an update, give its window a moment to close, so the exe can be rebuilt.
if defined ORVALE_RELAUNCH ping -n 4 127.0.0.1 >nul
rem Pin the output folder, so a CARGO_TARGET_DIR or cargo config elsewhere on the PC cannot move the exe.
set "CARGO_TARGET_DIR=%~dp0target"
set "LAUNCHER=%~dp0target\release\orvale_launcher.exe"
set "STAMP=%~dp0target\built_head.txt"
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
rem The build is skipped only when the last successful build was of this exact commit and the launcher is there.
set "BUILT="
if exist "%STAMP%" set /p BUILT=<"%STAMP%"
set "HEAD_NOW="
for /f %%c in ('git rev-parse HEAD') do set "HEAD_NOW=%%c"
set "SKIP_BUILD="
if defined BUILT if "%BUILT%"=="%HEAD_NOW%" if exist "%LAUNCHER%" set "SKIP_BUILD=1"
if defined SKIP_BUILD (
  echo Orvale is already up to date. Skipping the build.
) else (
  call :build
  if errorlevel 1 exit /b 1
)
rem Refresh the Orvale shortcuts, with the cairn icon. A failure here does not stop the game.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\make_shortcut.ps1" >nul 2>nul
if errorlevel 1 echo Could not refresh the Orvale shortcut. The game still starts.
start "" "%LAUNCHER%"
exit /b 0

:build
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Install it from https://rustup.rs and run this again.
  exit /b 1
)
echo Building Orvale. The first build downloads crates and takes a few minutes...
cargo build --release -p orvale_launcher -p terrane_app > "%~dp0build_log.txt" 2>&1
if errorlevel 1 (
  echo BUILD FAILED. The errors are in build_log.txt.
  exit /b 1
)
if not exist "%LAUNCHER%" (
  echo The build finished but the launcher is not at %LAUNCHER%. Details are in build_log.txt.
  echo. >> "%~dp0build_log.txt"
  echo Launcher missing after build: %LAUNCHER% >> "%~dp0build_log.txt"
  echo CARGO_TARGET_DIR=%CARGO_TARGET_DIR% >> "%~dp0build_log.txt"
  exit /b 1
)
rem Record the commit this build came from, so the next run can skip the build when nothing changed.
echo %HEAD_NOW%> "%STAMP%"
exit /b 0
