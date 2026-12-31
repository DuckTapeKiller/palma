# De dónde sale `palma.dat`

`palma.dat` lleva las palabras (`fst`), sus clases gramaticales (`clases`), los grupos de palabras que se confunden por la tilde (`iguales`) o por el sonido (`parecidas`), los pesos que deciden por el contexto (`modelo`), la tabla que reconoce la lengua (`idiomas`), los nombres propios y las palabras raras. No contiene ningún texto.

| Archivo | Qué es |
| --- | --- |
| `palabras_propias.txt` | Palabras corrientes que los diccionarios no traen |
| `palabras_malas.txt` | Formas que los diccionarios admiten y la norma no |
| `equivalentes.txt` | Parejas en las que las dos formas valen (*solo/sólo*, *periodo/período*) |
| `parecidas.txt` | Palabras que suenan igual (*haber / a ver*, *echo / hecho*) |
| `grafias_malas.txt`, `limpia.py` | Quitan las grafías que UniMorph trae y la norma no (*bolver*, *enbiar*) |
| `coloquiales.txt`, `raras.py` | Las palabras raras que no se subrayan al escribir: `raras.py` descarta las que parecen erratas |
| `nombres.py`, `no_nombres.txt`, `gentilicios.txt` | Qué se escribe siempre con mayúscula y qué no la lleva en mitad de la frase |
| `lexico.py` | Reúne todo lo que se sabe de cada palabra |
| `injerta.py` | Pone un modelo o una tabla de lenguas ya hechos en otro archivo de datos |
| `une.py` | Junta dos archivos de datos; donde chocan, manda el primero |
| `modelo/` | Los dos modelos pequeños de «Revisar a fondo», que van en archivos aparte: [modelo/LEEME.md](modelo/LEEME.md) |
| `idiomas/entrena.py` | Hace la tabla que reconoce la lengua |
| `idiomas/corrientes.py` | Hace `crates/palma-ingles/src/corrientes.txt`, las palabras inglesas que más se escriben |

## Cambiar una lista de palabras

No hace falta entrenar otra vez: se rehace la parte de las palabras y se le injerta el modelo que ya hay, con las órdenes 1, 2, 4, 5 y 7 de abajo, usando `palma.dat` como modelo. Después, `herramientas/motor.sh`, y construir la extensión y el plugin.

## Rehacerlo entero

Son las órdenes con las que se hizo el 30 de diciembre de 2026. Se ejecutaron una a una; no se ha comprobado que corran seguidas de principio a fin. `$W` es una carpeta vacía; `palma-datos` es el programa de `crates/palma-datos`; los `.tok` son los textos en una frase por línea, partidos en palabras, que dejan los guiones de `2 – Pruebas`.

```zsh
# 1. Formas de los diccionarios de España y América
palma-datos formas <diccionarios RLA-ES> $W/formas.tsv
# 2. Cuántas veces sale cada palabra en Wikipedia
palma-datos cuenta $W/cuenta.tsv 3 $W/art.tok $W/tal.tok
# 3. Género y número que se ven en los textos
palma-datos genero $W/genero.tsv $W/art.tok $W/tal.tok
# 4. La tabla de palabras (lex.tsv lo hace preparar.py, de la primera prueba)
python3 -I datos/lexico.py $W/formas.tsv $W/cuenta.tsv $W/lex.tsv $W/lexico.tsv <UniMorph>/spa $W/genero.tsv
# 5. El archivo de datos, sin modelo
palma-datos empaqueta $W/lexico.tsv $W/formas.tsv datos $W/base.dat
# 6. El modelo de contexto (unos cinco minutos)
palma-datos entrena $W/base.dat $W/modelo.dat textos=AnCora_train_s.tok*2,GSD_train_s.tok*2,art.tok,tal.tok \
  ajuste=AnCora_dev_l.tok,GSD_dev_l.tok medir=AnCora_test.tok,GSD_test.tok hilos=4 l1=1.5
# 7. Todo junto
python3 -I datos/injerta.py $W/base.dat $W/modelo.dat datos/palma.dat
```

