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
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro AGSYNC_USER_PATH add $INSTDIR
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    !insertmacro AGSYNC_USER_PATH remove $INSTDIR
  ${EndIf}
!macroend
