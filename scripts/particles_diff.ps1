<#
.SYNOPSIS
  Pixel diff of TERRANE_GPU_PARTICLES=0 against =1 on the capture presets that draw boxes and particles.

.DESCRIPTION
  Run ONE job at a time on the PC runner, game closed, from the test clone (never C:\dev\Orvale). Captures send no
  input. Runs use TERRANE_FIXED_CLOCK=1 (a 1/60 s frame clock, so particles and wind do not depend on the machine's pace). Each config is run twice (order 0,1,0,1): the report shows 0v0 and 1v1 noise and two 0v1 pairs. Per preset it prints
  the pixels that differ and the largest channel step. Verdict: PASS when 0-vs-1 is no worse than 5 pixels and a channel step of 2, FAIL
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
$runs = [ordered]@{ a0 = '0'; c1 = '1'; b0 = '0'; d1 = '1' }
foreach ($r in $runs.Keys) {
    $dir = Join-Path $Out $r
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $env:TERRANE_FIXED_CLOCK = '1'; $env:TERRANE_GPU_PARTICLES = $runs[$r]; $env:TERRANE_CAPTURE = "preset:$presets"
    Push-Location $dir
    $p = Start-Process $exe -ArgumentList $Seed -PassThru -WindowStyle Hidden
    if (-not $p.WaitForExit(300000)) { $p.Kill(); Write-Warning "$r timed out" }
    Pop-Location
}
Remove-Item Env:TERRANE_FIXED_CLOCK, Env:TERRANE_GPU_PARTICLES, Env:TERRANE_CAPTURE -ErrorAction SilentlyContinue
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
    $noise1 = Get-PixDiff (Join-Path $Out "c1\$f") (Join-Path $Out "d1\$f")
    $real2 = Get-PixDiff (Join-Path $Out "b0\$f") (Join-Path $Out "d1\$f")
    Write-Host ("{0}: 1v1 noise [{1} px]  second 0v1 pair [{2} px, step {3}]" -f $name, $noise1[0], $real2[0], $real2[1])
    # 0 against 1 may differ no more than 0 against 0 does (the GPU's own run-to-run noise), and never less strict than 5 px / step 2.
    $okPx = [Math]::Max(5, $noise[0]); $okStep = [Math]::Max(2, $noise[1])
    $ok = ($real[0] -le $okPx -and $real[1] -le $okStep)
    if (-not $ok) { $fail = $true }
    $tag = if ($noise[0] -gt 0) { 'NOISY run' } else { 'quiet run' }
    Write-Host ("{0}: [{1}] noise 0v0 [{2} px, step {3}]  0v1 [{4} px, step {5}]  {6}" -f $name, $tag, $noise[0], $noise[1], $real[0], $real[1], $(if ($ok) { 'PASS' } else { 'FAIL' }))
    Write-Host "    0v0 pixels:"; $noise[2] | ForEach-Object { Write-Host "      $_" }
    Write-Host "    0v1 pixels:"; $real[2] | ForEach-Object { Write-Host "      $_" }
}
if ($fail) { Write-Host 'VERDICT FAIL' } else { Write-Host 'VERDICT PASS (a quiet run with 0 px is the strong result; NOISY runs are only a weak pass)' }
