//! Todas las formas que admiten los diccionarios RLA-ES de los distintos países, más las de voseo.
use craft_afijos::{affix::AffixDict, voseo};
use std::collections::{BTreeMap, HashSet};
use std::{fs, path::Path, thread};

/// Marca de las formas que solo existen con «vos» (`tenés`, `decime`).
pub const VOSEO: u32 = 1 << 31;

/// Escribe `forma<TAB>marcas`: un bit por país, en orden alfabético de código, y el bit de voseo.
pub fn formas(dir: &str, salida: &str) -> Result<(), String> {
    let mut paises: Vec<String> = fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".dic").map(String::from)).filter(|n| n.starts_with("es_")).collect();
    paises.sort();
    let listas: Vec<Result<HashSet<String>, String>> = thread::scope(|s| {
        let h: Vec<_> = paises.iter().map(|p| s.spawn(move || expande(Path::new(dir), p))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut m: BTreeMap<String, u32> = BTreeMap::new();
    for (i, l) in listas.into_iter().enumerate() {
        let l = l?;
        println!("{} {} formas", paises[i], l.len());
        for w in l {
            *m.entry(w).or_default() |= 1 << i;
        }
    }
    let vos: HashSet<String> = m.keys().filter(|w| es_infinitivo(w)).flat_map(|w| de_vos(w)).collect();
    let mut n = 0;
    for v in vos {
        if voseo::is_vos_form(&v, |x| m.contains_key(x)) && !m.contains_key(&v) {
            m.insert(v, VOSEO);
            n += 1;
        }
    }
    println!("en total {} formas, de ellas {n} de voseo", m.len());
    let t: String = m.iter().map(|(w, b)| format!("{w}\t{b}\n")).collect();
    fs::write(salida, t).map_err(|e| e.to_string())
}

fn expande(dir: &Path, p: &str) -> Result<HashSet<String>, String> {
    let lee = |x: &str| fs::read_to_string(dir.join(format!("{p}.{x}"))).map_err(|e| format!("{p}.{x}: {e}"));
    let d = AffixDict::from_hunspell(&lee("aff")?, &lee("dic")?, &[])?;
    Ok(d.stems().flat_map(|s| d.forms(s)).collect())
}

fn es_infinitivo(w: &str) -> bool {
    w.chars().count() >= 4 && w.chars().all(char::is_lowercase) && ["ar", "er", "ir", "ír"].iter().any(|f| w.ends_with(f))
}

/// Imperativo y presente de «vos», solos y con pronombres: `tener` → `tené`, `tenés`, `teneme`, `tenémelo`.
fn de_vos(inf: &str) -> Vec<String> {
    let sin_r = &inf[..inf.len() - 1];
    let mut c = sin_r.chars();
    let v = c.next_back().unwrap();
    let raiz = c.as_str();
    let con = match v { 'a' => 'á', 'e' => 'é', _ => 'í' };
    let mut o = vec![format!("{raiz}{con}"), format!("{raiz}{con}s")];
    for p in ["me", "te", "se", "nos", "lo", "la", "le", "los", "las", "les"] {
        o.push(format!("{sin_r}{p}"));
    }
    for p in ["me", "te", "se", "nos"] {
        for q in ["lo", "la", "le", "los", "las", "les"] {
            o.push(format!("{raiz}{con}{p}{q}"));
        }
    }
    o
}
