<#
.SYNOPSIS
  Frame times on the PC for fixed scenes, compared with the shared baseline in the repo.

.DESCRIPTION
  Run it from a checkout of the branch to measure (the PC runner's test clone, never C:\dev\Orvale) with the game
  closed. It builds release, holds each scene with no screenshot (a screenshot stalls the game about 210 ms) and
  reads the settled frame log. Each scene runs -Reps times and the median is kept. It sends no input, and it uses a
  private settings folder, so Nathan's own settings neither change nor change the numbers.

  It writes <Out>\pc-frametimes.csv and <Out>\report.md. The shared baseline is
  docs\workflow\baselines\pc-frametimes.csv. To update it after an intended change, copy the new csv over it and
  commit it with that change: the diff is the record of what moved.

  Each row carries its own limits (p50_limit, p99_limit, percent): how far the reps of that run lay apart,
  (highest - lowest) / median, never under -FloorPct. A later run is SLOWER when its median is above the
  baseline median by more than that.

  Exit code: 0 nothing got slower, 1 a scene got slower than the limit or could not be measured.
#>
param(
    [string]$Out = "$env:TEMP\orvale-perf",
    [int]$Reps = 3,
    [int]$Hold = 20,
    [string]$Size = '1920x1080',
    [int]$FloorPct = 5,         # the smallest limit a scene can get, in percent
    [switch]$NoBuild
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (Get-Process terrane_app -ErrorAction SilentlyContinue) { throw 'the game is open; close it and run again' }

# name, preset, extra variables. gallery is a fixed lab (no world generation in view); far_view and plaza are seed 7,
# so their numbers only compare while the world digest is the same.
$Scenes = @(
    @{ Name = 'gallery';  Preset = 'block_gallery_wide+d=36+h=13'; Env = @{ TERRANE_BLOCK_GALLERY = '1' }; World = $false },
    @{ Name = 'far_view'; Preset = 'far_view'; Env = @{}; World = $true },
    @{ Name = 'plaza';    Preset = 'plaza';    Env = @{}; World = $true }
)

Push-Location $repo
try {
    $prev = $ErrorActionPreference; $ErrorActionPreference = 'Continue'   # cargo writes progress to stderr
    if (-not $NoBuild) {
        & cargo build --release -p orvale_game --locked 2>&1 | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'build failed' }
    }
    $digestLine = & cargo run --release -q -p orvale_core --bin digest 2>$null | Where-Object { $_ -match '^seed 7:' }
    $commit = (& git rev-parse --short HEAD)
    $ErrorActionPreference = $prev
} finally { Pop-Location }
$digest = if ($digestLine) { ($digestLine -split '\s+')[2] } else { '' }
if (-not $digest) { throw 'could not compute the world digest' }
$exe = Join-Path $repo 'target\release\terrane_app.exe'

New-Item -ItemType Directory -Force $Out | Out-Null
$config = Join-Path $Out 'config\Orvale'
New-Item -ItemType Directory -Force $config | Out-Null
Set-Content (Join-Path $config 'settings.txt') 'cheats = true' -Encoding ASCII
$oldConfig = $env:ORVALE_CONFIG_DIR

function Median($values) { $s = @($values | Sort-Object); $s[[int][Math]::Floor($s.Count / 2)] }
function LimitPct($values) {
    $s = @($values | Sort-Object)
    [int][Math]::Max($FloorPct, [Math]::Ceiling(100 * ($s[-1] - $s[0]) / (Median $s)))
}

$rows = @()
try {
    $env:ORVALE_CONFIG_DIR = $config
    foreach ($scene in $Scenes) {
        $p50 = @(); $p99 = @()
        for ($r = 1; $r -le $Reps; $r++) {
            $dir = Join-Path $Out ("{0}_r{1}" -f $scene.Name, $r)
            if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
            New-Item -ItemType Directory -Force $dir | Out-Null
            $log = Join-Path $dir 'frames.txt'
            $vars = @{
                TERRANE_FRAME_LOG = $log; TERRANE_FRAME_LOG_SETTLED = '1'; TERRANE_CAPTURE_HOLD = "$Hold"
                TERRANE_CAPTURE_NOIMAGE = '1'; TERRANE_CAPTURE = "preset:$($scene.Preset)"; TERRANE_CAPTURE_SIZE = $Size
            } + $scene.Env
            foreach ($k in $vars.Keys) { Set-Item "env:$k" $vars[$k] }
            try {
                $p = Start-Process -FilePath $exe -ArgumentList '7' -WorkingDirectory $dir -PassThru -WindowStyle Minimized
                if (-not $p.WaitForExit(600000)) { $p.Kill(); Write-Warning "timeout: $($scene.Name)" }
            } finally {
                foreach ($k in $vars.Keys) { Remove-Item "env:$k" -ErrorAction SilentlyContinue }
            }
            $last = Get-Content $log -ErrorAction SilentlyContinue | Where-Object { $_ -match ' p50=' } | Select-Object -Last 1
            if ($last -match ' p50=([0-9.]+)ms .* p99=([0-9.]+)ms ') { $p50 += [double]$Matches[1]; $p99 += [double]$Matches[2] }
        }
        $rows += [pscustomobject]@{
            scene = $scene.Name
            p50   = if ($p50.Count) { Median $p50 } else { '' }
            p99   = if ($p99.Count) { Median $p99 } else { '' }
            p50_limit = if ($p50.Count) { LimitPct $p50 } else { '' }
            p99_limit = if ($p99.Count) { LimitPct $p99 } else { '' }
            size  = $Size; commit = $commit; digest = $digest; date = (Get-Date -Format 'yyyy-MM-dd')
        }
    }
} finally {
    if ($oldConfig) { $env:ORVALE_CONFIG_DIR = $oldConfig } else { Remove-Item env:ORVALE_CONFIG_DIR -ErrorAction SilentlyContinue }
}
$rows | Export-Csv (Join-Path $Out 'pc-frametimes.csv') -NoTypeInformation

$baseFile = Join-Path $repo 'docs\workflow\baselines\pc-frametimes.csv'
$base = @{}
if (Test-Path $baseFile) { Import-Csv $baseFile | ForEach-Object { $base[$_.scene] = $_ } }
$report = @("# Frame times $commit ($Size, median of $Reps)", '', '| scene | p50 ms | p99 ms | baseline p50 / p99 | result |', '|---|---|---|---|---|')
$bad = 0
foreach ($row in $rows) {
    $b = $base[$row.scene]
    $world = ($Scenes | Where-Object { $_.Name -eq $row.scene }).World
    $was = if ($b) { "$($b.p50) (+$($b.p50_limit)%) / $($b.p99) (+$($b.p99_limit)%)" } else { '-' }
    if ($row.p50 -eq '') { $result = 'FAIL: no settled frames'; $bad++ }
    elseif (-not $b) { $result = 'NEW (no baseline)' }
    elseif ($b.size -ne $Size) { $result = "FAIL: baseline is $($b.size)"; $bad++ }
    elseif ($world -and $b.digest -ne $digest) { $result = 'FAIL: WORLD CHANGED since the baseline, look at the pose and update it'; $bad++ }
    elseif ($row.p50 -gt [double]$b.p50 * (1 + [double]$b.p50_limit / 100) -or $row.p99 -gt [double]$b.p99 * (1 + [double]$b.p99_limit / 100)) { $result = 'SLOWER'; $bad++ }
    else { $result = 'ok' }
    $report += "| $($row.scene) | $($row.p50) | $($row.p99) | $was | $result |"
}
$report | Set-Content (Join-Path $Out 'report.md') -Encoding utf8
$report
exit [int]($bad -gt 0)
