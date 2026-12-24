#!/usr/bin/env bash
# Pravi instalere za prijatelje: jedan .run za Linux i jedan .exe za Windows.
#   docker build -t klikeri-paket tools/instaler; docker build -t klikeri-nsis -f tools/instaler/Dockerfile.nsis tools/instaler      (jednom)
#   tools/instaler/napravi.sh IZLAZ [RADNI]
# Oba programa se prevode u kontejneru sa Ubuntu 22.04, pa rade na svakom Linuxu sa glibc 2.34 ili novijim.
set -euo pipefail
K=$(cd "$(dirname "$0")/../.." && pwd); O=$(mkdir -p "$1" && cd "$1" && pwd); R=${2:-$K/target/paket}; mkdir -p "$R"; R=$(cd "$R" && pwd)
T=$(rustc --print sysroot); V=$(sed -n 's/^version = "\(.*\)"/\1/p' "$K/Cargo.toml"); I=$K/tools/instaler
magick "$K/data/omoti/ikona_256.png" -define icon:auto-resize=256,64,48,32,16 "$R/klikeri.ico"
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
# --- Linux
P=$R/linux/klikeri; rm -rf "$R/linux"; mkdir -p "$P/lib"
cp "$R/t/x86_64-unknown-linux-gnu/release/klikeri" "$P/"; cp "$R/libSDL3.so.0" "$P/lib/"; cp "$R/SDL3-licenca.txt" "$K/CITAJ-ME.txt" "$P/"
cp "$I/ukloni.sh" "$P/"; chmod 755 "$P/klikeri" "$P/ukloni.sh"; cp -al "$K/data" "$P/data" 2>/dev/null || cp -a "$K/data" "$P/data"
tar -C "$R/linux" --sort=name --owner=0 --group=0 --numeric-owner -cf "$R/paket.tar" klikeri
S=$(sha256sum < "$R/paket.tar" | cut -d' ' -f1); N=$(($(wc -l < "$I/instaler.sh") + 1))
F=$O/Klikeri-$V-Linux.run
{ sed -e "s/@SUMA@/$S/; s/@RED@/$N/; s/@MB@/$(du -sm "$P" | cut -f1)/" "$I/instaler.sh"; cat "$R/paket.tar"; } > "$F.novo"; chmod 755 "$F.novo"; mv "$F.novo" "$F"; rm "$R/paket.tar"
# --- Windows
W=$R/win; rm -rf "$W"; mkdir -p "$W/data"; cp "$R/w/x86_64-pc-windows-gnu/release/klikeri.exe" "$R/SDL3.dll" "$R/SDL3-licenca.txt" "$R/klikeri.ico" "$W/"; sed 's/$/\r/' "$K/CITAJ-ME.txt" > "$W/CITAJ-ME.txt"
cp "$I/klikeri.nsi" "$R/"
docker run --rm -u "$(id -u):$(id -g)" -v "$R:/r" -v "$K/data:/r/win/data:ro" -v "$O:/o" -w /r klikeri-nsis makensis -V2 -INPUTCHARSET UTF8 -DVERZIJA="$V" -DIZLAZ="/o/Klikeri-$V-Windows.exe" klikeri.nsi
cd "$O"; sha256sum Klikeri-"$V"-* > SHA256.txt; ls -la
