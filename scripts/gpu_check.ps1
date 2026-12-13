<#
.SYNOPSIS
  Orvale GPU check: pull main, build release, capture one batch of presets, diff against the last good set.

.DESCRIPTION
  Run by a Windows scheduled task on Nathan's PC every few minutes (setup: docs/workflow/gpu-check.md).
  It does nothing unless origin/main has moved since the last run. It never sends keystrokes or clicks,
  never changes focus, and never kills a running game: if terrane_app.exe is open it skips the run and
  tries again on the next poll.

  Outputs (all outside the repo, in C:\dev\gpu-check):
    runs\<sha7>\            the PNGs of that run, plus report.md
    latest.md               the report of the newest run
    baseline\               the last accepted set of PNGs, the thing new runs are compared with
    last_sha.txt            the main commit the last finished run was built from

.PARAMETER Accept
  Copy the newest run's PNGs into baseline\ (after a human has looked at them and agreed the change is intended).

.PARAMETER Force
  Run even when main has not moved since the last run.
#>
param(
    [string]$Repo = 'C:\dev\Orvale',
    [string]$WorkRoot = 'C:\dev\gpu-check',
    [int]$Seed = 7,
    [double]$MaxChangedFraction = 0.02,   # a shot fails when more than this share of its coarse pixels moved
    [int]$ColorTolerance = 16,            # a coarse pixel counts as moved when a channel differs by more than this (0-255)
    [int]$BuildTimeoutMin = 40,
    [int]$RunTimeoutMin = 15,
    [switch]$Accept,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'

# Built-in presets run in ONE launch. Each name is a match arm in presets() in crates/terrane_app/src/capture.rs.
# Keep this list to shots the look depends on: sky, water, shadow, plants, village, HUD, menu.
$Presets = @(
    'spawn', 'plaza', 'far_view', 'shadow_close', 'ring_water', 'underwater',
    'village_aerial', 'sky_clouds', 'leaves_mid', 'plants_autumn', 'plants_meadow',
    'hud_tip', 'button_line'
)

Add-Type -AssemblyName System.Drawing

$runsDir     = Join-Path $WorkRoot 'runs'
$baseDir     = Join-Path $WorkRoot 'baseline'
$lastShaFile = Join-Path $WorkRoot 'last_sha.txt'
$latestFile  = Join-Path $WorkRoot 'latest.md'
$exe         = Join-Path $Repo 'target\release\terrane_app.exe'
New-Item -ItemType Directory -Force -Path $WorkRoot, $runsDir, $baseDir | Out-Null

# Process.WaitForExit(ms) can leave ExitCode unset, which read as a failed build. Poll for HasExited instead,
# then call the no-argument WaitForExit so ExitCode is filled in. Returns $false on timeout.
function Wait-Exit($proc, [int]$ms) {
    $deadline = (Get-Date).AddMilliseconds($ms)
    while (-not $proc.HasExited) {
        if ((Get-Date) -gt $deadline) { return $false }
        Start-Sleep -Milliseconds 500
    }
    $proc.WaitForExit(); $proc.Refresh()
    return $true
}
function Write-Log([string]$msg) {
    $line = '{0} {1}' -f (Get-Date -Format 's'), $msg
    Add-Content -Path (Join-Path $WorkRoot 'gpu_check.log') -Value $line
}

function Invoke-Git {
    param([string[]]$GitArgs)
    # Windows PowerShell 5.1 turns git's stderr into terminating errors under 'Stop'; read the exit code instead.
    $prev = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { $out = & git -C $Repo @GitArgs 2>&1 } finally { $ErrorActionPreference = $prev }
    if ($LASTEXITCODE -ne 0) { throw "git $($GitArgs -join ' ') failed: $out" }
    return $out
}

# Compare two PNGs at 1/8 size with a bicubic downscale. Averaging away fine detail means small
# jitter (a few pixels of shadow or grass) does not fail a shot, while a moved shadow, a missing
# plant or a colour shift does. Returns the share of coarse pixels that moved.
function Get-Thumb([string]$path, [int]$div = 8) {
    $src = [System.Drawing.Bitmap]::FromFile($path)
    try {
        $w = [int][Math]::Max(1, $src.Width / $div)
        $h = [int][Math]::Max(1, $src.Height / $div)
        $dst = New-Object System.Drawing.Bitmap -ArgumentList $w, $h
        $g = [System.Drawing.Graphics]::FromImage($dst)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.DrawImage($src, 0, 0, $w, $h)
        $g.Dispose()
        return $dst
    } finally { $src.Dispose() }
}

function Compare-Shot([string]$newPath, [string]$oldPath) {
    $a = Get-Thumb $newPath
    $b = Get-Thumb $oldPath
    try {
        if ($a.Width -ne $b.Width -or $a.Height -ne $b.Height) {
            return [pscustomobject]@{ Fraction = 1.0; Note = 'picture size changed' }
        }
        $moved = 0
        $total = $a.Width * $a.Height
        for ($y = 0; $y -lt $a.Height; $y++) {
            for ($x = 0; $x -lt $a.Width; $x++) {
                $p = $a.GetPixel($x, $y); $q = $b.GetPixel($x, $y)
                if ([Math]::Abs($p.R - $q.R) -gt $ColorTolerance -or
                    [Math]::Abs($p.G - $q.G) -gt $ColorTolerance -or
                    [Math]::Abs($p.B - $q.B) -gt $ColorTolerance) { $moved++ }
            }
        }
        return [pscustomobject]@{ Fraction = $moved / $total; Note = '' }
    } finally { $a.Dispose(); $b.Dispose() }
}

# ---- 1. Is there anything new on main? -------------------------------------------------------
try {
    Invoke-Git @('fetch', '--quiet', 'origin', 'main') | Out-Null
    $sha = (Invoke-Git @('rev-parse', 'origin/main')).Trim()
} catch {
    Write-Log "fetch failed: $_"; exit 1
}
$short = $sha.Substring(0, 7)
$lastSha = if (Test-Path $lastShaFile) { (Get-Content $lastShaFile -Raw).Trim() } else { '' }
if ($sha -eq $lastSha -and -not $Force -and -not $Accept) { exit 0 }

# ---- 2. Do not run while the game is open (the capture would share the GPU with a player) -----
if (Get-Process -Name terrane_app -ErrorAction SilentlyContinue) {
    Write-Log "skipped ${short}: terrane_app is running, will retry"; exit 0
}

# ---- 3. Accept mode: promote the newest run to the baseline, then stop ----------------------
if ($Accept) {
    $newest = Get-ChildItem $runsDir -Directory | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $newest) { Write-Log 'accept: no run to accept'; exit 1 }
    Remove-Item (Join-Path $baseDir '*.png') -ErrorAction SilentlyContinue
    Copy-Item (Join-Path $newest.FullName '*.png') $baseDir
    Write-Log "accepted run $($newest.Name) as the baseline"
    exit 0
}

