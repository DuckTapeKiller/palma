//! Mide las reglas de español con una lista de «mal | bien»: cargo run --release -p palma-core --example mide -- "pruebas/mil frases, control.txt" -t
//! Acepta siempre la primera propuesta y vuelve a mirar hasta que no queda ninguna. Con `-t` da solo los totales por tema. No usa el modelo.
use palma_core::{patrones::Patrones, revisa::Palma};
fn main() {
    let mut l = Palma::nuevo(palma_core::datos::lee(&std::fs::read("datos/palma.dat").unwrap()).unwrap());
    l.completa(Patrones::lee(&std::fs::read("datos/languagetool.dat").unwrap()).unwrap());
    let a: Vec<String> = std::env::args().collect();
    let t = std::fs::read_to_string(&a[1]).unwrap();
    let calla = a.get(2).is_some_and(|x| x == "-t");
    let pre = "Ayer estuvimos en la casa de mi madre y comimos muy bien.\n\n";
    let una = |t: &str| {
        let t = &format!("{pre}{t}");
        let mut u: Vec<u16> = t.encode_utf16().collect();
        let v = l.revisa_a_fondo(t, false).0;
        for (a, _) in v.iter().rev().filter(|a| !a.0.propuestas.is_empty()) {
            u.splice(a.ini as usize..a.fin as usize, a.propuestas[0].encode_utf16());
        }
        (String::from_utf16(&u).unwrap()[pre.len()..].to_string(), v.len(), v.iter().map(|(a, d)| format!("{}{}", a.regla, if *d { "?" } else { "" })).collect::<Vec<_>>().join(","))
    };
    let (mut tema, mut c, mut s) = (String::new(), [0; 5], [0; 5]);
    let cierra = |tema: &str, c: &mut [i32; 5]| { if c[0] > 0 && !tema.is_empty() { println!("{:4}/{:3}  (de una vez {:3}, sin ver {:3}, falsas {:2})  {tema}", c[2], c[0], c[1], c[3], c[4]); } *c = [0; 5]; };
    for f in t.lines() {
        if f.starts_with('#') { cierra(&tema, &mut c); tema = f.into(); continue }
        let Some((m, b)) = f.split_once(" | ") else { continue };
        let mut d = [1, 0, 0, 0, 0];
        let (r, k, reglas) = una(m);
        let mut z = r.clone();
        for _ in 0..5 { let q = una(&z).0; if q == z { break } z = q; }
        d[1] = i32::from(r == b); d[2] = i32::from(z == b); d[3] = i32::from(k == 0);
        if z != b && !calla { if k == 0 { println!("NADA  {m}") } else { println!("MAL   {m}\n      {z}   [{reglas}]\n      {b}") } }
        let (r, k, reglas) = una(b);
        if k > 0 { d[4] = 1; if !calla { println!("FALSA {b}\n      {r}   [{reglas}]") } }
        for i in 0..5 { c[i] += d[i]; s[i] += d[i]; }
    }
    cierra(&tema, &mut c);
    println!("{} frases: {} bien ({} de una vez), {} sin ver, {} falsas alarmas", s[0], s[2], s[1], s[3], s[4]);
}
