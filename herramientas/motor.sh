#!/bin/zsh
# Compila el motor a WebAssembly y lo deja en motor/, listo para la extensión y el plugin.
set -e
B="${0:A:h:h}"; cd "$B"
export CARGO_HOME="$B/.herramientas/cargo" RUSTUP_AUTO_INSTALL=0
cargo build --release -p lucio-wasm --target wasm32-unknown-unknown
rm -rf "$B/motor"; mkdir -p "$B/motor"
"$B/.herramientas/bin/wasm-bindgen" --target web --out-dir "$B/motor" "$B/target/wasm32-unknown-unknown/release/lucio_wasm.wasm"
"$B/extension/node_modules/.bin/wasm-opt" -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue "$B/motor/lucio_wasm_bg.wasm" -o "$B/motor/lucio_wasm_bg.wasm"
cp "$B/datos/lucio.dat" "$B/motor/lucio.dat"
ls -la "$B/motor"
