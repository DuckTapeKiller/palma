# Harper

Tres partes de [Harper](https://github.com/Automattic/harper), de Automattic (licencia Apache 2.0, en `LICENSE`), copiadas **sin cambios** de la versión 3.5.0 (`772961d0`, 30 de diciembre de 2026): `harper-core`, `harper-brill` y `harper-pos-utils`. Son el motor de inglés de Palma.

Faltan las pruebas, los ejemplos y las mediciones, que no hacen falta para construirlo. `Cargo.toml`, en esta carpeta, es de Palma.

Para pasar a otra versión, sustituye las tres carpetas, construye y repite las medidas de inglés (`datos/LEEME.md`). Lo que Palma enciende y apaga de Harper está en `crates/palma-ingles/src/lib.rs`.
