//! Las reglas inglesas de LanguageTool (LGPL-2.1, `datos/languagetool-en/`): lo que Harper no mira. Las lee `palma_core::patrones`.
use crate::{Aviso, GRUPOS, HUECO};
use palma_core::patrones::Patrones;
use palma_core::texto::{Ficha, Tipo};
use palma_core::texto_ingles::{fichas, tramos};
use std::collections::HashSet;

pub struct Reglas(pub Patrones);

impl Reglas {
    pub fn mira(&self, l: &[char], apagadas: &HashSet<String>, buenas: &HashSet<String>, corrientes: &HashSet<&str>) -> Vec<Aviso> {
        let mut o: Vec<Aviso> = vec![];
        for (a, b) in tramos(l) {
            let f = fichas(l, a, b, |w| self.0.conoce(w));
            let muda: Vec<bool> = f.iter().map(|x| x.tipo == Tipo::Intocable).collect();
            let grita = grita(&f);
            for (h, nombre) in self.0.todos(&f, &muda) {
                let regla = format!("en:{}", nombre.split('#').next().unwrap_or(nombre));
                if l[h.ini..h.fin].iter().any(|c| HUECO.contains(c)) || apagadas.contains(h.regla) || apagadas.contains(&regla) {
                    continue;
                }
                let escrito: String = l[h.ini..h.fin].iter().map(|c| if *c == '’' { '\'' } else { *c }).collect();
                let baja = escrito.to_lowercase();
                if h.regla == "en-ortografia" && buenas.contains(&baja) {
                    continue;
                }
                // «Sept. 17?» no pide otra interrogación: solo vale al final de la frase.
                if nombre.starts_with("QUESTION_MARK") && l[h.fin..].iter().find(|c| !c.is_whitespace()).is_some_and(|c| !c.is_uppercase()) {
                    continue;
                }
                // «It's better», «it's a…»: eso es «it is», diga lo que diga la regla.
                if matches!(baja.as_str(), "it's") && l[h.fin..].iter().collect::<String>().split(|c: char| !c.is_alphabetic()).find(|w| !w.is_empty()).is_none_or(|w| ES_IT_IS.split(' ').any(|x| x.eq_ignore_ascii_case(w))) {
                    continue;
                }
                let curva = l.contains(&'’');
                let mut p: Vec<String> = h.propuestas;
                // Por una palabra corriente no se propone una rara: «found» → «founds».
                p.retain(|w| !(corrientes.contains(baja.as_str()) && w.chars().all(char::is_alphabetic) && !corrientes.contains(w.to_lowercase().as_str())) && !raras(&baja, w));
                if nombre.starts_with("INTERJECTIONS") {
                    p.retain(|w| w.ends_with(','));
                }
                for w in &mut p {
                    if grita {
                        *w = w.to_uppercase();
                    }
                    if curva {
                        *w = w.replace('\'', "’");
                    }
                }
                p.retain(|w| *w != l[h.ini..h.fin].iter().collect::<String>());
                p.dedup();
                p.truncate(4);
                let Some(clase) = GRUPOS.iter().find(|x| x.0 == h.regla).map(|x| x.1) else { continue };
                if p.is_empty() {
                    continue;
                }
                let a = Aviso { ini: h.ini, fin: h.fin, regla, clase, mensaje: h.mensaje, propuestas: p, tambien: vec![] };
                if !o.iter().any(|x| a.toca(x)) {
                    o.push(a);
                } else if let Some(x) = o.iter_mut().find(|x| x.repite(&a, l)) {
                    x.tambien.push(a.regla);
                }
            }
        }
        o
    }
}

/// Lecturas que el diccionario admite y nadie tiene en la cabeza: «feed» de «fee», «rent» de «rend».
fn raras(a: &str, b: &str) -> bool {
    matches!((a, b.to_lowercase().as_str()), ("feed", "fee") | ("rent", "rend") | ("found", "founds" | "founded") | ("still", "stills") | ("wound", "wind"))
}

const ES_IT_IS: &str = "a an the not so very too been just all also still really pretty always never only now better worse best worst hard easy good bad great nice fine ok okay cool fun weird funny true false likely possible impossible important worth because that what why how where when who if my your his her our their this one more less like about time gonna going kind sort simple no pure such";

/// Si toda la frase va en mayúsculas.
fn grita(f: &[Ficha]) -> bool {
    let mut n = 0;
    f.iter().filter(|x| x.tipo == Tipo::Palabra).all(|x| {
        n += x.txt.chars().count();
        x.txt == x.txt.to_uppercase()
    }) && n > 5
}
