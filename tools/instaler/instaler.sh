#!/bin/sh
# KlikeriS++ - instaler. Pokretanje: sh KlikeriS++-*.run   (opcije: --pomoc)
# Instalira samo za trenutnog korisnika, bez administratorske lozinke i bez interneta.
SUMA=@SUMA@; RED=@RED@; UIB=@UIB@; MB=@MB@; IME="KlikeriS++"
PODACI=${XDG_DATA_HOME:-$HOME/.local/share}; U=$PODACI/klikeri-igra; TIHO=; DESKTOP=1; ORIGINAL=; IZDANJE=; UI=; NOVO=; R=
while [ $# -gt 0 ]; do case $1 in
  --folder) U=$2; shift ;;
  --original) ORIGINAL=$2; shift ;;
  --izdanje) IZDANJE=$2; shift ;;
  --tiho) TIHO=1 ;;
  --bez-desktopa) DESKTOP= ;;
  *) echo "Upotreba: sh $0 [--folder DIR] [--bez-desktopa] [--izdanje puna|original] [--tiho --original PUTANJA]"
     echo "PUTANJA je originalni CD igre KlikeriS, folder sa njegovim sadrzajem ili .iso slika."
     echo "Izdanje: puna (sve, podrazumevano) ili original (samo pitanja i igre iz 2002)."
     echo "Podrazumevani folder: $U"; [ "$1" = --pomoc ] && exit 0; exit 2 ;;
esac; shift; done
case $IZDANJE in ""|puna|original) ;; *) echo "--izdanje moze biti: puna ili original" >&2; exit 2 ;; esac
# brise se samo ono sto je instaler sam napravio, po imenu iz mktemp, pa greska u promenljivoj ne moze da obrise tudj folder
obrisi() { case ${1##*/} in klikeri-instaler-??????|.klikeri-??????) rm -rf "$1" ;; esac; }
pocisti() { obrisi "$NOVO"; obrisi "$R"; }
trap pocisti EXIT; trap 'exit 1' INT TERM HUP
javi() { [ -n "$UI" ] && printf '%s' "$2" > "$R/$1.novo" && mv "$R/$1.novo" "$R/$1"; }
greska() { echo "GRESKA: $1" >&2; [ -n "$UI" ] && { javi greska "$1"; wait "$UI"; }; exit 1; }
[ "$(uname -m)" = x86_64 ] || greska "Igra radi samo na 64-bitnim Intel i AMD racunarima (x86_64)."
# program za prozor; /tmp ponekad ne dozvoljava pokretanje, pa postoji i rezerva
for d in "${TMPDIR:-/tmp}" "$PODACI"; do
  mkdir -p "$d" && R=$(mktemp -d "$d/klikeri-instaler-XXXXXX") || continue
  tail -n +$RED "$0" | head -c $UIB | tar -C "$R" -xf - 2>/dev/null && "$R/ui/klikeri" --pomoc >/dev/null 2>&1 && break
  obrisi "$R"; R=
done
[ -n "$R" ] || greska "Igra ne moze da se pokrene na ovom sistemu. Potreban je Linux sa glibc 2.34 ili novijim (npr. Ubuntu 22.04, Debian 12, Fedora 35), ili je fajl ostecen."
original() { "$R/ui/klikeri" --proveri-original "$1"; }
if [ -n "$TIHO" ]; then
  [ -n "$ORIGINAL" ] || greska "Uz --tiho ide i --original PUTANJA (CD, folder ili .iso)."
  original "$ORIGINAL" || greska "$ORIGINAL nije originalno izdanje igre KlikeriS."
else
  if [ -n "$WAYLAND_DISPLAY$DISPLAY" ]; then
    "$R/ui/klikeri" --instaler "$R" --folder "$U" --mb $MB --meni "Meni > Igre > $IME" & UI=$!
    while [ ! -e "$R/izbor" ] && kill -0 $UI 2>/dev/null; do sleep 0.2; done
    if [ -e "$R/izbor" ]; then U=$(cat "$R/izbor"); ORIGINAL=$(cat "$R/original"); IZDANJE=$(cat "$R/izdanje"); elif [ -e "$R/pid" ]; then exit 1; else UI=; fi
  fi
  if [ -z "$UI" ]; then
    [ -t 0 ] || greska "Prozor ne moze da se otvori. Pokreni instaler iz terminala: sh $0"
    printf 'Instalirati igru "%s" (%s MB) u folder\n%s ? [D/n] ' "$IME" $MB "$U"; read -r o; case $o in [nN]*) exit 1 ;; esac
    while :; do
      printf 'Putanja do originalnog CD-a igre KlikeriS ili njegove .iso slike (prazno: prekid): '; read -r o || exit 1; [ -n "$o" ] || exit 1
      original "$o" && { ORIGINAL=$o; break; }; echo "A gde ti je CD?! Ovo nije originalno izdanje."
    done
    [ -n "$IZDANJE" ] || { printf 'Puna verzija, ili samo originalni remake bez ičega dodatog? [P/o] '; read -r o; case $o in [oO]*) IZDANJE=original ;; esac; }
  fi
