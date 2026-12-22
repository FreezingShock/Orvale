#!/bin/bash
# Photographs every screen a player meets on a Mac, on GitHub's machine: mac.sh <installer> <newer> <pictures>.
# It changes that machine's security settings to show the block a player meets, so never run it on a real Mac.
[ -n "${CI:-}" ] || { echo "Only for GitHub's machines."; exit 1; }
OUT="$1"; NEWER="$2"; PICS="$3"; mkdir -p "$PICS"
shot() { screencapture -x "$PICS/$1.png"; }
burst() { for n in $(seq -w 0 "$2"); do shot "$1_$n"; sleep "$3"; done; }
ui() { osascript -e "$1" 2>&1 | head -3; }
press() { ui "tell application \"System Events\" to tell process \"Installer\" to click button \"$1\" of window 1"; sleep 2; }
APP="$HOME/Applications/Orvale.app"
stop() { pkill -f orvale_launcher; pkill -f terrane_app; sleep 2; }
start() { ORVALE_UPDATE_FEED="$1" "$APP/Contents/MacOS/orvale_launcher" >/dev/null 2>&1 & sleep 10; }

# 1. The downloaded file, marked as coming from the internet like a browser would.
PKG="$HOME/Downloads/Orvale-Mac.pkg"; mkdir -p "$HOME/Downloads"; cp "$OUT/Orvale-Mac.pkg" "$PKG"
xattr -w com.apple.quarantine "0083;$(printf %x "$(date +%s)");Safari;$(uuidgen)" "$PKG"
open -R "$PKG"; sleep 4; shot 1_downloads

# 2. The block, and the setting that lifts it.
sudo spctl --global-enable 2>/dev/null || sudo spctl --master-enable; spctl --status
open "$PKG"; sleep 8; shot 2_blocked
ui 'tell application "System Events" to key code 53'; sleep 1
ui 'tell application "System Events" to key code 36'; sleep 1
open "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Security"; sleep 8; shot 3_open_anyway
ui 'quit app "System Settings"'; pkill -x CoreServicesUIAgent; sleep 1

# 3. The installer, page by page. It installs for this user only, so it asks for no password.
xattr -d com.apple.quarantine "$PKG"
open "$PKG"; sleep 7; shot 4_welcome
press Continue; shot 5_next
press Continue; shot 5_next2
press Install; burst 7_installing 14 0.6; sleep 6; shot 8_finished
[ -d "$APP" ] || { echo "installing by command instead"; installer -pkg "$PKG" -target CurrentUserHomeDirectory; sleep 5; }
pkill -x Installer; stop

# 4. Applications, first launch, an update waiting, updating, updated.
open -R "$APP"; sleep 4; shot 9_applications; ui 'tell application "Finder" to close every window'
start "$OUT"; shot 10_first_launch; stop
start "$NEWER"; shot 11_update_waiting
P=$(osascript -e 'tell application "System Events" to tell (first process whose name contains "orvale") to get {position, size} of window 1'); echo "window $P"
IFS=', ' read -r X Y W H <<< "$P"
[ -n "$H" ] && python3 - "$((X + W - 130))" "$((Y + H - 60))" <<'P'
import ctypes, sys, time
cg = ctypes.CDLL("/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices")
class Pt(ctypes.Structure): _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double)]
cg.CGEventCreateMouseEvent.restype = ctypes.c_void_p
cg.CGEventCreateMouseEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint32, Pt, ctypes.c_uint32]
cg.CGEventPost.argtypes = [ctypes.c_uint32, ctypes.c_void_p]
p = Pt(float(sys.argv[1]), float(sys.argv[2]))
for kind in (5, 1, 2):
    cg.CGEventPost(0, cg.CGEventCreateMouseEvent(None, kind, p, 0)); time.sleep(0.3)
P
burst 12_updating 14 0.3; sleep 12; shot 12_z_reopened; stop
start "$NEWER"; shot 13_updated; stop
tail -20 ~/Library/Logs/velopack*.log /tmp/velopack*.log 2>/dev/null
exit 0
