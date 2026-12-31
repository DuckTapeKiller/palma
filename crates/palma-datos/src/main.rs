//! Prepara los datos de Palma a partir de fuentes abiertas. Cada orden se explica en `datos/LEEME.md`.
mod cuenta;
mod empaqueta;
mod entrena;
mod estropea;
mod formas;
mod genero;
mod letras;
mod nombres;
mod prueba;
mod raras;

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
        Some("nombres") if a.len() >= 4 => nombres::nombres(&a[3..], a[2].parse().unwrap_or(10), &a[1]),
        Some("mayusculas") if a.len() == 5 => nombres::mete(&a[1], &a[2], &a[3], &a[4]),
        Some("revisa") if a.len() > 2 => prueba::revisa(&a[1], &a[2], &opciones(&a[3..])),
        Some("hondo") if a.len() > 4 => prueba::hondo(&a[1], &a[2], &a[3], &a[4]),
        Some("ingles") if a.len() == 3 => prueba::ingles(&a[1], &a[2]),
        Some("lengua") if a.len() == 3 => prueba::lengua(&a[1], &a[2]),
        Some("patrones") if a.len() == 5 => prueba::junta_patrones(&a[1], &a[2], &a[3], &a[4]),
        Some("patrones-ingles") if a.len() == 5 => prueba::junta_ingles(&a[1], &a[2], &a[3], &a[4]),
        Some("pasa") if a.len() == 4 => prueba::pasa(&a[1], &a[2], &a[3]),
        Some("salta") if a.len() == 4 => prueba::salta(&a[1], &a[2], &a[3]),
        Some("cada") if a.len() == 4 => prueba::cada(&a[1], &a[2], &a[3]),
        Some("ejemplos") if a.len() == 4 => prueba::ejemplos(&a[1], &a[2], &a[3]),
        Some("entrena") if a.len() > 3 => entrena::orden(&a[1], &a[2], &opciones(&a[3..])),
        Some("estropea") if a.len() > 2 => estropea::orden(&a[1], &opciones(&a[2..])),
        Some("raras") if a.len() > 4 => raras::orden(&a[1], &a[2], a[3].parse().unwrap_or(4), &a[4..]),
        Some("conraras") if a.len() > 3 => raras::mete(&a[1], &a[2], &a[3]),
        Some("sospechosas") if a.len() > 2 => raras::sospechosas(&a[1], &a[2]),
        Some("letras") if a.len() > 1 => letras::orden(&a[1]),
        Some("mide") if a.len() > 2 => entrena::solo_mide(&a[1], &opciones(&a[2..])),
        _ => Err("uso: palma-datos hondo <palma.dat> <modelo> <texto> <salida.tsv> | formas <carpeta con es_*.aff y es_*.dic> <salida.tsv> | cuenta <salida.tsv> <mínimo> <textos.tok>… | empaqueta <lexico.tsv> <formas.tsv> <carpeta de listas> <salida> | genero <salida.tsv> <textos.tok>… | nombres <salida.tsv> <mínimo> <textos.tok>… | mayusculas <palma.dat> <nombres.txt> <bajas.txt> <salida> | patrones <reglas.txt> <correcciones.txt> <es-ES.dict> <salida> | cada <languagetool.dat> <texto> <salida.tsv> | patrones-ingles <reglas.txt> <english.dict> <english_synth.dict> <salida> | pasa <languagetool-en.dat> <ejemplos.tsv> <salida.tsv> | salta <languagetool-en.dat> <texto> <salida.tsv> | entrena <base> <salida> textos=a.tok*2,b.tok ajuste=… medir=… | mide <datos> ajuste=… medir=…".into()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