### Lo que se añadió el 31 de diciembre de 2026

El modelo de contexto (orden 6) se volvió a entrenar con otra parte de Wikipedia (`art2.tok`) y con frases de Tatoeba: `textos=AnCora_train_s.tok*2,GSD_train_s.tok*2,art.tok*0.7,art2.tok*0.5,tal.tok,tatoeba.tok*4` y `l1=1.0`. Entre las órdenes 4 y 5, `limpia.py` quita las grafías malas de la tabla de palabras. Al final se ponen los nombres propios y las palabras raras:

```zsh
python3 -I datos/limpia.py $W/lexico.tsv datos/grafias_malas.txt $W/limpio.tsv
# Los nombres, contados en frases de Wikipedia partidas en palabras
palma-datos nombres $W/nombres.tsv 15 $W/art.tok
python3 -I datos/nombres.py $W/nombres.tsv $W/lexico.tsv crates/palma-ingles/src/corrientes.txt datos/no_nombres.txt $W
palma-datos mayusculas $W/palma.dat $W/nombres.txt $W/bajas.txt $W/con-nombres.dat
# Las palabras raras: vistas dos veces en artículos, o tres en conversación
TODAS=1 palma-datos raras $W/con-nombres.dat $W/raras.tsv 2 $W/art.tok
TODAS=1 palma-datos raras $W/con-nombres.dat $W/conversa.tsv 3 $W/tal.tok $W/tatoeba.tok
python3 -I datos/raras.py $W/raras.tsv $W/lexico.tsv $W/limpio.tsv datos/coloquiales.txt $W/elegidas.tsv $W/conversa.tsv
palma-datos conraras $W/con-nombres.dat $W/elegidas.tsv datos/palma.dat
```

Si solo cambian las listas, `une.py` pone las palabras nuevas sobre un `con-nombres.dat` ya hecho.

## La lengua de cada frase

La tabla distingue nueve lenguas (español, inglés, francés, portugués, italiano, catalán, alemán, neerlandés y gallego) por las palabras más corrientes y por los grupos de una a cuatro letras. Palma solo corrige las dos primeras; las demás están para no confundirlas. `$T` es una carpeta con un archivo por lengua (`es.txt`, `en.txt`…), una frase por línea, de las fuentes que nombra `NOTICE`.

```zsh
python3 -I datos/idiomas/entrena.py $T $W/idiomas.dat
python3 -I datos/injerta.py datos/palma.dat $W/idiomas.dat $W/palma.dat   # y se copia encima de datos/palma.dat
python3 -I datos/idiomas/corrientes.py $T/en.txt crates/palma-ingles/src/corrientes.txt
palma-datos lengua datos/palma.dat <texto>    # la lengua de cada línea, suelta
palma-datos ingles datos/palma.dat <texto>    # lo que Palma aparta como inglés, a la vista de lo que lo rodea
```

| 31 de diciembre de 2026, frases sueltas | 2 palabras | 3 | 4 | 6 |
| --- | --- | --- | --- | --- |
| Inglés que reconoce | 89,2 % | 91,0 % | 96,2 % | 98,6 % |
| Español de foro que toma por inglés | 2,5 % | 0,5 % | 0 % | 0 % |
| Otras lenguas que toma por inglés | 1,4 % | 0,7 % | 0,5 % | 0,1 % |

En la duda se queda con el español, que tiene además sus propias defensas contra lo que no lo es.

## Medir

`palma-datos revisa datos/palma.dat <texto> salida=<avisos.tsv>` cuenta los avisos de un texto y los escribe con su frase. Usa también el `languagetool.dat` que esté al lado; con `PALMA_LT=/no` delante, no. `PALMA_VARIEDAD=MX` (o `RP`, o `AM`) delante mide con el español de otro país; sin nada, con el de España. Antes de dar por buena cualquier regla nueva, pásala por los textos de `2 – Pruebas` y lee los avisos que cambian.