# ---- 4. Update the checkout to main: fast-forward only, never overwrite local work ----------
try {
    $dirty = (Invoke-Git @('status', '--porcelain', '--untracked-files=no'))
    if ($dirty) { throw "checkout has local changes, not touching it: $dirty" }
    Invoke-Git @('switch', 'main') | Out-Null
    Invoke-Git @('merge', '--ff-only', 'origin/main') | Out-Null
} catch {
    Write-Log "update failed for ${short}: $_"; exit 1
}

# ---- 5. Release build. Only orvale_game: the capture needs terrane_app.exe. Building the launcher too fails
#         with 'Access is denied' when orvale_launcher.exe is open, which blocks the whole check.
# ---------------------------------------------------------------------------------------------
Push-Location $Repo
try {
    # Plain call, not Start-Process: its ExitCode was unreliable here and read every good build as failed.
    $buildOut = Join-Path $WorkRoot 'build.out.txt'
    $buildErr = Join-Path $WorkRoot 'build.err.txt'
    # cargo writes progress to stderr; under 'Stop' that would become a terminating error, so relax it here.
    $prevEap = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
    try { & cargo build --release -p orvale_game --locked > $buildOut 2> $buildErr } finally { $ErrorActionPreference = $prevEap }
    if ($LASTEXITCODE -ne 0) { Write-Log "build failed for ${short}, see build.err.txt"; exit 1 }
} finally { Pop-Location }

