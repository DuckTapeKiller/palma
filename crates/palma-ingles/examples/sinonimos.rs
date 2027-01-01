//! Enseña los sinónimos de la palabra entre corchetes de cada frase que llega. uso: sinonimos [dialecto] < frases
use palma_ingles::Ingles;
use std::io::Read;

fn main() {
    let datos = |x: &str| std::fs::read(format!("{}/../../datos/{x}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut g = Ingles::nuevo(&std::env::args().nth(1).unwrap_or("GB".into()));
    g.completa(&datos("languagetool-en.dat")).unwrap();
    g.tesauro(String::from_utf8(datos("sinonimos-en.txt")).unwrap());
    let mut t = String::new();
    std::io::stdin().read_to_string(&mut t).unwrap();
    for f in t.lines() {
        let Some(k) = f.chars().position(|c| c == '[') else { continue };
        let l: Vec<char> = f.chars().filter(|c| !"[]".contains(*c)).collect();
        let (w, gs) = g.sinonimos_en(&l.iter().collect::<String>(), &l, k).unwrap();
        println!("{f}\n   {}: {}", w.texto, gs.iter().map(|g| g.iter().map(|x| x.texto.as_str()).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join(" / "));
    }
}
