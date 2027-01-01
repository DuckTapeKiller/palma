# Palma: las 1000 frases

Prueba del 1 de enero de 2027. «Bien» es que, al aceptar siempre la primera propuesta, la frase queda exactamente como debe. «Antes» es el motor que había en el repositorio el 31 de diciembre de 2026; «ahora», el mismo con las reglas nuevas, sin subir. El modelo es el mismo.

## Resultado

| Lista | Frases | Al escribir, antes | Al escribir, ahora | Con el modelo, antes | Con el modelo, ahora |
| --- | --- | --- | --- | --- | --- |
| `mil frases, ajuste.txt` | 500 | 115 | 424 | 271 | 474 |
| **`mil frases, control.txt`** | 500 | 103 | 338 | 256 | 404 |

La cifra que vale es la de control: de esas 500 solo se miraron los totales y no se corrigió ninguna regla con ellas. Las de ajuste salen mejor porque las reglas se afinaron leyéndolas. Las frases y las reglas las escribió la misma mano, así que en textos de otros la cifra puede ser más baja.

## Falsas alarmas

- Versiones correctas de las 1000: 1 señalada al escribir (antes, 1); con el modelo, 6 (antes, 7).
- 1,8 millones de palabras de foros que no se habían usado: 1.568 avisos de gramática, dudosos incluidos (antes, 1.322). De una muestra de 220, alrededor del 86 % eran faltas de verdad; después se corrigieron casi todas las falsas alarmas encontradas.

## Las 500 de control, por tipo de falta

| Tipo de falta | Frases | Al escribir, antes | Al escribir, ahora | Con el modelo, antes | Con el modelo, ahora |
| --- | --- | --- | --- | --- | --- |
| Sujeto singular, verbo plural | 25 | 0 | 16 | 17 | 20 |
| Sujeto plural, verbo singular | 25 | 0 | 20 | 20 | 24 |
| Sujeto lejos del verbo o con relativa | 25 | 0 | 12 | 22 | 23 |
| Gente y colectivos | 25 | 3 | 20 | 20 | 23 |
| Artículo y nombre: género | 25 | 22 | 22 | 22 | 22 |
| Artículo y nombre: número | 25 | 8 | 20 | 10 | 20 |
| Adjetivo pegado al nombre | 25 | 0 | 14 | 19 | 22 |
| Atributo: ser, estar, parecer, quedar | 25 | 0 | 23 | 17 | 25 |
| Determinantes, posesivos y cuantificadores | 25 | 9 | 17 | 19 | 21 |
| Haber y hacer impersonales | 25 | 17 | 18 | 17 | 18 |
| Gustar, le y les, laísmo | 25 | 1 | 17 | 6 | 21 |
| Que y de que | 25 | 9 | 17 | 16 | 20 |
| Preposiciones y régimen | 25 | 1 | 11 | 4 | 14 |
| Subjuntivo e indicativo | 25 | 0 | 13 | 0 | 17 |
| Condicionales y tiempos | 25 | 0 | 11 | 0 | 15 |
| Formas del verbo | 25 | 7 | 19 | 7 | 19 |
| Pronombres | 25 | 1 | 14 | 3 | 15 |
| Homófonos y tildes | 25 | 21 | 22 | 23 | 24 |
| Varios errores en la misma frase | 25 | 0 | 13 | 7 | 20 |
| Numerales, relativos, gradación y otras construcciones | 25 | 4 | 19 | 7 | 21 |

## Frases de libros estropeadas a propósito

Frases correctas y largas de los libros a las que un programa cambia una palabra. Sin modelo, con lo dudoso. Es la prueba más dura.

| Qué se estropea | Lo ve, antes de esta ronda | Lo ve, ahora |
| --- | --- | --- |
| Género del artículo | 82 % | 84 % |
| Número del artículo | 88 % | 92 % |
| Género del adjetivo | 34 % | 50 % |
| Número del adjetivo | 37 % | 52 % |
| Verbo junto al nombre | 76 % | 91 % |
| Verbo tras «de» y otro nombre | 57 % | 69 % |

## Libros

