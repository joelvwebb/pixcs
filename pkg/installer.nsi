; The Windows installer. It installs for the one who runs it, so it needs no administrator. Built by build-exe.sh, which gives VERSION, FROM and OUT.
Unicode true
!include MUI2.nsh
Name "PixCS"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\PixCS"
InstallDirRegKey HKCU "Software\PixCS" "Folder"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "PixCS"
VIAddVersionKey FileDescription "PixCS, Pixel Combat Simulator, installer"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey LegalCopyright "MIT license"
!define MUI_ICON "${FROM}/pixcs.ico"
!define MUI_UNICON "${FROM}/pixcs.ico"
!define MUI_WELCOMEPAGE_TITLE "PixCS ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "This installs PixCS, Pixel Combat Simulator, for you alone, so it needs no administrator.$\r$\n$\r$\nAn older version is replaced. Your campaigns, your pilot and your settings stay."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\PixCS.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Play PixCS now"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!define GONE "Software\Microsoft\Windows\CurrentVersion\Uninstall\PixCS"
Section
  SetOutPath "$INSTDIR"
  File "/oname=PixCS.exe" "${FROM}/pixcs.exe"
  File "/oname=LICENSE.txt" "${FROM}/LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\PixCS.lnk" "$INSTDIR\PixCS.exe"
  CreateShortcut "$DESKTOP\PixCS.lnk" "$INSTDIR\PixCS.exe"
  WriteRegStr HKCU "Software\PixCS" "Folder" "$INSTDIR"
  WriteRegStr HKCU "${GONE}" "DisplayName" "PixCS"
  WriteRegStr HKCU "${GONE}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${GONE}" "DisplayIcon" "$INSTDIR\PixCS.exe"
  WriteRegStr HKCU "${GONE}" "Publisher" "PixCS"
  WriteRegStr HKCU "${GONE}" "URLInfoAbout" "https://pixcs.joelvwebb.com"
  WriteRegStr HKCU "${GONE}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${GONE}" "NoModify" 1
  WriteRegDWORD HKCU "${GONE}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${GONE}" "EstimatedSize" $0
SectionEnd
; The campaigns and settings in %APPDATA%\pixcs stay.
Section "Uninstall"
  Delete "$INSTDIR\PixCS.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\PixCS.lnk"
  Delete "$DESKTOP\PixCS.lnk"
  DeleteRegKey HKCU "${GONE}"
  DeleteRegKey HKCU "Software\PixCS"
SectionEnd
