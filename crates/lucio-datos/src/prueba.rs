//! Pasa el motor entero por un texto, como lo vería quien escribe.
use lucio_core::avisos::Aviso;
use lucio_core::revisa::Lucio;
use std::collections::HashMap;
use std::fs;

fn abre(base: &str) -> Result<Lucio, String> {
    Ok(Lucio::nuevo(lucio_core::datos::lee(&fs::read(base).map_err(|e| e.to_string())?)?))
}
fn pinta(a: &Aviso, u: &[u16]) -> String {
    let t = |a: usize, b: usize| String::from_utf16_lossy(&u[a..b]).replace('\n', "⏎");
    let (i, f) = (a.ini as usize, a.fin as usize);
    format!("{}\t{} → {}\t{} [[{}]] {}\t{}", a.regla, a.escrito, a.propuestas.join(" / "), t(i.saturating_sub(60), i), t(i, f), t(f, u.len().min(f + 50)), a.mensaje)
}

/// Orden «revisa»: un archivo de texto entero (o cada línea por su cuenta, con `lineas=si`).
pub fn revisa(base: &str, archivo: &str, op: &HashMap<String, String>) -> Result<(), String> {
    let l = abre(base)?;
    let t = fs::read_to_string(archivo).map_err(|e| e.to_string())?;
    let md = archivo.ends_with(".md");
    let trozos: Vec<&str> = if op.contains_key("lineas") { t.lines().collect() } else { vec![&t] };
    let t0 = std::time::Instant::now();
    let (mut n, mut pal) = (0, 0);
    let mut por: HashMap<&str, usize> = HashMap::new();
    let mut s = String::new();
    for (k, x) in trozos.iter().enumerate() {
        let u: Vec<u16> = x.encode_utf16().collect();
        pal += x.split_whitespace().count();
        for a in l.revisa(x, md) {
            n += 1;
            *por.entry(a.regla).or_default() += 1;
            s.push_str(&format!("{}\t{}\n", k + 1, pinta(&a, &u)));
        }
    }
    let d = t0.elapsed();
    if let Some(p) = op.get("salida") {
        fs::write(p, &s).map_err(|e| e.to_string())?;
    } else {
        print!("{s}");
    }
    let mut v: Vec<_> = por.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("{}: {pal} palabras, {n} avisos (1 cada {}), {:.0} palabras por segundo; {}", archivo.rsplit('/').next().unwrap_or(""), pal / n.max(1), pal as f64 / d.as_secs_f64(), v.iter().map(|x| format!("{} {}", x.0, x.1)).collect::<Vec<_>>().join(", "));
    Ok(())
}

/// Orden «ejemplos»: líneas `MAL|BIEN, categoría, regla, apagada, posición, lo malo, lo bueno, frase` (ver `lt.tsv`).
pub fn ejemplos(base: &str, archivo: &str, salida: &str) -> Result<(), String> {
    let l = abre(base)?;
    let mut o = String::new();
    let mut por: HashMap<String, [usize; 5]> = HashMap::new();
    for x in fs::read_to_string(archivo).map_err(|e| e.to_string())?.lines() {
        let c: Vec<&str> = x.split('\t').collect();
        let [tipo, cat, regla, _, _, mal, bien, frase] = c[..] else { continue };
        let u: Vec<u16> = frase.encode_utf16().collect();
        let av = l.revisa(frase, false);
        let e = por.entry(cat.to_string()).or_default();
        if tipo == "BIEN" {
            e[3] += 1;
            if !av.is_empty() {
                e[4] += 1;
                for a in &av {
                    o.push_str(&format!("ALARMA\t{regla}\t{}\n", pinta(a, &u)));
                }
            }
            continue;
        }
        e[0] += 1;
        let pos = frase.find(mal).map_or(0, |b| frase[..b].encode_utf16().count() as u32);
        let toca: Vec<&Aviso> = av.iter().filter(|a| a.ini < pos + mal.encode_utf16().count() as u32 && pos < a.fin).collect();
        // Vale si, puesta alguna propuesta, la frase queda como la correcta.
        let buenas: Vec<String> = bien.split('|').map(|b| frase.replacen(mal, b, 1)).collect();
        let ok = toca.iter().any(|a| a.propuestas.iter().any(|p| {
            let r = format!("{}{p}{}", String::from_utf16_lossy(&u[..a.ini as usize]), String::from_utf16_lossy(&u[a.fin as usize..]));
            buenas.contains(&r)
        }));
        e[1] += usize::from(!toca.is_empty());
        e[2] += usize::from(ok);
        if !ok {
            o.push_str(&format!("{}\t{regla}\t{mal} → {bien}\t{frase}\t{}\n", if toca.is_empty() { "CALLA" } else { "OTRA" }, toca.iter().map(|a| a.propuestas.join("/")).collect::<Vec<_>>().join("; ")));
        }
    }
    let mut v: Vec<_> = por.into_iter().collect();
    v.sort();
    println!("categoría: malas, señaladas, con la corrección justa | buenas, con falsa alarma");
    for (k, e) in v {
        println!("{k}: {} {} {} | {} {}", e[0], e[1], e[2], e[3], e[4]);
    }
    fs::write(salida, o).map_err(|e| e.to_string())
}
