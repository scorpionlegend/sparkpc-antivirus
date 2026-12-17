; SparkPC Antivirus - Windows installer (NSIS).
; Built by the release workflow with:
;   /DEXE=... /DOUTFILE=... /DICON=... /DLICENSE=... /DVERSION=...

Unicode true
!include "MUI2.nsh"

Name "SparkPC Antivirus"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\SparkPC Antivirus"
InstallDirRegKey HKLM "Software\SparkPC\Antivirus" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
BrandingText "SparkPC Antivirus ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "SparkPC Antivirus"
VIAddVersionKey "FileDescription" "SparkPC Antivirus installer"
VIAddVersionKey "FileVersion" "${VERSION}.0"
VIAddVersionKey "ProductVersion" "${VERSION}.0"
VIAddVersionKey "LegalCopyright" "MIT License"

!define MUI_ABORTWARNING
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_WELCOMEPAGE_TITLE "Welcome to the SparkPC Antivirus setup"
!define MUI_WELCOMEPAGE_TEXT "This wizard will install SparkPC Antivirus on your computer.$\r$\n$\r$\nClick Next to continue."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\sparkpc-antivirus.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch SparkPC Antivirus"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "SparkPC Antivirus" SecMain
  SetOutPath "$INSTDIR"
  File "${EXE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\SparkPC Antivirus.lnk" "$INSTDIR\sparkpc-antivirus.exe"
  CreateShortcut "$DESKTOP\SparkPC Antivirus.lnk" "$INSTDIR\sparkpc-antivirus.exe"

  WriteRegStr HKLM "Software\SparkPC\Antivirus" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus" "DisplayName" "SparkPC Antivirus"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus" "DisplayIcon" "$INSTDIR\sparkpc-antivirus.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus" "Publisher" "SparkPC"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\sparkpc-antivirus.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\SparkPC Antivirus.lnk"
  Delete "$DESKTOP\SparkPC Antivirus.lnk"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SparkPC-Antivirus"
  DeleteRegKey HKLM "Software\SparkPC\Antivirus"
SectionEnd
