!include "MUI2.nsh"

Name "FranzReport"
OutFile "FranzReport-2.0.0-Setup.exe"
InstallDir "$LOCALAPPDATA\FranzReport"
InstallDirRegKey HKCU "Software\FranzReport" "InstallDir"
RequestExecutionLevel user

!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\franzreport.exe"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Indonesian"

Section "FranzReport" SecMain
  SetOutPath "$INSTDIR"
  File "..\src-tauri\target\release\franzreport.exe"
  File "..\src-tauri\icons\icon.ico"

  CreateDirectory "$SMPROGRAMS\FranzReport"
  CreateShortcut "$SMPROGRAMS\FranzReport\FranzReport.lnk" "$INSTDIR\franzreport.exe" "" "$INSTDIR\icon.ico"
  CreateShortcut "$SMPROGRAMS\FranzReport\Uninstall FranzReport.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\FranzReport.lnk" "$INSTDIR\franzreport.exe" "" "$INSTDIR\icon.ico"

  WriteRegStr HKCU "Software\FranzReport" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FranzReport" "DisplayName" "FranzReport"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FranzReport" "DisplayVersion" "2.0.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FranzReport" "Publisher" "FranzReport"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FranzReport" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\franzreport.exe"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\FranzReport\FranzReport.lnk"
  Delete "$SMPROGRAMS\FranzReport\Uninstall FranzReport.lnk"
  RMDir "$SMPROGRAMS\FranzReport"
  Delete "$DESKTOP\FranzReport.lnk"

  DeleteRegKey HKCU "Software\FranzReport"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FranzReport"
SectionEnd
