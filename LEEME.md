# Palma

*La presentación, la instalación y cómo añadir una lengua están en [README.md](README.md), en inglés. Esto son las notas técnicas.*

Corrector de español y de inglés, que reconoce por su cuenta en qué lengua está cada frase. En español mira la ortografía, las tildes (también las que dependen de la frase: *esta/está*, *hablo/habló*), las confusiones, la concordancia y los signos; en inglés trabajan juntos el motor de Harper, las reglas de LanguageTool y las propias. Todo ocurre en el ordenador de quien escribe: no hay servidor, ni cuenta, ni se guarda lo escrito. Cuando duda, calla; lo que calla por dudoso sale en «Revisar a fondo», donde además un modelo pequeño para cada lengua lee las frases enteras.

| Carpeta | Qué hay |
| --- | --- |
| `crates/palma-core` | El motor de español, en Rust, que también decide la lengua de cada frase (`idioma.rs`). Las comillas están en `comillas.rs`; la concordancia, los tiempos del verbo, *le/les* y las preposiciones que miran la frase entera, en `concuerda.rs` y su carpeta; las formas recomendadas y los lugares, en `formas.rs`; palabras correctas que faltaban en el diccionario, en `vocabulario.rs`, y otras normas, en `norma.rs` |
| `pruebas` | Frases con faltas y su corrección, para medir las reglas de español, y los informes. Las de control no se usan para ajustar |
| `crates/palma-ingles` | El inglés: junta lo que encuentran Harper, LanguageTool (`reglas.rs`) y las reglas para mensajes (`informal.rs`), y decide qué se enseña. Va en un módulo aparte, que solo se carga si aparece inglés |
| `terceros/harper` | Harper 3.5.0, sin cambios |
| `crates/palma-wasm` | El motor para el navegador y Obsidian |
| `crates/palma-datos` | Programa para hacer los datos, entrenar y medir |
| `crates/palma-modelo` | Lee los dos modelos pequeños. Va en su propio módulo, que se carga al revisar a fondo |
| `crates/craft-afijos` | Lector de diccionarios, tomado de craft-libs |
| `datos` | Las palabras y el modelo, y cómo se hacen (`datos/LEEME.md`) |
| `datos/modelo` | Cómo se entrenan los modelos pequeños (`datos/palma-modelo-es-1.bin` y `datos/palma-modelo-en-1.bin`), con sus licencias |
| `datos/languagetool`, `datos/languagetool-en` | Las reglas y los diccionarios de LanguageTool, en español y en inglés, y cómo se eligieron |
| `extension` | Extensión de Chrome y Firefox |
| `obsidian` | Plugin de Obsidian |
| `herramientas` | Guiones para construir, medir y probar |

## Revisar a fondo

El motor hace una segunda pasada en la que también dice lo dudoso (`revisa_a_fondo`) y prepara las frases para el modelo. `extension/src/modelo.ts` carga el modelo de cada lengua cuando aparece un texto en ella, le va enseñando las frases a ratos de 300 milisegundos, para no estorbar a quien escribe, y recuerda lo que contestó a cada una. Qué hace Palma con la respuesta está en `hondo.rs`, uno en `palma-core` y otro en `palma-ingles`. Donde Palma ya decía algo, manda Palma.

En Chrome y Firefox los dos modelos van dentro de la extensión. En Obsidian no hay panel: lo dudoso se señala en la propia nota, con una raya discontinua, cuando la persona deja de escribir (`obsidian/src/editor.ts`), y los modelos se descargan con un botón (`obsidian/src/modelos.ts`), se comprueba su huella y se guardan en el almacenamiento de Obsidian, fuera de la bóveda.

## Construir

Hacen falta Rust, Node y zsh, y Python solo para rehacer los datos. Las herramientas van en `.herramientas`, dentro de esta carpeta, y no están en el repositorio: en una copia nueva hay que ponerlas antes, con el primer paso de [README.md](README.md#build-it-yourself).

```zsh
herramientas/entrega.sh     # todo: motor, extensión, plugin y, junto a esta carpeta, «4 – Palma lista para usar»
```

## Probar

```zsh
cargo test --release -p palma-core                                     # el motor de español y la lengua de cada frase
cargo test --release -p palma-ingles                                   # el inglés
cargo test --release -p palma-modelo                                   # el lector de los modelos pequeños
cd extension && npm run tipos && npm run lint && npm run prueba        # la extensión, sin navegador
node build.mjs --pruebas && node test/e2e.mjs && node test/firefox.mjs # Chrome y Firefox de verdad, con perfiles de usar y tirar
node test/wordpress/prueba.mjs                                         # el editor de WordPress (npm install en test/wordpress)
cd ../obsidian && npm run build                                        # estilo, tipos y construcción
node ../herramientas/prueba-obsidian.mjs <carpeta de capturas>         # con un Obsidian aparte abierto en el vault de pruebas
```

El inglés se puede medir solo: `cargo run --release -p palma-ingles --example mide -- <texto> GB datos/languagetool-en.dat`. Para probar el plugin sin tocar un Obsidian ya abierto: `PUERTO=9224 VAULT=<nombre de la bóveda>` delante de la última orden.

Licencia Apache 2.0; los datos, CC BY-SA 4.0, salvo `languagetool.dat` y `languagetool-en.dat`, LGPL 2.1 o posterior, y el modelo español, CC BY 4.0 con el aviso de los autores de BETO. Los créditos están en `NOTICE`.

## El repositorio del plugin de Obsidian

Obsidian pide que `manifest.json`, `README.md` y `LICENSE` estén en la raíz, así que el plugin se publica en un repositorio aparte, `palma-obsidian`. Lo llena un programa desde aquí, y allí no se cambia nada a mano:

```zsh
herramientas/motor.sh                                   # si ha cambiado el motor
node herramientas/publica-obsidian.mjs <carpeta>        # con todo guardado en git, para que diga de qué commit sale
node herramientas/prueba-publica.mjs                    # si ha cambiado ese programa
```

Lo que solo existe allí (su README, `construye.mjs` y lo de GitHub Actions) está en `obsidian/publica`. El programa no borra nada, y se para si alguien ha cambiado a mano algo de lo que puso. Para sacar una versión: subir el número en `obsidian/manifest.json`, llenar la carpeta, guardar allí el cambio y subirlo; después, en GitHub, **Actions → Release → Run workflow** construye el plugin y deja un borrador para publicar.

El lint oficial de Obsidian, `eslint-plugin-obsidianmd`, va siempre en su última versión. Cuando sale una nueva, Dependabot abre allí una petición de cambio, y GitHub Actions no deja pasar ni publicar nada con una anterior. Después de aceptarla, y antes de volver a llenar la carpeta:

```zsh
git -C <carpeta> pull
node herramientas/trae-dependencias.mjs <carpeta>
npm --prefix obsidian ci && npm --prefix obsidian run build
```

## Colaborar

Las frases que Palma corrige mal, o que se le escapan, son lo que más ayuda: [github.com/DuckTapeKiller/palma](https://github.com/DuckTapeKiller/palma). Si te sirve, puedes [invitar a un café](https://ko-fi.com/ducktapekiller).
