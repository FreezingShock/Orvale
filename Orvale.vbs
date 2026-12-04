' Double-click to start Orvale with no console window.
' It pulls main, builds the launcher and the game, and opens the launcher.
' If anything fails, a message box says so and the details go to build_log.txt in the Orvale folder.
Set shell = CreateObject("WScript.Shell")
folder = CreateObject("Scripting.FileSystemObject").GetParentFolderName(WScript.ScriptFullName)
shell.CurrentDirectory = folder
shell.Environment("PROCESS")("TERRANE_NOPAUSE") = "1"
code = shell.Run("cmd /c """ & folder & "\update_and_run.bat""", 0, True)
If code = 3 Then
  MsgBox "Orvale started the previous version, because the new build failed." & vbCrLf & vbCrLf & "The details are in build_log.txt in the Orvale folder.", 64, "Orvale"
ElseIf code <> 0 Then
  MsgBox "Orvale did not start." & vbCrLf & vbCrLf & "The details are in build_log.txt in the Orvale folder. Run update_and_run.bat there to see them on screen.", 16, "Orvale"
End If
