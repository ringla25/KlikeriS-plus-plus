#!/usr/bin/env bash
# Pravi instalere: jedan .run za Linux i jedan .exe za Windows. U njima je samo folder data/nova;
# sve iz 2002. instaler prepisuje sa korisnikovog diska.
#   docker build -t klikeri-paket tools/instaler; docker build -t klikeri-nsis -f tools/instaler/Dockerfile.nsis tools/instaler      (jednom)
#   tools/instaler/napravi.sh IZLAZ [RADNI] [linux|windows]
# Oba programa se prevode u kontejneru sa Ubuntu 22.04, pa rade na svakom Linuxu sa glibc 2.34 ili novijim.
set -euo pipefail
K=$(cd "$(dirname "$0")/../.." && pwd); O=$(mkdir -p "$1" && cd "$1" && pwd); R=${2:-$K/target/paket}; mkdir -p "$R"; R=$(cd "$R" && pwd)
T=$(rustc --print sysroot); V=$(sed -n 's/^version = "\(.*\)"/\1/p' "$K/Cargo.toml"); I=$K/tools/instaler
magick "$K"/data/nova/omoti/ikona_{256,64,48,32,24,16}.png "$R/klikeri.ico"
cat > "$R/ikona.rc" <<X
1 ICON "/r/klikeri.ico"
X
docker run --rm -i -u "$(id -u):$(id -g)" -v "$K:/k:ro" -v "$R:/r" -v "$T:/rust:ro" -e CARGO_HOME=/tmp/cargo -e PATH=/rust/bin:/usr/bin:/bin -w /k klikeri-paket bash -euc '
  cp /izlaz/* /r/ && ln -sf libSDL3.so.0 /r/libSDL3.so
  M="--remap-path-prefix=/k=. --remap-path-prefix=/rust=rust"
  x86_64-w64-mingw32-windres /r/ikona.rc /r/ikona.o
  RUSTFLAGS="$M -L /r -C link-arg=-Wl,-rpath,\$ORIGIN/lib" cargo build --release --offline --target x86_64-unknown-linux-gnu --target-dir /r/t &
  a=$!
  RUSTFLAGS="$M -L /r -C link-arg=/r/ikona.o" CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc cargo build --release --offline --target x86_64-pc-windows-gnu --target-dir /r/w --bin klikeri &
  wait $a; wait $!
  strip -s /r/t/x86_64-unknown-linux-gnu/release/klikeri; x86_64-w64-mingw32-strip /r/w/x86_64-pc-windows-gnu/release/klikeri.exe'
# prazan paket za telefon; podatke mu instaler dodaje tek kod korisnika, sa njegovog diska
SDL=$(sed -n 's/^ARG SDL=//p' "$I/Dockerfile"); AAR=$R/SDL3-$SDL.aar
[ -s "$AAR" ] || { curl -fsSL -o "$R/sdla.zip" "https://github.com/libsdl-org/SDL/releases/download/release-$SDL/SDL3-devel-$SDL-android.zip"; unzip -qoj "$R/sdla.zip" "*SDL3-$SDL.aar" -d "$R"; }
"$K/android/napravi.sh" "$R/sablon.apk" "$AAR" arm64-v8a "$R/android"
ui() { # folder, program, biblioteka: samo ono sto treba prozoru instalera
  rm -rf "$1"; mkdir -p "$1/data/nova/img"; cp "$2" "$1/"; cp "$K"/data/nova/img/{INST_*,FONT_*,ST_*,KLIK_*,MINI_D_*}.png "$1/data/nova/img/"; cp "$K/data/nova/ikona.png" "$1/data/nova/"; }
# original na korisnikovom disku zauzima 313 MB
DISK=314
# --- Linux
if [ "${3:-}" != windows ]; then
P=$R/linux/klikeri; rm -rf "$R/linux"; mkdir -p "$P/lib"
cp "$R/t/x86_64-unknown-linux-gnu/release/klikeri" "$P/"; cp "$R/libSDL3.so.0" "$P/lib/"; cp "$R/SDL3-licenca.txt" "$K/CITAJ-ME.txt" "$P/"
cp "$I/ukloni.sh" "$P/"; chmod 755 "$P/klikeri" "$P/ukloni.sh"; mkdir "$P/data"; cp -a "$K/data/nova" "$P/data/nova"; mkdir "$P/telefon"; cp "$R/sablon.apk" "$P/telefon/"
rm -rf "$R/lui"; ui "$R/lui/ui" "$P/klikeri"; mkdir "$R/lui/ui/lib"; cp "$R/libSDL3.so.0" "$R/lui/ui/lib/"
tar -C "$R/lui" --sort=name --owner=0 --group=0 --numeric-owner -cf "$R/ui.tar" ui
tar -C "$R/linux" --sort=name --owner=0 --group=0 --numeric-owner -cf - klikeri | gzip -9n > "$R/paket.tar"
S=$(sha256sum < "$R/paket.tar" | cut -d' ' -f1); N=$(($(wc -l < "$I/instaler.sh") + 1))
F=$O/KlikeriS++-$V-Linux.run
{ sed -e "s/@SUMA@/$S/; s/@RED@/$N/; s/@UIB@/$(stat -c %s "$R/ui.tar")/; s/@MB@/$(($(du -sm "$P" | cut -f1) + DISK))/" "$I/instaler.sh"; cat "$R/ui.tar" "$R/paket.tar"; } > "$F.novo"; chmod 755 "$F.novo"; mv "$F.novo" "$F"; rm "$R/paket.tar" "$R/ui.tar"
fi
# --- Windows
if [ "${3:-}" != linux ]; then
W=$R/win; rm -rf "$W"; mkdir -p "$W/data"; cp -a "$K/data/nova" "$W/data/nova"; mkdir "$W/telefon"; cp "$R/sablon.apk" "$W/telefon/"; cp "$R/w/x86_64-pc-windows-gnu/release/klikeri.exe" "$R/SDL3.dll" "$R/SDL3-licenca.txt" "$R/klikeri.ico" "$W/"; sed 's/$/\r/' "$K/CITAJ-ME.txt" > "$W/CITAJ-ME.txt"
cp "$I/klikeri.nsi" "$R/"; ui "$R/winui" "$W/klikeri.exe"; cp "$R/SDL3.dll" "$R/winui/"
docker run --rm -u "$(id -u):$(id -g)" -v "$R:/r" -v "$O:/o" -w /r klikeri-nsis makensis -V2 -INPUTCHARSET UTF8 -DVERZIJA="$V" -DMB="$(($(du -sm "$W" | cut -f1) + DISK))" -DIZLAZ="/o/KlikeriS++-$V-Windows.exe" klikeri.nsi
fi
cd "$O"; sha256sum KlikeriS++-"$V"-* > SHA256.txt; ls -la
