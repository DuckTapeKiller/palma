//! Parte un texto inglés en frases y palabras como lo hace LanguageTool, que es lo que esperan sus reglas: «don't» son dos, «do» y «n't».
use crate::texto::{Ficha, Tipo};

/// Lo que Palma ha tapado (código, enlaces) antes de mirar el texto.
pub const HUECO: [char; 2] = ['\u{FFFC}', '\u{FFFB}'];
const ABREVIATURAS: [&str; 34] = ["approx", "fig", "figs", "etc", "vs", "mr", "mrs", "ms", "dr", "prof", "st", "no", "nos", "vol", "vols", "pp", "ch", "jr", "sr", "inc", "ltd", "co", "corp", "dept", "est", "max", "min", "cf", "al", "ed", "eds", "ca", "tel", "ext"];
const ANTES_DE_NOT: [&str; 26] = ["are", "is", "were", "was", "do", "does", "did", "have", "has", "had", "wo", "would", "ca", "could", "sha", "should", "must", "ai", "ought", "might", "need", "may", "am", "dare", "use", "used"];
const COLAS: [&str; 6] = ["'m", "'re", "'ll", "'ve", "'d", "'s"];

/// Si lo que hay delante termina una frase: no lo hacen «approx.», «fig.» ni el número de una lista.
pub fn acaba_frase(l: &[char]) -> bool {
    let Some(i) = l.iter().rposition(|c| !c.is_whitespace() && !"\"'“‘«(*_".contains(*c)) else { return false };
    if l[i] != '.' {
        return "!?…".contains(l[i]);
    }
    let ini = l[..i].iter().rposition(|c| !c.is_alphanumeric() && *c != '.').map_or(0, |x| x + 1);
    let w = l[ini..i].iter().collect::<String>().to_lowercase();
    let de_lista = w.chars().all(|c| c.is_ascii_digit()) && l[..ini].iter().rev().take_while(|c| **c != '\n').all(|c| c.is_whitespace());
    !(de_lista || w.chars().count() == 1 || w.contains('.') && !w.starts_with('.') && !w.ends_with('.') || ABREVIATURAS.contains(&w.as_str()))
}

/// Los tramos de cada frase, sin los espacios de alrededor.
pub fn tramos(l: &[char]) -> Vec<(usize, usize)> {
    let mut o = vec![];
    let mut ini = 0;
    let mut i = 0;
    while i <= l.len() {
        let corta = i == l.len() || l[i] == '\n' || l[i].is_whitespace() && i > ini && {
            // Las comillas y los paréntesis que cierran van con la frase.
            let b = l[ini..i].iter().rposition(|c| !"\"'”’)]*_".contains(*c)).map_or(ini, |x| ini + x + 1);
            acaba_frase(&l[ini..b])
        };
        if corta {
            let a = l[ini..i].iter().position(|c| !c.is_whitespace()).map_or(i, |x| ini + x);
            if a < i {
                o.push((a, i));
            }
            ini = i + 1;
        }
        i += 1;
    }
    o
}

fn de_palabra(c: char) -> bool {
    c.is_alphanumeric() || HUECO.contains(&c) || "±§©@€£¥$°%‰‱&-'’\u{ad}\u{ac}".contains(c) || ('\u{300}'..='\u{36f}').contains(&c)
}

/// Las palabras y los signos de una frase; las posiciones son las letras de `l`. Los apóstrofos salen siempre rectos.
pub fn fichas(l: &[char], ini: usize, fin: usize, conoce: impl Fn(&str) -> bool) -> Vec<Ficha> {
    let mut o: Vec<Ficha> = vec![];
    let mut i = ini;
    while i < fin {
        if l[i].is_whitespace() {
            i += 1;
            continue;
        }
        let mut f = i + 1;
        if de_palabra(l[i]) {
            while f < fin && de_palabra(l[f]) {
                f += 1;
            }
        }
        for (a, b) in parte(&l[i..f], &conoce) {
            let (a, b) = (i + a, i + b);
            let txt: String = l[a..b].iter().map(|c| if *c == '’' { '\'' } else { *c }).collect();
            let tipo = if l[a..b].iter().any(|c| HUECO.contains(c)) {
                Tipo::Intocable
            } else if txt.chars().all(|c| c.is_ascii_digit()) {
                Tipo::Cifra
            } else if txt.chars().any(char::is_alphabetic) {
                Tipo::Palabra
            } else {
                Tipo::Signo
            };
            o.push(Ficha { ini: a, fin: b, tipo, txt, sep: a > ini && l[a - 1].is_whitespace() });
        }
        i = f;
    }
    o
}