fi
case $U in /*) ;; *) U=$PWD/$U ;; esac
IZDANJE=${IZDANJE:-puna}
if [ -e "$U" ] && [ ! -e "$U/.klikeri" ]; then [ -d "$U" ] && [ -z "$(ls -A "$U")" ] || greska "Folder $U već postoji i nije folder ove igre."; fi
D=$(dirname "$U"); mkdir -p "$D" || greska "Ne mogu da napravim folder $D"
S=$(df -Pm "$D" | awk 'NR==2{print $4}'); [ "$S" -gt $((MB + 50)) ] || greska "Nema dovoljno mesta: treba $MB MB, slobodno je $S MB."
paket() { tail -n +$RED "$0" | tail -c +$((UIB + 1)); }
echo "Proveravam instaler..."; [ "$(paket | sha256sum | cut -d' ' -f1)" = $SUMA ] || greska "Fajl je oštećen ili nije preuzet do kraja. Preuzmi ga ponovo."
NOVO=$(mktemp -d "$D/.klikeri-XXXXXX") || greska "Ne mogu da pišem u $D"
javi meri "$NOVO"
echo "Raspakujem..."; paket | gzip -dc | tar -C "$NOVO" -xf - || greska "Raspakivanje nije uspelo."
"$NOVO/klikeri/klikeri" --pomoc >/dev/null 2>&1 || greska "Igra ne može da se pokrene iz foldera $D. Izaberi drugi."
echo "Prepisujem original sa diska..."
if [ -n "$UI" ]; then "$NOVO/klikeri/klikeri" --prepisi-iz "$R" "$NOVO/klikeri/data" || { wait "$UI"; exit 1; }
else "$NOVO/klikeri/klikeri" --prepisi "$ORIGINAL" "$NOVO/klikeri/data" "$IZDANJE" || greska "Original nije prepisan, pa igra nije instalirana."; fi
: > "$NOVO/klikeri/.klikeri"; chmod 755 "$NOVO/klikeri"
[ -e "$U" ] && { mv "$U" "$NOVO/staro" || greska "Stara verzija ne može da se zameni."; }
mv "$NOVO/klikeri" "$U" || { [ -e "$NOVO/staro" ] && mv "$NOVO/staro" "$U"; greska "Ne mogu da upišem u $U"; }
obrisi "$NOVO"; NOVO=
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
Icon=$U/data/nova/omoti/ikona_256.png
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
  RP=$(xdg-user-dir DESKTOP 2>/dev/null) || RP=; [ -n "$RP" ] && [ "$RP" != "$HOME" ] || RP=$HOME/Desktop
  [ -d "$RP" ] && { cp "$F" "$RP/klikeri-igra.desktop"; chmod 755 "$RP/klikeri-igra.desktop"; gio set "$RP/klikeri-igra.desktop" metadata::trusted true; echo "$RP/klikeri-igra.desktop" > "$U/.desktop-precica"; } 2>/dev/null
fi
update-desktop-database "$M" >/dev/null 2>&1; command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1
echo "Igra je instalirana. Nalazi se u meniju, u grupi Igre."; echo "Folder: $U"; echo "Uklanjanje: $U/ukloni.sh"
if [ -n "$UI" ]; then javi gotovo da; wait "$UI"; [ -e "$R/pokreni" ] && { cd "$U" && setsid ./klikeri >/dev/null 2>&1 & }; fi
exit 0
