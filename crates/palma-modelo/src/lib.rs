//! El modelo pequeño: un BERT de pocas capas con los pesos en enteros de 8 bits. No depende de nada más que de su archivo.
mod cuentas;
mod trozos;

use cuentas::{Lineal, Norma, gelu, softmax, suma_a};
use trozos::Vocabulario;
use wasm_bindgen::prelude::*;

/// Lo más larga que puede ser una frase, en trozos de palabra. Se entrenó con 96.
pub const TOPE: usize = 96;
/// Números por palabra en lo que devuelve `Modelo::mira`.
pub const POR_PALABRA: usize = 6;

struct Capa {
    q: Lineal,
    k: Lineal,
    v: Lineal,
    o: Lineal,
    n1: Norma,
    sube: Lineal,
    baja: Lineal,
    n2: Norma,
}

#[wasm_bindgen]
pub struct Modelo {
    datos: Vec<u8>,
    voc: Vocabulario,
    ancho: usize,
    cabezas: usize,
    escalas: Vec<f32>,
    palabras: usize,
    sitios: Vec<f32>,
    n0: Norma,
    capas: Vec<Capa>,
    cambia: Lineal,
    falta: Lineal,
}

/// Va leyendo el archivo.
struct Lector<'a>(&'a [u8], usize);
impl Lector<'_> {
    fn trozo(&mut self, n: usize) -> Result<std::ops::Range<usize>, String> {
        let r = self.1..self.1.checked_add(n).filter(|f| *f <= self.0.len()).ok_or("el modelo está incompleto")?;
        self.1 = r.end;
        Ok(r)
    }
    fn u32(&mut self) -> Result<usize, String> {
        let r = self.trozo(4)?;
        Ok(u32::from_le_bytes(self.0[r].try_into().unwrap()) as usize)
    }
    fn f32s(&mut self, n: usize) -> Result<Vec<f32>, String> {
        let r = self.trozo(n * 4)?;
        Ok(self.0[r].chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect())
    }
    fn norma(&mut self, n: usize) -> Result<Norma, String> {
        Ok(Norma { w: self.f32s(n)?, b: self.f32s(n)? })
    }
    fn lineal(&mut self, entra: usize, sale: usize) -> Result<Lineal, String> {
        Ok(Lineal { entra, sale, escalas: self.f32s(sale)?, b: self.f32s(sale)?, en: self.trozo(entra * sale)?.start })
    }
}

impl Modelo {
    pub fn lee(datos: Vec<u8>) -> Result<Modelo, String> {
        let mut l = Lector(&datos, 0);
        let r = l.trozo(4)?;
        if &datos[r] != b"PLM1" {
            return Err("no es un modelo de Palma".into());
        }
        let [capas, ancho, cabezas, medio, palabras, sitios, cambios, faltan, texto] = [(); 9].map(|()| l.u32());
        let (capas, ancho, cabezas, medio, palabras, sitios, cambios, faltan, texto) = (capas?, ancho?, cabezas?, medio?, palabras?, sitios?, cambios?, faltan?, texto?);
        if capas > 24 || ancho > 2048 || medio > 8192 || palabras > 200_000 || sitios < TOPE || sitios > 4096 || ancho == 0 || medio == 0 || cambios == 0 || faltan == 0 || cabezas == 0 || ancho % cabezas != 0 || cambios > 1000 || faltan > 1000 {
            return Err("el modelo es de otra clase".into());
        }
        let r = l.trozo(texto)?;
        let voc = Vocabulario::lee(std::str::from_utf8(&datos[r]).map_err(|e| e.to_string())?);
        if voc.cuantas() != palabras {
            return Err("al modelo le faltan palabras".into());
        }
        let escalas = l.f32s(palabras)?;
        let en = l.trozo(palabras * ancho)?.start;
        let sitios = l.f32s(sitios * ancho)?;
        let n0 = l.norma(ancho)?;
        let mut cs = vec![];
        for _ in 0..capas {
            cs.push(Capa { q: l.lineal(ancho, ancho)?, k: l.lineal(ancho, ancho)?, v: l.lineal(ancho, ancho)?, o: l.lineal(ancho, ancho)?, n1: l.norma(ancho)?, sube: l.lineal(ancho, medio)?, baja: l.lineal(medio, ancho)?, n2: l.norma(ancho)? });
        }
        let (cambia, falta) = (l.lineal(ancho, cambios)?, l.lineal(ancho, faltan)?);
        Ok(Modelo { voc, ancho, cabezas, escalas, palabras: en, sitios, n0, capas: cs, cambia, falta, datos })
    }

    /// Los trozos de cada palabra, para comprobarlos.
    pub fn trozos(&self, palabras: &[&str]) -> Vec<Vec<u32>> {
        // Una dirección larguísima no cabe en una frase: el modelo la ve como una palabra que no conoce.
        palabras.iter().map(|w| Some(self.voc.parte(w)).filter(|p| p.len() <= TOPE - 2).unwrap_or_else(|| vec![self.voc.nada])).collect()
    }

