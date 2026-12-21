<#
.SYNOPSIS
  One batched real-GPU look pass over a day's new features: presets in one launch, a bone-block gallery launch,
  and the look-pass input scripts. Pictures only: nothing here is compared with a baseline.

.DESCRIPTION
  Run it in the PC's testing clone (C:\dev\orvale-test), never in C:\dev\Orvale, after building
  `cargo build --release -p orvale_game --locked`. It never sends keystrokes to the desktop: the window stays hidden,
  like gpu_check.ps1. Scripts run with APPDATA and ORVALE_CONFIG_DIR pointed at a private folder (cheats = true), so the real settings
  are never touched. Output: target\pc-out\look-pass\<sha7>\ (PNGs, report.md). A preset the build does not know logs
  "capture failed" in capture.err.txt and is listed as missing; that is expected for features not merged yet.
#>
param(
    [string]$Repo = (Get-Location).Path,
    [int]$Seed = 7,
    [int]$TimeoutMin = 20
)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $Repo 'target\release\terrane_app.exe'
if (-not (Test-Path $exe)) { throw "build first: cargo build --release -p orvale_game --locked ($exe missing)" }
$sha = (git -C $Repo rev-parse --short HEAD).Trim()
$out = Join-Path $Repo "target\pc-out\look-pass\$sha"
New-Item -ItemType Directory -Force -Path $out | Out-Null

# Wait until the process exits; Kill and return $false on timeout.
function Wait-Run($p) {
    $deadline = (Get-Date).AddMinutes($TimeoutMin)
    while (-not $p.HasExited) { if ((Get-Date) -gt $deadline) { $p.Kill(); return $false }; Start-Sleep -Milliseconds 500 }
    $p.WaitForExit(); return $true
}

# Presets, one launch. Each name is a match arm in capture.rs (docs/REFERENCE.md lists them).
$presets = @(
    'mob_fox', 'mob_farm', 'mob_levels', 'mob_hostiles', 'mob_wild',
    'dwarf_armour_leather_front', 'dwarf_armour_leather_side',
    'hand_hold_iron_spear', 'hand_hold_hunters_spear', 'hand_hold_leather_chestplate',
    'hand_hold_bone_block', 'hand_hold_bone_meal', 'hand_hold_bluebell', 'hand_hold_blue_dye',
    'mode_switcher', 'mode_toast', 'hud_tip_armour', 'hud_xp', 'hud_full',
    'hud_icons_armour', 'hud_icons_books',
    'hand_hold_sugarcane', 'hand_hold_paper', 'shore_band', 'waterline',
    'mob_fox+night', 'mob_levels+night'
)
# Every launch reads a private settings folder, never the PC's real one. APPDATA alone is not enough: the game's
# ORVALE_CONFIG_DIR wins over it, and a session that has it set (or a settings file with rebound keys) made the
# 13 Dec run press M with the Hearthbook on Z, so three scripts opened no menu.
$appData = Join-Path $out 'script-appdata'
$cfgDir = Join-Path $appData 'Orvale'
New-Item -ItemType Directory -Force -Path $cfgDir | Out-Null
Set-Content -Path (Join-Path $cfgDir 'settings.txt') -Value 'cheats = true' -Encoding ASCII
$realAppData = $env:APPDATA
$realCfg = $env:ORVALE_CONFIG_DIR
$env:APPDATA = $appData
$env:ORVALE_CONFIG_DIR = $cfgDir
$capDir = Join-Path $Repo 'captures'
New-Item -ItemType Directory -Force -Path $capDir | Out-Null
Remove-Item (Join-Path $capDir '*.png') -ErrorAction SilentlyContinue

