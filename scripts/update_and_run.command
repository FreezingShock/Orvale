#!/bin/sh
# Double-click to run update_and_run.sh with its messages on screen. This is the Mac version of
# update_and_run.bat. It stays open at the end so you can read what happened.
cd "$(dirname "$0")" || exit 1
./update_and_run.sh
status=$?
echo
if [ "$status" -eq 3 ]; then
  echo "Orvale started the previous version, because the new build failed. The errors are in build_log.txt."
elif [ "$status" -ne 0 ]; then
  echo "Orvale did not start. The reason is above. A failed build also writes build_log.txt."
fi
printf "Press Return to close this window. "
read -r _
exit "$status"
