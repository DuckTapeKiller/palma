//! Lo que falta en los mensajes escritos deprisa y ni Harper ni LanguageTool miran: «yo what do you mean= ?» → «Yo, what do you mean?».
use crate::{Aviso, HUECO};
use palma_core::texto::Tipo;
use palma_core::texto_ingles::{fichas, tramos};
use std::collections::HashSet;

const SUJETO: &str = "i you we they he she it";
const AUXILIAR: &str = "is are was were am do does did can could will would should have has had isn't aren't wasn't weren't don't doesn't didn't can't couldn't won't wouldn't shouldn't haven't hasn't hadn't";
const PREGUNTA: &str = "what why how when where who which whose whom";
const SALUDO: &str = "thanks thx yo hey hi hello hiya howdy greetings bro dude lol lmao omg wow nope yep yeah yup nah ok okay well no yes";
const A_QUIEN: &str = "there guys all everyone everybody folks man bro dude mate friends friend team buddy";
/// Con lo que puede seguir lo que se dice detrás del saludo.
const SIGUE: &str = "i i'm im i've ive i'll i'd you you're youre we we're they they're he he's she she's it it's this that that's thats there there's theres my what what's whats why how how's when where who who's whos u ur which is are do does did can could would will should have has just please any anyone does doesn't doesnt don't dont can't cant let's lets";

fn en(lista: &str, w: &str) -> bool {
    lista.split(' ').any(|x| x == w)
}

struct Palabra {
    ini: usize,
    fin: usize,
    baja: String,
}

