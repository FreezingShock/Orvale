# Creates or refreshes the Orvale shortcuts: one next to Orvale.vbs and one on the desktop.
# Each runs wscript.exe on Orvale.vbs, with the cairn icon from brand/icon/orvale.ico.
# update_and_run.bat runs this on every update. It is safe to run again.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$vbs = Join-Path $root 'Orvale.vbs'
$icon = Join-Path $root 'brand\icon\orvale.ico'
$wscript = Join-Path $env:WINDIR 'System32\wscript.exe'
if (-not (Test-Path -LiteralPath $vbs)) { throw "Orvale.vbs not found at $vbs" }
if (-not (Test-Path -LiteralPath $icon)) { throw "Icon not found at $icon" }

$shell = New-Object -ComObject WScript.Shell
$desktop = [Environment]::GetFolderPath('Desktop')
$paths = @((Join-Path $root 'Orvale.lnk'), (Join-Path $desktop 'Orvale.lnk'))
foreach ($path in $paths) {
    $link = $shell.CreateShortcut($path)
    $link.TargetPath = $wscript
    $link.Arguments = '"' + $vbs + '"'
    $link.WorkingDirectory = $root
    $link.IconLocation = "$icon,0"
    $link.Description = 'Orvale'
    $link.Save()
    Write-Output "Shortcut: $path"
}
