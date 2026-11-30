' Double-click to start Orvale with no console window.
' It pulls main, builds the launcher and the game, and opens the launcher.
' If anything fails, a message box says so; run update_and_run.bat to see the details.
Set shell = CreateObject("WScript.Shell")
folder = CreateObject("Scripting.FileSystemObject").GetParentFolderName(WScript.ScriptFullName)
shell.CurrentDirectory = folder
shell.Environment("PROCESS")("TERRANE_NOPAUSE") = "1"
code = shell.Run("cmd /c """ & folder & "\update_and_run.bat""", 0, True)
If code <> 0 Then
  MsgBox "Orvale did not start. Run update_and_run.bat in the Orvale folder to see why.", 16, "Orvale"
End If