pub fn mira(l: &[char], apagadas: &HashSet<String>, conoce: impl Fn(&str) -> bool, suya: impl Fn(&str) -> bool) -> Vec<Aviso> {
    let mut o: Vec<Aviso> = vec![];
    let trozo = |a: usize, b: usize| l[a..b].iter().collect::<String>();
    let mut pon = |ini: usize, fin: usize, grupo: &str, regla: &str, mensaje: &str, p: String| {
        let regla = format!("en:{regla}");
        if !apagadas.contains(grupo) && !apagadas.contains(&regla) {
            o.push(Aviso { ini, fin, regla, clase: "puntuacion", mensaje: mensaje.into(), propuestas: vec![p], tambien: vec![] });
        }
    };
    for (a, b) in tramos(l) {
        let b = l[a..b].iter().rposition(|c| !c.is_whitespace()).map_or(b, |x| a + x + 1);
        // Las palabras enteras: «don't» es una.
        let mut p: Vec<Palabra> = vec![];
        for f in fichas(l, a, b, |_| true) {
            if f.tipo != Tipo::Palabra {
                continue;
            }
            match p.last_mut() {
                Some(u) if u.fin == f.ini && f.txt.contains('\'') => {
                    u.fin = f.fin;
                    u.baja.push_str(&f.txt.to_lowercase());
                }
                _ => p.push(Palabra { ini: f.ini, fin: f.fin, baja: f.txt.to_lowercase() }),
            }
        }
        if p.is_empty() || l[a..b].iter().any(|c| HUECO.contains(c)) && p.len() < 3 {
            continue;
        }
        let seguidas = |i: usize| p.get(i + 1).is_some_and(|x| l[p[i].fin..x.ini].iter().all(|c| c.is_whitespace()));
        let empieza = p[0].ini == a;
        // El saludo, con a quién va o sin ello: «hey guys».
        let mut desde = 0;
        let mut coma = None;
        if empieza && en(SALUDO, &p[0].baja) {
            let fin = usize::from(seguidas(0) && p.len() > 1 && en(A_QUIEN, &p[1].baja) && !en("no yes well ok okay", &p[0].baja));
            // «No you don't» y «Well that depends», pero no «No one» ni «Well done».
            let corto = en("no yes well ok okay", &p[0].baja);
            // «Thanks bro, that helped», pero «Thanks that helped» se deja.
            let gracias = fin == 0 && en("thanks thx", &p[0].baja);
            // «Hi John, can you…».
            let nombre = fin == 0 && en("hey hi hello thanks thx yo", &p[0].baja) && seguidas(0) && p.get(1).is_some_and(|x| l[x.ini].is_uppercase() && x.fin - x.ini > 2 && !l[x.ini + 1].is_uppercase() && !en(SIGUE, &x.baja));
            let fin = fin + usize::from(nombre);
            desde = fin + 1;
            let sigue = !(gracias && !nombre) && p.get(fin + 1).is_some_and(|x| if corto { en(SUJETO, &x.baja) || en("i'm it's that's you're he's she's they're we're", &x.baja) } else { en(SIGUE, &x.baja) });
            // «Hey Jude is a song»: con un nombre detrás, el verbo solo abre algo nuevo si es una pregunta.
            let titulo = nombre && p.get(fin + 1).is_some_and(|x| en("is are was were do does did can could would will should", &x.baja)) && !l[a..b].contains(&'?') && !p.get(fin + 2).is_some_and(|x| en(SUJETO, &x.baja) || en("anyone someone", &x.baja));
            if seguidas(fin) && sigue && !titulo && p.len() > fin + 2 {
                coma = Some(fin);
            }
        }
        // «So what are you going to do»: detrás de estas palabras también empieza una pregunta.
        let abre = desde == 0 && en("so and but then also", &p[0].baja) && seguidas(0);
        desde += usize::from(abre);
        let resto = p.get(desde..).unwrap_or(&[]);
        let w = |i: usize| resto.get(i).map_or("", |x| x.baja.as_str());
        let sujeto = |x: &str| en(SUJETO, x);
        let unidas = |n: usize| (desde..desde + n).all(&seguidas);
        // Una pregunta con el verbo delante del sujeto: «what do you mean», «can you help me».
        let pregunta = resto.len() > 2
            && (en(PREGUNTA, w(0)) && en(AUXILIAR, w(1)) && (sujeto(w(2)) || en("is are was were", w(1)) && resto.len() > 3 && en("the your my this that", w(2)) && w(0) != "which" && w(0) != "whose") && unidas(2)
                || en("anyone anybody", w(0)) && en("know knows have has got tried want need seen heard", w(1)) && unidas(1)
                || w(0) == "do" && en("i you we they anyone anybody", w(1)) && unidas(1)
                || en("does did can could will would is are was isn't aren't doesn't didn't can't couldn't won't wouldn't haven't hasn't", w(0)) && (sujeto(w(1)) || en("anyone anybody", w(1)) || en("this that these those", w(1)) && resto.len() < 9) && unidas(1)
                || w(0) == "don't" && en("you we they", w(1)) && !en("dare worry ever forget", w(2)) && !l[p[p.len() - 1].fin..b].contains(&'.') && unidas(1))
            && !(w(0) == "how" && w(1) == "is" && w(2) == "that" && w(3) == "for");
        // Un signo que se ha colado delante del último: «mean= ?».
        let u = &p[p.len() - 1];
        let cola: Vec<char> = l[u.fin..b].to_vec();
        let signos: String = cola.iter().filter(|c| !c.is_whitespace()).collect();
        let fin: String = signos.chars().rev().take_while(|c| "?!.".contains(*c)).collect::<Vec<_>>().into_iter().rev().collect();
        let colado = &signos[..signos.len() - fin.len()];
        let letras = u.fin - u.ini > 1;
        let pegado = cola.first().is_some_and(|c| !c.is_whitespace());
        let sobra = letras && !fin.is_empty() && !colado.is_empty() && colado.chars().all(|c| "=+|;:,_\\-<>^".contains(c)) && !matches!(colado, "+" | "++" | "-") && (pegado || pregunta) && (colado.contains('=') || cola.contains(&' '));
        let signo_mal = if sobra {
            pon(u.ini, b, "en-signos", "StraySign", "There is a stray sign before the final mark.", format!("{}{fin}", trozo(u.ini, u.fin)));
            true
        } else {
            false
        };
        if pregunta && !signo_mal {
            // Sin nada detrás, o con un punto.
            let ultima = b == l.len() || l[b..].iter().all(|c| c.is_whitespace()) || l[b] == '\n';
            if signos == "." || signos.is_empty() && ultima && resto.len() > 2 {
                pon(u.ini, b, "en-signos", "QuestionMark", "A direct question ends with a question mark.", format!("{}?", trozo(u.ini, u.fin)));
            }
        }
        // La mayúscula del principio de un mensaje. Un título o un elemento de una lista pueden no llevarla: solo si es claramente una frase.
        let primera = l[..a].iter().rev().find(|c| !c.is_whitespace()).is_none() || l[..a].iter().rev().take_while(|c| c.is_whitespace()).any(|c| *c == '\n');
        let acaba = !fin.is_empty();
        let frase = coma.is_some() || p.len() == 3 && (sujeto(&p[0].baja) || en("it's that's there's we're they're you're he's she's", &p[0].baja)) || p.len() > 2 && (acaba || pregunta || p.len() > 3 && p.iter().take(6).any(|x| sujeto(&x.baja) || en("i'm im i've ive it's its you're youre that's they're we're", &x.baja)));
        let quiere = empieza && primera && frase && l[a].is_ascii_lowercase() && l.get(p[0].fin).is_none_or(|c| c.is_whitespace() || *c == ',') && l[a..p[0].fin].iter().all(|c| c.is_ascii_lowercase() || "'’".contains(*c)) && !matches!(p[0].baja.as_str(), "i" | "im" | "ive") && !p[0].baja.starts_with("i'") && !p[0].baja.starts_with("i’") && (conoce(&p[0].baja) || en(SALUDO, &p[0].baja));
        let alta = |t: String| t[..1].to_uppercase() + &t[1..];
        for (i, x) in p.iter().enumerate() {
            // Lo que la persona ha añadido a su diccionario no se toca.
            if suya(&x.baja) || suya(&trozo(x.ini, x.fin)) {
                continue;
            }
            let bien = match x.baja.as_str() {
                "im" if l[x.ini + 1] == 'm' && p.get(i + 1).is_some_and(|_| seguidas(i)) => "I'm",
                "ive" if l[x.ini + 1] == 'v' => "I've",
                "whats" => "what's",
                "thats" => "that's",
                "theres" => "there's",
                "wheres" => "where's",
                "hows" => "how's",
                "dont" if i > 0 && en("he she it", &p[i - 1].baja) && !(i > 1 && en("make makes made let help see", &p[i - 2].baja)) => "doesn't",
                "u" if p.len() > 2 && trozo(x.ini, x.fin) == "u" && (i > 0 && seguidas(i - 1) && en("do did are can could will would have if that when what how thank love miss see tell give for to with and were", &p[i - 1].baja) || seguidas(i) && p.get(i + 1).is_some_and(|y| en("are have can could will would were do did know want need think get got should", &y.baja))) => "you",
                _ => continue,
            };
            pon(x.ini, x.fin, "en-ortografia", "MissingApostrophe", if bien == "you" { "In full:" } else { "An apostrophe is missing." }, if l[x.ini].is_uppercase() { alta(bien.into()) } else { bien.into() });
        }
        match coma {
            Some(c) => {
                let t = trozo(p[0].ini, p[c].fin);
                let t = if quiere { alta(t) } else { t };
                pon(p[0].ini, p[c].fin, "en-signos", "GreetingComma", if quiere { "A sentence starts with a capital letter, and a comma follows this opening word." } else { "A comma separates this opening word from the rest of the sentence." }, format!("{t},"));
            }
            None if quiere => pon(p[0].ini, p[0].fin, "en-mayuscula", "SentenceCapitalization", "A sentence starts with a capital letter.", alta(trozo(p[0].ini, p[0].fin))),
            None => {}
        }
    }
    // Un espacio delante de un signo: «what do you mean ?».
    let mut i = 1;
    while i < l.len() {
        if !l[i].is_whitespace() || l[i] == '\n' || !l[i - 1].is_alphanumeric() {
            i += 1;
            continue;
        }
        let j = l[i..].iter().position(|c| !c.is_whitespace() || *c == '\n').map_or(l.len(), |x| i + x);
        let k = l[j..].iter().position(|c| !"?!,.;:".contains(*c)).map_or(l.len(), |x| j + x);
        let s: String = l[j..k].iter().collect();
        // «Press ? for help»: si la frase sigue en minúscula, el signo va suelto a propósito. «hey ? i am here», no.
        let sigue: String = l[k..].iter().skip_while(|c| c.is_whitespace()).take_while(|c| c.is_alphanumeric() || **c == '\'').collect();
        let cierra = s.starts_with(',') || sigue.is_empty() || sigue.starts_with(char::is_uppercase) || en(SUJETO, &sigue) || en("im i'm ive i've", &sigue);
        let bien = k > j && cierra && l.get(k).is_none_or(|c| c.is_whitespace()) && !s.starts_with("..") && !(s.contains(':') || s.contains(';')) && !(s.len() > 1 && s.contains('.'));
        if bien {
            let ini = l[..i].iter().rposition(|c| !c.is_alphanumeric() && !"'’-".contains(*c)).map_or(0, |x| x + 1);
            pon(ini, k, "en-signos", "SpaceBeforeSign", "There is no space before this sign.", format!("{}{s}", trozo(ini, i)));
        }
        i = k.max(j).max(i + 1);
    }
    o
}
