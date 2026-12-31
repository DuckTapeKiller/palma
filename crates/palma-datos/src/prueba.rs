//! Pasa el motor entero por un texto, como lo vería quien escribe.
use palma_core::avisos::Aviso;
use palma_core::patrones::Patrones;
use palma_core::revisa::{Ajustes, Palma};
use palma_core::variedad::Variedad;
use palma_core::texto::{fichas, frases};
use std::collections::HashMap;
use std::fs;

fn abre(base: &str) -> Result<Palma, String> {
    let mut l = Palma::nuevo(palma_core::datos::lee(&fs::read(base).map_err(|e| e.to_string())?)?);
    // El archivo de LanguageTool, si está al lado; `PALMA_LT` pone otro, o ninguno si va vacía.
    let lt = std::env::var("PALMA_LT").unwrap_or_else(|_| fs::canonicalize(base).ok().and_then(|p| Some(p.parent()?.join("languagetool.dat").to_string_lossy().into_owned())).unwrap_or_default());
    if let Ok(b) = fs::read(&lt) {
        l.completa(Patrones::lee(&b)?);
    }
    // `PALMA_VARIEDAD`: ES, MX, RP o AM.
    if let Ok(v) = std::env::var("PALMA_VARIEDAD") {
        l.ajusta(Ajustes { variedad: Variedad::de(&v), ..Ajustes::default() });
    }
    Ok(l)
}
fn patrones(p: &str) -> Result<Patrones, String> {
    Patrones::lee(&fs::read(p).map_err(|e| format!("{p}: {e}"))?)
}

/// Orden «patrones»: junta las reglas ya convertidas y el diccionario de LanguageTool en `languagetool.dat`.
pub fn junta_patrones(reglas: &str, correcciones: &str, dic: &str, salida: &str) -> Result<(), String> {
    let lee = |p: &str| fs::read(p).map_err(|e| format!("{p}: {e}"));
    let b = palma_core::datos::junta(&[("reglas", &lee(reglas)?), ("correcciones", &lee(correcciones)?), ("diccionario", &lee(dic)?)]);
    println!("{} reglas de LanguageTool, {:.1} MB", Patrones::lee(&b)?.cuantas(), b.len() as f64 / 1e6);
    fs::write(salida, b).map_err(|e| e.to_string())
}

/// Orden «patrones-ingles»: lo mismo con las reglas y los dos diccionarios del inglés.
pub fn junta_ingles(reglas: &str, dic: &str, formas: &str, salida: &str) -> Result<(), String> {
    let lee = |a: &str| std::fs::read(a).map_err(|e| format!("{a}: {e}"));
    let b = palma_core::datos::junta(&[("diccionario", &lee(dic)?), ("formas", &lee(formas)?), ("reglas", &lee(reglas)?)]);
    let n = Patrones::lee(&b)?.cuantas();
    println!("{n} reglas, {:.1} MB", b.len() as f64 / 1e6);
    std::fs::write(salida, b).map_err(|e| e.to_string())
}

/// Lo que encuentra cada regla inglesa en un texto: nombre, principio, fin y propuestas.
fn en_ingles(p: &Patrones, t: &str) -> Vec<(String, usize, usize, Vec<String>, String)> {
    use palma_core::texto_ingles::{fichas, tramos};
    let l: Vec<char> = t.chars().collect();
    let mut o = vec![];
    for (a, b) in tramos(&l) {
        let f = fichas(&l, a, b, |w| p.conoce(w));
        o.extend(p.todos(&f, &vec![false; f.len()]).into_iter().map(|(h, n)| (n.to_string(), h.ini, h.fin, h.propuestas, h.mensaje)));
    }
    o
}

