//! Lo que les falta a los mensajes escritos deprisa: «oye que haces= ?» → «Oye, ¿qué haces?».
//! Son retoques: se suman a la corrección que ya tenga la palabra en vez de taparla.
use crate::avisos::*;
use crate::letras::{como, empieza_mayuscula, mayuscula, sin_tilde};
use crate::lexico::{Lexico, Origen};
use crate::reglas::Hallazgo;
use crate::texto::{Ficha, Tipo, es_abreviatura, frases};

/// Un añadido a una palabra o a unas pocas seguidas.
#[derive(Clone, Debug, Default)]
pub struct Retoque {
    pub ini: usize,
    /// Donde acaba la última palabra.
    pub fin: usize,
    /// Hasta dónde llega lo que se cambia, si detrás sobra algo.
    pub hasta: usize,
    pub bien: Option<String>,
    pub abre: &'static str,
    pub cierra: String,
    pub alta: bool,
    pub regla: &'static str,
    pub mensaje: &'static str,
}

impl Retoque {
    fn compone(&self, w: &str) -> String {
        let mut w = w.to_string();
        if self.alta {
            let n = w.chars().take_while(|c| matches!(c, '¿' | '¡')).map(char::len_utf8).sum::<usize>();
            w = format!("{}{}", &w[..n], mayuscula(&w[n..]));
        }
        if !self.abre.is_empty() && !w.starts_with(['¿', '¡']) {
            w.insert_str(0, self.abre);
        }
        if !self.cierra.is_empty() && w.ends_with(char::is_alphanumeric) {
            w.push_str(&self.cierra);
        }
        w
    }
}

/// Suma los retoques a los avisos que ya hay, sin pisar ninguno.
pub fn suma(q: &mut Vec<Hallazgo>, rs: Vec<Retoque>, letras: &[char]) {
    for r in rs {
        // «haces .»: el espacio que sobra ya va en el arreglo de la palabra.
        if r.hasta > r.fin {
            q.retain(|h| h.ini < r.fin || h.ini >= r.hasta);
        }
        match q.iter_mut().find(|x| x.ini < r.hasta && r.ini < x.fin) {
            None => {
                let escrito: String = letras[r.ini..r.fin].iter().collect();
                q.push(Hallazgo { ini: r.ini, fin: r.hasta, regla: r.regla, mensaje: r.mensaje.into(), propuestas: vec![r.compone(r.bien.as_deref().unwrap_or(&escrito))] });
            }
            Some(x) => {
                let delante = r.bien.is_none() && r.abre.is_empty() && !r.alta || x.ini == r.ini;
                let detras = r.cierra.is_empty() || x.fin == r.fin;
                if !delante || !detras || x.propuestas.is_empty() {
                    continue;
                }
                // Si solo se sabía que faltaba la mayúscula o la coma, la tilde se pone ahora.
                for p in &mut x.propuestas {
                    let n = p.len() - p.trim_start_matches(['¿', '¡']).len();
                    if let Some(b) = r.bien.as_ref().filter(|b| sin_tilde(b) == p[n..]) {
                        p.replace_range(n.., b);
                    }
                    *p = r.compone(p);
                }
                x.fin = x.fin.max(r.hasta);
                if !x.mensaje.contains(r.mensaje) {
                    x.mensaje = format!("{} {}", x.mensaje, r.mensaje);
                }
            }
        }
    }
    q.sort_by_key(|h| h.ini);
}

fn en(x: &str, l: &str) -> bool {
    l.split(' ').any(|y| y == x)
}

const HOLA_SIN_COMA: &str = "a de otra y e o es en por para con buenas buenos hola desde pues se";
const AMIGO: &str = "amigo amiga amigos amigas hermano hermana tío tía compañero compañera compañeros señor señora señores doctor doctora profe profesor profesora chicos chicas chavales gente crack bro mamá papá cariño amor guapo guapa";
const EXCLAMA: &str = "lindo linda lindos lindas bonito bonita bonitos bonitas bueno malo rico rica feo fea triste pena asco miedo rabia risa suerte vergüenza verguenza lástima lastima horror maravilla bien mal raro rara guapo guapa pereza envidia difícil dificil fácil divertido divertida interesante locura alegría alegria ilusión ilusion tontería tonteria barbaridad";

