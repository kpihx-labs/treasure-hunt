#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release --lib --target wasm32-unknown-unknown --target-dir target
mkdir -p target/web/config
cp web/*.html web/*.css web/*.js web/*.svg web/*.woff2 web/*-OFL.txt web/pi-ui-LICENSE.txt target/web/
cp -R config/presets target/web/config/
cp config/schema.json target/web/config/
"${WASM_BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-dir target/web --out-name engine \
    target/wasm32-unknown-unknown/release/treasure_hunt.wasm
