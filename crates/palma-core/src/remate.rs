//! El punto que falta: al acabar un párrafo y en las abreviaturas.
use crate::avisos::{ABREVIATURA, PUNTO_FINAL};
use crate::letras::empieza_mayuscula;
use crate::lexico::Lexico;
use crate::reglas::{Hallazgo, en};
use crate::texto::{Ficha, Parrafo, Sitio, Tipo};

/// Van con punto siempre, delante de un nombre o delante de una cifra.
const SIEMPRE: &str = "etc Ud Uds Vd Vds aprox";
const CON_NOMBRE: &str = "Sr Sra Srta Dr Dra sr sra srta dr dra";
const CON_CIFRA: &str = "pág págs núm art tel vol cap";

pub(crate) fn mira(lx: &Lexico, p: &Parrafo, f: &[Ficha], muda: &[bool], ultima: Option<&std::ops::Range<usize>>, frases: usize, fondo: bool, o: &mut Vec<Hallazgo>) {
    for (i, x) in f.iter().enumerate() {
        if !x.palabra() || muda[i] || f.get(i + 1).is_some_and(|s| !s.sep && !matches!(s.txt.as_str(), "," | ";" | ":" | ")" | "?" | "!" | "»" | "”")) {
            continue;
        }
        let t = x.txt.as_str();
        let luego = f.get(i + 1);
        let nombre = en(t, CON_NOMBRE) && luego.is_some_and(|s| s.palabra() && empieza_mayuscula(&s.txt) && s.txt != "Pepper");
        let cifra = en(t, CON_CIFRA) && luego.is_some_and(|s| s.tipo == Tipo::Cifra);
        if en(t, SIEMPRE) || nombre || cifra {
            o.push(Hallazgo { ini: x.ini, fin: x.fin, regla: ABREVIATURA, mensaje: format!("«{t}» es una abreviatura: lleva punto."), propuestas: vec![format!("{t}.")] });
        }
    }
    // Mientras se escribe, a todo le falta el punto: solo se dice a fondo.
    let (true, Some(r), Some(u)) = (fondo, ultima, f.last()) else { return };
    let prosa = match p.sitio_en {
        Sitio::Prosa => !p.es_verso(),
        Sitio::Llano => frases > 1,
        Sitio::Suelto => false,
    };
    let s = &f[r.clone()];
    let verbo = s.iter().filter(|x| x.palabra()).any(|x| lx.clase(&x.txt.to_lowercase()).is_some_and(|c| c.verbo > 0));
    if prosa && r.end == f.len() && u.palabra() && !muda[f.len() - 1] && !en(&u.txt, SIEMPRE) && s.iter().filter(|x| x.palabra()).count() > 4 && verbo && empieza_mayuscula(&f[0].txt) {
        o.push(Hallazgo { ini: u.ini, fin: u.fin, regla: PUNTO_FINAL, mensaje: "El párrafo acaba sin punto.".into(), propuestas: vec![format!("{}.", u.txt)] });
    }
}
