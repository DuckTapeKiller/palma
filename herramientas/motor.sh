#!/bin/zsh
# Compila el motor a WebAssembly y lo deja en motor/, listo para la extensión y el plugin.
set -e
B="${0:A:h:h}"; cd "$B"
export CARGO_HOME="$B/.herramientas/cargo" RUSTUP_AUTO_INSTALL=0
# Que las rutas de este ordenador no viajen dentro del motor. Si valen varias, rustc usa la última: la más concreta va al final. El separador es el que pide cargo, porque la carpeta lleva espacios.
S=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=casa${S}--remap-path-prefix=$B=palma${S}--remap-path-prefix=$B/.herramientas/cargo=cargo"
cargo build --release -p palma-wasm -p palma-modelo -p palma-ingles --target wasm32-unknown-unknown
rm -rf "$B/motor"; mkdir -p "$B/motor"
# El inglés, que es Harper, va aparte: pesa más y solo se carga si hace falta. También el modelo pequeño, que pide instrucciones de 128 bits.
hilos=()
for m in palma_wasm palma_modelo palma_ingles; do
  "$B/.herramientas/bin/wasm-bindgen" --target web --out-dir "$B/motor" "$B/target/wasm32-unknown-unknown/release/$m.wasm"
  simd=(); [[ $m == palma_modelo ]] && simd=(--enable-simd)
  "$B/extension/node_modules/.bin/wasm-opt" -O3 $simd --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue "$B/motor/${m}_bg.wasm" -o "$B/motor/${m}_bg.wasm" &
  hilos+=($!)
done
# «wait» a secas no dice si alguno ha fallado.
for h in $hilos; do wait $h; done
cp "$B/datos/palma.dat" "$B/datos/languagetool.dat" "$B/datos/languagetool-en.dat" "$B/datos/sinonimos.txt" "$B/datos/sinonimos-en.txt" "$B/motor/"
ls -la "$B/motor"
for m in palma_wasm palma_modelo palma_ingles; do
  # El vocabulario de Harper lleva alguna dirección con «/home/»; lo que no puede salir es la carpeta de quien construye.
  if grep -qaF -e "$HOME" -e "${B#$HOME/}" -e "${${B#$HOME/}%%/*}/" "$B/motor/${m}_bg.wasm"; then echo "El motor $m lleva dentro rutas de este ordenador." >&2; exit 1; fi
done
