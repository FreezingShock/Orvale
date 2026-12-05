#!/bin/sh
# Double-click to start Orvale on a Mac. This is the Mac version of Orvale.vbs: it runs scripts/update_and_run.sh,
# which pulls main, builds the launcher and the game, and opens the launcher. If anything fails, a dialog
# says so and the details go to build_log.txt in the Orvale folder. Terminal closes by itself on success.
cd "$(dirname "$0")" || exit 1
./scripts/update_and_run.sh
