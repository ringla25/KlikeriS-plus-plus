#!/bin/sh
# Uklanja igru koju je postavio instaler. Rezultati ostaju, osim ako se doda --i-rezultate.
U=$(cd "$(dirname "$0")" && pwd -P); PODACI=${XDG_DATA_HOME:-$HOME/.local/share}; TIHO=; REZ=
for a; do case $a in --tiho) TIHO=1 ;; --i-rezultate) REZ=1 ;; *) echo "Upotreba: $0 [--tiho] [--i-rezultate]"; exit 2 ;; esac; done
[ -e "$U/.klikeri" ] && [ -f "$U/data/nova/recepti.txt" ] || { echo "Ovo nije folder instalirane igre: $U" >&2; exit 1; }
if [ -z "$TIHO" ]; then
  if [ -t 0 ]; then printf 'Ukloniti igru iz %s ? [d/N] ' "$U"; read -r o; case $o in [dD]*) ;; *) exit 1 ;; esac
  elif command -v kdialog >/dev/null; then kdialog --title "KlikeriS++" --yesno "Ukloniti igru iz $U ?" || exit 1
  elif command -v zenity >/dev/null; then zenity --question --title="KlikeriS++" --text="Ukloniti igru iz $U ?" || exit 1
  else echo "Pokreni iz terminala ili sa --tiho" >&2; exit 1; fi
fi
[ -f "$U/.desktop-precica" ] && rm -f "$(cat "$U/.desktop-precica")"
rm -f "$PODACI/applications/klikeri-igra.desktop"
cd / && for f in klikeri lib data telefon CITAJ-ME.txt SDL3-licenca.txt .klikeri .desktop-precica ukloni.sh; do rm -rf "${U:?}/$f"; done
rmdir "$U" 2>/dev/null || echo "U folderu $U ima jos fajlova koji nisu deo igre; oni su ostavljeni."
[ -n "$REZ" ] && rm -rf "$PODACI/klikeri"
update-desktop-database "$PODACI/applications" >/dev/null 2>&1
echo "Igra je uklonjena."
