!include LogicLib.nsh
!include WinMessages.nsh

!define AGSYNC_WINDOWS_DIR "${__FILEDIR__}"
!define AGSYNC_DATA_DIR "$LOCALAPPDATA\agsync"
!define AGSYNC_DEFAULT_INSTALL_DIR "$LOCALAPPDATA\Programs\agsync"
!define MUI_CUSTOMFUNCTION_GUIINIT AgsyncInstallOutsideDataDir

!macro AGSYNC_INSTALL_OUTSIDE_DATA_DIR
  Push $R0
  Push $R1
  StrLen $R1 "${AGSYNC_DATA_DIR}\"
  StrCpy $R0 "$INSTDIR\" $R1
  ${If} $R0 == "${AGSYNC_DATA_DIR}\"
    StrCpy $INSTDIR "${AGSYNC_DEFAULT_INSTALL_DIR}"
  ${EndIf}
  Pop $R1
  Pop $R0
!macroend

Function AgsyncInstallOutsideDataDir
  !insertmacro AGSYNC_INSTALL_OUTSIDE_DATA_DIR
  System::Call 'kernel32::SetEnvironmentVariable(t "AGSYNC_NSIS_REINSTALL", t "1")'
FunctionEnd

!macro AGSYNC_USER_PATH ACTION DIR
  InitPluginsDir
  File "/oname=$PLUGINSDIR\agsync-user-path.ps1" "${AGSYNC_WINDOWS_DIR}\user-path.ps1"
  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\agsync-user-path.ps1" -Action ${ACTION} -Dir "${DIR}"'
  Pop $0
  ${If} $0 != 0
    DetailPrint "agsync: could not ${ACTION} ${DIR} in the user Path (exit $0)"
    MessageBox MB_OK|MB_ICONEXCLAMATION "agsync could not ${ACTION} ${DIR} in your user Path (exit $0). Edit the Path in the Windows environment variables settings by hand." /SD IDOK
  ${EndIf}
  System::Call 'user32::SendMessageTimeout(p ${HWND_BROADCAST}, i ${WM_SETTINGCHANGE}, p 0, t "Environment", i 0x2, i 5000, *p .r1)'
!macroend

; A running `agsync mcp-run` keeps agsync.exe open, and a silent install then skips the new CLI without
; an error. Windows lets a running exe be renamed, so it moves aside and the MCP goes on. The app
; check comes first: the template runs it after this hook, and a cancel there must keep the CLI.
; AgsyncMovedCli holds where this install put the old CLI, to give it back if the new one does not run.
Var AgsyncMovedCli

!macro AGSYNC_MOVE_CLI_ASIDE
  StrCpy $AgsyncMovedCli ""
  ${If} ${FileExists} "$INSTDIR\agsync.exe"
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    Push $0
    System::Call 'kernel32::GetTickCount() i .r0'
    ClearErrors
    Rename "$INSTDIR\agsync.exe" "$INSTDIR\agsync.exe.old-$0"
    ${If} ${Errors}
      DetailPrint "agsync: could not move the old agsync.exe aside; if it is in use, it stays"
    ${Else}
      StrCpy $AgsyncMovedCli "$INSTDIR\agsync.exe.old-$0"
    ${EndIf}
    Pop $0
  ${EndIf}
!macroend

; A copy cut short (full disk, antivirus, a skipped file) leaves no CLI that runs: the old one returns.
!macro AGSYNC_KEEP_A_WORKING_CLI
  ${If} $AgsyncMovedCli != ""
    Push $0
    nsExec::Exec /TIMEOUT=60000 '"$INSTDIR\agsync.exe" --version'
    Pop $0
    ${If} $0 != 0
      Delete "$INSTDIR\agsync.exe"
      Rename "$AgsyncMovedCli" "$INSTDIR\agsync.exe"
      DetailPrint "agsync: the new agsync.exe does not run ($0); the previous one was kept"
      MessageBox MB_OK|MB_ICONEXCLAMATION "The new agsync command line did not install; the previous one was kept. Run the installer again." /SD IDOK
    ${EndIf}
    Pop $0
  ${EndIf}
!macroend

; An aborted install skips the hook after the files.
Function .onInstFailed
  !insertmacro AGSYNC_KEEP_A_WORKING_CLI
FunctionEnd

; The copies still in use stay until a later install or uninstall.
!macro AGSYNC_DELETE_OLD_CLI
  Delete "$INSTDIR\agsync.exe.old-*"
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro AGSYNC_INSTALL_OUTSIDE_DATA_DIR
  SetOutPath $INSTDIR
  ${If} ${FileExists} "${AGSYNC_DATA_DIR}\uninstall.exe"
    Delete "${AGSYNC_DATA_DIR}\agsync-desktop.exe"
    Delete "${AGSYNC_DATA_DIR}\agsync.exe"
    Delete "${AGSYNC_DATA_DIR}\uninstall.exe"
  ${EndIf}
  Push $R0
  ReadRegStr $R0 SHCTX "${MANUPRODUCTKEY}" ""
  ${If} $R0 != ""
  ${AndIf} $R0 != $INSTDIR
    !insertmacro AGSYNC_USER_PATH remove $R0
  ${EndIf}
  Pop $R0
  !insertmacro AGSYNC_MOVE_CLI_ASIDE
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro AGSYNC_KEEP_A_WORKING_CLI
  !insertmacro AGSYNC_DELETE_OLD_CLI
  !insertmacro AGSYNC_USER_PATH add $INSTDIR
!macroend

!macro AGSYNC_CLI_UNINSTALL
  Push $0
  Push $1
  Push $2
  ReadEnvStr $1 AGSYNC_NSIS_REINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} $1 == ""
  ${AndIf} ${FileExists} "$INSTDIR\agsync.exe"
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    nsExec::ExecToStack /TIMEOUT=60000 '"$INSTDIR\agsync.exe" schedule status'
    Pop $0
    Pop $1
    ClearErrors
    ${WordFind} $1 "aponta para outro bin" "E+1{" $2
    ${IfNot} ${Errors}
      DetailPrint "agsync: the scheduled check runs another agsync, so its schedule and shell hook stay: $1"
    ${Else}
      DetailPrint "agsync: removing the scheduled check and the shell hook (agsync uninstall)"
      nsExec::ExecToLog /TIMEOUT=300000 '"$INSTDIR\agsync.exe" uninstall --yes'
      Pop $0
      ${If} $0 != 0
        DetailPrint "agsync: agsync uninstall failed ($0)"
        MessageBox MB_OK|MB_ICONEXCLAMATION "agsync uninstall failed ($0). The scheduled check or the shell hook may be left behind: with another agsync, run 'agsync schedule remove' and 'agsync hook remove', or remove them by hand. Your machine.toml and backups were kept." /SD IDOK
      ${EndIf}
    ${EndIf}
  ${EndIf}
  Pop $2
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro AGSYNC_CLI_UNINSTALL
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro AGSYNC_DELETE_OLD_CLI
  RMDir "$INSTDIR"
  ${If} $UpdateMode <> 1
    !insertmacro AGSYNC_USER_PATH remove $INSTDIR
    Push $1
    ReadEnvStr $1 AGSYNC_NSIS_REINSTALL
    ${If} $1 == ""
      DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "agsync"
      DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "agsync"
    ${EndIf}
    Pop $1
  ${EndIf}
!macroend