# ---- 6. One batched capture launch -----------------------------------------------------------
$runDir = Join-Path $runsDir $short
New-Item -ItemType Directory -Force -Path $runDir | Out-Null
$capDir = Join-Path $Repo 'captures'
New-Item -ItemType Directory -Force -Path $capDir | Out-Null
Remove-Item (Join-Path $capDir '*.png') -ErrorAction SilentlyContinue   # generated, gitignored

$env:TERRANE_CAPTURE = 'preset:' + ($Presets -join ',')
$env:TERRANE_CAPTURE_SIZE = '1280x720'
try {
    # The app prints a "saved" line per shot on stderr. Keep it in the run folder, not on the console.
    $capOut = Join-Path $runDir 'capture.out.txt'
    $capErr = Join-Path $runDir 'capture.err.txt'
    $cap = Start-Process -FilePath $exe -ArgumentList "$Seed" -WorkingDirectory $Repo -WindowStyle Hidden -PassThru -RedirectStandardOutput $capOut -RedirectStandardError $capErr
    if (-not (Wait-Exit $cap ($RunTimeoutMin * 60 * 1000))) { $cap.Kill(); Write-Log "capture timed out for $short"; exit 1 }
} finally {
    Remove-Item Env:TERRANE_CAPTURE, Env:TERRANE_CAPTURE_SIZE -ErrorAction SilentlyContinue
}

if (Test-Path $capErr) {
    $capFails = @(Select-String -Path $capErr -Pattern 'capture failed' -SimpleMatch)
    if ($capFails.Count -gt 0) { Write-Log "capture reported $($capFails.Count) failed shot(s), see $capErr" }
}
$shots = Get-ChildItem $capDir -Filter '*.png'
$missing = $Presets | Where-Object { -not (Test-Path (Join-Path $capDir "$_.png")) }
Copy-Item (Join-Path $capDir '*.png') $runDir -ErrorAction SilentlyContinue

# ---- 7. Compare with the baseline ------------------------------------------------------------
$rows = @()
$fails = 0
foreach ($shot in $shots) {
    $base = Join-Path $baseDir $shot.Name
    if (-not (Test-Path $base)) {
        $rows += "| $($shot.BaseName) | - | NEW (no baseline) |"; continue
    }
    $r = Compare-Shot $shot.FullName $base
    if ($r.Note) { $status = "FAIL ($($r.Note))"; $fails++ }
    elseif ($r.Fraction -gt $MaxChangedFraction) { $status = 'FAIL'; $fails++ }
    else { $status = 'ok' }
    $rows += '| {0} | {1:P2} | {2} |' -f $shot.BaseName, $r.Fraction, $status
}

