# Reglas y diccionario de LanguageTool

`datos/languagetool.dat` lleva una parte de los datos españoles de [LanguageTool](https://github.com/languagetool-org/languagetool) 6.6: 645 reglas, 114 correcciones fijas y su diccionario. Va aparte de `palma.dat` porque su licencia es otra, la **LGPL 2.1 o posterior** (`COPYING.txt`). En la extensión es un archivo suelto: se puede cambiar por otro o quitar, y sin él Palma revisa con lo suyo. En el plugin de Obsidian va dentro de `main.js`; para cambiarlo se pone otro en `motor/` y se construye el plugin. El programa que lo lee, `crates/palma-core/src/patrones.rs`, es de Palma y no lleva código de LanguageTool.

| Archivo | Qué es |
| --- | --- |
| `elegidas.txt` | Las reglas elegidas, por su nombre y número de orden |
| `reglas.txt` | Esas reglas, en el formato que lee Palma. Lo hace `convierte.py` |
| `correcciones.txt` | Palabras que siempre están mal, con su corrección |
| `ejemplos.tsv` | Las frases con que LanguageTool prueba esas reglas; las usan las pruebas del motor |
| `es-ES.dict`, `es-ES.info` | El diccionario original, sin cambios |
| `etiquetas.txt` | Las etiquetas gramaticales que usa ese diccionario; las necesita `convierte.py` |

## Qué ha cambiado respecto al original (31 de diciembre de 2026)

- Las reglas están pasadas de XML a otro formato, y los mensajes tratan de tú y dicen «tilde» donde decían «acento».
- De las 1.137 reglas que se pueden leer (niveles 1 y 2) quedan 645. Salieron las que fallaban sus propias pruebas, las que saltaban en textos bien escritos, las que Palma ya cubre y las de estilo, puntuación, nombres propios o usos regionales.
- De las 728 correcciones quedan las que Palma no hacía ya y no son discutibles. Hay seis añadidas para Palma, señaladas en el archivo. De las tomadas, 37 vienen de la lista que LanguageTool sacó de Wikipedia en español (CC BY-SA).
- No se usan los n-gramas.

## Cómo las usa Palma

- Una propuesta solo se enseña si todas sus palabras existen.
- Una palabra que solo conoce este diccionario se da por buena, salvo que en el de Palma esté la misma con otra tilde (*rehizo / rehízo*).

## Rehacer el archivo

`<paquete>` es la carpeta de `1 – Recursos/9 – Datos abiertos/LanguageTool 6.6 (reglas para Palma)`.

```zsh
python3 -I datos/languagetool/convierte.py <paquete> datos/languagetool/reglas.txt datos/languagetool/elegidas.txt datos/languagetool/ejemplos.tsv
palma-datos patrones datos/languagetool/reglas.txt datos/languagetool/correcciones.txt datos/languagetool/es-ES.dict datos/languagetool.dat
```

Para quitar una regla, borra su línea de `elegidas.txt` y repite las dos órdenes. `palma-datos cada datos/languagetool.dat <texto> <salida.tsv>` dice qué regla salta en cada sitio.