function Run-Capture($list, $tag, $extraEnv) {
    # A single .capture file path runs that pose script instead of presets.
    $env:TERRANE_CAPTURE = if ($list.Count -eq 1 -and "$($list[0])" -like '*.capture') { "$($list[0])" } else { 'preset:' + ($list -join ',') }
    $env:TERRANE_CAPTURE_SIZE = '1280x720'
    foreach ($k in $extraEnv.Keys) { Set-Item -Path "Env:$k" -Value $extraEnv[$k] }
    try {
        $p = Start-Process -FilePath $exe -ArgumentList "$Seed" -WorkingDirectory $Repo -WindowStyle Hidden -PassThru `
            -RedirectStandardOutput (Join-Path $out "$tag.out.txt") -RedirectStandardError (Join-Path $out "$tag.err.txt")
        # Read the handle while the process runs: Start-Process -PassThru gives an empty ExitCode otherwise.
        $null = $p.Handle
        if (-not (Wait-Run $p)) { return "$tag TIMED OUT" }
        $code = $p.ExitCode
    } finally {
        Remove-Item Env:TERRANE_CAPTURE, Env:TERRANE_CAPTURE_SIZE -ErrorAction SilentlyContinue
        foreach ($k in $extraEnv.Keys) { Remove-Item -Path "Env:$k" -ErrorAction SilentlyContinue }
    }
    Copy-Item (Join-Path $capDir '*.png') $out -ErrorAction SilentlyContinue
    Remove-Item (Join-Path $capDir '*.png') -ErrorAction SilentlyContinue
    $failed = @(Select-String -Path (Join-Path $out "$tag.err.txt") -Pattern 'capture failed' -SimpleMatch -ErrorAction SilentlyContinue).Count
    # An empty exit code is not a failure by itself (the pictures and the failed-shot count say more).
    if (($null -ne $code -and $code -ne 0) -or $failed -gt 0) { return "$tag FAILED (exit $code, $failed failed shots, see $tag.err.txt)" }
    return "$tag ok"
}
$notes = @()
$notes += Run-Capture $presets 'presets' @{}
# Sugarcane on a river shore (poses from the sugarcane thread).
$notes += Run-Capture @((Join-Path $Repo 'docs\workflow\input-scripts\look_pass_cane.capture')) 'cane' @{}
# The block-art gallery (needs TERRANE_BLOCK_GALLERY=1): the bone block and every other block patch, from above.
$notes += Run-Capture @('block_gallery_wide', 'block_gallery') 'gallery' @{ TERRANE_BLOCK_GALLERY = '1' }

# Input scripts, each in its own empty folder with isolated settings (same rules as gpu_check.ps1).
$scripts = @('look_pass_talismans', 'look_pass_tooltips', 'mode_switcher', 'collections_milestones', 'station_blocks', 'banner_menu', 'enchant_table_walk', 'menu_fit_enchanting_table', 'hearthbook_profile_gear_art')
$rows = @()
foreach ($name in $scripts) {
    $file = Join-Path $Repo "docs\workflow\input-scripts\$name.input"
    if (-not (Test-Path $file)) { $rows += "| $name | missing | - |"; continue }
    $dir = Join-Path $out "input\$name"; $work = Join-Path $dir 'work'
    New-Item -ItemType Directory -Force -Path $work | Out-Null
    $env:TERRANE_INPUT = $file; $env:TERRANE_INPUT_OUT = $dir
    $extra = @(Select-String -Path $file -Pattern '^# env: ([A-Za-z0-9_]+)=(.*)$')
    foreach ($m in $extra) { Set-Item -Path ("Env:" + $m.Matches[0].Groups[1].Value) -Value $m.Matches[0].Groups[2].Value.Trim() }
    try {
        $p = Start-Process -FilePath $exe -ArgumentList "$Seed" -WorkingDirectory $work -WindowStyle Hidden -PassThru
        $null = $p.Handle
        $done = Wait-Run $p
    } finally {
        Remove-Item Env:TERRANE_INPUT, Env:TERRANE_INPUT_OUT -ErrorAction SilentlyContinue
        foreach ($m in $extra) { Remove-Item -Path ("Env:" + $m.Matches[0].Groups[1].Value) -ErrorAction SilentlyContinue }
        Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
    }
    $fails = 0; $pngs = @(Get-ChildItem $dir -Filter '*.png' -ErrorAction SilentlyContinue).Count
    $rep = Join-Path $dir 'report.txt'
    if (Test-Path $rep) { $fails = @(Select-String -Path $rep -Pattern '^FAIL ').Count }
    $rows += "| $name | $(if ($done) { "exit $($p.ExitCode)" } else { 'timed out' }) | $pngs shots, $fails failed checks |"
}

$env:APPDATA = $realAppData
if ($realCfg) { $env:ORVALE_CONFIG_DIR = $realCfg } else { Remove-Item Env:ORVALE_CONFIG_DIR -ErrorAction SilentlyContinue }
$shots = @(Get-ChildItem $out -Filter '*.png').Count
$missing = $presets | Where-Object { -not (Test-Path (Join-Path $out "$_.png")) }
@(
    "# Look pass $sha",
    "", ($notes -join '; '), "", "$shots preset/gallery PNGs. Presets with no picture: $($missing -join ', ')", "",
    '| script | result | output |', '| --- | --- | --- |') + $rows | Set-Content (Join-Path $out 'report.md') -Encoding UTF8
Write-Host "look pass done: $out"