# ---- 7b. Scripted input: one hidden launch per script, in sequence ----------------------------
$inputRows = @()
$inputFails = 0
$inputDir = Join-Path $runDir 'input'
# Scripts never read Nathan's own settings: they run with APPDATA pointed at a private folder whose settings enable
# cheats (the creative scripts need /gamemode) and keep the default binds. A script that rebinds keys or unbinds W
# then cannot leak into his real settings.txt (7 Dec: a rebind check unbound W there).
$scriptAppData = Join-Path $runDir 'script-appdata'
New-Item -ItemType Directory -Force -Path (Join-Path $scriptAppData 'Orvale') | Out-Null
Set-Content -Path (Join-Path $scriptAppData 'Orvale\settings.txt') -Value 'cheats = true' -Encoding ASCII
$realAppData = $env:APPDATA
$realCfgDir = $env:ORVALE_CONFIG_DIR   # the game prefers this over APPDATA, so scripts must set it too
foreach ($script in Get-ChildItem (Join-Path $Repo 'docs\workflow\input-scripts') -Filter '*.input' -ErrorAction SilentlyContinue) {
    $name = $script.BaseName
    $outDir = Join-Path $inputDir $name
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
    $env:TERRANE_INPUT = $script.FullName
    $env:TERRANE_INPUT_OUT = $outDir
    $env:APPDATA = $scriptAppData
    $env:ORVALE_CONFIG_DIR = (Join-Path $scriptAppData 'Orvale')
    # A script can ask for environment variables with header lines `# env: NAME=VALUE` (a lab such as TERRANE_DOOR_LAB).
    $scriptEnv = @(Select-String -Path $script.FullName -Pattern '^# env: ([A-Za-z0-9_]+)=(.*)$')
    foreach ($m in $scriptEnv) { Set-Item -Path ("Env:" + $m.Matches[0].Groups[1].Value) -Value $m.Matches[0].Groups[2].Value.Trim() }
    try {
        # Each script starts in its own empty folder: the game keeps edits and the clock in saves/ next to the working
        # directory, and a block or bed placed by one script made the next one miss its aim (12 Dec: station blocks and
        # doors left in the plaza, Winter day 15 on the clock).
        $workDir = Join-Path $outDir 'work'
        if (Test-Path $workDir) { Remove-Item -Recurse -Force $workDir }
        New-Item -ItemType Directory -Force -Path $workDir | Out-Null
        $run = Start-Process -FilePath $exe -ArgumentList "$Seed" -WorkingDirectory $workDir -WindowStyle Hidden -PassThru
        $finished = (Wait-Exit $run ($RunTimeoutMin * 60 * 1000))
        if (-not $finished) { $run.Kill() }
        Remove-Item -Recurse -Force $workDir -ErrorAction SilentlyContinue
    } finally {
        Remove-Item Env:TERRANE_INPUT, Env:TERRANE_INPUT_OUT -ErrorAction SilentlyContinue
        foreach ($m in $scriptEnv) { Remove-Item -Path ("Env:" + $m.Matches[0].Groups[1].Value) -ErrorAction SilentlyContinue }
        $env:APPDATA = $realAppData
        if ($realCfgDir) { $env:ORVALE_CONFIG_DIR = $realCfgDir } else { Remove-Item Env:ORVALE_CONFIG_DIR -ErrorAction SilentlyContinue }
    }
    if (-not $finished) { $inputRows += "| $name | timed out | FAIL |"; $inputFails++; continue }
    # A script that wrote no PASS or FAIL line checked nothing, so it fails loudly even when it exits 0.
    $checks = @()
    $reportFile = Join-Path $outDir 'report.txt'
    if (Test-Path $reportFile) { $checks = @(Select-String -Path $reportFile -Pattern '^(PASS|FAIL) ') }
    # A screenshot-only script has no expect lines by design: exit 0 with at least one 'shot' line counts as a capture.
    $shotLines = @()
    if (Test-Path $reportFile) { $shotLines = @(Select-String -Path $reportFile -Pattern '^shot ') }
    if ($checks.Count -eq 0 -and $run.ExitCode -eq 0 -and $shotLines.Count -gt 0) { $note = "exit 0, capture only, $($shotLines.Count) shots"; $status = 'capture' }
    elseif ($checks.Count -eq 0) { $note = 'no PASS or FAIL lines'; $status = 'FAIL'; $inputFails++ }
    elseif ($run.ExitCode -eq 0) { $note = "exit 0, $($checks.Count) checks"; $status = 'PASS' }
    else { $note = "exit $($run.ExitCode)"; $status = 'FAIL'; $inputFails++ }
    $inputRows += "| $name | $note | $status |"
}
$fails += $inputFails
$inputTable = if ($inputRows.Count -gt 0) { $inputRows } else { @('| none | - | no scripts in docs/workflow/input-scripts |') }
$report = @()
$report += "# GPU check $short"
$report += ''
$report += "- main: $sha"
$report += "- finished: $(Get-Date -Format 's')"
$report += "- presets: $($Presets.Count), pictures: $($shots.Count), missing: $(if ($missing) { $missing -join ', ' } else { 'none' })"
$report += "- thresholds: a shot fails above $([int]($MaxChangedFraction*100))% of coarse pixels moved (channel diff > $ColorTolerance)"
$report += ''
$report += '| shot | moved | result |'
$report += '|---|---|---|'
$report += $rows
$report += ''
$report += if ($fails -eq 0 -and -not $missing) { 'Result: PASS' } else { "Result: CHECK ($fails differ, $($missing.Count) missing). Pictures: $runDir" }
$report += ''
$report += '## Scripted input'
$report += ''
$report += '| script | run | result |'
$report += '|---|---|---|'
$report += $inputTable
$report | Set-Content -Path (Join-Path $runDir 'report.md') -Encoding utf8
Copy-Item (Join-Path $runDir 'report.md') $latestFile -Force

Set-Content -Path $lastShaFile -Value $sha -Encoding ascii
Write-Log "done ${short}: $fails differ, $($missing.Count) missing, $($shots.Count) pictures"
exit 0






