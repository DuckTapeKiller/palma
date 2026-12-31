//! El archivo de datos de Palma: diccionario, listas y modelo en un solo bloque.
use crate::contexto::Modelo;
use crate::idioma::Idiomas;
use crate::lexico::Lexico;
use crate::nombres::Nombres;
use crate::raras::Raras;

const MARCA: &[u8] = b"PALMA1";

/// Junta secciones con nombre en un solo bloque.
pub fn junta(secciones: &[(&str, &[u8])]) -> Vec<u8> {
    let mut o = MARCA.to_vec();
    for (n, d) in secciones {
        o.push(n.len() as u8);
        o.extend(n.as_bytes());
        o.extend((d.len() as u32).to_le_bytes());
        o.extend(*d);
    }
    o
}

pub fn separa(b: &[u8]) -> Result<Vec<(String, &[u8])>, String> {
    let mal = || "archivo de datos dañado".to_string();
    let mut r = b.strip_prefix(MARCA).ok_or_else(mal)?;
    let mut o = vec![];
    while let Some((&n, x)) = r.split_first() {
        let (nom, x) = x.split_at_checked(n.into()).ok_or_else(mal)?;
        let (lon, x) = x.split_first_chunk::<4>().ok_or_else(mal)?;
        let (dat, x) = x.split_at_checked(u32::from_le_bytes(*lon) as usize).ok_or_else(mal)?;
        o.push((String::from_utf8(nom.into()).map_err(|_| mal())?, dat));
        r = x;
    }
    Ok(o)
}

/// Escribe un modelo: escala, umbrales, y cada peso con la distancia a la casilla ocupada anterior.
pub fn escribe_modelo(pares: &[(usize, i8)], escala: f32, umbrales: [f32; 3]) -> Vec<u8> {
    let mut o = escala.to_le_bytes().to_vec();
    for u in umbrales {
        o.extend(u.to_le_bytes());
    }
    o.extend((pares.len() as u32).to_le_bytes());
    let mut ant = 0;
    let mut p = Vec::with_capacity(pares.len());
    for (c, w) in pares {
        let mut d = c - ant;
        ant = *c;
        while d >= 128 {
            o.push((d & 127) as u8 | 128);
            d >>= 7;
        }
        o.push(d as u8);
        p.push(*w as u8);
    }
    o.extend(p);
    o
}

pub fn lee_modelo(b: &[u8]) -> Result<Modelo, String> {
    let mal = || "modelo dañado".to_string();
    let f = |i: usize| b.get(i..i + 4).map(|x| [x[0], x[1], x[2], x[3]]).ok_or_else(mal);
    let (escala, u) = (f32::from_le_bytes(f(0)?), [f32::from_le_bytes(f(4)?), f32::from_le_bytes(f(8)?), f32::from_le_bytes(f(12)?)]);
    let n = u32::from_le_bytes(f(16)?) as usize;
    let pesos = b.len().checked_sub(n).filter(|p| *p >= 20).ok_or_else(mal)?;
    let mut i = 20;
    let mut c = 0usize;
    let mut casillas = Vec::with_capacity(n);
    for _ in 0..n {
        let (mut d, mut s) = (0usize, 0);
        loop {
            let x = *b.get(i).ok_or_else(mal)?;
            i += 1;
            d |= usize::from(x & 127) << s;
            s += 7;
            if x < 128 || s > 28 {
                break;
            }
        }
        c += d;
        if c >= 1 << crate::contexto::BITS {
            return Err(mal());
        }
        casillas.push(c);
    }
    Ok(Modelo::nuevo(casillas.into_iter().zip(b[pesos..].iter().map(|x| *x as i8)), escala, u))
}

pub struct Datos {
    pub lexico: Lexico,
    pub modelo: Option<Modelo>,
    /// Para reconocer la lengua de una frase. Sin él, solo se mira el español.
    pub idiomas: Option<Idiomas>,
    /// Las mayúsculas de los nombres propios. Sin ella, solo se conocen los del diccionario.
    pub nombres: Option<Nombres>,
    /// Palabras raras que existen. Con ella, lo que no conoce nadie se marca.
    pub raras: Option<Raras>,
}

pub fn lee(b: &[u8]) -> Result<Datos, String> {
    let s = separa(b)?;
    let sec = |n: &str| s.iter().find(|x| x.0 == n).map(|x| x.1);
    let txt = |n: &str| sec(n).and_then(|x| std::str::from_utf8(x).ok()).ok_or_else(|| format!("falta la sección «{n}»"));
    let lexico = Lexico::nuevo(sec("fst").ok_or("falta el diccionario")?.to_vec(), txt("clases")?, txt("iguales")?, txt("parecidas")?)?;
    let modelo = sec("modelo").map(lee_modelo).transpose()?;
    let idiomas = sec("idiomas").map(Idiomas::lee).transpose()?;
    let nombres = sec("bajas").map(|b| Nombres::nuevo(txt("nombres")?, b.to_vec())).transpose()?;
    let raras = sec("raras").map(Raras::nuevo).transpose()?;
    Ok(Datos { lexico, modelo, idiomas, nombres, raras })
}
