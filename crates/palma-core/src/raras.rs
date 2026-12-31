//! Palabras que no están en el diccionario y, aun así, se escriben: tecnicismos, voces de otras lenguas, apellidos. No se guarda la
//! lista, solo una huella de cada una: puede dar por vista una que no lo está (tres de cada mil), nunca al revés.
use crate::contexto::{huella, mezcla};

const VUELTAS: u64 = 8;

pub struct Raras(Vec<u8>);

fn sitios(w: &str, bits: u64) -> impl Iterator<Item = usize> {
    let a = mezcla(huella(w));
    let b = mezcla(a ^ 0x9e37_79b9_7f4a_7c15) | 1;
    (0..VUELTAS).map(move |i| (a.wrapping_add(b.wrapping_mul(i)) % bits) as usize)
}

impl Raras {
    pub fn construye<'a>(l: impl ExactSizeIterator<Item = &'a str>) -> Vec<u8> {
        let mut o = vec![0u8; (l.len() * 12).div_ceil(8).max(8)];
        let n = o.len() as u64 * 8;
        for w in l {
            for i in sitios(w, n) {
                o[i >> 3] |= 1 << (i & 7);
            }
        }
        o
    }
    pub fn nuevo(b: &[u8]) -> Result<Self, String> {
        if b.is_empty() { Err("falta la lista de palabras raras".into()) } else { Ok(Raras(b.to_vec())) }
    }
    pub fn tiene(&self, w: &str) -> bool {
        sitios(w, self.0.len() as u64 * 8).all(|i| self.0[i >> 3] >> (i & 7) & 1 == 1)
    }
}
