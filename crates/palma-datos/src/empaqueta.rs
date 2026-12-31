//! Compila la tabla de palabras (`datos/lexico.py`) y las listas en el archivo que lee el motor.
use crate::formas::VOSEO;
use fst::MapBuilder;
use palma_core::datos::junta;
use palma_core::lexico::{Entrada, Origen};
use std::collections::HashMap;
use std::fs;

/// `formas`: la salida de la orden «formas»; dice qué palabras son solo americanas y de voseo.
pub fn empaqueta(lexico: &str, formas: &str, listas: &str, salida: &str) -> Result<(), String> {
    let lee = |p: &str| fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let (t, f) = (lee(lexico)?, lee(formas)?);
    // España es el noveno diccionario por orden alfabético (AR BO CL CO CR CU DO EC ES…).
    let en: HashMap<&str, u32> = f.lines().filter_map(|l| l.split_once('\t')).map(|(w, b)| (w, b.parse().unwrap_or(0))).collect();
    let regional = |w: &str| en.get(w).is_some_and(|b| b & (1 << 8) == 0 && (*b == VOSEO || craft_afijos::voseo::is_vos_form(w, |x| en.contains_key(x))));
    let mut clases: Vec<String> = vec![String::new()];
    let mut n: HashMap<String, u16> = HashMap::from([(String::new(), 0)]);
    let mut filas: Vec<(&str, u64)> = vec![];
    for l in t.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        let [w, cl, fr, or, ge] = c[..] else { return Err(format!("línea mal formada: {l}")) };
        let clase = match n.get(cl) {
            Some(x) => *x,
            None if clases.len() < 4096 => {
                clases.push(cl.into());
                n.insert(cl.into(), clases.len() as u16 - 1);
                clases.len() as u16 - 1
            }
            None => return Err("demasiadas clases".into()),
        };
        let origen = match or {
            "d" if regional(w) => Origen::Regional,
            "d" => Origen::Diccionario,
            "v" => Origen::Regional,
            "u" => Origen::Unimorph,
            "x" => Origen::Vista,
            _ => Origen::Nombre,
        };
        filas.push((w, Entrada { clase, frec: fr.parse().map_err(|_| l.to_string())?, origen, genero: ge.chars().find(|c| "mf".contains(*c)), numero: ge.chars().find(|c| "sp".contains(*c)) }.empaqueta()));
    }
    filas.sort_unstable();
    filas.dedup_by_key(|x| x.0);
    let mut m = MapBuilder::memory();
    for (w, v) in &filas {
        m.insert(w, *v).map_err(|e| e.to_string())?;
    }
    let fst = m.into_inner().map_err(|e| e.to_string())?;
    // Las dos series regulares de formas equivalentes.
    let mut iguales = lee(&format!("{listas}/equivalentes.txt"))?;
    let hay: std::collections::HashSet<&str> = filas.iter().map(|x| x.0).collect();
    for (w, _) in &filas {
        for (a, b) in [("iaco", "íaco"), ("iaca", "íaca"), ("iacos", "íacos"), ("iacas", "íacas")] {
            if let Some(r) = w.strip_suffix(b) && hay.contains(format!("{r}{a}").as_str()) {
                iguales.push_str(&format!("{r}{a} {w}\n"));
            }
        }
        for r in ["adec", "evac", "lic", "oblic", "promisc", "colic", "antic"] {
            if let Some(x) = w.strip_prefix(r).and_then(|x| x.strip_prefix('ú')) && ["o", "a", "as", "an", "e", "es", "en"].contains(&x) {
                iguales.push_str(&format!("{r}u{x} {w}\n"));
            }
        }
    }
    let parecidas = lee(&format!("{listas}/parecidas.txt"))?;
    let sin: String = parecidas.lines().filter(|l| !l.starts_with('#')).map(|l| format!("{l}\n")).collect();
    let igs: String = iguales.lines().filter(|l| !l.starts_with('#')).map(|l| format!("{l}\n")).collect();
    let b = junta(&[("fst", &fst), ("clases", clases.join("\n").as_bytes()), ("iguales", igs.as_bytes()), ("parecidas", sin.as_bytes())]);
    println!("{} palabras, {} clases, diccionario de {:.1} MB", filas.len(), clases.len(), fst.len() as f64 / 1e6);
    fs::write(salida, b).map_err(|e| e.to_string())
}
