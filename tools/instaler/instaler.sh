#!/bin/sh
# Upotrebi klikere - instaler. Pokretanje: sh Klikeri-*.run   (opcije: --pomoc)
# Instalira samo za trenutnog korisnika, bez administratorske lozinke i bez interneta.
SUMA=@SUMA@; RED=@RED@; MB=@MB@; IME="Upotrebi klikere"
PODACI=${XDG_DATA_HOME:-$HOME/.local/share}; U=$PODACI/klikeri-igra; TIHO=; DESKTOP=1
while [ $# -gt 0 ]; do case $1 in
  --folder) U=$2; shift ;;
  --tiho) TIHO=1 ;;
  --bez-desktopa) DESKTOP= ;;
  *) echo "Upotreba: sh $0 [--folder DIR] [--tiho] [--bez-desktopa]"; echo "Podrazumevani folder: $U"; [ "$1" = --pomoc ] && exit 0; exit 2 ;;
esac; shift; done
if [ -z "$TIHO" ] && [ ! -t 0 ]; then [ -n "$WAYLAND_DISPLAY$DISPLAY" ] && { command -v kdialog >/dev/null && P=k || { command -v zenity >/dev/null && P=z; }; }; fi
reci() { echo "$1"; case $P in k) kdialog --title "$IME" --msgbox "$1" ;; z) zenity --info --title="$IME" --text="$1" ;; esac 2>/dev/null; }
greska() { echo "GRESKA: $1" >&2; case $P in k) kdialog --title "$IME" --error "$1" ;; z) zenity --error --title="$IME" --text="$1" ;; esac 2>/dev/null; [ -n "$NOVO" ] && rm -rf "$NOVO"; exit 1; }
PITANJE="Instalirati igru \"$IME\" ($MB MB) u folder
$U ?"
if [ -z "$TIHO" ]; then case $P in
  k) kdialog --title "$IME" --yesno "$PITANJE" || exit 1 ;;
  z) zenity --question --title="$IME" --text="$PITANJE" || exit 1 ;;
  *) [ -t 0 ] || greska "Pokreni instaler iz terminala: sh $0"; printf '%s [D/n] ' "$PITANJE"; read -r o; case $o in [nN]*) exit 1 ;; esac ;;
esac; fi
[ "$(uname -m)" = x86_64 ] || greska "Igra radi samo na 64-bitnim Intel i AMD racunarima (x86_64)."
case $U in /*) ;; *) U=$PWD/$U ;; esac
if [ -e "$U" ] && [ ! -e "$U/.klikeri" ]; then [ -d "$U" ] && [ -z "$(ls -A "$U")" ] || greska "Folder $U vec postoji i nije folder ove igre. Izaberi drugi sa --folder."; fi
D=$(dirname "$U"); mkdir -p "$D" || greska "Ne mogu da napravim $D"
S=$(df -Pm "$D" | awk 'NR==2{print $4}'); [ "$S" -gt $((MB + 50)) ] || greska "Nema dovoljno mesta: treba $MB MB, slobodno je $S MB."
echo "Proveravam instaler..."; [ "$(tail -n +$RED "$0" | sha256sum | cut -d' ' -f1)" = $SUMA ] || greska "Fajl je ostecen ili nije preuzet do kraja. Preuzmi ga ponovo."
NOVO=$(mktemp -d "$D/.klikeri-XXXXXX") || greska "Ne mogu da pisem u $D"
echo "Raspakujem..."; tail -n +$RED "$0" | tar -C "$NOVO" -xf - || greska "Raspakivanje nije uspelo."
"$NOVO/klikeri/klikeri" --pomoc >/dev/null 2>&1 || greska "Igra ne moze da se pokrene na ovom sistemu. Potreban je Linux sa glibc 2.34 ili novijim (npr. Ubuntu 22.04, Debian 12, Fedora 35)."
: > "$NOVO/klikeri/.klikeri"; chmod 755 "$NOVO/klikeri"
[ -e "$U" ] && { mv "$U" "$NOVO/staro" || greska "Stara verzija ne moze da se zameni."; }
mv "$NOVO/klikeri" "$U" || { [ -e "$NOVO/staro" ] && mv "$NOVO/staro" "$U"; greska "Ne mogu da upisem u $U"; }
rm -rf "$NOVO"; NOVO=
M=$PODACI/applications; mkdir -p "$M"; F=$M/klikeri-igra.desktop
cat > "$F" <<X
[Desktop Entry]
Type=Application
Version=1.0
Name=$IME
GenericName=Kviz
Comment=Kviz znanja: pitanja, klikeri, slagalica i BumBam
Exec="$U/klikeri"
Path=$U
Icon=$U/data/omoti/ikona_256.png
Terminal=false
Categories=Game;KidsGame;LogicGame;
StartupWMClass=klikeri
Actions=Prozor;Ukloni;

[Desktop Action Prozor]
Name=Pokreni u prozoru
Exec="$U/klikeri" --prozor

[Desktop Action Ukloni]
Name=Ukloni igru
Exec="$U/ukloni.sh"
X
chmod 755 "$F"
if [ -n "$DESKTOP" ]; then
  R=$(xdg-user-dir DESKTOP 2>/dev/null) || R=; [ -n "$R" ] && [ "$R" != "$HOME" ] || R=$HOME/Desktop
  [ -d "$R" ] && { cp "$F" "$R/klikeri-igra.desktop"; chmod 755 "$R/klikeri-igra.desktop"; gio set "$R/klikeri-igra.desktop" metadata::trusted true; echo "$R/klikeri-igra.desktop" > "$U/.desktop-precica"; } 2>/dev/null
fi
update-desktop-database "$M" >/dev/null 2>&1; command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1
reci "Igra je instalirana. Nalazi se u meniju, u grupi Igre.
Folder: $U
Uklanjanje: $U/ukloni.sh"
exit 0
