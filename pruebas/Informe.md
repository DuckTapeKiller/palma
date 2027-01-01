# Palma: frases mal escritas, antes y después de las reglas nuevas

Prueba del 31 de diciembre de 2026. «Bien» es que, al aceptar siempre la primera propuesta, la frase queda exactamente como debe. «Antes» es el motor que había en el repositorio el 31 de diciembre de 2026; «ahora», el mismo con las reglas nuevas, todavía sin subir. El modelo es el mismo.

## Resultado

| Lista | Frases | Al escribir, antes | Al escribir, ahora | Con el modelo, antes | Con el modelo, ahora |
| --- | --- | --- | --- | --- | --- |
| `frases.txt` | 200 | 63 | 170 | 129 | 196 |
| `frases nuevas.txt` | 98 | 25 | 85 | 62 | 96 |
| `frases ciegas.txt` | 89 | 22 | 79 | 55 | 88 |
| **`frases de control.txt`** | 60 | 11 | 43 | 30 | 51 |

Las reglas se ajustaron mirando las tres primeras listas, así que esas cifras salen mejores de lo que será el uso normal. La última no se usó para ajustar nada: es la que dice lo que cabe esperar.

## Falsas alarmas

- Versiones correctas de las 447 frases: ninguna señalada al escribir; con el modelo, 2 dudosas en las 60 de control, las mismas que antes.
- 101 frases correctas y difíciles (`frases correctas.txt`): ninguna al escribir; con el modelo, 3 dudosas (antes, 2).
- Las 2.050 notas del vault de prueba, dos millones y medio de palabras, sin modelo: 79 avisos nuevos. Leídos todos, casi todos son faltas de verdad; fallan unos pocos, en versos, palabras citadas en notas de gramática y títulos en plural.
- Revisar un texto tarda alrededor de un 10 % más.

## Las 200, por tipo de falta

| Tipo de falta | Frases | Al escribir, antes | Al escribir, ahora | Con el modelo, antes | Con el modelo, ahora |
| --- | --- | --- | --- | --- | --- |
| Gente y colectivos | 24 | 1 | 23 | 19 | 24 |
| Sujeto y verbo | 21 | 4 | 20 | 18 | 21 |
| Adjetivo | 19 | 0 | 15 | 11 | 19 |
| Determinantes | 16 | 11 | 16 | 13 | 16 |
| Haber y hacer | 10 | 9 | 10 | 9 | 10 |
| Gustar y pronombres | 14 | 3 | 13 | 7 | 13 |
| Confusiones | 23 | 16 | 18 | 22 | 23 |
| Tildes | 15 | 11 | 13 | 12 | 14 |
| Preposiciones y que | 15 | 7 | 13 | 8 | 15 |
| Tiempos y formas del verbo | 19 | 1 | 17 | 2 | 19 |
| Varias faltas juntas | 24 | 0 | 12 | 8 | 22 |

## Lo que sigue fallando, con el modelo

### De las 200

| Escrito | Como la deja Palma | Correcto |
| --- | --- | --- |
| Nos falta dos sillas. | (no señala nada) | Nos faltan dos sillas. |
| Ayer compre dos camisas. | (no señala nada) | Ayer compré dos camisas. |
| Los vecinos de arriba hace mucho ruido y no me deja dormir. | Los vecinos de arriba hacen mucho ruido y no me deja dormir. | Los vecinos de arriba hacen mucho ruido y no me dejan dormir. |
| La mayor parte del equipo estaban lesionado. | La mayor parte del equipo estaba lesionado. | La mayor parte del equipo estaba lesionada. |

### De las 60 de control

| Escrito | Como la deja Palma | Correcto |
| --- | --- | --- |
| Hacían años que no nos veíamos. | (no señala nada) | Hacía años que no nos veíamos. |
| Había demasiado gente en la sala. | (no señala nada) | Había demasiada gente en la sala. |
| Ves a comprar pan. | (no señala nada) | Ve a comprar pan. |
| Vaya valla más alta, no halla quien la salte. | Vaya más alta, no haya quien la salte. | Vaya valla más alta, no hay quien la salte. |
| Echo un año que no fumo. | (no señala nada) | Hecho un año que no fumo. |
| Pienso en que es una buena idea. | (no señala nada) | Pienso que es una buena idea. |
| Todo depende en cómo lo mires. | (no señala nada) | Todo depende de cómo lo mires. |
| Me dijo que venga ayer. | (no señala nada) | Me dijo que viniera ayer. |
| Los turistas que visita la ciudad gasta mucho dinero. | Los turistas que visita la ciudad gastan mucho dinero. | Los turistas que visitan la ciudad gastan mucho dinero. |