- Leído directamente, de la *Nueva gramática*: los capítulos 31, 33 y 37 y los apartados 12.4, 13.5, 25.3, 41.6 y 47.8. Del *Diccionario panhispánico de dudas*: casi toda la entrada *haber*, buena parte de *pronombres personales átonos* y el principio de *género*.
- Solo con un programa: el diccionario de Slager (1.862 entradas de verbos y preposiciones), cruzado con los foros, y el resto de las páginas.
- En el repositorio no hay texto de los libros ni de los foros.

## Velocidad

El motor tarda alrededor de un 30 % más que el publicado (932.594 palabras: 53 s frente a 40 s). En Obsidian, con una nota de 88.974 letras, la parada más larga al escribir fue de 10 ms.

## Lo que sigue fallando, con el modelo, en las 500 de ajuste

| Escrito | Como la deja Palma | Correcto |
| --- | --- | --- |
| Mi grupo de amigas quedan los viernes. | (no señala nada) | Mi grupo de amigas queda los viernes. |
| Ni siquiera el médico supieron qué decirnos. | Ni siquiera el médico supo que decirnos. | Ni siquiera el médico supo qué decirnos. |
| Lo que dicen mis padres no me importan. | (no señala nada) | Lo que dicen mis padres no me importa. |
| La tema de la charla era muy aburrido. | La tema de la charla era muy aburrida. | El tema de la charla era muy aburrido. |
| Tenía las manos frío y mojado. | Tenía las manos frías y mojado. | Tenía las manos frías y mojadas. |
| Escribió dos novelas histórico. | (no señala nada) | Escribió dos novelas históricas. |
| Pedimos dos cafés solo y un té. | (no señala nada) | Pedimos dos cafés solos y un té. |
| Se queja a todo. | (no señala nada) | Se queja de todo. |
| Entró de trabajar muy joven en la fábrica. | (no señala nada) | Entró a trabajar muy joven en la fábrica. |
| Buscamos el perro por todo el barrio. | (no señala nada) | Buscamos al perro por todo el barrio. |
| Siento mucho que no te encuentras bien. | (no señala nada) | Siento mucho que no te encuentres bien. |
| Que te diviertes mucho. | (no señala nada) | Que te diviertas mucho. |
| Las casa de mi pueblo es muy antiguo. | La casa de mi pueblo es muy antigua. | Las casas de mi pueblo son muy antiguas. |
| Si tendría más tiempo, voy a verte. | Si tuviera más tiempo, voy a verte. | Si tuviera más tiempo, iría a verte. |
| Mi hermana y su novio vino ayer y me trajo un regalo. | Mi hermana y su novio vinieron ayer y me trajo un regalo. | Mi hermana y su novio vinieron ayer y me trajeron un regalo. |
| Los perro del vecino ladra toda la noche. | El perro del vecino ladra toda la noche. | Los perros del vecino ladran toda la noche. |
| Quiero que vienes a mis fiesta. | Quiero que vengas a mis fiestas. | Quiero que vengas a mi fiesta. |
| Mi primas es muy alto. | Mi prima es muy alta. | Mis primas son muy altas. |
| La película que vi ayer mi novia y yo fueron muy malo. | La película que vi ayer mi novia y yo fueron muy mala. | La película que vimos ayer mi novia y yo fue muy mala. |
| Mi madre me dijeron que compro pan. | Mi madre me dijo que compró pan. | Mi madre me dijo que comprara pan. |
| Las profesora de mis hijos es muy simpática. | La profesora de mis hijos es muy simpática. | Las profesoras de mis hijos son muy simpáticas. |
| Unas señora preguntó por ti. | Una señora preguntó por ti. | Unas señoras preguntaron por ti. |
| El niños juega en la calle. | El niño juega en la calle. | Los niños juegan en la calle. |
| Les dijo yo a mis hijos que no salen. | (no señala nada) | Les dije yo a mis hijos que no salieran. |
| Mis vecinas es ruidoso y no me deja dormir. | Mis vecinas son ruidosas y no me deja dormir. | Mis vecinas son ruidosas y no me dejan dormir. |
| Mi hermano es más mayor que yo. | (no señala nada) | Mi hermano es mayor que yo. |
