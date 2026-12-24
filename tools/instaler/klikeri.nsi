; Windows instaler: za trenutnog korisnika, bez administratorskih prava
Unicode true
SetCompress off
!include MUI2.nsh
!include FileFunc.nsh
!define IME "Upotrebi klikere"
!define KLJUC "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klikeri"
Name "${IME}"
OutFile "${IZLAZ}"
InstallDir "$LOCALAPPDATA\Programs\Klikeri"
InstallDirRegKey HKCU "Software\Klikeri" "Folder"
RequestExecutionLevel user
!define MUI_ICON "klikeri.ico"
!define MUI_UNICON "klikeri.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\klikeri.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SerbianLatin"
Section
  SetOutPath "$INSTDIR"
  File win\klikeri.exe
  File win\SDL3.dll
  File win\SDL3-licenca.txt
  File win\CITAJ-ME.txt
  File win\klikeri.ico
  File /r win\data
  WriteUninstaller "$INSTDIR\ukloni.exe"
  WriteRegStr HKCU "Software\Klikeri" "Folder" "$INSTDIR"
  WriteRegStr HKCU "${KLJUC}" "DisplayName" "${IME}"
  WriteRegStr HKCU "${KLJUC}" "DisplayVersion" "${VERZIJA}"
  WriteRegStr HKCU "${KLJUC}" "DisplayIcon" "$INSTDIR\klikeri.ico"
  WriteRegStr HKCU "${KLJUC}" "UninstallString" '"$INSTDIR\ukloni.exe"'
  WriteRegStr HKCU "${KLJUC}" "QuietUninstallString" '"$INSTDIR\ukloni.exe" /S'
  WriteRegDWORD HKCU "${KLJUC}" "NoModify" 1
  WriteRegDWORD HKCU "${KLJUC}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${KLJUC}" "EstimatedSize" "$0"
  CreateShortCut "$SMPROGRAMS\${IME}.lnk" "$INSTDIR\klikeri.exe" "" "$INSTDIR\klikeri.ico"
  CreateShortCut "$DESKTOP\${IME}.lnk" "$INSTDIR\klikeri.exe" "" "$INSTDIR\klikeri.ico"
SectionEnd
Section Uninstall
  ; brise se samo ono sto je instaler postavio; rezultati u %APPDATA%\klikeri ostaju
  Delete "$INSTDIR\klikeri.exe"
  Delete "$INSTDIR\SDL3.dll"
  Delete "$INSTDIR\SDL3-licenca.txt"
  Delete "$INSTDIR\CITAJ-ME.txt"
  Delete "$INSTDIR\klikeri.ico"
  RMDir /r "$INSTDIR\data"
  Delete "$INSTDIR\ukloni.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${IME}.lnk"
  Delete "$DESKTOP\${IME}.lnk"
  DeleteRegKey HKCU "${KLJUC}"
  DeleteRegKey HKCU "Software\Klikeri"
SectionEnd