/// Orden «pasa»: cada regla inglesa contra las frases con que la prueba LanguageTool.
/// Salida: regla, mal señaladas, mal bien corregidas, mal en total, bien señaladas, bien en total, primer fallo.
pub fn pasa(datos: &str, ejemplos: &str, salida: &str) -> Result<(), String> {
    let p = patrones(datos)?;
    let t = std::fs::read_to_string(ejemplos).map_err(|e| e.to_string())?;
    let mut v: std::collections::BTreeMap<&str, ([usize; 5], String)> = Default::default();
    for l in t.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        let [r, k, frase, resto @ ..] = &c[..] else { continue };
        let h: Vec<_> = en_ingles(&p, frase).into_iter().filter(|x| x.0 == *r).collect();
        let x = v.entry(r).or_default();
        let nota = if *k == "bien" {
            x.0[4] += 1;
            x.0[3] += usize::from(!h.is_empty());
            h.first().map(|h| format!("salta: {frase} → {:?}", h.3))
        } else {
            let buenas: Vec<&str> = resto.first().map_or(vec![], |x| x.split('|').collect());
            let ini: usize = resto.get(1).and_then(|x| x.parse().ok()).unwrap_or(0);
            let fin = ini + resto.get(2).and_then(|x| x.parse().ok()).unwrap_or(0);
            let todo: Vec<char> = frase.chars().collect();
            let con = |a: usize, b: usize, w: &str| format!("{}{w}{}", todo[..a].iter().collect::<String>(), todo[b..].iter().collect::<String>()).replace('’', "'");
            let queda: Vec<String> = buenas.iter().map(|b| con(ini, fin, b)).collect();
            let bien = h.iter().any(|h| h.3.iter().any(|w| queda.contains(&con(h.1, h.2, w))));
            x.0[2] += 1;
            x.0[0] += usize::from(!h.is_empty());
            x.0[1] += usize::from(bien);
            (!bien).then(|| format!("{}: {frase} → {:?} y no {buenas:?}", if h.is_empty() { "calla" } else { "propone" }, h.first().map(|h| &h.3)))
        };
        if x.1.is_empty() && let Some(n) = nota {
            x.1 = n;
        }
    }
    let o: String = v.iter().map(|(r, (n, x))| format!("{r}\t{}\t{x}\n", n.map(|n| n.to_string()).join("\t"))).collect();
    let limpias = v.values().filter(|x| x.0[0] == x.0[2] && x.0[1] == x.0[2] && x.0[3] == 0 && x.0[2] > 0).count();
    println!("{} reglas con ejemplos, {limpias} los pasan todos", v.len());
    std::fs::write(salida, o).map_err(|e| e.to_string())
}

/// Orden «salta»: qué reglas inglesas saltan en cada línea, una por una y sin contar con las demás.
pub fn salta(datos: &str, archivo: &str, salida: &str) -> Result<(), String> {
    use std::fmt::Write;
    let p = patrones(datos)?;
    let t = std::fs::read_to_string(archivo).map_err(|e| e.to_string())?;
    let t0 = std::time::Instant::now();
    let l: Vec<&str> = t.lines().collect();
    let mut o = String::new();
    for (i, x) in l.iter().enumerate() {
        for (n, a, b, w, m) in en_ingles(&p, x) {
            let _ = writeln!(o, "{i}\t{n}\t{a}\t{b}\t{}\t{}\t{x}\t{m}", x.chars().skip(a).take(b - a).collect::<String>(), w.join("|"));
        }
    }
    println!("{} palabras, {:.0} por segundo", t.split_whitespace().count(), t.split_whitespace().count() as f64 / t0.elapsed().as_secs_f64());
    std::fs::write(salida, o).map_err(|e| e.to_string())
}