/// Los trozos de una palabra: «isn't» → «is», «n't»; «John's» → «John», «'s».
fn parte(w: &[char], conoce: &impl Fn(&str) -> bool) -> Vec<(usize, usize)> {
    let n = w.len();
    let b: Vec<char> = w.iter().map(|c| if *c == '’' { '\'' } else { c.to_lowercase().next().unwrap_or(*c) }).collect();
    let t: String = b.iter().collect();
    let entera = |a: usize, z: usize, o: &mut Vec<(usize, usize)>| {
        let (mut a, mut z) = (a, z);
        while a < z && b[a] == '-' {
            o.push((a, a + 1));
            a += 1;
        }
        let fin = z;
        while z > a && b[z - 1] == '-' {
            z -= 1;
        }
        if z > a {
            let como_es: String = w[a..z].iter().map(|c| if *c == '’' { '\'' } else { *c }).collect();
            if !b[a..z].contains(&'\'') || conoce(&como_es) || conoce(&como_es.to_lowercase()) {
                o.push((a, z));
            } else {
                let mut p = a;
                for i in a..z {
                    if b[i] == '\'' {
                        if i > p {
                            o.push((p, i));
                        }
                        o.push((i, i + 1));
                        p = i + 1;
                    }
                }
                if p < z {
                    o.push((p, z));
                }
            }
        }
        o.extend((z..fin).map(|i| (i, i + 1)));
    };
    let mut o = vec![];
    if b.contains(&'\'') {
        if n > 3 && b[n - 3..] == ['n', '\'', 't'] {
            let desde = usize::from(b[0] == '\'');
            let r: String = b[desde..n - 3].iter().collect();
            if ANTES_DE_NOT.contains(&r.as_str()) {
                if desde == 1 {
                    o.push((0, 1));
                }
                o.extend([(desde, n - 3), (n - 3, n)]);
                return o;
            }
        }
        // «John's-» deja fuera el guion del final.
        let m = if n > 1 && matches!(b[n - 1], '\'' | '-') { n - 1 } else { n };
        for m in [n, m] {
            let x: String = b[..m].iter().collect();
            if let Some(c) = COLAS.iter().find(|c| x.ends_with(**c)) && m > c.len() {
                let k = m - c.len();
                entera(0, k, &mut o);
                o.push((k, m));
                if m < n {
                    o.push((m, n));
                }
                return o;
            }
        }
        if matches!(t.as_str(), "'twas" | "'twere" | "'tis") {
            return vec![(0, 2), (2, n)];
        }
    }
    entera(0, n, &mut o);
    o
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn trozos(t: &str) -> Vec<String> {
        let l: Vec<char> = t.chars().collect();
        tramos(&l).into_iter().map(|(a, b)| fichas(&l, a, b, |w| matches!(w, "o'clock" | "well-known")).iter().map(|f| f.txt.clone()).collect::<Vec<_>>().join(" ")).collect()
    }
    #[test]
    fn parte_como_languagetool() {
        assert_eq!(trozos("I don’t know John's well-known o'clock. it's 3.5, ok?"), ["I do n't know John 's well-known o'clock .", "it 's 3 . 5 , ok ?"]);
        assert_eq!(trozos("See fig. two, Mr. Smith!\n(\"Really?\") yo what= ?"), ["See fig . two , Mr . Smith !", "( \" Really ? \" )", "yo what = ?"]);
        assert_eq!(trozos("'cause they'll wouldn't"), ["' cause they 'll would n't"]);
    }
}