    /// De los trozos (con el principio y el fin puestos), lo que se piensa de cada uno: cambios y faltas, en bruto.
    pub fn corre(&self, ids: &[u32]) -> (Vec<f32>, Vec<f32>) {
        let (n, d) = (ids.len(), self.ancho);
        let mut x = vec![0f32; n * d];
        for (i, id) in ids.iter().enumerate() {
            let e = self.palabras + *id as usize * d;
            for ((x, w), p) in x[i * d..(i + 1) * d].iter_mut().zip(&self.datos[e..e + d]).zip(&self.sitios[i * d..(i + 1) * d]) {
                *x = f32::from(*w as i8) * self.escalas[*id as usize] + p;
            }
        }
        self.n0.pasa(&mut x);
        let (h, dh) = (self.cabezas, d / self.cabezas);
        for c in &self.capas {
            let (q, k, v) = (c.q.pasa(&self.datos, &x), c.k.pasa(&self.datos, &x), c.v.pasa(&self.datos, &x));
            let mut s = vec![0f32; n * d];
            let mut p = vec![0f32; n];
            let r = 1.0 / (dh as f32).sqrt();
            for i in 0..n {
                for z in 0..h {
                    let qi = &q[i * d + z * dh..][..dh];
                    for (j, p) in p.iter_mut().enumerate() {
                        *p = cuentas::por(qi, &k[j * d + z * dh..][..dh]) * r;
                    }
                    softmax(&mut p);
                    let sale = &mut s[i * d + z * dh..][..dh];
                    for (j, p) in p.iter().enumerate() {
                        suma_a(sale, &v[j * d + z * dh..][..dh], *p);
                    }
                }
            }
            let s = c.o.pasa(&self.datos, &s);
            suma_a(&mut x, &s, 1.0);
            c.n1.pasa(&mut x);
            let mut m = c.sube.pasa(&self.datos, &x);
            gelu(&mut m);
            let m = c.baja.pasa(&self.datos, &m);
            suma_a(&mut x, &m, 1.0);
            c.n2.pasa(&mut x);
        }
        (self.cambia.pasa(&self.datos, &x), self.falta.pasa(&self.datos, &x))
    }

    fn frase(&self, partes: &[Vec<u32>], o: &mut Vec<f32>) {
        let mut ids = vec![self.voc.empieza];
        let mut en = vec![];
        for p in partes {
            en.push(ids.len());
            ids.extend(p);
        }
        ids.push(self.voc.acaba);
        let (mut a, mut b) = self.corre(&ids);
        for i in en {
            let a = &mut a[i * self.cambia.sale..][..self.cambia.sale];
            let b = &mut b[i * self.falta.sale..][..self.falta.sale];
            softmax(a);
            softmax(b);
            let mejor = |l: &[f32], no: usize| (0..l.len()).filter(|i| *i != no).max_by(|x, y| l[*x].total_cmp(&l[*y])).unwrap_or(0);
            let m = mejor(a, usize::MAX);
            let s = mejor(a, m);
            let f = mejor(b, usize::MAX);
            o.extend([m as f32, a[m], s as f32, a[s], f as f32, b[f]]);
        }
    }

    /// Por cada palabra: el cambio que más le parece y cuánto (de 0 a 1), el segundo y cuánto, y lo que falta delante y cuánto.
    pub fn palabras(&self, palabras: &[&str]) -> Vec<f32> {
        let partes = self.trozos(palabras);
        let mut o = vec![];
        let mut i = 0;
        while i < partes.len() {
            // Una frase muy larga se mira por partes, cortada donde haya un signo si se puede.
            let mut n = 0;
            let mut j = i;
            while j < partes.len() && n + partes[j].len() <= TOPE - 2 {
                n += partes[j].len();
                j += 1;
            }
            if j < partes.len() && let Some(c) = (i + (j - i) / 2..j).rev().find(|c| matches!(palabras[*c], "," | ";" | ":" | "." | ")")) {
                j = c + 1;
            }
            self.frase(&partes[i..j.max(i + 1)], &mut o);
            i = j.max(i + 1);
        }
        o
    }
}

#[wasm_bindgen]
impl Modelo {
    #[wasm_bindgen(constructor)]
    pub fn nuevo(datos: Vec<u8>) -> Result<Modelo, JsError> {
        Modelo::lee(datos).map_err(|e| JsError::new(&e))
    }

    /// `frase`: las palabras y los signos, separados por un espacio. Devuelve seis números por cada uno (ver `palabras`).
    pub fn mira(&self, frase: &str) -> Vec<f32> {
        self.palabras(&frase.split(' ').collect::<Vec<_>>())
    }
}
