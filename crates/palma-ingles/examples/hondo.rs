//! El inglés y su modelo pequeño por un texto, línea a línea: cargo run --release -p palma-ingles --example hondo -- <languagetool-en.dat> <modelo | -> <texto> <dialecto> <salida.tsv> [seguro]
//! Salida: línea, regla, principio y fin (en letras), lo escrito, las propuestas, la seguridad (vacía si no lo dice el modelo) y la línea.
use palma_ingles::Ingles;
use palma_modelo::Modelo;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (reglas, texto) = (std::fs::read(&a[0]).unwrap(), std::fs::read_to_string(&a[2]).unwrap());
    let modelo = (a[1] != "-").then(|| Modelo::lee(std::fs::read(&a[1]).unwrap()).unwrap());
    let seguro: f32 = a.get(5).map_or(palma_ingles::hondo::SEGURO, |x| x.parse().unwrap());
    let l: Vec<&str> = texto.lines().collect();
    let trozo = l.len().div_ceil(9).max(1);
    let r: Vec<String> = std::thread::scope(|s| {
        let h: Vec<_> = l.chunks(trozo).enumerate().map(|(q, v)| {
            let (reglas, modelo, a) = (&reglas, &modelo, &a);
            s.spawn(move || {
                let mut g = Ingles::nuevo(&a[3]);
                g.completa(reglas).unwrap();
                g.ajusta("en-estilo", &a[3]);
                let mut o = String::new();
                for (i, t) in v.iter().enumerate() {
                    let c: Vec<char> = t.chars().collect();
                    let mut pon = |x: &palma_ingles::Aviso, p: String| o.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{p}\t{t}\n", q * trozo + i, &x.regla[3..], x.ini, x.fin, c[x.ini..x.fin].iter().collect::<String>(), x.propuestas.join("|")));
                    for x in g.mira(t, &c, "").iter() {
                        pon(x, String::new());
                    }
                    let Some(m) = modelo else { continue };
                    g.hondo_empieza();
                    g.hondo_prepara(t, &[], "");
                    let f = g.frases_hondas();
                    for (k, f) in f.lines().enumerate() {
                        for (x, p) in g.hondos(k, &m.mira(f), seguro) {
                            pon(&x, format!("{p:.3}"));
                        }
                    }
                }
                o
            })
        }).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    std::fs::write(&a[4], r.concat()).unwrap();
}
