#!/usr/bin/env bash
# Pravi prazan paket za Android, bez ijednog podatka igre. Podatke dodaje i paket potpisuje sama igra na racunaru
# (klikeri --apk), i to samo ako je na njemu instaliran original.
#   android/napravi.sh IZLAZ.apk SDL3-VERZIJA.aar [arm64-v8a|x86_64] [RADNI]
# SDL3 za Android: https://github.com/libsdl-org/SDL/releases (SDL3-devel-*-android.zip, u njemu je .aar).
set -euo pipefail
K=$(cd "$(dirname "$0")/.." && pwd); O=$(realpath -m "$1"); AAR=$(realpath "$2"); ABI=${3:-arm64-v8a}; R=${4:-$K/target/android}
R=$R/$ABI; mkdir -p "$R" "$(dirname "$O")"; R=$(cd "$R" && pwd); T=$(rustc --print sysroot)
case $ABI in arm64-v8a) C=aarch64-linux-android ;; x86_64) C=x86_64-linux-android ;; *) echo "nepoznat ABI $ABI" >&2; exit 2 ;; esac
VER=$(sed -n 's/^version = "\(.*\)"/\1/p' "$K/Cargo.toml"); KOD=$(echo "$VER" | awk -F. '{print $1*10000+$2*100+$3}')
docker run --rm -i -u "$(id -u):$(id -g)" -v "$K:/k:ro" -v "$R:/r" -v "$T:/rust:ro" -v "$AAR:/sdl.aar:ro" -e CARGO_HOME=/tmp/cargo -e HOME=/tmp -w /r \
  -e ABI="$ABI" -e C="$C" -e VER="$VER" -e KOD="$KOD" -e TV="${TV:-}" ghcr.io/cirruslabs/android-sdk:36-ndk bash -euo pipefail -c '
  SDK=${ANDROID_HOME:-/opt/android-sdk-linux}; BT=$(ls -d "$SDK"/build-tools/* | tail -1); J=$SDK/platforms/android-36/android.jar
  NDK=$(ls -d "$SDK"/ndk/* | tail -1)/toolchains/llvm/prebuilt/linux-x86_64/bin; PATH=/rust/bin:$BT:$PATH
  rm -rf aar p kl dex; mkdir -p aar "p/lib/$ABI" kl dex; unzip -q /sdl.aar -d aar
  L=$(find aar -path "*$ABI/libSDL3.so" | head -1); cp "$L" "p/lib/$ABI/"; "$NDK/llvm-strip" "p/lib/$ABI/libSDL3.so"
  V=$(echo $C | tr a-z- A-Z_)
  FEAT=${TV:+--features tv}
  env "CARGO_TARGET_${V}_LINKER=$NDK/${C}24-clang" RUSTFLAGS="--remap-path-prefix=/k=. --remap-path-prefix=/rust=rust -L $PWD/p/lib/$ABI -C link-arg=-Wl,-z,max-page-size=16384" \
    cargo build --release --offline $FEAT --manifest-path /k/android/Cargo.toml --target $C --target-dir /r/t
  cp t/$C/release/libmain.so "p/lib/$ABI/"
  javac -nowarn --release 11 -cp "$J:aar/classes.jar" -d kl /k/android/java/*.java
  d8 --release --min-api 24 --lib "$J" --output dex $(find kl -name "*.class") aar/classes.jar
  aapt2 compile --dir /k/android/res -o res.zip
  aapt2 link -o p.apk -I "$J" --manifest /k/android/AndroidManifest.xml --min-sdk-version 24 --target-sdk-version 35 --version-code "$KOD" --version-name "$VER" res.zip
  cp dex/classes.dex p/; cd p; zip -q -X ../p.apk classes.dex; zip -q -X -0 ../p.apk lib/$ABI/*.so'
mv "$R/p.apk" "$O"; ls -la "$O"
