!include LogicLib.nsh
!include WinMessages.nsh

!define AGSYNC_WINDOWS_DIR "${__FILEDIR__}"
!define AGSYNC_DATA_DIR "$LOCALAPPDATA\agsync"
!define AGSYNC_DEFAULT_INSTALL_DIR "$LOCALAPPDATA\Programs\agsync"
!define MUI_CUSTOMFUNCTION_GUIINIT AgsyncInstallOutsideDataDir

!macro AGSYNC_INSTALL_OUTSIDE_DATA_DIR
  ${If} $INSTDIR == "${AGSYNC_DATA_DIR}"
    StrCpy $INSTDIR "${AGSYNC_DEFAULT_INSTALL_DIR}"
  ${EndIf}
!macroend

Function AgsyncInstallOutsideDataDir
  !insertmacro AGSYNC_INSTALL_OUTSIDE_DATA_DIR
FunctionEnd

!macro AGSYNC_USER_PATH ACTION
  InitPluginsDir
  File "/oname=$PLUGINSDIR\agsync-user-path.ps1" "${AGSYNC_WINDOWS_DIR}\user-path.ps1"
  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\agsync-user-path.ps1" -Action ${ACTION} -Dir "$INSTDIR"'
  Pop $0
  ${If} $0 != 0
    DetailPrint "agsync: could not ${ACTION} $INSTDIR in the user Path (exit $0)"
  ${EndIf}
  System::Call 'user32::SendMessageTimeout(p ${HWND_BROADCAST}, i ${WM_SETTINGCHANGE}, p 0, t "Environment", i 0x2, i 5000, *p .r1)'
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro AGSYNC_INSTALL_OUTSIDE_DATA_DIR
  SetOutPath $INSTDIR
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro AGSYNC_USER_PATH add
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    !insertmacro AGSYNC_USER_PATH remove
  ${EndIf}
!macroend
