# Informe de las preposiciones

Reglas nuevas a partir de la lectura completa de un libro sobre las preposiciones (*Las preposiciones en español*, de Emile Slager) y del índice completo de su diccionario de construcciones, 5146 entradas; de los ejemplos del diccionario solo se miraron los de las palabras dudosas. En el repositorio no hay texto de esos libros: las frases, las explicaciones y las listas son propias.

## Qué se ha añadido

- Una tabla con unos 130 verbos, adjetivos y nombres, casi todos nuevos, y la preposición que llevan: *adolecer de*, *adentrarse en*, *reacio a*, *coherente con*, *el intento de*. Cada combinación se contó antes en un tercio de los foros, y las que también se usan bien se dejaron fuera.
- Usos que no caben en una tabla: *para mi madre y para mí*, *entre mi primo y yo*, *a las nueve de la noche*, *conscientes de que*, *al lado de la iglesia*, *cerca de cincuenta*, *no vimos a nadie*, *constar de*.
- Se dejan de señalar usos correctos que se tomaban por faltas: *visitamos Toledo*, *no logro dormir*, *que encima la gente…*, *fiel con*, *suerte en*.

## Un fallo grave, arreglado

Un plural con tilde en la cuarta letra detrás de un singular (*otro parágrafos*) paraba el motor. Venía de antes. Después del arreglo se han pasado por el motor 170 000 palabras en varias frases, 110 000 de ellas repartidas entre las cuatro variedades de español, y 2,5 millones de palabras de notas reales, sin ninguna parada.

## Resultados, sin modelo

| Lista | Antes | Ahora |
|---|---|---|
| `slager, ajuste.txt`, 102 frases con faltas | 18 | 98 |
| `slager, sondeo.txt`, 56 frases | 19 | 52 |
| `slager, control.txt`, 50 frases | 8 | 34 |
| `slager, frases correctas.txt`, 110 frases sin faltas | 7 falsas alarmas | 1 |
| Las 17 listas anteriores | | igual, y dos suben una frase |

La cifra que dice cuánto acierta con frases no usadas para ajustar es la de control: 34 de 50. Los dos controles generales no cambian, 361 y 382 de 500: estas palabras son poco corrientes y no salen en ellos.

Casi todos los avisos de la tabla salen como «posible». En 64 000 textos de foro aparecen 23 avisos nuevos; en 2,5 millones de palabras de notas, 3.

## Lo que queda

- Con algo en medio no se ve: «Supeditaron el viaje en la opinión del médico».
- «Aparcó detrás el hospital», «fue rápido a responder» y «voy a Ramón» se callan, porque la misma forma puede ser correcta.
- «Soñar en» se señala como «posible», aunque el diccionario lo recoge.
