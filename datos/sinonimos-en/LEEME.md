# Sinónimos ingleses

`datos/sinonimos-en.txt` lleva los sinónimos ingleses que enseña Palma, una palabra y clase por línea: `palabra<TAB>clase<TAB>grupo<TAB>grupo…`. Las clases son n (nombre), v (verbo), a (adjetivo) y r (adverbio); cada grupo es un sentido. Lo lee `crates/palma-ingles/src/sinonimos.rs`, que pone cada palabra en la forma que pide la frase.

| Archivo | Qué es |
| --- | --- |
| `junta.py` | Hace `sinonimos-en.txt` |
| `quita.txt` | Palabras que no se proponen nunca, o no para otra |
| `propios.txt` | Grupos escritos para Palma: palabras corrientes que WordNet trae pobres |
| `LICENSE-WordNet.md` | Las licencias de WordNet |

## De dónde sale

- [Open English WordNet](https://github.com/globalwordnet/english-wordnet), edición de 2026 (`english-wordnet-2026-json.zip`): los sentidos, sus sinónimos y las palabras emparentadas. CC BY 4.0 y licencia de WordNet.
- Moby Thesaurus II, de Grady Ward, de dominio público ([Gutenberg 3202](https://www.gutenberg.org/ebooks/3202); aquí, la copia `words.txt` de [words/moby](https://github.com/words/moby)). Una palabra emparentada solo entra si Moby también la da por sinónima, y las que más comparten con la palabra van primero.
- `harper-thesaurus/word-freq.txt`, de [Harper](https://github.com/Automattic/harper) (Apache-2.0): lo corriente que es cada palabra.

No entran los sentidos que WordNet marca como insultos, groserías o arcaísmos.

## Rehacer el archivo

```zsh
python3 -I datos/sinonimos-en/junta.py <carpeta src/yaml del zip> words.txt word-freq.txt datos/sinonimos-en/quita.txt datos/sinonimos-en/propios.txt datos/sinonimos-en.txt
```

Para ver cómo queda en frases, con la palabra entre corchetes: `echo "She [walked] home." | cargo run --release -p palma-ingles --example sinonimos`.
