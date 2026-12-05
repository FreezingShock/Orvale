' Double-click to start Orvale with no console window.
' It pulls main, builds the launcher and the game, and opens the launcher.
' If anything fails, a message box says so and the details go to build_log.txt in the Orvale folder.
' A build that is already running (a second double-click during an update, say) is not started twice: the open
' launcher is asked to show its window instead. The build writes launcher.building in the Orvale folder while it
' runs. A marker more than 20 minutes old is left over from a build that was stopped, so it is ignored.
Set shell = CreateObject("WScript.Shell")
Set fso = CreateObject("Scripting.FileSystemObject")
folder = fso.GetParentFolderName(WScript.ScriptFullName)
shell.CurrentDirectory = folder
building = folder & "\launcher.building"
shell.Environment("PROCESS")("TERRANE_NOPAUSE") = "1"

If fso.FileExists(building) Then
  If DateDiff("n", fso.GetFile(building).DateLastModified, Now) < 20 Then
    AskToRaise
    WScript.Quit 0
  End If
  fso.DeleteFile building, True
End If

Set marker = fso.CreateTextFile(building, True)
marker.Write Now
marker.Close
code = shell.Run("cmd /c """ & folder & "\scripts\update_and_run.bat""", 0, True)
If fso.FileExists(building) Then fso.DeleteFile building, True

If code = 3 Then
  MsgBox "Orvale started the previous version, because the new build failed." & vbCrLf & vbCrLf & "The details are in build_log.txt in the Orvale folder.", 64, "Orvale"
ElseIf code <> 0 Then
  MsgBox "Orvale did not start." & vbCrLf & vbCrLf & "The details are in build_log.txt in the Orvale folder. Run scripts\update_and_run.bat there to see them on screen.", 16, "Orvale"
End If

' Write the raise request the running launcher watches for (see single.rs). If no launcher is open, nothing reads it,
' and the next launcher takes it as its own raise request.
Sub AskToRaise()
  On Error Resume Next
  Dim request
  Set request = fso.CreateTextFile(shell.ExpandEnvironmentStrings("%APPDATA%") & "\Orvale\launcher.raise", True)
  request.Write "raise"
  request.Close
End Sub
