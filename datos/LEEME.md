# De dónde sale `lucio.dat`

`lucio.dat` lleva cinco cosas: las palabras (`fst`), sus clases gramaticales (`clases`), los grupos de palabras que se confunden por la tilde (`iguales`) o por el sonido (`parecidas`) y los pesos que deciden por el contexto (`modelo`). No contiene ningún texto.

| Archivo | Qué es |
| --- | --- |
| `palabras_propias.txt` | Palabras corrientes que los diccionarios no traen |
| `palabras_malas.txt` | Formas que los diccionarios admiten y la norma no |
| `equivalentes.txt` | Parejas en las que las dos formas valen (*solo/sólo*, *periodo/período*) |
| `parecidas.txt` | Palabras que suenan igual (*haber / a ver*, *echo / hecho*) |
| `lexico.py` | Reúne todo lo que se sabe de cada palabra |
| `injerta.py` | Pone un modelo ya entrenado en un archivo de datos nuevo |

## Cambiar una lista de palabras

No hace falta entrenar otra vez: se rehace la parte de las palabras y se le injerta el modelo que ya hay, con las órdenes 1, 2, 4, 5 y 7 de abajo, usando `lucio.dat` como modelo. Después, `herramientas/motor.sh`, y construir la extensión y el plugin.

## Rehacerlo entero

Son las órdenes con las que se hizo el 30 de diciembre de 2026. Se ejecutaron una a una; no se ha comprobado que corran seguidas de principio a fin. `$W` es una carpeta vacía; `lucio-datos` es el programa de `crates/lucio-datos`; los `.tok` son los textos en una frase por línea, partidos en palabras, que dejan los guiones de `2 – Pruebas`.

```zsh
# 1. Formas de los diccionarios de España y América
lucio-datos formas <diccionarios RLA-ES> $W/formas.tsv
# 2. Cuántas veces sale cada palabra en Wikipedia
lucio-datos cuenta $W/cuenta.tsv 3 $W/art.tok $W/tal.tok
# 3. Género y número que se ven en los textos
lucio-datos genero $W/genero.tsv $W/art.tok $W/tal.tok
# 4. La tabla de palabras (lex.tsv lo hace preparar.py, de la primera prueba)
python3 -I datos/lexico.py $W/formas.tsv $W/cuenta.tsv $W/lex.tsv $W/lexico.tsv <UniMorph>/spa $W/genero.tsv
# 5. El archivo de datos, sin modelo
lucio-datos empaqueta $W/lexico.tsv $W/formas.tsv datos $W/base.dat
# 6. El modelo de contexto (unos cinco minutos)
lucio-datos entrena $W/base.dat $W/modelo.dat textos=AnCora_train_s.tok*2,GSD_train_s.tok*2,art.tok,tal.tok \
  ajuste=AnCora_dev_l.tok,GSD_dev_l.tok medir=AnCora_test.tok,GSD_test.tok hilos=4 l1=1.5
# 7. Todo junto
python3 -I datos/injerta.py $W/base.dat $W/modelo.dat datos/lucio.dat
```

## Medir

`lucio-datos revisa datos/lucio.dat <texto> salida=<avisos.tsv>` cuenta los avisos de un texto y los escribe con su frase. Antes de dar por buena cualquier regla nueva, pásala por los textos de `2 – Pruebas` y lee los avisos que cambian.
