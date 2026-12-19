<#
.SYNOPSIS
  Pixel diff of TERRANE_GPU_PARTICLES=0 against =1 on the capture presets that draw boxes and particles.

.DESCRIPTION
  Run ONE job at a time on the PC runner, game closed, from the test clone (never C:\dev\Orvale). Captures send no
  input. Each config is run twice, so the report also shows the run-to-run noise (0 against 0). Per preset it prints
  the pixels that differ and the largest channel step. A preset whose 0-vs-0 differs is skipped as noisy
  (hud_drops moves with the clock). Verdict: PASS when 0-vs-1 is no worse than 5 pixels and a channel step of 2, FAIL
  otherwise; a FAIL lists the first differing pixels (x,y, colour with 0 -> colour with 1).
#>
param([string]$Repo = 'C:\dev\orvale-test', [string]$Out = 'C:\dev\particles-diff', [int]$Seed = 7)
$ErrorActionPreference = 'Stop'
if (Get-Process terrane_app -ErrorAction SilentlyContinue) { throw 'terrane_app is running: close the game first.' }
Add-Type -AssemblyName System.Drawing
Set-Location $Repo
cargo build --release -p orvale_game --locked
$exe = Join-Path $Repo 'target\release\terrane_app.exe'
$presets = 'ability_cleave_50,ability_frostfall_62,ambient_night'
$runs = [ordered]@{ a0 = '0'; b0 = '0'; c1 = '1' }
foreach ($r in $runs.Keys) {
    $dir = Join-Path $Out $r
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $env:TERRANE_GPU_PARTICLES = $runs[$r]; $env:TERRANE_CAPTURE = "preset:$presets"
    Push-Location $dir
    $p = Start-Process $exe -ArgumentList $Seed -PassThru -WindowStyle Hidden
    if (-not $p.WaitForExit(300000)) { $p.Kill(); Write-Warning "$r timed out" }
    Pop-Location
}
Remove-Item Env:TERRANE_GPU_PARTICLES, Env:TERRANE_CAPTURE -ErrorAction SilentlyContinue
function Get-PixDiff($x, $y) {
    $a = [System.Drawing.Bitmap]::FromFile($x); $b = [System.Drawing.Bitmap]::FromFile($y)
    $n = 0; $m = 0; $where = @()
    for ($i = 0; $i -lt $a.Width; $i++) { for ($j = 0; $j -lt $a.Height; $j++) {
        $p = $a.GetPixel($i, $j); $q = $b.GetPixel($i, $j)
        $d = [Math]::Max([Math]::Abs($p.R - $q.R), [Math]::Max([Math]::Abs($p.G - $q.G), [Math]::Abs($p.B - $q.B)))
        if ($d -gt 0) { $n++; if ($d -gt $m) { $m = $d }
            if ($where.Count -lt 12) { $where += ("({0},{1}) {2},{3},{4} -> {5},{6},{7}" -f $i, $j, $p.R, $p.G, $p.B, $q.R, $q.G, $q.B) } } } }
    $a.Dispose(); $b.Dispose()
    return , @($n, $m, $where)
}
$fail = $false
foreach ($name in $presets.Split(',')) {
    $f = "captures\$name.png"
    $noise = Get-PixDiff (Join-Path $Out "a0\$f") (Join-Path $Out "b0\$f")
    $real = Get-PixDiff (Join-Path $Out "a0\$f") (Join-Path $Out "c1\$f")
    if ($noise[0] -gt 0) { Write-Host "${name}: NOISY (0v0 differs by $($noise[0]) px): not a fair test, skipped"; continue }
    $ok = ($real[0] -le 5 -and $real[1] -le 2)
    if (-not $ok) { $fail = $true }
    if (-not $ok) { $real[2] | ForEach-Object { Write-Host "    $_" } }
    Write-Host ("{0}: noise 0v0 [{1} px, {2}]  0v1 [{3} px, step {4}]  {5}" -f $name, $noise[0], $noise[1], $real[0], $real[1], $(if ($ok) { 'PASS' } else { 'FAIL' }))
}
if ($fail) { Write-Host 'VERDICT FAIL' } else { Write-Host 'VERDICT PASS' }
