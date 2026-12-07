@echo off
rem Pull the latest main, build the launcher and the game, then open the launcher.
rem Orvale.vbs runs this with no window and shows a message box if it fails.
rem Run this file directly to see the messages here. Details of a failed build go to build_log.txt.
rem Exit codes: 0 = started, 3 = started the previous version because the new build failed, 1 = did not start.
set "ROOT=%~dp0.."
for %%R in ("%ROOT%") do set "ROOT=%%~fR"
cd /d "%ROOT%"
rem Pin the output folder, so a CARGO_TARGET_DIR or cargo config elsewhere on the PC cannot move the exe.
set "CARGO_TARGET_DIR=%ROOT%\target"
set "LAUNCHER=%ROOT%\target\release\orvale_launcher.exe"
set "GAME=%ROOT%\target\release\terrane_app.exe"
set "STAMP=%ROOT%\target\built_head.txt"
set "FAILED=%ROOT%\target\build_failed.txt"
set "FALLBACK="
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
if defined BUILT if "%BUILT%"=="%HEAD_NOW%" if exist "%LAUNCHER%" if exist "%GAME%" set "SKIP_BUILD=1"
if defined SKIP_BUILD (
  echo Orvale is already up to date. Skipping the build.
) else (
  call :build
  if errorlevel 1 exit /b 1
)
rem Refresh the Orvale shortcuts, with the cairn icon. A failure here does not stop the game.
powershell -NoProfile -ExecutionPolicy Bypass -File "%ROOT%\tools\make_shortcut.ps1" >nul 2>nul
if errorlevel 1 echo Could not refresh the Orvale shortcut. The game still starts.
start "" "%LAUNCHER%"
if defined FALLBACK exit /b 3
exit /b 0

:build
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Install it from https://rustup.rs and run this again.
  exit /b 1
)
rem Windows will not overwrite or delete an exe that is still running, but it does let one be renamed.
rem So the running copies are moved aside first, and cargo writes new ones under the usual names.
rem If the build fails, the old copies are moved back and the previous version is started instead.
rem A build that was stopped half way (window closed, PC shut down) leaves the previous exes parked as .old with no
rem exe in place. Move them back first, so the old copies are never deleted while they are the only ones left.
call :restore "%LAUNCHER%"
call :restore "%GAME%"
call :park "%LAUNCHER%"
call :park "%GAME%"
echo Building Orvale. The first build downloads crates and takes a few minutes...
cargo build --release -p orvale_launcher -p orvale_game > "%ROOT%\build_log.txt" 2>&1
if errorlevel 1 (
  call :restore "%LAUNCHER%"
  call :restore "%GAME%"
  echo %HEAD_NOW%> "%FAILED%"
  if exist "%LAUNCHER%" (
    echo BUILD FAILED. Starting the previous version of Orvale. The errors are in build_log.txt.
    echo BUILD FAILED. Starting the previous version of Orvale. The errors are in build_log.txt. >> "%ROOT%\build_log.txt"
    set "FALLBACK=1"
    exit /b 0
  )
  echo BUILD FAILED. The errors are in build_log.txt.
  exit /b 1
)
if not exist "%LAUNCHER%" (
  echo %HEAD_NOW%> "%FAILED%"
  echo The build finished but the launcher is not at %LAUNCHER%. Details are in build_log.txt.
  echo. >> "%ROOT%\build_log.txt"
  echo Launcher missing after build: %LAUNCHER% >> "%ROOT%\build_log.txt"
  echo CARGO_TARGET_DIR=%CARGO_TARGET_DIR% >> "%ROOT%\build_log.txt"
  exit /b 1
)
rem Record the commit this build came from, so the next run can skip the build when nothing changed.
echo %HEAD_NOW%> "%STAMP%"
del /f /q "%FAILED%" >nul 2>nul
del /f /q "%ROOT%\target\release\orvale_launcher.old.exe" "%ROOT%\target\release\terrane_app.old.exe" >nul 2>nul
exit /b 0

rem Move a file aside (name.old.exe), so the build can write a new one, even if the old one is running.
:park
if exist "%~1" move /y "%~1" "%~dpn1.old%~x1" >nul 2>nul
exit /b 0

rem Bring an old file back, if the build did not write a new one.
:restore
if not exist "%~1" if exist "%~dpn1.old%~x1" move /y "%~dpn1.old%~x1" "%~1" >nul 2>nul
exit /b 0
