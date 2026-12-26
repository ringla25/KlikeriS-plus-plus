#!/usr/bin/env bash
# Isto sto i napravi.sh, ali bez NDK-a i Dockera: treba clang, lld, JDK 17, Android SDK (build-tools, platforms/android-35)
# i ranije napravljen paket, iz kog se uzimaju SDL (libSDL3.so i njegove Java klase).
#   [TV=1] android/bez_ndk.sh IZLAZ.apk STARI-SABLON.apk [RADNI]
# Sistemske biblioteke telefona ovde ne postoje, pa se povezuje sa praznim zamenama koje imaju samo imena funkcija.
set -euo pipefail
K=$(cd "$(dirname "$0")/.." && pwd); O=$(realpath -m "$1"); STARI=$(realpath "$2"); R=$(realpath -m "${3:-$K/target/bez-ndk}")${TV:+-tv}
SDK=${ANDROID_HOME:-$HOME/Android/Sdk}; BT=$(ls -d "$SDK"/build-tools/* | tail -1); J=$SDK/platforms/android-35/android.jar
JDK=${JAVA_HOME:-$HOME/.local/jdk-17}; export JAVA_HOME=$JDK; PATH=$JDK/bin:$BT:$PATH; C=aarch64-linux-android
VER=$(sed -n 's/^version = "\(.*\)"/\1/p' "$K/Cargo.toml"); KOD=$(echo "$VER" | awk -F. '{print $1*10000+$2*100+$3}')
rm -rf "$R"/{p,kl,dex,zamene,java}; mkdir -p "$R"/{p/lib/arm64-v8a,kl,dex,zamene,java/org/libsdl/app}; cd "$R"
unzip -qoj "$STARI" lib/arm64-v8a/libSDL3.so -d p/lib/arm64-v8a; unzip -qo "$STARI" classes.dex -d dex
# --- zamene za sistemske biblioteke
CC="clang --target=${C}24 -fPIC -nostdlib -fuse-ld=lld -ffreestanding -Wno-everything"
zamena() { # biblioteka, verzija ili -, funkcije
  local l=$1 v=$2; shift 2; printf '__attribute__((visibility("default"))) void %s(void){}\n' "$@" > zamene/$l.c
  local d=(); [ "$v" = - ] || { echo "$v { global: *; };" > zamene/$l.map; d=(-Wl,--version-script=zamene/$l.map); }
  $CC -shared -Wl,-soname,lib$l.so "${d[@]}" -o zamene/lib$l.so zamene/$l.c; }
zamena log - __android_log_write
zamena dl LIBC dlsym dlopen dlclose dlerror dladdr dl_iterate_phdr
zamena m LIBC $(for f in sin cos sincos tan asin acos atan atan2 exp exp2 expm1 log log2 log10 log1p pow sinh cosh tanh hypot cbrt fmod fma round floor ceil trunc rint; do echo $f ${f}f; done)
echo '{ local: *; };' > zamene/prazno.map
# pri greski program odmah staje (panic=abort), pa trag poziva nije potreban
cat > zamene/unwind.c <<'X'
typedef void* P; typedef unsigned long U;
int _Unwind_Backtrace(P f, P a) { return 5; } U _Unwind_GetIP(P c) { return 0; } U _Unwind_GetIPInfo(P c, int* b) { *b = 0; return 0; }
U _Unwind_GetCFA(P c) { return 0; } P _Unwind_FindEnclosingFunction(P f) { return 0; } U _Unwind_GetLanguageSpecificData(P c) { return 0; }
U _Unwind_GetRegionStart(P c) { return 0; } U _Unwind_GetTextRelBase(P c) { return 0; } U _Unwind_GetDataRelBase(P c) { return 0; }
void _Unwind_SetGR(P c, int i, U v) {} void _Unwind_SetIP(P c, U v) {} void _Unwind_DeleteException(P e) {}
int _Unwind_RaiseException(P e) { __builtin_trap(); } void _Unwind_Resume(P e) { __builtin_trap(); }
X
$CC -c -O2 -fvisibility=hidden -o zamene/unwind.o zamene/unwind.c; ar rcs zamene/libunwind.a zamene/unwind.o
cat > zamene/kraj.c <<'X'
__attribute__((visibility("hidden"))) void* __dso_handle = &__dso_handle;
extern void __cxa_finalize(void*); __attribute__((destructor)) static void kraj(void) { __cxa_finalize(&__dso_handle); }
X
$CC -c -O2 -o zamene/kraj.o zamene/kraj.c
cat > zamene/cc.sh <<X
#!/bin/sh
exec clang --target=${C}24 -fuse-ld=lld -nostdlib "\$@" $R/zamene/kraj.o
X
chmod 755 zamene/cc.sh
gradi() { CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$R/zamene/cc.sh RUSTFLAGS="--remap-path-prefix=$K=. -L $R/p/lib/arm64-v8a -L $R/zamene -C link-arg=-Wl,-z,max-page-size=16384 $1" \
  cargo build --release --offline ${TV:+--features tv} --manifest-path "$K/android/Cargo.toml" --target $C --target-dir "$R/$2"; }
# prvi prolaz samo kaze koje funkcije libc trebaju, drugi povezuje strogo
zamena c LIBC __cxa_finalize
gradi "-C link-arg=-Wl,--unresolved-symbols=ignore-all" t1
SO=t1/$C/release/libmain.so
llvm-nm -D --undefined-only $SO | awk '{print $NF}' | sed 's/@.*//' | sort -u > zamene/treba
cat <(llvm-nm -D --defined-only p/lib/arm64-v8a/libSDL3.so) <(for l in log dl m; do llvm-nm -D --defined-only zamene/lib$l.so; done) | awk '{print $NF}' | sed 's/@.*//' | sort -u > zamene/ima
zamena c LIBC __cxa_finalize $(comm -23 zamene/treba zamene/ima | grep -v '^SDL_\|^__cxa_finalize$')
gradi "-C link-arg=-Wl,--no-undefined" t2
SO=t2/$C/release/libmain.so
cp $SO p/lib/arm64-v8a/; llvm-strip p/lib/arm64-v8a/libmain.so
# --- Java: prevodi se prema praznom SDLActivity, a prave SDL klase su u starom paketu
cat > java/org/libsdl/app/SDLActivity.java <<'X'
package org.libsdl.app;
public class SDLActivity extends android.app.Activity {
    protected String[] getArguments() { return null; }
    protected boolean onUnhandledMessage(int command, Object param) { return false; }
    public void setOrientationBis(int w, int h, boolean resizable, String hint) {}
}
X
javac -nowarn -source 11 -target 11 -cp "$J" -d kl java/org/libsdl/app/SDLActivity.java "$K"/android/java/*.java 2>&1 | grep -v '^warning\|^Note\|warnings$' || true
d8 --release --min-api 24 --lib "$J" --classpath kl --output p kl/rs/klikeri/plusplus/*.class
# prvi dex ima prednost, pa nasa nova klasa zamenjuje staru; ako je stari paket vec ovako napravljen, SDL je u classes2
if unzip -l "$STARI" | grep -q classes2.dex; then unzip -qo "$STARI" classes2.dex -d p; else cp dex/classes.dex p/classes2.dex; fi
aapt2 compile --dir "$K/android/res" -o res.zip
aapt2 link -o p.apk -I "$J" --manifest "$K/android/AndroidManifest.xml" --min-sdk-version 24 --target-sdk-version 35 --version-code "$KOD" --version-name "$VER" res.zip
python3 -I - <<'X'
import zipfile
with zipfile.ZipFile("p.apk", "a") as z:
    for f in ["classes.dex", "classes2.dex", "lib/arm64-v8a/libSDL3.so", "lib/arm64-v8a/libmain.so"]:
        i = zipfile.ZipInfo(f, (1980, 1, 1, 0, 0, 0))
        i.compress_type = zipfile.ZIP_DEFLATED if f.endswith(".dex") else zipfile.ZIP_STORED
        z.writestr(i, open("p/" + f, "rb").read())
X
mkdir -p "$(dirname "$O")"; mv p.apk "$O"; ls -la "$O"
