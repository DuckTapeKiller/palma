//! En qué lengua está una frase. Cada palabra suma lo que dicen de ella sus letras, de una en una y hasta de cuatro en cuatro,
//! y, si es muy corriente, la palabra entera. La tabla sale de `datos/idiomas/entrena.py`.
use crate::texto::Ficha;
use std::collections::HashMap;

/// Cuánto cuenta cada rasgo: los de una misma palabra se repiten entre sí.
const PESO: f32 = 0.03;
/// Palma es para quien escribe en español y en inglés: las demás lenguas parten con desventaja.
const AJENA: f32 = 1.5;

pub struct Idiomas {
    lenguas: Vec<String>,
    /// Lo que resta cada rasgo a cada lengua, en décimas; todo seguido, una fila por rasgo.
    pesos: Vec<u8>,
    filas: HashMap<Box<str>, u32>,
}

/// Lo que suma una frase a favor del español, del inglés y de la otra lengua que más se le parece.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Puntos {
    pub es: f32,
    pub en: f32,
    pub otra: f32,
}

impl Puntos {
    /// Ventaja del inglés sobre el español, sin pasar de `tope`.
    pub fn ventaja(&self, tope: f32) -> f32 {
        (self.en - self.es).clamp(-tope, tope)
    }
}

impl Idiomas {
    /// Las lenguas en una línea; después, por cada rasgo, su longitud, sus letras y un peso por lengua.
    pub fn lee(b: &[u8]) -> Result<Self, String> {
        let mal = || "la tabla de lenguas está dañada".to_string();
        let i = b.iter().position(|x| *x == b'\n').ok_or_else(mal)?;
        let lenguas: Vec<String> = std::str::from_utf8(&b[..i]).map_err(|_| mal())?.split(' ').map(String::from).collect();
        if lenguas.len() < 3 || lenguas[0] != "es" || lenguas[1] != "en" {
            return Err(mal());
        }
        let (mut r, mut pesos, mut filas) = (&b[i + 1..], vec![], HashMap::new());
        while let Some((&n, x)) = r.split_first() {
            let (t, x) = x.split_at_checked(n.into()).ok_or_else(mal)?;
            let (p, x) = x.split_at_checked(lenguas.len()).ok_or_else(mal)?;
            filas.insert(std::str::from_utf8(t).map_err(|_| mal())?.into(), filas.len() as u32);
            pesos.extend(p);
            r = x;
        }
        Ok(Idiomas { lenguas, pesos, filas })
    }

    pub fn puntos<'a>(&self, palabras: impl Iterator<Item = &'a str>) -> Puntos {
        let n = self.lenguas.len();
        let mut s = vec![0u32; n];
        let mut suma = |r: &str, veces: u32| {
            if let Some(f) = self.filas.get(r) {
                let f = *f as usize * n;
                for (x, p) in s.iter_mut().zip(&self.pesos[f..f + n]) {
                    *x += u32::from(*p) * veces;
                }
            }
        };
        for w in palabras {
            let w = w.to_lowercase().replace('’', "'");
            suma(&format!("={w}"), 3);
            let p = format!("_{w}_");
            let c: Vec<usize> = p.char_indices().map(|x| x.0).chain([p.len()]).collect();
            for l in 1..=4 {
                for i in 0..c.len().saturating_sub(l) {
                    // Las letras sueltas, sin los bordes.
                    if l > 1 || i > 0 && i + 2 < c.len() {
                        suma(&p[c[i]..c[i + l]], 1);
                    }
                }
            }
        }
        let v = |i: usize| -(s[i] as f32) * PESO;
        Puntos { es: v(0), en: v(1), otra: (2..n).map(v).fold(f32::MIN, f32::max) }
    }

    pub fn frase(&self, f: &[Ficha]) -> Puntos {
        // Un nombre propio no dice en qué lengua se escribe.
        self.puntos(f.iter().enumerate().filter(|(i, x)| x.palabra() && (*i == 0 || !crate::letras::empieza_mayuscula(&x.txt) || x.txt == "I")).map(|x| x.1.txt.as_str()))
    }
}

/// La lengua de una frase, con lo que se inclina hacia el inglés (+) o el español (−) el texto que la rodea. Si hay duda, ninguna.
pub fn decide(p: Puntos, alrededor: f32) -> Option<bool> {
    let (es, en) = (p.es - alrededor / 2.0, p.en + alrededor / 2.0);
    let otra = p.otra - AJENA;
    // Cuatro a uno, contando las dos rivales. Se resta antes la mayor, para que las exponenciales no se queden en cero.
    let m = es.max(en).max(otra);
    let gana = |a: f32, b: f32| a - m - ((b - m).exp() + (otra - m).exp()).ln() > 1.4;
    if gana(en, es) {
        Some(true)
    } else if gana(es, en) {
        Some(false)
    } else {
        None
    }
}
