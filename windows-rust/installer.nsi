; LedSync for Windows installer (NSIS 3). Built by build.sh: makensis -DVERSION=x.y -DDIST=<folder> -DOUT=<file> (Rust version: one LedSync.exe)
; Installs for the current user only (no administrator rights needed) in %LOCALAPPDATA%\Programs\LedSync.
Unicode true
!include "MUI2.nsh"

Name "LedSync"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\LedSync"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "LedSync ${VERSION}"
VIProductVersion "${VERSION}.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "LedSync"
VIAddVersionKey /LANG=1033 "FileDescription" "LedSync setup"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "GPL-3.0-or-later"

!define MUI_ICON "res\ledsync.ico"
!define MUI_UNICON "res\ledsync.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\LedSync.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "English"

!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\LedSync"

Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

Section "LedSync"
  ; an older LedSync that is still running would keep its files locked
  nsExec::Exec 'taskkill /IM LedSync.exe /F'
  nsExec::Exec 'taskkill /IM ledsync-audio.exe /F'
  Sleep 500
  SetOutPath "$INSTDIR"
  RMDir /r "$INSTDIR\runtime"
  RMDir /r "$INSTDIR\app"
  File /r "${DIST}\*.*"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\LedSync.lnk" "$INSTDIR\LedSync.exe"
  CreateShortcut "$DESKTOP\LedSync.lnk" "$INSTDIR\LedSync.exe"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "LedSync"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}" "Publisher" "LedSync contributors"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\LedSync.exe"
  WriteRegStr HKCU "${UNINST}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINST}" "URLInfoAbout" "https://github.com/IlGiurgi/LedSync"
  WriteRegDWORD HKCU "${UNINST}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM LedSync.exe /F'
  nsExec::Exec 'taskkill /IM ledsync-audio.exe /F'
  Sleep 500
  Delete "$SMPROGRAMS\LedSync.lnk"
  Delete "$DESKTOP\LedSync.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LedSync"
  DeleteRegKey HKCU "${UNINST}"
  RMDir /r "$INSTDIR\runtime"
  RMDir /r "$INSTDIR\app"
  Delete "$INSTDIR\*.*"
  RMDir "$INSTDIR"
  ; the settings in %APPDATA%\LedSync are kept, so a reinstall finds your lights again
SectionEnd
