# De dónde sale `palma.dat`

`palma.dat` lleva seis cosas: las palabras (`fst`), sus clases gramaticales (`clases`), los grupos de palabras que se confunden por la tilde (`iguales`) o por el sonido (`parecidas`) los pesos que deciden por el contexto (`modelo`) y la tabla que reconoce la lengua (`idiomas`). No contiene ningún texto.

| Archivo | Qué es |
| --- | --- |
| `palabras_propias.txt` | Palabras corrientes que los diccionarios no traen |
| `palabras_malas.txt` | Formas que los diccionarios admiten y la norma no |
| `equivalentes.txt` | Parejas en las que las dos formas valen (*solo/sólo*, *periodo/período*) |
| `parecidas.txt` | Palabras que suenan igual (*haber / a ver*, *echo / hecho*) |
| `lexico.py` | Reúne todo lo que se sabe de cada palabra |
| `injerta.py` | Pone un modelo o una tabla de lenguas ya hechos en otro archivo de datos |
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
