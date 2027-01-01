# Frases para medir a Palma

Cada línea es «mal | bien», y los temas empiezan por `#`. Las frases son propias.

- `control 2.txt`, `mil frases, control.txt` y `frases de control.txt` son de control: se miran los totales, nunca los fallos, y no se corrige ninguna regla con ellas. Si no, dejan de medir.
- Las demás sirven para ajustar.
- Las tres listas que empiezan por «manual» prueban las formas recomendadas. En `manual, frases correctas.txt` no hay nada que corregir. La de lugares y extranjerismos pide encender todas las reglas.
- Las cuatro que empiezan por «slager» prueban las preposiciones. `slager, control.txt` es de control, y en `slager, frases correctas.txt` no hay nada que corregir.
- `Informe de las preposiciones.md`, `Informe del manual.md`, `Informe de la segunda ronda.md`, `Informe de las 1000.md` e `Informe.md` cuentan los resultados.

Sin modelo, desde la raíz del repositorio:

```
cargo run --release -p palma-core --example mide -- "pruebas/mil frases, control.txt" -t
```
