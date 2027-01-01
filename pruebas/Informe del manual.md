# Informe del manual y del vocabulario

Reglas nuevas a partir de la lectura completa del *Manual de español urgente* y unas 300 palabras elegidas del diccionario de la RAE. En el repositorio no hay texto de esos libros: las frases, las explicaciones y las listas son propias.

## Qué se ha añadido

- Unas 670 formas con su corrección: palabras mal escritas (*disgresión*, *inflingir*), voces con forma española (*slogan*, *capot*), expresiones (*a espera de*, *pecata minuta*) y lugares (*New York*, *Zurich*). En cursiva o entre comillas, las voces extranjeras se respetan.
- Verbos que se confunden (*infringir* e *infligir*, *enjuagar* y *enjugar*), preposiciones que faltan o sobran (*incautarse de*) y concordancias con lo que viene detrás (*no son capaces*, *de carácter político*).
- Unas 300 palabras correctas que se señalaban como faltas, con sus plurales y conjugaciones.
- Dos casillas en los ajustes: «Lugares con nombre español», encendida, y «Palabras extranjeras con equivalente español», apagada.

## Resultados, sin modelo

| Lista | Antes | Ahora |
|---|---|---|
| `manual, ajuste.txt`, 198 frases con faltas | 54 | 197 |
| `manual, lugares y extranjerismos.txt`, 36 frases, con todas las reglas encendidas | 1 | 36 |
| `manual, frases correctas.txt`, 81 frases sin faltas | 2 falsas alarmas | 1 falsa alarma, anterior a estas reglas |
| Las 14 listas anteriores, control incluido | | salida idéntica |

Las reglas se hicieron con esas mismas listas, así que 197 de 198 dice que funcionan, no cuánto aciertan con un texto cualquiera. Las listas de control no han subido: estas reglas corrigen faltas concretas que no salen en ellas.

En 5,9 millones de palabras de foros aparecen 1194 avisos nuevos y desaparecen 172. La mayoría son dudosos y salen como «posible» (*scooter*, *gays*, *spray*). Se leyeron los lugares, las expresiones, las preposiciones, las concordancias y los que desaparecen, y del resto, las palabras más repetidas. La velocidad es la misma.

## Lo que queda

- «El negocio va de viento en popa.», sola en una nota, no se reconoce como español y no se revisa.
- «Uso horario» se cambia por «huso horario» también cuando se habla del uso de un gimnasio.
- Un personaje o una marca con nombre de ciudad puede señalarse (*Dresden*).
