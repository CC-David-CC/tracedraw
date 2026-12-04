#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=$(realpath -m -- "$1")
test ! -e "$out"
test -z "$(git status --porcelain)"
git rev-parse HEAD
wasm-bindgen --version
rustc --version
cargo build --locked --target wasm32-unknown-unknown --profile web -p tracedraw
mkdir -p "$out/lang" "$out/notices"
wasm-bindgen --target web --no-typescript --out-dir "$out" \
    "$(cargo metadata --locked --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/wasm32-unknown-unknown/web/tracedraw.wasm"
wasm-opt -Oz --strip-debug --strip-producers \
    "$out/tracedraw_bg.wasm" -o "$out/tracedraw_bg.wasm"
cp web/webos/{index.html,workspace.mjs} "$out/"
python3 web/help_site.py --webos docs/help apps/tracedraw/lang "$out/help"
cp ATTRIBUTION.md web/FONTS.md apps/tracedraw/assets/fonts/Selawik-OFL.txt "$out/notices/"
cp apps/tracedraw/assets/fonts/trace/FONTS.md "$out/notices/trace-fonts.md"
cp apps/tracedraw/assets/fonts/trace/OFL.txt "$out/notices/trace-fonts-OFL.txt"
for package in fonts-dejavu-core fonts-liberation fonts-noto-core; do
    cp "/usr/share/doc/$package/copyright" "$out/notices/$package.txt"
done
for f in apps/tracedraw/lang/*.toml; do
    if [[ "$(basename "$f")" != en.toml ]]; then cp "$f" "$out/lang/"; fi
done
