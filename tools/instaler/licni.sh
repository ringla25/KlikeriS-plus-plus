#!/usr/bin/env bash
# Linux instaler za licnu upotrebu, bez Dockera: uz igru nosi i AI slike, AI glas i poboljsane snimke. Original i dalje uzima sa diska.
#   tools/instaler/licni.sh FOLDER-ISPORUKE      (u njemu su klikeri, lib, telefon, data)
set -euo pipefail
K=$(cd "$(dirname "$0")/../.." && pwd); D=$(realpath "$1"); I=$K/tools/instaler; R=$K/target/licni; V=$(sed -n 's/^version = "\(.*\)"/\1/p' "$K/Cargo.toml")
rm -rf "$R"; mkdir -p "$R"/{lui/ui/data/nova/img,l/klikeri}; U=$R/lui/ui
cp -r "$D/klikeri" "$D/lib" "$U/"; cp "$D"/data/nova/img/{INST_*,FONT_*,ST_*,KLIK_*,MINI_D_*}.png "$U/data/nova/img/"; cp "$D/data/nova/ikona.png" "$U/data/nova/"
cp -r "$D"/{klikeri,lib,telefon,CITAJ-ME.txt,SDL3-licenca.txt} "$I/ukloni.sh" "$R/l/klikeri/"; chmod 755 "$R/l/klikeri/ukloni.sh"
rsync -a --exclude=/disk "$D/data" "$R/l/klikeri/"
T="tar --sort=name --owner=0 --group=0 --numeric-owner"
$T -C "$R/lui" -cf "$R/ui.tar" ui; $T -C "$R/l" -cf - klikeri | gzip -1n > "$R/paket"
S=$(sha256sum < "$R/paket" | cut -d' ' -f1); N=$(($(wc -l < "$I/instaler.sh") + 1)); F=$D/KlikeriS++-$V-Linux.run
{ sed -e "s/@SUMA@/$S/; s/@RED@/$N/; s/@UIB@/$(stat -c %s "$R/ui.tar")/; s/@MB@/$(($(du -sm "$R/l" | cut -f1) + 314))/" "$I/instaler.sh"; cat "$R/ui.tar" "$R/paket"; } > "$F.novo"
chmod 755 "$F.novo"; mv "$F.novo" "$F"; rm -rf "$R"; ls -la "$F"
