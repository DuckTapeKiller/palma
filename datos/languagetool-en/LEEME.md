# Reglas y diccionarios ingleses de LanguageTool

`datos/languagetool-en.dat` lleva una parte de los datos ingleses de [LanguageTool](https://github.com/languagetool-org/languagetool) 6.6: 4.682 reglas, sus dos diccionarios y las expresiones hechas, más las 56 reglas inglesas de Palma (`propias.xml`). Va aparte porque su licencia es la **LGPL 2.1 o posterior** (`COPYING.txt`). En la extensión es un archivo suelto: se puede cambiar por otro o quitar, y sin él el inglés se revisa solo con Harper. En el plugin de Obsidian va dentro de `main.js`; para cambiarlo se pone otro en `motor/` y se construye el plugin. El programa que lo lee, `crates/palma-core/src/patrones.rs`, es de Palma y no lleva código de LanguageTool.

| Archivo | Qué es |
| --- | --- |
| `convierte.py` | Pasa el XML de LanguageTool al formato que lee Palma |
| `prioridades.txt` | Qué regla manda cuando dos señalan lo mismo, según LanguageTool |
| `propias.py`, `propias.xml` | Las reglas de Palma, con sus frases de prueba. El XML lo escribe el programa |
| `quitadas.txt` | Las que se quitaron a mano después de leer sus avisos |
| `elegidas.txt` | Las que se usan. Con `*`, sin las excepciones que dependen de los grupos de palabras |
| `english.dict`, `english_synth.dict` | Los diccionarios originales, sin cambios |

## Qué ha cambiado respecto al original (31 de diciembre de 2026)

- Las reglas están pasadas de XML a otro formato.
- LanguageTool agrupa las palabras de cada frase (`chunk`) y Palma no: las reglas que lo usan van sin esa condición. Se quedan solo si siguen pasando sus ejemplos y callan en los textos de medir.
- Fuera las que no pasan sus propias pruebas, las que saltan en textos bien escritos y las que solo aconsejan un estilo.
- No se usan los n-gramas ni las reglas que LanguageTool tiene escritas en Java.

## Orden entre los tres

Primero mandan las reglas de los mensajes (`crates/palma-ingles/src/informal.rs`); después, las de este archivo; al final, Harper. Las reglas de Harper que más se equivocaban están en `APAGADAS`, en `crates/palma-ingles/src/lib.rs`.

## Rehacer el archivo

`<paquete>` es la carpeta de `1 – Recursos/9 – Datos abiertos/LanguageTool 6.6 (reglas inglesas)`.

```zsh
python3 -I datos/languagetool-en/propias.py datos/languagetool-en/propias.xml
python3 -I datos/languagetool-en/convierte.py <paquete> <reglas.txt> <ejemplos.tsv> datos/languagetool-en/elegidas.txt
palma-datos patrones-ingles <reglas.txt> datos/languagetool-en/english.dict datos/languagetool-en/english_synth.dict datos/languagetool-en.dat
```

Una regla propia nueva también tiene que estar en `elegidas.txt`. Para quitar una, borra su línea y repite las órdenes. `palma-datos pasa datos/languagetool-en.dat <ejemplos.tsv> <salida.tsv>` comprueba que cada regla corrige sus ejemplos, y `palma-datos salta datos/languagetool-en.dat <texto> <salida.tsv>` dice cuál salta en cada sitio. Cómo se eligieron está en la carpeta `cómo se eligieron` del paquete.
