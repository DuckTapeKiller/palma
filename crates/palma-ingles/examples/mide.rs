//! Pasa el inglés por un texto, línea a línea: cargo run --release -p palma-ingles --example mide -- <texto> [dialecto] [languagetool-en.dat] [salida.tsv]
use std::time::Instant;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let t = std::fs::read_to_string(&a[0]).expect("no se puede leer el texto");
    let d = a.get(1).map_or("GB", |x| x.as_str());
    let mut i = palma_ingles::Ingles::nuevo(d);
    if let Some(x) = a.get(2) {
        i.completa(&std::fs::read(x).expect("no se pueden leer las reglas")).expect("reglas");
    }
    i.ajusta("en-estilo", d);
    let t0 = Instant::now();
    let mut n = 0;
    for l in t.lines() {
        let s: Vec<u32> = l.chars().scan(0, |p, c| { let x = *p; *p += c.len_utf16() as u32; Some(x) }).collect();
        let r = i.revisa(l, &s, "");
        if r != "[]" {
            n += r.matches("\"ini\":").count();
            println!("{l}\n  {r}");
        }
    }
    let p = t.split_whitespace().count();
    eprintln!("{p} palabras, {n} avisos (1 cada {}), {:.0} palabras por segundo", p / n.max(1), p as f32 / t0.elapsed().as_secs_f32());
}
