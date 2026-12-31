//! Qué se escribe siempre con mayúscula («Juego de Tronos», «iPhone») y qué no la lleva nunca en mitad de frase, contado en los textos.
use std::collections::HashMap;
use std::{fs, thread};

const NEXOS: [&str; 9] = ["de", "del", "la", "las", "los", "el", "y", "e", "en"];
/// Detrás de estos signos la mayúscula no dice nada.
const ABRE: &str = ".:\"«“—-¿¡(…!?*•";

/// Las veces que sale cada nombre (tal como se escribe) y cada palabra suelta en minúscula o con mayúscula, siempre en mitad de frase.
type Cuenta = (HashMap<String, u32>, HashMap<String, (u32, u32, u32)>);

fn reparte<T: Send, F: Fn(&[&str]) -> T + Sync>(l: &[&str], f: F) -> Vec<T> {
    thread::scope(|s| {
        let h: Vec<_> = l.chunks(l.len() / 6 + 1).map(|c| s.spawn(|| f(c))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Un rótulo o un título: casi todo en mayúsculas, no enseña nada.
fn rotulo(t: &[&str]) -> bool {
    let p = t.iter().filter(|x| x.chars().any(char::is_alphabetic)).count();
    t.iter().filter(|x| x.chars().any(char::is_uppercase)).count() * 5 > p * 3
}

fn altas(l: &[&str]) -> Cuenta {
    let mut n: HashMap<String, u32> = HashMap::new();
    let mut p: HashMap<String, (u32, u32, u32)> = HashMap::new();
    for f in l {
        let t: Vec<&str> = f.split(' ').collect();
        if rotulo(&t) {
            continue;
        }
        let mitad = |i: usize| i > 0 && !t[i - 1].chars().next().is_none_or(|c| ABRE.contains(c));
        let alta = |x: &str| x.chars().next().is_some_and(char::is_alphabetic) && x.chars().any(char::is_uppercase);
        for i in 0..t.len() {
            if !t[i].chars().next().is_some_and(char::is_alphabetic) || !mitad(i) {
                continue;
            }
            let e = p.entry(t[i].to_lowercase()).or_default();
            if !alta(t[i]) {
                e.0 += 1;
                continue;
            }
            e.1 += 1;
            // Sola entre minúsculas y sin abrir un nombre («Sindicato de Obreros»): ahí la mayúscula sobra, o la palabra es un nombre.
            let baja = |j: usize| t.get(j).is_some_and(|x| x.chars().next().is_some_and(char::is_alphabetic) && !alta(x));
            let abre = (i + 1..t.len().min(i + 5)).find(|j| !NEXOS.contains(&t[*j])).is_some_and(|j| j > i + 1 && alta(t[j]));
            let cierra = (1..5.min(i + 1)).map(|d| i - d).find(|j| !NEXOS.contains(&t[*j])).is_some_and(|j| j + 1 < i && alta(t[j]));
            e.2 += u32::from(baja(i - 1) && !t.get(i + 1).is_some_and(|x| alta(x)) && !abre && !cierra);
            let mut s = String::from(t[i]);
            *n.entry(s.clone()).or_default() += 1;
            for x in t.iter().skip(i + 1).take(4) {
                if !alta(x) && !NEXOS.contains(x) {
                    break;
                }
                s.push(' ');
                s.push_str(x);
                if alta(x) {
                    *n.entry(s.clone()).or_default() += 1;
                }
            }
        }
    }
    (n, p)
}

/// Cuántas veces sale cada grupo de palabras en minúsculas, esté donde esté.
fn todas(l: &[&str], quiero: &HashMap<String, u32>) -> HashMap<String, u32> {
    let mut o: HashMap<String, u32> = HashMap::new();
    for f in l {
        let b = f.to_lowercase();
        let t: Vec<&str> = b.split(' ').collect();
        let crudo: Vec<&str> = f.split(' ').collect();
        if t.len() != crudo.len() || rotulo(&crudo) {
            continue;
        }
        for i in 0..t.len() {
            if i == 0 || crudo[i - 1].chars().next().is_none_or(|c| ABRE.contains(c)) {
                continue;
            }
            let mut s = String::new();
            for x in t.iter().skip(i).take(5) {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(x);
                if quiero.contains_key(&s) {
                    *o.entry(s.clone()).or_default() += 1;
                }
            }
        }
    }
    o
}

/// Escribe en `salida` una línea por nombre: `forma<TAB>veces<TAB>veces escrito de otra manera`, y en `salida.sueltas`, por palabra, `palabra<TAB>minúscula<TAB>mayúscula<TAB>mayúscula entre minúsculas`.
pub fn nombres(textos: &[String], min: u32, salida: &str) -> Result<(), String> {
    let (mut n, mut p): Cuenta = Default::default();
    let mut lee = vec![];
    for t in textos {
        lee.push(fs::read_to_string(t).map_err(|e| format!("{t}: {e}"))?);
    }
    for s in &lee {
        for (a, b) in reparte(&s.lines().collect::<Vec<_>>(), altas) {
            for (k, v) in a {
                *n.entry(k).or_default() += v;
            }
            for (k, v) in b {
                let e = p.entry(k).or_default();
                e.0 += v.0;
                e.1 += v.1;
                e.2 += v.2;
            }
        }
        // Lo visto una sola vez casi nunca llega al mínimo.
        n.retain(|_, v| *v > 1);
    }
    // De cada grupo, la forma más usada.
    let mut mejor: HashMap<String, (String, u32)> = HashMap::new();
    for (k, v) in n.into_iter().filter(|x| x.1 >= min) {
        let e = mejor.entry(k.to_lowercase()).or_default();
        if v > e.1 {
            *e = (k, v);
        }
    }
    let quiero: HashMap<String, u32> = mejor.iter().map(|(k, v)| (k.clone(), v.1)).collect();
    let mut total: HashMap<String, u32> = HashMap::new();
    for s in &lee {
        for m in reparte(&s.lines().collect::<Vec<_>>(), |l| todas(l, &quiero)) {
            for (k, v) in m {
                *total.entry(k).or_default() += v;
            }
        }
    }
    let mut v: Vec<(String, u32, u32)> = mejor.into_iter().map(|(k, (f, c))| { let t = total.get(&k).copied().unwrap_or(c); (f, c, t.saturating_sub(c)) }).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("{} nombres vistos {min} veces o más", v.len());
    fs::write(salida, v.iter().map(|(f, c, o)| format!("{f}\t{c}\t{o}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    let mut s: Vec<_> = p.into_iter().filter(|x| x.1.0 + x.1.1 >= min).collect();
    s.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(&b.0)));
    fs::write(format!("{salida}.sueltas"), s.iter().map(|(w, (a, b, c))| format!("{w}\t{a}\t{b}\t{c}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    Ok(())
}

/// Pone en un archivo de datos las dos tablas de mayúsculas, en lugar de las que tuviera.
pub fn mete(datos: &str, nombres: &str, bajas: &str, salida: &str) -> Result<(), String> {
    let b = fs::read(datos).map_err(|e| format!("{datos}: {e}"))?;
    let lee = |p: &str| fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let (n, w) = (lee(nombres)?, lee(bajas)?);
    let mut l: Vec<&str> = w.lines().filter(|x| !x.is_empty()).collect();
    l.sort_unstable();
    l.dedup();
    let fst = fst::Set::from_iter(&l).map_err(|e| e.to_string())?.into_fst().into_inner();
    let mut s: Vec<(&str, &[u8])> = vec![];
    let viejas = palma_core::datos::separa(&b)?;
    s.extend(viejas.iter().filter(|x| x.0 != "nombres" && x.0 != "bajas").map(|x| (x.0.as_str(), x.1)));
    s.push(("nombres", n.trim_end().as_bytes()));
    s.push(("bajas", &fst));
    println!("{} nombres, {:.2} MB; {} palabras que no llevan mayúscula, {:.2} MB", n.lines().count(), n.len() as f64 / 1e6, l.len(), fst.len() as f64 / 1e6);
    fs::write(salida, palma_core::datos::junta(&s)).map_err(|e| e.to_string())
}
