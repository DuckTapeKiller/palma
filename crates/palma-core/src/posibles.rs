//! Qué letras pueden ir juntas en español o en inglés. Se construye con `datos/posibles/posibles.py`.
use crate::letras::sin_tilde_c;

const TABLA: &[u8] = include_bytes!("posibles.bin");

/// Cuántos grupos de tres letras de la palabra no existen en ninguna de las dos lenguas: «nç» al final, «tmn», «sdf».
/// Las palabras con letras de otros alfabetos o acentos ajenos no se juzgan: son de otra lengua, no una falta.
pub fn imposibles(w: &str) -> usize {
    let c: Vec<char> = w.to_lowercase().chars().map(sin_tilde_c).collect();
    if c.len() < 5 {
        return 0;
    }
    let mut v = vec![Some(0)];
    for (i, x) in c.iter().enumerate() {
        v.push(match x {
            'a'..='z' => Some(*x as usize - 'a' as usize + 1),
            'ñ' => Some(27),
            // «garçon», «façade»; «comerç» y «esforç», que son catalanas.
            'ç' if matches!(c.get(i + 1), Some('a' | 'o' | 'u')) || i + 1 == c.len() && matches!(c[i - 1], 'r' | 'l') => Some(3),
            'ç' => None,
            _ => return 0,
        });
    }
    v.push(Some(0));
    v.windows(3)
        .filter(|t| match t {
            [Some(a), Some(b), Some(c)] => {
                let i = (a * 28 + b) * 28 + c;
                TABLA[i >> 3] >> (i & 7) & 1 == 0
            }
            _ => true,
        })
        .count()
}

#[cfg(test)]
mod pruebas {
    use super::imposibles;

    #[test]
    fn distingue_lo_imposible_de_lo_raro() {
        for w in ["mariccaonç", "absolutmnte", "asdfgh", "sdkfjh"] {
            assert!(imposibles(w) > 1, "{w}");
        }
        for w in ["depndde", "prblema"] {
            assert_eq!(imposibles(w), 1, "{w}");
        }
        for w in ["fenileno", "histónica", "tsunami", "garçon", "esforç", "strength", "rhythm", "ñandú", "pingüino", "електро", "tqm"] {
            assert_eq!(imposibles(w), 0, "{w}");
        }
    }
}
