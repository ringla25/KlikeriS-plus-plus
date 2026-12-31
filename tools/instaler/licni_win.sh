#!/usr/bin/env bash
# Windows instaler za licnu upotrebu, bez Dockera: uz igru nosi i AI slike, AI glas i poboljsane snimke. Original uzima sa diska.
#   tools/instaler/licni_win.sh FOLDER-ISPORUKE [RADNI]
# U RADNI (target/win) treba da postoje: sys (Rust std za x86_64-pc-windows-gnu), lib/SDL3.dll i nsis (raspakovani Debian paketi nsis i nsis-common).
# Za javni instaler, bez AI materijala: JAVNO= tools/instaler/licni_win.sh ...
set -euo pipefail
K=$(cd "$(dirname "$0")/../.." && pwd); D=$(realpath "$1"); W=$(realpath "${2:-$K/target/win}"); I=$K/tools/instaler; V=$(sed -n 's/^version = "\(.*\)"/\1/p' "$K/Cargo.toml"); C=x86_64-w64-mingw32
magick "$K"/data/nova/omoti/ikona_{256,64,48,32,24,16}.png "$W/klikeri.ico"; echo "1 ICON \"$W/klikeri.ico\"" > "$W/ikona.rc"; $C-windres "$W/ikona.rc" "$W/ikona.o"
RUSTFLAGS="--sysroot $W/sys --remap-path-prefix=$K=. -L $W/lib -C link-arg=$W/ikona.o" CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$C-gcc \
  cargo build --release --offline --manifest-path "$K/Cargo.toml" --target x86_64-pc-windows-gnu --target-dir "$W/t" --bin klikeri
R=$W/paket; rm -rf "$R"; mkdir -p "$R"/{win,winui/data/nova/img}; E=$W/t/x86_64-pc-windows-gnu/release/klikeri.exe
for d in win winui; do cp "$E" "$W/lib/SDL3.dll" "$R/$d/"; $C-strip "$R/$d/klikeri.exe"; done
cp "$D"/data/nova/img/{INST_*,FONT_*,ST_*,KLIK_*,MINI_D_*}.png "$R/winui/data/nova/img/"; cp "$D/data/nova/ikona.png" "$R/winui/data/nova/"
cp "$W/klikeri.ico" "$I/klikeri.nsi" "$R/"; cp -r "$W/klikeri.ico" "$D/SDL3-licenca.txt" "$D/telefon" "$R/win/"; sed 's/$/\r/' "$D/CITAJ-ME.txt" > "$R/win/CITAJ-ME.txt"
rsync -a --exclude=/disk "$D/data" "$R/win/"
F=$D/KlikeriS++-$V-Windows.exe; cd "$R"
NSISDIR=$W/nsis/usr/share/nsis "$W/nsis/usr/bin/makensis" -V2 -INPUTCHARSET UTF8 ${JAVNO--DLICNO} -DVERZIJA="$V" -DMB="$(($(du -sm win | cut -f1) + 314))" -DIZLAZ="$F" klikeri.nsi
rm -rf "$R"; ls -la "$F"
