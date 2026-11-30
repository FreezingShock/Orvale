@echo off
rem Pull the latest main and start the game. Used after a thread's PR merges.
cd /d "%~dp0"
git switch main
if errorlevel 1 (
  echo Could not switch to main. Commit or stash local changes first.
  if not defined TERRANE_NOPAUSE pause
  exit /b 1
)
git pull --ff-only
if errorlevel 1 (
  echo git pull failed. Local main has diverged from GitHub; ask Claude to sort it out.
  if not defined TERRANE_NOPAUSE pause
  exit /b 1
)
call run.bat %1
