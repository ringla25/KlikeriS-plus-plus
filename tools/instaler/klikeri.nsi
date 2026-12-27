; Windows instaler: za trenutnog korisnika, bez administratorskih prava
Unicode true
!ifdef LICNO ; sa AI slikama i snimcima ima oko 1 GB vec sazetih podataka
  SetCompressor zlib
!else
  SetCompressor /SOLID lzma
!endif
!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!define IME "KlikeriS++"
!define STARO "Upotrebi klikere"
!define KLJUC "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klikeri"
Name "${IME}"
OutFile "${IZLAZ}"
InstallDir "$LOCALAPPDATA\Programs\KlikeriS++"
InstallDirRegKey HKCU "Software\Klikeri" "Folder"
RequestExecutionLevel user
!define MUI_ICON "klikeri.ico"
!define MUI_UNICON "klikeri.ico"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SerbianLatin"
; Prozor instalera je sama igra (--instaler); sa njim se razgovara preko fajlova u $PLUGINSDIR, vidi src/ekran_instalera.rs
Var Prozor
!macro Upisi ime tekst
  FileOpen $9 "$PLUGINSDIR\${ime}.novo" w
  FileWriteUTF16LE /BOM $9 "${tekst}"
  FileClose $9
  Rename "$PLUGINSDIR\${ime}.novo" "$PLUGINSDIR\${ime}"
!macroend
!macro Javi ime tekst
  ${If} $Prozor != 0
    !insertmacro Upisi ${ime} "${tekst}"
  ${EndIf}
!macroend
!macro Cekaj
  ${If} $Prozor != 0
    System::Call "kernel32::WaitForSingleObject(p $Prozor, i -1)"
  ${EndIf}
!macroend
!macro Greska tekst
  !insertmacro Javi greska "${tekst}"
  !insertmacro Cekaj
  RMDir /r "$INSTDIR\novo"
  SetErrorLevel 2
  Quit
!macroend
Function .onInit
  StrCpy $Prozor 0
  InitPluginsDir
  SetOutPath "$PLUGINSDIR\ui"
  File /r winui\*.*
  ${If} ${Silent}
    ; /S /ORIGINAL=putanja [/IZDANJE=puna|original]
    ${GetParameters} $R0
    ${GetOptions} $R0 "/ORIGINAL=" $R1
    ClearErrors
    ExecWait '"$PLUGINSDIR\ui\klikeri.exe" --proveri-original "$R1"' $R2
    ${If} ${Errors}
    ${OrIf} $R2 != 0
      SetErrorLevel 3
      Quit
    ${EndIf}
    ClearErrors
    ${GetOptions} $R0 "/IZDANJE=" $R3
    ${If} ${Errors}
      StrCpy $R3 "puna"
    ${EndIf}
    !insertmacro Upisi original "$R1"
    !insertmacro Upisi izdanje "$R3"
    Return
  ${EndIf}
  ClearErrors
  Exec '"$PLUGINSDIR\ui\klikeri.exe" --instaler "$PLUGINSDIR" --folder "$INSTDIR" --mb ${MB} --meni "Start > ${IME}"'
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "Instaler ne moze da se pokrene. Potreban je 64-bitni Windows 10 ili noviji."
    Quit
  ${EndIf}
  ; prozor javlja svoj broj, preko koga se vidi da li jos radi
  StrCpy $0 0
  ${DoUntil} ${FileExists} "$PLUGINSDIR\pid"
    Sleep 100
    IntOp $0 $0 + 1
    ${If} $0 > 600
      Quit
    ${EndIf}
  ${Loop}
  FileOpen $9 "$PLUGINSDIR\pid" r
  FileReadUTF16LE $9 $1
  FileClose $9
  System::Call "kernel32::OpenProcess(i 0x100000, i 0, i $1) p .s"
  Pop $Prozor
  ${DoUntil} ${FileExists} "$PLUGINSDIR\izbor"
    System::Call "kernel32::WaitForSingleObject(p $Prozor, i 100) i .r2"
    ${If} $2 != 258
    ${AndIfNot} ${FileExists} "$PLUGINSDIR\izbor"
      SetErrorLevel 1
      Quit
    ${EndIf}
  ${Loop}
  FileOpen $9 "$PLUGINSDIR\izbor" r
  FileReadUTF16LE $9 $INSTDIR
  FileClose $9
  SetSilent silent
