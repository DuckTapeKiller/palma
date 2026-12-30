//! Prepara los datos de Lucio a partir de fuentes abiertas. Cada orden se explica en `datos/LEEME.md`.
mod cuenta;
mod empaqueta;
mod entrena;
mod formas;
mod genero;
mod prueba;

/// Lee los pares «clave=valor».
fn opciones(a: &[String]) -> std::collections::HashMap<String, String> {
    a.iter().filter_map(|x| x.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.first().map(String::as_str) {
        Some("formas") if a.len() == 3 => formas::formas(&a[1], &a[2]),
        Some("cuenta") if a.len() >= 4 => cuenta::cuenta(&a[3..], a[2].parse().unwrap_or(3), &a[1]),
        Some("empaqueta") if a.len() == 5 => empaqueta::empaqueta(&a[1], &a[2], &a[3], &a[4]),
        Some("genero") if a.len() >= 3 => genero::genero(&a[2..], &a[1]),
        Some("revisa") if a.len() > 2 => prueba::revisa(&a[1], &a[2], &opciones(&a[3..])),
        Some("ejemplos") if a.len() == 4 => prueba::ejemplos(&a[1], &a[2], &a[3]),
        Some("entrena") if a.len() > 3 => entrena::orden(&a[1], &a[2], &opciones(&a[3..])),
        Some("mide") if a.len() > 2 => entrena::solo_mide(&a[1], &opciones(&a[2..])),
        _ => Err("uso: lucio-datos formas <carpeta con es_*.aff y es_*.dic> <salida.tsv> | cuenta <salida.tsv> <mínimo> <textos.tok>… | empaqueta <lexico.tsv> <formas.tsv> <carpeta de listas> <salida> | genero <salida.tsv> <textos.tok>… | entrena <base> <salida> textos=a.tok*2,b.tok ajuste=… medir=… | mide <datos> ajuste=… medir=…".into()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
