# Sinónimos

`datos/sinonimos.txt` lleva los grupos de sinónimos que enseña Palma, uno por línea. Salen del tesauro español de [RLA-ES](https://github.com/sbosio/rla-es), el mismo que usa LibreOffice: OpenThesaurus-es, de Marcelo Garrone y quienes colaboraron en él (foto de enero de 2012). Va en un archivo aparte porque su licencia es la **LGPL 2.1** (el texto está en `datos/languagetool/COPYING.txt`). En el plugin de Obsidian va dentro de `main.js`; para cambiarlo se pone otro en `motor/` y se construye el plugin. El programa que lo lee, `crates/palma-core/src/sinonimos.rs`, es de Palma.

| Archivo | Qué es |
| --- | --- |
| `limpia.py` | Hace `sinonimos.txt` a partir del original |
| `correcciones.tsv` | Erratas del original, palabras que se quitan y palabras que estaban en un grupo que no era el suyo |
| `propios.txt` | Grupos hechos para Palma: palabras corrientes que el original no trae, o trae mal |

## Qué ha cambiado respecto al original (1 de enero de 2027)

- Cada grupo va una sola vez; el original lo repite bajo todas sus palabras.
- No están las palabras que el original señala como ajenas al diccionario, poco usadas, vulgares o contrarias, ni los insultos.
- Los grupos que mezclaban dos sentidos («accidente, percance» con «azar, casualidad») están separados.
- Hay erratas corregidas y grupos añadidos.

## Rehacer el archivo

`th_es_v2.dat` está en la carpeta `es` de [los diccionarios de LibreOffice](https://github.com/LibreOffice/dictionaries).

```zsh
python3 -I datos/sinonimos/limpia.py th_es_v2.dat datos/sinonimos/correcciones.tsv datos/sinonimos/propios.txt datos/sinonimos.txt
```