struct Pregunta {
    /// Dónde empieza y dónde está la palabra que lleva tilde.
    desde: usize,
    tilde: Option<(usize, usize, &'static str)>,
}

/// Mira un párrafo ya troceado. `muda` son las palabras que no se tocan.
pub fn mira(f: &[Ficha], muda: &[bool], lx: &Lexico) -> Vec<Retoque> {
    let mut o = vec![];
    let b: Vec<String> = f.iter().map(|x| x.txt.to_lowercase()).collect();
    let mut minuscula = false;
    for r in frases(f) {
        // «😀 que haces»: la frase empieza en la primera palabra.
        let empieza = r.clone().find(|i| f[*i].palabra() || f[*i].txt.chars().any(|c| c.is_alphanumeric() || c.is_ascii_punctuation() || "¿¡«»“”‘’…—–•·".contains(c))).unwrap_or(r.start);
        let Some(ultima) = r.clone().rev().find(|i| f[*i].palabra()) else { continue };
        let palabras: Vec<usize> = r.clone().filter(|i| f[*i].palabra()).collect();
        if !f[empieza].palabra() || palabras.iter().any(|i| muda[*i]) && palabras.iter().filter(|i| muda[**i]).count() * 3 > palabras.len() || muda[empieza] {
            minuscula = false;
            continue;
        }
        let cola: String = f[ultima + 1..r.end].iter().map(|x| x.txt.as_str()).collect();
        let cierre: String = cola.chars().skip_while(|c| !"?!.…".contains(*c)).collect();
        let colado = &cola[..cola.len() - cierre.len()];
        let dentro = |s: &str| f[empieza..r.end].iter().any(|x| x.es(s));

        // El saludo.
        let t = |i: usize| if i < r.end && f[i].palabra() { b[i].as_str() } else { "" };
        let s = empieza;
        let mut desde = s;
        let mut coma = None;
        match t(s) {
            "hola" if en(t(s + 1), "buenas buenos") => {
                let z = s + 1 + usize::from(en(t(s + 2), "días dias tardes noches"));
                desde = z + 1;
                if !t(z + 1).is_empty() && !en(t(z + 1), "a de y") {
                    coma = Some(z);
                }
            }
            "hola" | "ola" | "hey" => {
                desde = s + 1;
                if !t(s + 1).is_empty() && !en(t(s + 1), HOLA_SIN_COMA) && (b[s] != "ola" || en(t(s + 1), "que qué como cómo")) {
                    coma = Some(s);
                    // «Hola, Juan, ¿puedes…?».
                    if es_nombre(lx, &f[s + 1].txt) || en(t(s + 1), AMIGO) {
                        // «Hola Kitty es una marca»: no se saluda a nadie.
                        if !dentro("?") && lx.clase(t(s + 2)).is_some_and(|c| c.verbo > 0 && c.nombre.split('/').any(|p| p.ends_with("3S"))) && !segunda(lx, t(s + 2)) {
                            coma = None;
                        } else if !t(s + 2).is_empty() && !empieza_mayuscula(&f[s + 2].txt) && !en(t(s + 2), "de del y e que con") {
                            pon_coma(&mut o, f, s + 1, s + 1);
                        }
                    }
                }
            }
            "buenos" | "buenas" if en(t(s + 1), "días dias tardes noches") => {
                desde = s + 2;
                if !t(s + 2).is_empty() && !en(t(s + 2), "a de para en y con que las los son") {
                    coma = Some(s + 1);
                }
            }
            "gracias" if en(t(s + 1), AMIGO) || s + 1 < r.end && f[s + 1].palabra() && es_nombre(lx, &f[s + 1].txt) => coma = Some(s),
            "oye" | "oiga" | "oigan" => {
                let j = if en(t(s + 1), "tu tú vos usted") { s + 2 } else { s + 1 };
                let sigue = pregunta(&b, f, lx, j, ultima).is_some() || dentro("?") && !en(t(s + 1), "cómo a la el los las lo una un");
                if !t(s + 1).is_empty() && (sigue || j == s + 2 && segunda(lx, t(j)) || en(t(s + 1), "no si sí yo pero me te gracias perdona")) {
                    coma = Some(s);
                    desde = s + 1;
                }
            }
            _ => {}
        }
        if let Some(c) = coma {
            o.push(Retoque { ini: f[s].ini, fin: f[c].fin, hasta: f[c].fin, cierra: ",".into(), regla: COMA_SALUDO, mensaje: "Detrás del saludo o la llamada va una coma.", ..Retoque::default() });
        }

        // Un signo que se ha colado delante del último: «haces= ?».
        let letra = f[ultima].fin - f[ultima].ini > 1 && palabras.len() > 1;
        let espacio = f[ultima + 1..r.end].iter().any(|x| x.sep);
        let sobra = letra && !cierre.is_empty() && cierre.chars().all(|c| "?!.".contains(c)) && !colado.is_empty() && colado != "," && colado.chars().all(|c| "=+|;:,_\\<>^".contains(c)) && (colado.contains('=') || espacio) && !f[ultima + 1].sep && !matches!(colado, "+" | "++");
        if sobra {
            o.push(Retoque { ini: f[ultima].ini, fin: f[ultima].fin, hasta: f[r.end - 1].fin, cierra: cierre.clone(), regla: SIGNO_SUELTO, mensaje: "Se ha colado un signo delante del último.", ..Retoque::default() });
        }

        // La pregunta sin signos, sola o detrás del saludo.
        if desde < r.end && f[desde].txt == "," {
            desde += 1;
        }
        if en(t(desde), "tu tú vos usted") && desde > s {
            desde += 1;
        }
        let sin_signos = colado.is_empty() && (cierre.is_empty() && r.end == f.len() || cierre == ".") && !dentro("¿") && !dentro("¡");
        let p = if sin_signos { pregunta(&b, f, lx, desde, ultima) } else { None };
        if let Some(p) = &p {
            let ini = if desde > s + 1 && en(&b[desde - 1], "tu tú vos usted") { desde - 1 } else { p.desde };
            const M: &str = "Una pregunta directa va entre «¿» y «?».";
            match p.tilde {
                Some((a, z, w)) if a == ini => o.push(Retoque { ini: f[a].ini, fin: f[z].fin, hasta: f[z].fin, bien: Some(como(&f[a].txt, w)), abre: "¿", regla: PREGUNTA_SIN_SIGNOS, mensaje: M, ..Retoque::default() }),
                x => {
                    let tu = (b[ini] == "tu" && ini + 1 == p.desde).then(|| como(&f[ini].txt, "tú"));
                    o.push(Retoque { bien: tu, ini: f[ini].ini, fin: f[ini].fin, hasta: f[ini].fin, abre: "¿", regla: PREGUNTA_SIN_SIGNOS, mensaje: M, ..Retoque::default() });
                    if let Some((a, z, w)) = x {
                        o.push(Retoque { ini: f[a].ini, fin: f[z].fin, hasta: f[z].fin, bien: Some(como(&f[a].txt, w)), regla: TILDE_CONTEXTO, mensaje: "En las preguntas lleva tilde.", ..Retoque::default() });
                    }
                }
            }
            o.push(Retoque { ini: f[ultima].ini, fin: f[ultima].fin, hasta: if cierre == "." { f[ultima + 1].fin } else { f[ultima].fin }, cierra: "?".into(), regla: PREGUNTA_SIN_SIGNOS, mensaje: M, ..Retoque::default() });
        }

        // Con sus signos ya puestos, puede faltar solo la tilde.
        if p.is_none() && cierre.starts_with('?') && let Some((a, z, w)) = pregunta(&b, f, lx, desde, ultima).and_then(|p| p.tilde) {
            o.push(Retoque { ini: f[a].ini, fin: f[z].fin, hasta: f[z].fin, bien: Some(como(&f[a].txt, w)), regla: TILDE_CONTEXTO, mensaje: "En las preguntas lleva tilde.", ..Retoque::default() });
        }

        // «Que pena», «que lindo día»: exclaman aunque no lleven signos.
        let q = if coma.is_some() { desde } else { s };
        if p.is_none() && t(q) == "que" && en(t(q + 1), EXCLAMA) && !en(t(q + 2), "te le les nos os venga vengan sea sean") {
            o.push(Retoque { ini: f[q].ini, fin: f[q].fin, hasta: f[q].fin, bien: Some(como(&f[q].txt, "qué")), regla: TILDE_CONTEXTO, mensaje: "En preguntas y exclamaciones, «qué» lleva tilde.", ..Retoque::default() });
        }

        // La mayúscula del principio. Un título o un elemento de una lista pueden no llevarla: solo si es claramente una frase.
        let baja = f[s].txt.chars().all(char::is_lowercase) && f.get(s + 1).is_none_or(|x| x.sep || matches!(x.txt.as_str(), "," | "." | "?" | "!"));
        let verbo = palabras.iter().take(6).enumerate().any(|(n, i)| {
            !(n > 0 && en(&b[palabras[n - 1]], "que donde quien cuando cual cuyo como el la los las un una de en")) && (lx.clase(&b[*i]).is_some_and(|c| c.verbo == 2) || en(&b[*i], "estas estan esta") || n > 0 && b[*i] == "se" && en(&b[palabras[n - 1]], "no lo"))
        });
        let frase = cierre.contains(['?', '!']) && palabras.len() > 1 || palabras.len() > 2 && (!cierre.is_empty() || verbo && colado.is_empty()) || (coma.is_some() || p.is_some()) && palabras.len() > 1;
        let primera = s == 0 || minuscula && f[s].sep && f[s - 1].es(".");
        // «Donde k es la constante», «y los dioses»: siguen algo que va antes, como una fórmula o un verso.
        let continua = p.is_none() && !cierre.contains(['?', '!']) && !en(t(s + 1), EXCLAMA) && en(&b[s], "donde que o y e u ni es era de del al con sin para sobre") || en(&b[s], "por a en") && s == 0 && cierre.is_empty() && p.is_none();
        // Pero una frase larga, con su verbo y su punto, empieza ahí aunque lo haga por «con», «de» o «que».
        let larga = palabras.len() > 9 && cierre.contains(['.', '?', '!']) && palabras.iter().any(|i| lx.clase(&b[*i]).is_some_and(|c| c.verbo == 2));
        minuscula = baja && primera && frase && (!continua || larga && s == 0);
        if minuscula {
            let mut alta = |i: usize| o.push(Retoque { ini: f[i].ini, fin: f[i].fin, hasta: f[i].fin, alta: true, regla: MAYUSCULA, mensaje: "La frase empieza con mayúscula.", ..Retoque::default() });
            alta(s);
            // «estoy en casa. luego te llamo».
            for i in s + 1..r.end.saturating_sub(1) {
                if f[i].es(".") && f[i - 1].palabra() && f[i - 1].fin - f[i - 1].ini > 3 && !es_abreviatura(&f[i - 1].txt) && f[i + 1].sep && f[i + 1].palabra() && !muda[i + 1] && f[i + 1].txt.chars().all(char::is_lowercase) {
                    alta(i + 1);
                }
            }
        }
    }
    // Primero lo que cambia la palabra; la mayúscula y la coma se suman después.
    o.sort_by_key(|r| (r.ini, r.bien.is_none(), r.alta));
    o
}

fn pon_coma(o: &mut Vec<Retoque>, f: &[Ficha], a: usize, z: usize) {
    o.push(Retoque { ini: f[a].ini, fin: f[z].fin, hasta: f[z].fin, cierra: ",".into(), regla: COMA_SALUDO, mensaje: "El nombre de la persona a la que se habla va entre comas.", ..Retoque::default() });
}

/// Si es un nombre propio: solo existe con mayúscula, o así es mucho más corriente. Escrito ya con ella, basta con que exista.
fn es_nombre(lx: &Lexico, w: &str) -> bool {
    let b = w.to_lowercase();
    let Some(e) = lx.busca(&mayuscula(&b)) else { return false };
    w != b || lx.busca(&b).is_none_or(|m| matches!(m.origen, Origen::Vista | Origen::Nombre) || m.frec + 8 < e.frec)
}

/// Verbo en segunda persona, con tilde o sin ella.
fn segunda(lx: &Lexico, w: &str) -> bool {
    en(w, "estas estás tienes quieres puedes sabes haces vas vienes eres dices crees piensas has podrias podrías podes podés queres querés tenes tenés sabes sabés sos conoces necesitas prefieres vives")
        // El diccionario da algunos subjuntivos por indicativos: «que tengas buen día» no pregunta.
        || w.ends_with('s') && !["engas", "ongas", "algas", "aigas", "oigas", "hagas", "digas"].iter().any(|x| w.ends_with(x)) && lx.clase(w).is_some_and(|c| c.verbo == 2 && c.nombre.split('/').all(|p| p.starts_with("VI") && !p.starts_with("VI-") && p.ends_with("2S")))
}

/// Si lo que va de `d` a `ultima` es una pregunta directa, aunque no lleve signos. Ante la duda, no lo es.
fn pregunta(b: &[String], f: &[Ficha], lx: &Lexico, d: usize, ultima: usize) -> Option<Pregunta> {
    if d >= ultima || ultima - d > 11 || !f[d..=ultima].iter().all(Ficha::palabra) || f[d..=ultima].iter().any(|x| x.tipo == Tipo::Intocable) {
        return None;
    }
    let t = |i: usize| if i <= ultima { b[i].as_str() } else { "" };
    let n = ultima + 1 - d;
    let dos = |i: usize| segunda(lx, t(i));
    // Con una preposición delante: «de donde eres», «a que hora vienes», «por que no me contestas».
    let k = d + usize::from(en(t(d), "a de en con por para desde hasta"));
    let w = sin_tilde(t(k));
    let suelto = k == d;
    // Las que también son títulos («Cómo funciona») solo valen si empiezan en minúscula, como en un mensaje.
    let mensaje = !empieza_mayuscula(&f[d].txt);
    let con_tilde = w != t(k);
    let clitico = |i: usize| i + usize::from(en(t(i), "te le les os se me nos lo la los las"));
    let (vale, bien) = match w.as_str() {
        "que" if suelto => (
            dos(k + 1)
                || en(t(k + 1), "significa pasa pasó haces hacemos hago")
                || t(k + 1) == "paso" && n < 6
                || t(k + 1) == "tal" && n < 7 && t(k + 2) != "vez" && !(n == 3 && mensaje)
                || en(t(k + 1), "hora día dia edad tiempo") && (en(t(k + 2), "es era hace") || dos(k + 2))
                || en(t(k + 1), "te le os") && en(t(k + 2), "pasa pasó paso parece ocurre apetece")
                || t(k + 1) == "me" && en(t(k + 2), "dices cuentas recomiendas aconsejas recomiendan")
                || t(k + 1) == "es" && en(t(k + 2), "esto eso aquello") && n == 3,
            "qué",
        ),
        "que" if t(d) == "por" => {
            let v = clitico(k + 1 + usize::from(t(k + 1) == "no"));
            (t(k + 1) == "no" && lx.clase(t(v)).is_some_and(|c| c.verbo > 0) || dos(v), "qué")
        }
        "que" => (en(t(k + 1), "hora") && lx.clase(t(k + 2)).is_some_and(|c| c.verbo > 0) || dos(k + 1), "qué"),
        "como" if suelto => (
            !(t(k + 1) == "estas" && lx.clase(t(k + 2)).is_some_and(|c| c.tiene("N") || c.verbo > 0)) && en(t(k + 1), "estas estás estais estáis vas te") && (t(k + 1) != "te" || en(t(k + 2), "va fue llamas encuentras sientes")) && n < 9 && (con_tilde || n < 6)
                || mensaje && en(t(k + 1), "va están estan hago puedo") && n < 6
                || mensaje && en(t(k + 1), "se") && en(t(k + 2), "dice hace llama escribe") && n < 8
                || con_tilde && dos(k + 1),
            "cómo",
        ),
        "cuando" => (dos(clitico(k + 1)) && (con_tilde || n < 4 || t(k + 1) == "vas" && t(k + 2) == "a" && n < 7 || t(d) == "desde"), "cuándo"),
        "donde" | "adonde" => (dos(k + 1) && (con_tilde || n < 7) || mensaje && en(t(k + 1), "queda quedamos está") && n < 7 || t(k + 1) == "eres", if w == "donde" { "dónde" } else { "adónde" }),
        "quien" => (t(k + 1) == "eres" || en(t(k + 1), "es era") && en(t(k + 2), "ese esa este esta él ella usted") && n < 6 || !suelto && dos(k + 1), "quién"),
        "cual" | "cuales" => (en(t(k + 1), "es son era eran fue sería seria") && n > 2 || dos(k + 1) || t(k + 1) == "te" && en(t(k + 2), "gusta gustó"), if w == "cual" { "cuál" } else { "cuáles" }),
        "cuanto" | "cuanta" | "cuantos" | "cuantas" => (
            en(t(k + 1), "cuesta cuestan vale valen mide pesa cobras cobra falta") && n < 8 || en(t(k + 1), "tiempo años dias días veces personas gente dinero") && (dos(k + 2) || en(t(k + 2), "hay hace falta queda son")),
            match w.as_str() { "cuanto" => "cuánto", "cuanta" => "cuánta", "cuantos" => "cuántos", _ => "cuántas" },
        ),
        "me" if suelto => {
            let pide = "ayudar decir explicar pasar mandar enviar dar prestar traer recomendar";
            (en(t(k + 1), "puedes podrias podrías podés podes puede podría podria") && en(t(k + 2), pide) && !b[k..=ultima].iter().any(|x| en(x, "si cuando siempre luego después cualquier")), "")
        }
        "sabes" => (en(t(k + 1), "si donde dónde cuando cuándo quien quién cual cuál cuanto cuánto") && n > 2, ""),
        "alguien" => (en(t(k + 1), "sabe conoce") && n > 2 || t(k + 1) == "tiene" && t(k + 2) != "que" && n > 2 || t(k + 1) == "me" && en(t(k + 2), "puede podría podria ayuda"), ""),
        _ => return None,
    };
    // Otro verbo sin «que», «si» o algo parecido por medio: «que tienes razón es evidente» no pregunta nada.
    let mut nexo = false;
    let otro = (k + 1..=ultima).any(|i| {
        nexo |= en(t(i), "que si donde dónde cuando cuándo como cómo quien quién cual cuál cuanto cuánto porque para y o pero qué");
        i > k + 1 && !nexo && !en(t(k + 1), "te le os me se hora día dia edad tiempo años dias días veces personas gente dinero no") && (lx.clase(t(i)).is_some_and(|c| c.verbo == 2) || en(t(i), "es sé hay importa depende"))
    });
    // Con mayúscula y punto, quien escribe sabe cerrar una frase: solo lo que no puede ser otra cosa.
    let cerrada = !mensaje && f.get(ultima + 1).is_some_and(|x| x.es("."));
    let vale = vale && !otro && !(cerrada && (n > 5 || w == "alguien" || w == "cuanto" && n > 4 || w == "quien" && n > 2));
    vale.then(|| Pregunta { desde: d, tilde: (!bien.is_empty() && !con_tilde).then_some((k, k, bien)) })
}
