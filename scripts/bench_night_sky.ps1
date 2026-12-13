<#
.SYNOPSIS
  Night sky A/B bench: TERRANE_STARS_FAST=0 (old path) against 1 (default fast path), alternating runs.

.DESCRIPTION
  One job for the PC queue. Build release first (cargo build --release -p orvale_game). Runs from a scratch folder,
  never touches settings, sends no input. Each run holds the pose so the settled frame log fires; capture mode runs
  with vsync off, so frame times show the GPU work. Writes one summary line per run and the medians.
#>
param(
    [string]$Repo = 'C:\dev\Orvale',
    [string]$Out = 'C:\dev\Orvale\target\pc-out\night-sky',
    [int]$Reps = 3,
    [int]$Hold = 20,
    [string]$Size = '1920x1080',
    [string[]]$Presets = @('night_sky_up+h=22', 'night_seam+h=1', 'sky_aurora+h=23'),
    # -Split: fast path on, and TERRANE_SKY_DIAG drops one part per run (0 none, 1 galaxy, 2 star layers,
    # 4 constellations, 8 aurora, 15 all) so each part's GPU cost is the difference from 0. Diagnostic only.
    [switch]$Split
)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $Repo 'target\release\terrane_app.exe'
if (-not (Test-Path $exe)) { throw "build first: $exe missing" }
if (Get-Process terrane_app -ErrorAction SilentlyContinue) { throw 'the game is open; close it and run again' }
New-Item -ItemType Directory -Force $Out | Out-Null
$rows = @()
foreach ($preset in $Presets) {
    for ($r = 1; $r -le $Reps; $r++) {
        $modes = if ($Split) { '0', '1', '2', '4', '8', '15' } else { 'f0', 'f1' }
        foreach ($mode in $modes) {
            $fast = if ($Split) { '1' } else { $mode.Substring(1) }
            $diag = if ($Split) { $mode } else { '0' }
            $dir = Join-Path $Out ("{0}_f{1}_d{2}_r{3}" -f ($preset -replace '[^a-z0-9]', '_'), $fast, $diag, $r)
            New-Item -ItemType Directory -Force $dir | Out-Null
            $log = Join-Path $dir 'frames.txt'
            $env:TERRANE_STARS_FAST = $fast
            $env:TERRANE_SKY_DIAG = $diag
            $env:TERRANE_FRAME_LOG = $log
            $env:TERRANE_FRAME_LOG_SETTLED = '1'
            $env:TERRANE_CAPTURE_HOLD = "$Hold"
            $env:TERRANE_CAPTURE_NOIMAGE = '1'
            $env:TERRANE_CAPTURE = "preset:$preset"
            $env:TERRANE_CAPTURE_SIZE = $Size
            $p = Start-Process -FilePath $exe -WorkingDirectory $dir -PassThru -WindowStyle Minimized
            if (-not $p.WaitForExit(600000)) { $p.Kill(); Write-Warning "timeout $preset fast=$fast" ; continue }
            $last = Get-Content $log -ErrorAction SilentlyContinue | Where-Object { $_ -match 'p50=' } | Select-Object -Last 1
            $p50 = if ($last -match 'p50=([0-9.]+)ms') { [double]$Matches[1] } else { [double]::NaN }
            $rows += [pscustomobject]@{ preset = $preset; fast = $fast; diag = $diag; rep = $r; p50 = $p50 }
            "{0} fast={1} diag={2} rep={3} p50={4}ms" -f $preset, $fast, $diag, $r, $p50
        }
    }
}
'--- medians (ms, frame p50) ---'
foreach ($g in $rows | Group-Object preset, fast, diag) {
    $v = $g.Group.p50 | Sort-Object
    "{0}  median={1}" -f $g.Name, $v[[int][math]::Floor($v.Count / 2)]
}
$rows | Export-Csv (Join-Path $Out 'summary.csv') -NoTypeInformation
foreach ($k in 'TERRANE_STARS_FAST','TERRANE_SKY_DIAG','TERRANE_FRAME_LOG','TERRANE_FRAME_LOG_SETTLED','TERRANE_CAPTURE_HOLD','TERRANE_CAPTURE_NOIMAGE','TERRANE_CAPTURE','TERRANE_CAPTURE_SIZE') { Remove-Item "env:$k" -ErrorAction SilentlyContinue }
