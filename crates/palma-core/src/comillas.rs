//! Las comillas y los signos dobles: «» fuera, “” dentro y ‘’ en último lugar, y el punto siempre detrás del cierre.
//! Es lo que recomienda la Ortografía académica. Un par se corrige con dos avisos, uno en cada signo.
use crate::avisos::{COMILLAS, PUNTO_DENTRO};
use crate::reglas::Hallazgo;
use crate::texto::{Ficha, Tipo, es_abreviatura};
use std::ops::Range;

const ABREN: &str = "«“„";
const CIERRAN: &str = "»”";

/// Lo que se escribe a cada profundidad.
fn par(inglesas: bool, hondo: usize) -> Option<(char, char)> {
    [('«', '»'), ('“', '”'), ('‘', '’')].get(hondo + usize::from(inglesas)).copied()
}

/// Los pares de comillas dobles, con su profundidad, y los de paréntesis. Si alguna comilla queda suelta, ninguna: puede ser una medida
/// en pulgadas, un trozo de código o una cita de varios párrafos.
fn pares(l: &[char], tapado: impl Fn(usize) -> bool) -> (Vec<(usize, usize, usize)>, Vec<(usize, usize)>) {
    let (mut o, mut pila) = (vec![], vec![]);
    let (mut p, mut abiertos) = (vec![], vec![]);
    let mut sueltas = false;
    for i in 0..l.len() {
        let c = l[i];
        if tapado(i) {
            continue;
        }
        if c == '(' {
            abiertos.push(i);
        } else if c == ')' {
            p.extend(abiertos.pop().map(|a| (a, i)));
        }
        let (abre, cierra) = if ABREN.contains(c) {
            (true, false)
        } else if CIERRAN.contains(c) {
            (false, true)
        } else if c == '"' {
            let ant = i.checked_sub(1).map(|j| l[j]);
            let sig = l.get(i + 1).copied();
            (ant.is_none_or(|a| a.is_whitespace() || "([¿¡—–-«“‘/*_\"".contains(a)) && sig.is_some_and(|s| !s.is_whitespace()), ant.is_some_and(|a| !a.is_whitespace()) && sig.is_none_or(|s| s.is_whitespace() || ".,;:!?)]»”’—–-…/*_\"".contains(s)))
        } else {
            continue;
        };
        // «print("hola")»: es código.
        if c == '"' && i > 1 && l[i - 1] == '(' && l[i - 2].is_alphanumeric() {
            sueltas = true;
        }
        if cierra && !pila.is_empty() {
            let a = pila.pop().unwrap();
            o.push((a, i, pila.len()));
        } else if abre {
            pila.push(i);
        } else {
            sueltas = true;
        }
    }
    if sueltas || !pila.is_empty() {
        o.clear();
    }
    (o, p)
}

/// `muda`: lo que no está en español. `fr`: las frases del párrafo, en fichas. `apagada`: si no se quiere una regla.
pub fn mira(l: &[char], f: &[Ficha], muda: &[bool], fr: &[Range<usize>], inglesas: bool, apagada: impl Fn(&str) -> bool) -> Vec<Hallazgo> {
    let mut o = vec![];
    let codigo = l.windows(2).any(|p| matches!(p, ['<', '%'] | ['{', '{']));
    if codigo || !l.iter().any(|c| *c == '"' || *c == ')' || ABREN.contains(*c) || CIERRAN.contains(*c)) {
        return o;
    }
    let (comillas, parentesis) = pares(l, |i| f.iter().any(|x| x.tipo == Tipo::Intocable && (x.ini..x.fin).contains(&i)));
    // Cuenta la lengua de la frase que lleva las comillas, no la de lo que se cita. Si la cita es toda la frase, la suya.
    let espanol = |a: usize, b: usize| {
        let (mut fuera, mut dentro) = ((0, 0), (0, 0));
        for r in fr.iter().filter(|r| f[r.start].ini <= b && a < f[r.end - 1].fin) {
            for i in r.clone().filter(|i| f[*i].palabra()) {
                let n = if f[i].fin <= a || f[i].ini > b { &mut fuera } else { &mut dentro };
                *(if muda[i] { &mut n.1 } else { &mut n.0 }) += 1;
            }
        }
        if fuera != (0, 0) { fuera.0 > 0 && fuera.0 >= fuera.1 } else { dentro.0 > dentro.1 }
    };
    // El punto que ha quedado dentro. El de una abreviatura se queda donde está.
    let punto = |a: usize, b: usize| {
        if b < a + 4 || l[b - 1] != '.' || matches!(l[b - 2], '.' | '…' | '?' | '!' | ' ' | '\u{a0}') || apagada(PUNTO_DENTRO) {
            return None;
        }
        let k = f.iter().rposition(|x| x.fin < b)?;
        let w = &f[k].txt;
        let corta = f[k].fin - f[k].ini < 3 || es_abreviatura(w) || w.chars().all(char::is_uppercase) || k > 0 && f[k - 1].es(".") && !f[k].sep;
        let palabras = f.iter().filter(|x| x.palabra() && x.ini > a && x.fin < b).count();
        if !matches!(f[k].tipo, Tipo::Palabra | Tipo::Cifra) || muda[k] && f[k].palabra() || corta || palabras < 2 {
            return None;
        }
        let otro = l.get(b + 1) == Some(&'.') && l.get(b + 2) != Some(&'.');
        let sigue = l[b + 1..].iter().find(|c| !c.is_whitespace());
        (otro || l.get(b + 1).is_none_or(|c| c.is_whitespace()) && sigue.is_none_or(|c| !c.is_lowercase())).then_some(b + 1 + usize::from(otro))
    };
    const FUERA: &str = "El punto va detrás del cierre.";
    for (a, b, hondo) in comillas {
        if !espanol(a, b) {
            continue;
        }
        // Quien prefiere las inglesas las escribe con la tecla de las rectas: valen igual.
        let rectas = inglesas && hondo == 0 && l[a] == '"' && l[b] == '"';
        let bien = par(inglesas, hondo).filter(|_| !apagada(COMILLAS) && !rectas && l[a + 1..b].iter().any(|c| c.is_alphanumeric()));
        let (x, y) = bien.unwrap_or((l[a], l[b]));
        let mensaje = match (hondo, inglesas) {
            (0, false) => "En español se recomiendan las comillas angulares: «así».",
            (0, true) => "Has elegido las comillas inglesas: “así”.",
            (1, false) => "Dentro de unas comillas angulares van las inglesas: “así”.",
            _ => "Dentro de unas comillas inglesas van las simples: ‘así’.",
        };
        if l[a] != x {
            o.push(Hallazgo { ini: a, fin: a + 1, regla: COMILLAS, mensaje: mensaje.into(), propuestas: vec![x.into()] });
        }
        if let Some(fin) = punto(a, b) {
            let mensaje = if l[b] == y { FUERA.into() } else { format!("{mensaje} {FUERA}") };
            o.push(Hallazgo { ini: b - 1, fin, regla: PUNTO_DENTRO, mensaje, propuestas: vec![format!("{y}.")] });
        } else if l[b] != y {
            o.push(Hallazgo { ini: b, fin: b + 1, regla: COMILLAS, mensaje: mensaje.into(), propuestas: vec![y.into()] });
        }
    }
    for (a, b) in parentesis {
        if let Some(fin) = punto(a, b).filter(|_| espanol(a, b)) {
            o.push(Hallazgo { ini: b - 1, fin, regla: PUNTO_DENTRO, mensaje: FUERA.into(), propuestas: vec![").".into()] });
        }
    }
    o
}
