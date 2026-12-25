#!/bin/sh
# Svi testovi istovremeno, svaki kao svoj proces sa ogranicenjem vremena: zaglavljen test se odmah vidi po imenu.
# tools/testovi.sh [deo imena]
cd "$(dirname "$0")/.." || exit 1
L=$(mktemp -d); trap 'rm -r "$L"' EXIT
cargo test --release --no-run 2>&1 | tee "$L/gradnja" | grep -E '^(warning|error)' -A9
sed -n 's/.*Executable.*(\(.*\))$/\1/p' "$L/gradnja" | while read -r b; do
  "$b" --list 2>/dev/null | sed -n 's/: test$//p' | grep -F "${1:-}" | sed "s|^|$b |"
done > "$L/svi"
[ -s "$L/svi" ] || { echo "nema testova"; exit 1; }
xargs -a "$L/svi" -P 6 -L1 sh -c 'f=$(mktemp -p "$0"); timeout 90 "$1" --exact "$2" > "$f" 2>&1; i=$?; [ $i = 0 ] && echo ok >> "$0/ok" || { echo "PAO ($i) $2"; grep -A4 panicked "$f"; echo x >> "$0/pali"; }' "$L"
echo "proslo $(wc -l < "$L/ok") od $(wc -l < "$L/svi")"; [ ! -e "$L/pali" ]
