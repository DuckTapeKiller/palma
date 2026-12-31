# Los modelos pequeños

`datos/palma-modelo-es-1.bin` y `datos/palma-modelo-en-1.bin` leen frases enteras cuando se pulsa «Revisar a fondo». No escriben texto: a cada palabra le ponen una etiqueta de una lista cerrada («está bien», «sobra», «en vez de *el* va *en*», «falta *de* delante»), y con ella Palma prepara un aviso, que siempre se presenta como posible.

| | Español | Inglés |
| --- | --- | --- |
| Punto de partida | [BETO](https://huggingface.co/dccuchile/bert-base-spanish-wwm-cased), revisión `c4d8661`, 6 de sus 12 capas | [DistilBERT](https://huggingface.co/distilbert/distilbert-base-cased), revisión `6ea8117`, sus 6 capas |
| Licencia de partida | CC BY 4.0 | Apache 2.0 |
| Textos para entrenar | Tatoeba | Hansard, prensa, Wikipedia y Tatoeba |
| Etiquetas | 93 de palabra y 24 de palabra que falta | 131 y 30 |
| Licencia del resultado | CC BY 4.0 | CC BY-SA 4.0 |

**Aviso de los autores de BETO:** no están seguros de que todos los textos con que lo entrenaron tengan licencias compatibles con la CC BY 4.0, sobre todo para uso comercial. Quien quiera dar ese uso al modelo español debe comprobarlo. Las citas completas están en `NOTICE`.

Las etiquetas del español salen de `crates/palma-core/src/cambios.rs`; las del inglés, de `crates/palma-ingles/src/cambios.rs`. Si cambia una lista, hay que volver a entrenar.

## Cómo se hacen

Hacen falta Python con `torch`, `transformers`, `tokenizers`, `safetensors` y `numpy`, y los dos modelos de partida descargados, cada uno en su carpeta. `$W` es una carpeta de trabajo.

```zsh
# 1. Frases bien escritas, una por renglón. Las inglesas:
python datos/modelo/frases_en.py $W/bajado $W/tx   # deja .tr, para entrenar, y .pr, apartadas para medir
# 2. Se estropean: español e inglés
palma-datos estropea datos/palma.dat textos=$W/tatoeba.tok salida=$W/es/tr.tsv
cargo run --release -p palma-ingles --example estropea -- datos/languagetool-en.dat $W/en/tr.tsv 1 "$W/tx/hans.tr=GB*2" "$W/tx/news.tr=US*2" "$W/tx/wiki.tr=US*2" "$W/tx/tato.tr=US*2"
# 3. A números. Lo mismo con dv.tsv, hecho con frases apartadas
python datos/modelo/prepara.py $W/distilbert $W/en/tr.tsv $W/en/tr.npz
# 4. Se entrena
python datos/modelo/entrena.py en $W/distilbert $W/en 8600 $W/en.pt
# 5. A 8 bits, en el formato que lee crates/palma-modelo
python datos/modelo/cuantiza.py $W/en.pt $W/distilbert/vocab.txt datos/palma-modelo-en-1.bin
```

El archivo final ocupa unos 66 MB. Si cambia, hay que poner su tamaño y su huella en `obsidian/src/modelos.ts` (una prueba lo comprueba) y subir el número del nombre, para que quien tenga el anterior descargue el nuevo.

Las frases inglesas se estropean con faltas de quien escribe deprisa o aprende la lengua: *its/it's*, *their/they're*, *should of*, *a/an*, concordancias, tiempos verbales, preposiciones, y palabras que faltan, sobran, van pegadas o partidas. Lo que en británico está bien («the team play», «the data are») no se estropea ni se da por malo.

## Cómo se miden

Con frases que no se usaron ni para entrenar ni para ajustar. `crates/palma-ingles/examples/hondo.rs` y `palma-datos` sacan los avisos con el modelo y sin él.

Del inglés, con la mitad de JFLEG y CWEB que no sirvió para ajustar (`SEGURO` en `crates/palma-ingles/src/hondo.rs`):

| | Errores | Vistos sin modelo | Con modelo | Bien corregidos sin modelo | Con modelo | Sobran por mil palabras |
| --- | --- | --- | --- | --- | --- | --- |
| JFLEG, redacciones de estudiantes | 1.327 | 534 | 637 | 430 | 501 | de 0,8 a 1,9 |
| CWEB, páginas web de nativos | 1.263 | 194 | 265 | 165 | 220 | de 2,0 a 2,7 |

En textos cuidados que tampoco se usaron (30.000 palabras de cada uno), el modelo añade 0,5 avisos por cada mil palabras en el Hansard, 1,3 en prensa y 0,8 en Wikipedia; una parte son faltas de verdad. `crates/palma-ingles/tests/modelo.rs` comprueba que calla con lo que en británico está bien dicho.

Lo que más se le escapa: comas, palabras que piden reescribir la frase y concordancias con el sujeto lejos («the boxes on the top shelf was…»).