FunctionEnd
Function .onInstSuccess
  !insertmacro Javi gotovo "da"
  !insertmacro Cekaj
  ${If} ${FileExists} "$PLUGINSDIR\pokreni"
    SetOutPath "$INSTDIR"
    Exec '"$INSTDIR\klikeri.exe"'
  ${EndIf}
  SetOutPath "$TEMP"
FunctionEnd
Section
  ${GetRoot} "$INSTDIR" $0
  ${DriveSpace} "$0\" "/D=F /S=M" $1
  ${If} $1 != ""
  ${AndIf} $1 < ${MB}
    !insertmacro Greska "Nema dovoljno mesta na disku $0. Treba ${MB} MB, a slobodno je $1 MB."
  ${EndIf}
  ; sve se prvo kopira sa strane, pa prekid usred posla ne kvari vec instaliranu igru
  RMDir /r "$INSTDIR\novo"
  ClearErrors
  SetOverwrite try
  SetOutPath "$INSTDIR\novo"
  File win\klikeri.exe
  File win\SDL3.dll
  File win\SDL3-licenca.txt
  File win\CITAJ-ME.txt
  File win\klikeri.ico
  File /r win\data
  File /r win\telefon
  SetOutPath "$INSTDIR"
  ${If} ${Errors}
    !insertmacro Greska "Kopiranje nije uspelo. Proveri da li u taj folder sme da se piše."
  ${EndIf}
  ; original se prepisuje sa diska pravo u nov folder; ako nesto ne valja, poruku je vec prikazao prozor
  ExecWait '"$INSTDIR\novo\klikeri.exe" --prepisi-iz "$PLUGINSDIR" "$INSTDIR\novo\data"' $R2
  ${If} ${Errors}
  ${OrIf} $R2 != 0
    !insertmacro Cekaj
    RMDir /r "$INSTDIR\novo"
    SetErrorLevel 4
    Quit
  ${EndIf}
  Delete "$INSTDIR\klikeri.exe"
  ${If} ${Errors}
    !insertmacro Greska "Stara verzija ne može da se zameni. Zatvori igru, pa pokreni instaler ponovo."
  ${EndIf}
  Delete "$INSTDIR\SDL3.dll"
  Delete "$INSTDIR\SDL3-licenca.txt"
  Delete "$INSTDIR\CITAJ-ME.txt"
  Delete "$INSTDIR\klikeri.ico"
  RMDir /r "$INSTDIR\data"
  RMDir /r "$INSTDIR\telefon"
  ClearErrors
  Rename "$INSTDIR\novo\klikeri.exe" "$INSTDIR\klikeri.exe"
  Rename "$INSTDIR\novo\SDL3.dll" "$INSTDIR\SDL3.dll"
  Rename "$INSTDIR\novo\SDL3-licenca.txt" "$INSTDIR\SDL3-licenca.txt"
  Rename "$INSTDIR\novo\CITAJ-ME.txt" "$INSTDIR\CITAJ-ME.txt"
  Rename "$INSTDIR\novo\klikeri.ico" "$INSTDIR\klikeri.ico"
  Rename "$INSTDIR\novo\data" "$INSTDIR\data"
  Rename "$INSTDIR\novo\telefon" "$INSTDIR\telefon"
  ${If} ${Errors}
    !insertmacro Greska "Igra ne može da se upiše u izabrani folder."
  ${EndIf}
  RMDir "$INSTDIR\novo"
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
  Delete "$SMPROGRAMS\${STARO}.lnk"
  Delete "$DESKTOP\${STARO}.lnk"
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
  RMDir /r "$INSTDIR\telefon"
  Delete "$INSTDIR\ukloni.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${IME}.lnk"
  Delete "$DESKTOP\${IME}.lnk"
  DeleteRegKey HKCU "${KLJUC}"
  DeleteRegKey HKCU "Software\Klikeri"
SectionEnd
