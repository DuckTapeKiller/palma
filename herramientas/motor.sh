#!/bin/zsh
# Compila el motor a WebAssembly y lo deja en motor/, listo para la extensión y el plugin.
set -e
B="${0:A:h:h}"; cd "$B"
export CARGO_HOME="$B/.herramientas/cargo" RUSTUP_AUTO_INSTALL=0
# Que las rutas de este ordenador no viajen dentro del motor. El separador es el que pide cargo, porque la carpeta lleva espacios.
S=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$B/.herramientas/cargo=cargo${S}--remap-path-prefix=$B=lucio${S}--remap-path-prefix=$HOME=casa"
cargo build --release -p lucio-wasm --target wasm32-unknown-unknown
rm -rf "$B/motor"; mkdir -p "$B/motor"
"$B/.herramientas/bin/wasm-bindgen" --target web --out-dir "$B/motor" "$B/target/wasm32-unknown-unknown/release/lucio_wasm.wasm"
"$B/extension/node_modules/.bin/wasm-opt" -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue "$B/motor/lucio_wasm_bg.wasm" -o "$B/motor/lucio_wasm_bg.wasm"
cp "$B/datos/lucio.dat" "$B/motor/lucio.dat"
ls -la "$B/motor"
if grep -qaE "/Users/|/home/" "$B/motor/lucio_wasm_bg.wasm"; then echo "El motor lleva dentro rutas de este ordenador." >&2; exit 1; fi
