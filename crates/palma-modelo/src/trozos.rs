//! Parte las palabras en los trozos que conoce el modelo, como el `BertTokenizer` con que se entrenó.
use std::collections::HashMap;

pub struct Vocabulario {
    voc: HashMap<String, u32>,
    pub empieza: u32,
    pub acaba: u32,
    pub nada: u32,
}

/// Letras que el modelo no conoce, y por cuáles se le cambian. Al entrenarlo se hizo lo mismo.
fn llana(c: char) -> &'static str {
    match c {
        '«' | '»' | '“' | '”' => "\"",
        '—' | '–' => "-",
        '’' | '‘' | '´' => "'",
        '…' => "...",
        'º' | '°' => "o",
        'ª' => "a",
        'ü' => "u",
        'Ü' => "U",
        _ => "",
    }
}
/// La letra sin su acento, para las que no están en español.
fn pelada(c: char) -> char {
    const T: &[(&str, char)] = &[("àâäãåāăą", 'a'), ("èêëēĕėęě", 'e'), ("ìîïĩīĭį", 'i'), ("òôöõōŏő", 'o'), ("ùûũūŭůűų", 'u'), ("çćĉċč", 'c'), ("ńņň", 'n'), ("śŝşšș", 's'), ("źżž", 'z'), ("ýÿ", 'y'), ("ĝğġģ", 'g'), ("ţťț", 't'), ("ŕŗř", 'r'), ("ďḍ", 'd'), ("ĺļľ", 'l'), ("ḥĥ", 'h'), ("ķ", 'k'), ("ĵ", 'j'), ("ŵ", 'w'), ("ÀÂÄÃÅĀĂĄ", 'A'), ("ÈÊËĒĖĘĚ", 'E'), ("ÌÎÏĪĮİ", 'I'), ("ÒÔÖÕŌŐ", 'O'), ("ÙÛŪŮŰ", 'U'), ("ÇĆČ", 'C'), ("ŃŇ", 'N'), ("ŚŞŠȘ", 'S'), ("ŹŻŽ", 'Z'), ("Ý", 'Y'), ("ĞĢ", 'G'), ("ŢŤȚ", 'T'), ("Ř", 'R'), ("Ď", 'D'), ("ĽĻ", 'L'), ("ḤĤ", 'H')];
    T.iter().find(|(l, _)| l.contains(c)).map_or(c, |x| x.1)
}
/// Lo que el modelo separa siempre: los signos.
fn signo(c: char) -> bool {
    c.is_ascii_punctuation() || matches!(c, '¿' | '¡' | '«' | '»' | '·' | '§' | '¶' | '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{205e}')
}

impl Vocabulario {
    pub fn lee(t: &str) -> Vocabulario {
        let voc: HashMap<String, u32> = t.split('\n').enumerate().map(|(i, w)| (w.to_string(), i as u32)).collect();
        let de = |w: &str| voc.get(w).copied().unwrap_or(0);
        Vocabulario { empieza: de("[CLS]"), acaba: de("[SEP]"), nada: de("[UNK]"), voc }
    }

    pub fn cuantas(&self) -> usize {
        self.voc.len()
    }

    pub fn parte(&self, w: &str) -> Vec<u32> {
        let mut t = String::new();
        for c in w.chars() {
            let l = llana(c);
            if !l.is_empty() {
                t.push_str(l);
            } else if c.is_ascii() || self.voc.contains_key(c.encode_utf8(&mut [0; 4]) as &str) {
                t.push(c);
            } else {
                t.push(pelada(c));
            }
        }
        let mut o = vec![];
        let mut a = 0;
        let l: Vec<char> = t.chars().collect();
        for i in 0..=l.len() {
            if i == l.len() || signo(l[i]) {
                if i > a {
                    self.trocea(&l[a..i], &mut o);
                }
                if i < l.len() {
                    self.trocea(&l[i..=i], &mut o);
                }
                a = i + 1;
            }
        }
        if o.is_empty() {
            o.push(self.nada);
        }
        o
    }

    /// Siempre el trozo más largo que se conozca.
    fn trocea(&self, l: &[char], o: &mut Vec<u32>) {
        let cuantos = o.len();
        let mut i = 0;
        while i < l.len() && l.len() <= 100 {
            let mut s: String = if i > 0 { "##".into() } else { String::new() };
            s.extend(&l[i..]);
            let mut j = l.len();
            let id = loop {
                if let Some(x) = self.voc.get(s.as_str()) {
                    break Some(*x);
                }
                s.pop();
                j -= 1;
                if j == i {
                    break None;
                }
            };
            let Some(id) = id else { break };
            o.push(id);
            i = j;
        }
        // Si una parte no se conoce, no se conoce la palabra.
        if i < l.len() {
            o.truncate(cuantos);
            o.push(self.nada);
        }
    }
}
