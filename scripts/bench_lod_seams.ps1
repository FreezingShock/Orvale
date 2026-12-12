<#
.SYNOPSIS
  LOD seam A/B on the PC: an old build (before the coarse-band fix) against the new one, alternating runs.

.DESCRIPTION
  One job for the PC queue. Needs two release builds, each in its own worktree:
    -Old  repo folder at origin/main from before the fix (build: cargo build --release -p orvale_game)
    -New  repo folder at the seam-fix branch
  Runs each capture preset with vsync off and a held pose, so the settled frame log gives GPU-bound frame times, and keeps
  the PNGs of both builds side by side (<Out>\<preset>_old.png, _new.png) for a look and a pixel diff.
  Never touches settings, sends no input. Close the game first.
#>
param(
    [Parameter(Mandatory = $true)][string]$Old,
    [Parameter(Mandatory = $true)][string]$New,
    [string]$Out = 'C:\dev\Orvale\target\pc-out\lod-seams',
    [int]$Reps = 3,
    [int]$Hold = 20,
    [string]$Size = '1920x1080',
    [string[]]$Presets = @('far_view', 'ring_band', 'terraces', 'forest_edge_wide', 'plaza')
)
$ErrorActionPreference = 'Stop'
if (Get-Process terrane_app -ErrorAction SilentlyContinue) { throw 'the game is open; close it and run again' }
New-Item -ItemType Directory -Force $Out | Out-Null
$rows = @()
foreach ($preset in $Presets) {
    for ($r = 1; $r -le $Reps; $r++) {
        foreach ($which in 'old', 'new') {
            $repo = if ($which -eq 'old') { $Old } else { $New }
            $exe = Join-Path $repo 'target\release\terrane_app.exe'
            if (-not (Test-Path $exe)) { throw "build first: $exe missing" }
            $dir = Join-Path $Out ("{0}_{1}_r{2}" -f $preset, $which, $r)
            New-Item -ItemType Directory -Force $dir | Out-Null
            $log = Join-Path $dir 'frames.txt'
            $env:TERRANE_FRAME_LOG = $log
            $env:TERRANE_FRAME_LOG_SETTLED = '1'
            $env:TERRANE_CAPTURE_HOLD = "$Hold"
            $env:TERRANE_CAPTURE = "preset:$preset"
            $env:TERRANE_CAPTURE_SIZE = $Size
            $p = Start-Process -FilePath $exe -ArgumentList '7' -WorkingDirectory $dir -PassThru -WindowStyle Minimized
            if (-not $p.WaitForExit(600000)) { $p.Kill(); Write-Warning "timeout $preset $which"; continue }
            $last = Get-Content $log -ErrorAction SilentlyContinue | Where-Object { $_ -match 'p50=' } | Select-Object -Last 1
            $p50 = if ($last -match 'p50=([0-9.]+)ms') { [double]$Matches[1] } else { [double]::NaN }
            $p99 = if ($last -match 'p99=([0-9.]+)ms') { [double]$Matches[1] } else { [double]::NaN }
            $png = Join-Path $dir "captures\$preset.png"
            if (($r -eq 1) -and (Test-Path $png)) { Copy-Item $png (Join-Path $Out ("{0}_{1}.png" -f $preset, $which)) -Force }
            $rows += [pscustomobject]@{ preset = $preset; build = $which; rep = $r; p50 = $p50; p99 = $p99 }
            "{0} {1} rep={2} p50={3}ms p99={4}ms" -f $preset, $which, $r, $p50, $p99
        }
    }
}
'--- medians (ms) ---'
foreach ($g in $rows | Group-Object preset, build) {
    $a = $g.Group.p50 | Sort-Object
    $b = $g.Group.p99 | Sort-Object
    "{0}  p50 median={1}  p99 median={2}" -f $g.Name, $a[[int][math]::Floor($a.Count / 2)], $b[[int][math]::Floor($b.Count / 2)]
}
$rows | Export-Csv (Join-Path $Out 'summary.csv') -NoTypeInformation
foreach ($k in 'TERRANE_FRAME_LOG','TERRANE_FRAME_LOG_SETTLED','TERRANE_CAPTURE_HOLD','TERRANE_CAPTURE','TERRANE_CAPTURE_SIZE') { Remove-Item "env:$k" -ErrorAction SilentlyContinue }
