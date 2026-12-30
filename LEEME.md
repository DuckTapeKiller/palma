# Lucio

Corrector de español: ortografía, tildes (también las que dependen de la frase: *esta/está*, *hablo/habló*), confusiones, concordancia y signos. Todo ocurre en el ordenador de quien escribe: no hay servidor, ni cuenta, ni se guarda lo escrito. Cuando duda, calla.

| Carpeta | Qué hay |
| --- | --- |
| `crates/lucio-core` | El motor, en Rust |
| `crates/lucio-wasm` | El motor para el navegador y Obsidian |
| `crates/lucio-datos` | Programa para hacer los datos, entrenar y medir |
| `crates/craft-afijos` | Lector de diccionarios, tomado de craft-libs |
| `datos` | Las palabras y el modelo, y cómo se hacen (`datos/LEEME.md`) |
| `extension` | Extensión de Chrome y Firefox |
| `obsidian` | Plugin de Obsidian |
| `herramientas` | Guiones para construir, medir y probar |

## Construir

Las herramientas están en `.herramientas`, dentro de esta carpeta; fuera solo hace falta Rust, Node y Python.

```zsh
herramientas/entrega.sh     # todo: motor, extensión, plugin y la carpeta «4 – Lucio listo para usar»
```

## Probar

```zsh
cargo test --release -p lucio-core                                     # el motor
cd extension && npm run tipos && npm run lint && npm run prueba        # la extensión, sin navegador
node build.mjs --pruebas && node test/e2e.mjs && node test/firefox.mjs # Chrome y Firefox de verdad, con perfiles de usar y tirar
node test/wordpress/prueba.mjs                                         # el editor de WordPress (npm install en test/wordpress)
cd ../obsidian && npm run build                                        # estilo, tipos y construcción
node ../herramientas/prueba-obsidian.mjs <carpeta de capturas>         # con un Obsidian aparte abierto en el vault de pruebas
```

Licencia Apache 2.0; los datos, CC BY-SA 4.0. Los créditos están en `NOTICE`.
