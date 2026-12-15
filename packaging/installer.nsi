Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!define VERSION "0.3.1"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\dfcgaming.OpenVideo"
!define PROG "Software\Classes\dfcgaming.OpenVideo.Video"
!define CAP "Software\dfcgaming\OpenVideo\Capabilities"
Name "OpenVideo"
OutFile "..\target\OpenVideo-0.3.1-x64-Setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\OpenVideo"
VIProductVersion "0.3.1.0"
VIAddVersionKey "ProductName" "OpenVideo"
VIAddVersionKey "CompanyName" "dfcgaming"
VIAddVersionKey "FileDescription" "OpenVideo Setup"
VIAddVersionKey "FileVersion" "0.3.1"
VIAddVersionKey "LegalCopyright" "OpenVideo contributors"
!define MUI_ICON "..\assets\OpenVideo.ico"
!define MUI_UNICON "..\assets\OpenVideo.ico"
!define MUI_WELCOMEPAGE_TEXT "Install OpenVideo for your Windows account.$\r$\n$\r$\nThe first launch downloads the playback engine (31 MB) from GitHub and checks its SHA-256 digest. Later launches work offline.$\r$\n$\r$\nYour default apps will stay unchanged."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\openvideo.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK "OpenVideo requires 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd
Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\OpenVideo\openvideo.exe"
  File "..\LICENSE"
  File "..\THIRD-PARTY.txt"
  File "..\README.md"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\OpenVideo.lnk" "$INSTDIR\openvideo.exe"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "OpenVideo"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "dfcgaming"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\openvideo.exe"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
  WriteRegStr HKCU "${PROG}" "" "OpenVideo video"
  WriteRegStr HKCU "${PROG}\DefaultIcon" "" "$INSTDIR\openvideo.exe,0"
  WriteRegStr HKCU "${PROG}\shell\open\command" "" '"$INSTDIR\openvideo.exe" "%1"'
  WriteRegStr HKCU "${CAP}" "ApplicationName" "OpenVideo"
  WriteRegStr HKCU "${CAP}" "ApplicationDescription" "Play local videos with OpenVideo"
  WriteRegStr HKCU "${CAP}" "ApplicationIcon" "$INSTDIR\openvideo.exe,0"
  WriteRegStr HKCU "Software\RegisteredApplications" "dfcgaming.OpenVideo" "${CAP}"
  !macro Associate ext
    WriteRegStr HKCU "${CAP}\FileAssociations" ".${ext}" "dfcgaming.OpenVideo.Video"
  !macroend
  !insertmacro Associate mp4
  !insertmacro Associate mkv
  !insertmacro Associate mov
  !insertmacro Associate avi
  !insertmacro Associate webm
  !insertmacro Associate wmv
  !insertmacro Associate m4v
  !insertmacro Associate mpg
  !insertmacro Associate mpeg
  !insertmacro Associate flv
  !insertmacro Associate m2ts
  !insertmacro Associate mts
  !insertmacro Associate 3gp
  !insertmacro Associate 3g2
  !insertmacro Associate ogv
  !insertmacro Associate vob
  !insertmacro Associate m2v
  !insertmacro Associate divx
  !insertmacro Associate mxf
  !insertmacro Associate f4v
  !insertmacro Associate rmvb
  !insertmacro Associate ts
  !insertmacro Associate 3gp2
  !insertmacro Associate 3gpp
  !insertmacro Associate asf
  !insertmacro Associate m1v
  !insertmacro Associate m2t
  !insertmacro Associate mp2v
  !insertmacro Associate mp4v
  !insertmacro Associate mpe
  !insertmacro Associate mpeg4
  !insertmacro Associate ogm
  !insertmacro Associate xvid
  !insertmacro Associate mk3d
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\OpenVideo.lnk"
  DeleteRegKey HKCU "${UNKEY}"
  DeleteRegKey HKCU "${PROG}"
  DeleteRegKey HKCU "${CAP}"
  DeleteRegValue HKCU "Software\RegisteredApplications" "dfcgaming.OpenVideo"
  Delete "$INSTDIR\openvideo.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
