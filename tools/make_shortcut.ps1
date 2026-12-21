# Creates or refreshes the Orvale shortcuts: one next to Orvale.vbs and one on the desktop.
# Each runs wscript.exe on Orvale.vbs, with the cairn icon from brand/icon/orvale.ico.
# Each shortcut also carries the AppUserModelID "Orvale.Orvale" (the same ID the launcher and the game set, see
# crates/orvale_shell/src/taskbar.rs). That is what makes a taskbar pin of this shortcut group with the running
# launcher and game, instead of opening a second icon beside them.
# update_and_run.bat runs this on every update. It is safe to run again.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$vbs = Join-Path $root 'Orvale.vbs'
$icon = Join-Path $root 'brand\icon\orvale.ico'
$wscript = Join-Path $env:WINDIR 'System32\wscript.exe'
$appId = 'Orvale.Orvale'
if (-not (Test-Path -LiteralPath $vbs)) { throw "Orvale.vbs not found at $vbs" }
if (-not (Test-Path -LiteralPath $icon)) { throw "Icon not found at $icon" }

# Writes System.AppUserModel.ID into a .lnk through the shell's property store. WScript.Shell cannot do this.
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;
public static class OrvaleShortcutId {
    [StructLayout(LayoutKind.Sequential, Pack = 4)]
    public struct PROPERTYKEY { public Guid fmtid; public uint pid; }
    [StructLayout(LayoutKind.Explicit)]
    public struct PROPVARIANT {
        [FieldOffset(0)] public ushort vt;
        [FieldOffset(8)] public IntPtr pointerValue;
    }
    [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IPropertyStore {
        [PreserveSig] int GetCount(out uint count);
        [PreserveSig] int GetAt(uint index, out PROPERTYKEY key);
        [PreserveSig] int GetValue(ref PROPERTYKEY key, out PROPVARIANT value);
        [PreserveSig] int SetValue(ref PROPERTYKEY key, ref PROPVARIANT value);
        [PreserveSig] int Commit();
    }
    [ComImport, Guid("00021401-0000-0000-C000-000000000046")]
    public class CShellLink { }
    public static void Set(string lnkPath, string appId) {
        object link = new CShellLink();
        IPersistFile file = (IPersistFile)link;
        file.Load(lnkPath, 0);
        IPropertyStore store = (IPropertyStore)link;
        PROPERTYKEY key = new PROPERTYKEY();
        key.fmtid = new Guid("9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3");
        key.pid = 5;
        PROPVARIANT value = new PROPVARIANT();
        value.vt = 31; // VT_LPWSTR
        value.pointerValue = Marshal.StringToCoTaskMemUni(appId);
        try {
            int hr = store.SetValue(ref key, ref value);
            if (hr < 0) Marshal.ThrowExceptionForHR(hr);
            hr = store.Commit();
            if (hr < 0) Marshal.ThrowExceptionForHR(hr);
            file.Save(lnkPath, true);
        } finally {
            Marshal.FreeCoTaskMem(value.pointerValue);
        }
    }
}
"@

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
    [OrvaleShortcutId]::Set($path, $appId)
    Write-Output "Shortcut: $path"
}
