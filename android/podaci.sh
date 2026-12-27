#!/usr/bin/env bash
# Folder sa podacima za telefon i televizor: iste slike i zvuk, ali slike bez providnosti idu kao JPEG, a uvodne spice
# su 960x720 umesto 1200x896, jer ih slabiji uredjaji inace ne stizu na vreme.
#   android/podaci.sh IZLAZ      (posle: cd IZLAZ/.. && klikeri --apk FAJL)
set -euo pipefail
K=$(cd "$(dirname "$0")/.." && pwd); O=$(realpath -m "$1"); KL=$K/target/release/kltool
mkdir -p "$O"; rsync -a --delete --exclude=/img_ai --exclude=/anim/KMINTRO.klv --exclude=/anim/DTVINTRO.klv --link-dest="$K/data" "$K/data/" "$O/"
spica() { "$KL" prikazi "$K/data/anim/$1.klv" | ffmpeg -v error -f rawvideo -pix_fmt yuv420p -s 1200x896 -r 15 -i - -vf scale=960:720:flags=lanczos -f rawvideo -pix_fmt yuv420p - | "$KL" video 960 720 15 5 "$O/anim/$1.klv"; }
spica KMINTRO & spica DTVINTRO &
mkdir -p "$O/img_ai"
export O; find "$K/data/img_ai" -type f -print0 | xargs -0 -P 6 -n 24 bash -c 'for f; do b=$(basename "$f"); b=${b%.*}
  { [ "$O/img_ai/$b.jpg" -nt "$f" ] || [ "$O/img_ai/$b.png" -nt "$f" ]; } && continue
  if [ "${f##*.}" = png ] && [ "$(magick identify -format "%[opaque]" "$f")" = True ]; then magick "$f" -quality 95 -sampling-factor 1x1 -interlace none "$O/img_ai/$b.jpg"
    # sitne slike sa slovima su kao PNG i manje i ostrije
    [ "$(stat -c %s "$f")" -gt "$(stat -c %s "$O/img_ai/$b.jpg")" ] || { rm "$O/img_ai/$b.jpg"; cp "$f" "$O/img_ai/"; touch "$O/img_ai/$b.png"; }
  else cp "$f" "$O/img_ai/"; touch "$O/img_ai/${f##*/}"; fi; done' _
wait; du -sh "$O"
