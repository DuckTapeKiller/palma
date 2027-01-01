# Palma: segunda ronda de reglas

Prueba del 1 de enero de 2027, con 500 frases de control nuevas, `control 2.txt`, escritas antes de tocar las reglas. «Bien» es que, al aceptar siempre la primera propuesta, la frase queda exactamente como debe. «Publicada» es la que había en `palma-obsidian` el 31 de diciembre de 2026; «antes», el motor con el que empezó esta ronda; «ahora», el de esta ronda. El modelo es el mismo en las tres.

## Resultado, con el modelo

| Lista de control | Frases | Publicada | Antes | Ahora |
| --- | --- | --- | --- | --- |
| **`control 2.txt`** | 500 | 240 | 375 | **392** |
| `mil frases, control.txt` | 500 | 256 | 404 | 409 |

Al escribir, sin esperar al modelo, `control 2.txt` pasa de 83 (publicada) y 291 (antes) a 296. Solo con las reglas, con lo dudoso y sin el modelo, de 336 a 361.

De las listas de control solo se miran los totales. En las de ajuste, que sí se leen para escribir las reglas, sale bastante más: `ajuste 2.txt`, 244 de 264; `ajuste 3.txt`, 206 de 231; `ajuste 4.txt`, 88 de 112. La diferencia dice lo que hay: las reglas nuevas aciertan en las construcciones que conocen, y a una frase cualquiera le ayudan menos. Las frases y las reglas las escribió la misma mano, así que en textos de otros la cifra puede ser más baja.

## Las 500 de control, por tipo de falta, con el modelo

| Tipo de falta | Frases | Publicada | Ahora |
| --- | --- | --- | --- |
| Sujeto y verbo cerca | 25 | 19 | 23 |
| Sujeto lejos o con relativa | 25 | 19 | 23 |
| Colectivos y gente | 25 | 25 | 25 |
| Artículo y determinante: género | 25 | 22 | 22 |
| Artículo y determinante: número | 25 | 2 | 20 |
| Adjetivo pegado al nombre | 25 | 23 | 24 |
| Adjetivo lejos del nombre | 25 | 11 | 15 |
| Atributo: ser, estar, parecer | 25 | 22 | 23 |
| Predicativo | 25 | 9 | 18 |
| Haber y hacer | 25 | 16 | 20 |
| Gustar, le y les, laísmo | 25 | 11 | 21 |
| Que y de que | 25 | 21 | 24 |
| Preposiciones con verbos | 25 | 0 | 13 |
| Preposiciones con nombres, adjetivos y lugares | 25 | 0 | 12 |
| Subjuntivo e indicativo | 25 | 0 | 21 |
| Condicionales y tiempos | 25 | 0 | 17 |
| Formas del verbo | 25 | 7 | 20 |
| Pronombres | 25 | 1 | 16 |
| Homófonos y tildes | 25 | 23 | 23 |
| Varios errores | 25 | 9 | 12 |

## Qué hay de nuevo

- `concuerda/lleva.rs`: qué preposición lleva cada verbo, nombre y adjetivo, en tablas, y las locuciones («junto de», «a punto a», «mayor a»).
- `concuerda/epoca.rs`: tiempos que no casan con «ayer», «la próxima semana» o «de pequeño»; relativos sin preposición («la casa que vivo»); pronombres que no casan con lo que repiten; «gustar» y los verbos como él.
- `concuerda/lejos.rs`: el adjetivo que va lejos de su nombre («la fiesta de anoche fue muy divertido»). Siempre como dudoso.

## Falsas alarmas

- Versiones correctas de `control 2.txt`: 1 señalada al escribir (publicada, 1) y 3 con el modelo (publicada, 4).
- Foros, algo menos de seis millones de palabras: esta ronda quita 758 avisos, casi todos tildes dudosas, y añade unos 90. Se leyeron 110 avisos nuevos uno a uno; después se quitaron 23, casi todos falsas alarmas. De los que quedan, la mayoría son faltas de verdad, pero alguno no lo es.
- Libros, 100.000 frases correctas: unos 50 avisos nuevos y unos 200 menos. Parte de los nuevos son ejemplos agramaticales que el propio libro cita.

## Velocidad

El motor tarda un 8 o un 10 % más que antes de esta ronda, y alrededor de un 40 % más que el publicado. En Obsidian, con una nota de 88.974 letras, la parada más larga al escribir fue de 9 ms.

## Lo más flojo

Preposiciones, con nombres y con verbos; adjetivos lejos del nombre; frases con varios errores a la vez; y pronombres que remiten a otra parte de la frase («Mis primos viven lejos y casi nunca lo veo»).
