# Frases para medir a Palma

Cada línea es «mal | bien», y los temas empiezan por `#`. Las frases son propias.

- `control 2.txt`, `mil frases, control.txt` y `frases de control.txt` son de control: se miran los totales, nunca los fallos, y no se corrige ninguna regla con ellas. Si no, dejan de medir.
- Las demás sirven para ajustar.
- `Informe de la segunda ronda.md`, `Informe de las 1000.md` e `Informe.md` cuentan los resultados.

Sin modelo, desde la raíz del repositorio:

```
cargo run --release -p palma-core --example mide -- "pruebas/mil frases, control.txt" -t
```
