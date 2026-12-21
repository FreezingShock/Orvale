<#
.SYNOPSIS
  Drop-storm GPU A/B: the same stress on the old and new drop paths, frame log and GPU pass times per run.

.DESCRIPTION
  Run ONE job at a time on the PC runner, with the game closed, from the test clone (C:\dev\orvale-test), never from
  C:\dev\Orvale. Sends no keystrokes (scripted input stays inside the app) and never writes the real settings.
  Builds release once, then runs 4 configs x 3 storms (about 12 x 50 s):
             old    TERRANE_DROP_LOD=0 TERRANE_GPU_PARTICLES=0 (the pre-#1692 behaviour; both are on by default now)
             lod    TERRANE_DROP_LOD=1 TERRANE_GPU_PARTICLES=0
             inst   TERRANE_DROP_LOD=1 TERRANE_GPU_PARTICLES=1   (opaque boxes only, pixel-identical)
             install TERRANE_DROP_LOD=1 TERRANE_GPU_PARTICLES=all (every box, a few pixels differ)
    storms:  farm   20 breaks/s, 40 items, 24 kinds, 6 blocks round the player (a Fortune farm)
             heavy  60 breaks/s, 99 items, 40 kinds, 10 blocks (worst case: the bag fills, overflow takes over)
             scatter 400 breaks/s for 5 s, 1 item, 60 kinds, 22 blocks (a thousand singles to see)
  Output in $Out\<config>_<storm>\: frame_log.txt (percentiles and gpu_<pass> medians), stderr.txt (drop_storm lines and char_prof lines: mean/worst ms of each part of the character span, every 2 s),
  shots, report.txt. summary.csv has one row per run.
#>
param(
    [string]$Repo = 'C:\dev\orvale-test',
    [string]$Out = 'C:\dev\drop-stress',
    [int]$Seed = 7
)
$ErrorActionPreference = 'Stop'
if (Get-Process terrane_app -ErrorAction SilentlyContinue) { throw 'terrane_app is running: close the game first.' }
Set-Location $Repo
cargo build --release -p orvale_game --locked
$exe = Join-Path $Repo 'target\release\terrane_app.exe'
$configs = [ordered]@{
    old  = @{ TERRANE_DROP_LOD = '0'; TERRANE_GPU_PARTICLES = '0' }
    lod  = @{ TERRANE_DROP_LOD = '1'; TERRANE_GPU_PARTICLES = '0' }
    inst = @{ TERRANE_DROP_LOD = '1'; TERRANE_GPU_PARTICLES = '1' }
    install = @{ TERRANE_DROP_LOD = '1'; TERRANE_GPU_PARTICLES = 'all' }
}
$storms = [ordered]@{
    farm    = '20,40,30,24,6'
    heavy   = '60,99,20,40,10'
    scatter = '400,1,5,60,22'
}
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$rows = @('config,storm,frames,p50_ms,p99_ms,worst_ms')
# Private settings so a run never touches the real ones (cheats on, as the GPU check does).
$appdata = Join-Path $Out 'appdata'
New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'Orvale') | Out-Null
Set-Content (Join-Path $appdata 'Orvale\settings.txt') 'cheats = true'
foreach ($c in $configs.Keys) {
    foreach ($s in $storms.Keys) {
        $dir = Join-Path $Out "${c}_$s"
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        $saved = @{}
        $vars = @{
            APPDATA = $appdata
            TERRANE_INPUT = (Join-Path $Repo 'docs\workflow\input-scripts\drop_storm.input')
            TERRANE_INPUT_OUT = $dir
            TERRANE_DROP_STORM = $storms[$s]
            TERRANE_GPU_TIME = '1'
            TERRANE_CHAR_PROFILE = '1'
            TERRANE_FRAME_LOG = (Join-Path $dir 'frame_log.txt')
        } + $configs[$c]
        foreach ($k in $vars.Keys) { $saved[$k] = [Environment]::GetEnvironmentVariable($k); [Environment]::SetEnvironmentVariable($k, $vars[$k]) }
        try {
            $p = Start-Process $exe -ArgumentList $Seed -RedirectStandardError (Join-Path $dir 'stderr.txt') -PassThru -WindowStyle Hidden
            if (-not $p.WaitForExit(120000)) { $p.Kill(); Write-Warning "$c $s timed out" }
        } finally {
            foreach ($k in $saved.Keys) { [Environment]::SetEnvironmentVariable($k, $saved[$k]) }
        }
        $log = Join-Path $dir 'frame_log.txt'
        $last = if (Test-Path $log) { Get-Content $log -Tail 1 } else { '' }
        $rows += "$c,$s,$($last -replace ',',';')"
        Write-Host "$c $s done: $last"
    }
}
$rows | Set-Content (Join-Path $Out 'summary.csv')
Write-Host "Results in $Out (summary.csv, per-run folders)."