/// Orden «cada»: qué reglas de LanguageTool saltan en cada línea, una por una y sin contar con las demás.
pub fn cada(datos: &str, archivo: &str, salida: &str) -> Result<(), String> {
    let p = patrones(datos)?;
    let t0 = std::time::Instant::now();
    let mut o = String::new();
    let mut n = 0;
    for (k, l) in fs::read_to_string(archivo).map_err(|e| e.to_string())?.lines().enumerate() {
        let c: Vec<char> = l.chars().collect();
        let f = fichas(&c);
        n += f.len();
        for r in frases(&f) {
            for (h, nombre) in p.todos(&f[r.clone()], &vec![false; r.len()]) {
                let t = |a: usize, b: usize| c[a..b].iter().collect::<String>();
                o.push_str(&format!("{}\t{nombre}\t{}\t{}\t{}\t{} [[{}]] {}\t{}\n", k + 1, h.ini, t(h.ini, h.fin), h.propuestas.join(" / "), t(h.ini.saturating_sub(50), h.ini), t(h.ini, h.fin), t(h.fin, c.len().min(h.fin + 40)), h.mensaje));
            }
        }
    }
    println!("{archivo}: {n} fichas en {:.1} s", t0.elapsed().as_secs_f64());
    fs::write(salida, o).map_err(|e| e.to_string())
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

/// La lengua de cada línea de un texto, sin mirar las demás.
pub fn lengua(datos: &str, texto: &str) -> Result<(), String> {
    let b = fs::read(datos).map_err(|e| e.to_string())?;
    let d = palma_core::datos::lee(&b)?;
    let i = d.idiomas.ok_or("el archivo no lleva la tabla de lenguas")?;
    for l in fs::read_to_string(texto).map_err(|e| e.to_string())?.lines() {
        let f = palma_core::texto::fichas(&l.chars().collect::<Vec<_>>());
        let p = i.frase(&f);
        println!("{}\t{:.1}\t{:.1}\t{:.1}", match palma_core::idioma::decide(p, 0.0) { Some(true) => "en", Some(false) => "es", None => "?" }, p.es, p.en, p.otra);
    }
    Ok(())
}

/// Los trozos de cada línea que se apartan como inglés.
pub fn ingles(datos: &str, texto: &str) -> Result<(), String> {
    let b = fs::read(datos).map_err(|e| e.to_string())?;
    let l = palma_core::revisa::Palma::nuevo(palma_core::datos::lee(&b)?);
    for t in fs::read_to_string(texto).map_err(|e| e.to_string())?.lines() {
        for i in l.revisa_todo(t, false).1 {
            println!("{}\t{t}", i.texto);
        }
    }
    Ok(())
}

/// Lo que añade el modelo pequeño en un texto, una línea por párrafo, y lo seguro que está de cada cosa.
pub fn hondo(base: &str, modelo: &str, archivo: &str, salida: &str) -> Result<(), String> {
    let red = palma_modelo::Modelo::lee(fs::read(modelo).map_err(|e| e.to_string())?)?;
    let t = fs::read_to_string(archivo).map_err(|e| e.to_string())?;
    let l: Vec<&str> = t.lines().collect();
    let hay = std::thread::available_parallelism().map_or(4, |n| n.get());
    let (cuenta, red) = (std::sync::atomic::AtomicUsize::new(0), &red);
    let t0 = std::time::Instant::now();
    let r: Vec<Result<(String, usize, usize), String>> = std::thread::scope(|s| {
        let h: Vec<_> = (0..hay).map(|_| s.spawn(|| {
            let p = abre(base)?;
            let (mut o, mut n, mut avisos) = (String::new(), 0, 0);
            while let Some(x) = l.get(cuenta.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                p.revisa_a_fondo(x, false);
                for (i, f) in p.frases_hondas().iter().enumerate() {
                    let w: Vec<&str> = f.split(' ').collect();
                    n += w.len();
                    for (a, seguro) in p.avisos_hondos(i, &red.palabras(&w)) {
                        avisos += 1;
                        let u: Vec<u16> = x.encode_utf16().collect();
                        let cerca = |a: usize, b: usize| String::from_utf16_lossy(&u[a.min(u.len())..b.min(u.len())]);
                        let (ini, fin) = (a.ini as usize, a.fin as usize);
                        o += &format!("{seguro:.3}\t{}\t{}\t{}\t{}[{}]{}\n", a.regla, a.escrito, a.propuestas.join("/"), cerca(ini.saturating_sub(50), ini), cerca(ini, fin), cerca(fin, fin + 50));
                    }
                }
            }
            Ok((o, n, avisos))
        })).collect();
        h.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("un hilo ha fallado".into()))).collect()
    });
    let (mut o, mut n, mut avisos) = (String::new(), 0, 0);
    for x in r {
        let x = x?;
        o += &x.0;
        n += x.1;
        avisos += x.2;
    }
    fs::write(salida, o).map_err(|e| e.to_string())?;
    println!("{archivo}: {n} palabras y signos, {avisos} avisos del modelo ({:.1} por mil), {:.0} por segundo", avisos as f64 * 1000.0 / n as f64, n as f64 / t0.elapsed().as_secs_f64());
    Ok(())
}
