# 2026-12-12 Long-play audit
## Made
Script long_play_audit.input, tools/audit_long_play.sh, particle pool `dropped` counter shown in script `log` lines, audit page.
## Verified (and how)
Cloud lavapipe run end to end (11.5 min); particles unit test passes (cargo test -p terrane_core particles).
## Not verified
Real-GPU hitches, pop-in, os_private creep (+250 MB claim), particle saturation in a long fight, PowerShell path.
## Next
One PC job with the script (see audit page); fix what it shows.
