# Photographs every screen a player meets on Windows, on GitHub's machine: windows.ps1 <installer> <newer> <pictures>.
# Mesa (a software OpenGL) stands in for the graphics card that machine lacks; it is never shipped.
param([string]$Out, [string]$Newer, [string]$Pics)
$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force $Pics | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public class U {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  public struct R { public int L, T, Rt, B; }
}
'@
[U]::SetProcessDPIAware() | Out-Null
function Shot($name) {
  $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  $g = [System.Drawing.Graphics]::FromImage($i)
  $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $i.Save("$Pics\$name.png"); $g.Dispose(); $i.Dispose()
}
function Burst($name, $count, $ms) { for ($n = 0; $n -lt $count; $n++) { Shot ("{0}_{1:d2}" -f $name, $n); Start-Sleep -Milliseconds $ms } }
$App = "$env:LOCALAPPDATA\Orvale"
function Stop-Orvale { Get-Process orvale_launcher, terrane_app -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1 }
function Start-Orvale($feed) {
  Copy-Item "$env:RUNNER_TEMP\mesa\x64\*.dll" "$App\current\" -Force
  $env:ORVALE_UPDATE_FEED = $feed; $env:GALLIUM_DRIVER = 'llvmpipe'
  Start-Process "$App\current\orvale_launcher.exe"; Start-Sleep 9
}
function Click-Button { # the round-cornered button, bottom right of the launcher
  $p = Get-Process orvale_launcher -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1
  if (-not $p) { Write-Host 'no launcher window'; return }
  $r = New-Object U+R; [U]::GetWindowRect($p.MainWindowHandle, [ref]$r) | Out-Null
  Write-Host "window $($r.L) $($r.T) $($r.Rt) $($r.B)"
  [U]::SetForegroundWindow($p.MainWindowHandle) | Out-Null
  [U]::SetCursorPos($r.Rt - 130, $r.B - 60) | Out-Null; Start-Sleep -Milliseconds 400
  [U]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 120; [U]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
}
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2

# 1. The downloaded file, marked as coming from the internet like a browser would.
$dl = "$env:USERPROFILE\Downloads"; New-Item -ItemType Directory -Force $dl | Out-Null
Copy-Item "$Out\Orvale-Windows-Setup.exe" $dl; $setup = "$dl\Orvale-Windows-Setup.exe"
Set-Content -Path $setup -Stream Zone.Identifier -Value "[ZoneTransfer]`r`nZoneId=3"
explorer.exe $dl; Start-Sleep 5; Shot '1_downloads'

# 2. The security warning. SmartScreen is turned on as on a home PC; it may still not show on a server.
New-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer' SmartScreenEnabled -Value 'Warn' -Force | Out-Null
New-Item 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Force | Out-Null
New-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' EnableSmartScreen -Value 1 -PropertyType DWord -Force | Out-Null
explorer.exe $setup; Start-Sleep 8; Shot '2_warning'
Get-Process smartscreen, consent, Orvale-Windows-Setup -ErrorAction SilentlyContinue | Format-Table Name, Id
Get-Process Orvale-Windows-Setup, smartscreen -ErrorAction SilentlyContinue | Stop-Process -Force
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 1

# 3. Installing.
Unblock-File $setup; Start-Process $setup; Burst '3_install' 24 250
Start-Sleep 5; Stop-Orvale

# 4. The desktop icon and the Start menu.
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2; Shot '4_desktop'
[System.Windows.Forms.SendKeys]::SendWait('^{ESC}'); Start-Sleep 3; [System.Windows.Forms.SendKeys]::SendWait('Orvale'); Start-Sleep 5; Shot '5_start_menu'
[System.Windows.Forms.SendKeys]::SendWait('{ESC}'); [System.Windows.Forms.SendKeys]::SendWait('{ESC}'); Start-Sleep 1

# 5. First launch, an update waiting, updating, updated.
Start-Orvale $Out; Shot '6_first_launch'; Stop-Orvale
Start-Orvale $Newer; Shot '7_update_waiting'
Click-Button; Burst '8_updating' 24 200; Start-Sleep 12; Shot '8_z_reopened'; Stop-Orvale
Start-Orvale $Newer; Shot '9_updated'; Stop-Orvale

# 6. Uninstalling.
Start-Process 'ms-settings:appsfeatures'; Start-Sleep 8; Shot '10_apps_list'
Get-Process SystemSettings -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Process appwiz.cpl; Start-Sleep 5; Shot '10_programs_list'
Start-Process "$App\Update.exe" 'uninstall'; Burst '11_uninstall' 16 300
Get-Content "$App\*.log", "$env:TEMP\velopack*.log" -Tail 15 -ErrorAction SilentlyContinue
exit 0
