//! Revisa un texto entero: junta la ortografía, el contexto y las reglas, y decide qué se dice y qué se calla.
use crate::avisos::*;
use crate::contexto::{Candidata, Duda, Vista, candidatas, dudas, piezas, rasgos};
use crate::datos::Datos;
use crate::letras::{como, empieza_mayuscula, es_sigla, lleva_tilde, mayuscula, sin_tilde};
use crate::lexico::{Entrada, Lexico, Origen};
use crate::reglas::{self, Frase, Hallazgo};
use crate::sugerencias::{Propuesta, propone};
use crate::texto::{Ficha, Parrafo, Tipo, fichas, frases, parrafos_llanos, parrafos_markdown};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Lo que la persona ha elegido.
#[derive(Clone, Debug)]
pub struct Ajustes {
    /// Reglas apagadas.
    pub apagadas: HashSet<String>,
    /// Palabras suyas, en minúsculas.
    pub propias: HashSet<String>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { apagadas: REGLAS.iter().filter(|r| !r.encendida).map(|r| r.id.to_string()).collect(), propias: HashSet::new() }
    }
}

type Avisados = Rc<Vec<Hallazgo>>;

pub struct Lucio {
    datos: Datos,
    ajustes: Ajustes,
    grupos: RefCell<HashMap<String, Rc<Vec<Candidata>>>>,
    propuestas: RefCell<HashMap<String, Rc<Vec<Propuesta>>>>,
    /// Lo que ya se revisó, con la vuelta en que se usó por última vez.
    parrafos: RefCell<HashMap<(String, u8), (Avisados, u64)>>,
    vuelta: Cell<u64>,
    /// Cuántos bytes de texto guarda `parrafos`.
    guardado: Cell<usize>,
}

/// Cuánto le faltan las tildes a quien escribe, a la vista de las palabras que solo existen con ella.
#[derive(Clone, Copy, Debug)]
struct Costumbre {
    vista: Vista,
    /// Ventaja que se pide para decir que falta una tilde.
    falta: f32,
    cubo: u8,
}

const TOPE: usize = 4000;
/// Bytes de texto que se recuerdan antes de olvidar los que no son de la última vuelta.
const TOPE_TEXTO: usize = 2_000_000;
/// Palabras muy corrientes que bastan para reconocer la lengua de una frase.
const ESPANOL: &str = "de la que el en y los se del las un por con una su para es al lo como más mas pero sus le ya o este sí si porque esta entre cuando muy sin sobre también tambien me hasta hay donde quien desde todo nos durante todos uno les ni contra otros ese eso ante ellos esto mí antes algunos qué unos yo otro otras otra él tanto esa estos mucho quienes nada muchos cual poco ella estar estas algunas algo nosotros mi mis tú te ti tu tus ellas son fue era está estoy tengo tiene había hola gracias bien no a he ha han";
const AJENAS: &[&str] = &[
    "the of and to in is that for it was with as his be on by at have are this not but had from or you which she they we an there been their has will would if who more when what your can said my all were so out up about into them then than its our do how did get just like good make over also back after use two way even want because any these give most us i'm it's don't",
    "le les et des du une dans est pas pour qui sur au avec ce il plus ne vous nous sont mais ou je cette tout ils ont être aux elle deux même c'est très bien fait",
    "o os da do em um uma não para com na no mais dos das ao ele foi são você pelo pela até isso seu sua nos já está eu também só muito quando mesmo",
    "il di che è la per un in non sono del una con ma le si da come più anche io della nel gli alla ha ci questo lo suo quello molto",
    "el i de la que les un una amb per els és no del al en es va més com són ha seva també dels aquest han però seu quan",
    "ad et in cum ex ab non est sed per pro inter ac atque quod qui quae sunt nec aut ut sic",
    "der die und das den von zu mit sich des auf für ist im dem nicht ein eine als auch es an werden aus er hat dass sie nach wird bei einer um am sind noch wie",
];

impl Lucio {
    pub fn nuevo(datos: Datos) -> Self {
        Lucio { datos, ajustes: Ajustes::default(), grupos: RefCell::default(), propuestas: RefCell::default(), parrafos: RefCell::default(), vuelta: Cell::new(0), guardado: Cell::new(0) }
    }
    pub fn lexico(&self) -> &Lexico {
        &self.datos.lexico
    }
    pub fn ajusta(&mut self, a: Ajustes) {
        self.ajustes = a;
        self.parrafos.borrow_mut().clear();
        self.guardado.set(0);
    }
    pub fn ajustes(&self) -> &Ajustes {
        &self.ajustes
    }

    /// Los avisos de un texto, por orden de aparición y sin solaparse.
    pub fn revisa(&self, texto: &str, markdown: bool) -> Vec<Aviso> {
        let ps = if markdown { parrafos_markdown(texto) } else { parrafos_llanos(texto) };
        let fs: Vec<Vec<Ficha>> = ps.iter().map(|p| fichas(&p.letras)).collect();
        let lengua = self.lengua_del_texto(&fs);
        let cos = self.costumbre(&fs);
        let vuelta = self.vuelta.get() + 1;
        self.vuelta.set(vuelta);
        let mut o = vec![];
        for (p, f) in ps.iter().zip(&fs) {
            let clave = (p.letras.iter().collect::<String>(), cos.cubo | if lengua { 128 } else { 0 });
            let ya = self.parrafos.borrow_mut().get_mut(&clave).map(|x| {
                x.1 = vuelta;
                x.0.clone()
            });
            let h = ya.unwrap_or_else(|| {
                let h = Rc::new(self.parrafo(p, f, cos, lengua));
                self.guardado.set(self.guardado.get() + clave.0.len());
                self.parrafos.borrow_mut().insert(clave, (h.clone(), vuelta));
                h
            });
            for x in h.iter().filter(|x| p.seguido(x.ini, x.fin)) {
                let (ini, fin) = p.tramo(x.ini, x.fin);
                o.push(Aviso { ini, fin, regla: x.regla, mensaje: x.mensaje.clone(), propuestas: x.propuestas.clone(), escrito: p.letras[x.ini..x.fin].iter().collect() });
            }
        }
        if self.guardado.get() > TOPE_TEXTO {
            let mut m = self.parrafos.borrow_mut();
            m.retain(|_, x| x.1 == vuelta);
            self.guardado.set(m.keys().map(|k| k.0.len()).sum());
        }
        o.sort_by_key(|a| a.ini);
        o
    }

    /// Si el texto, en conjunto, está en español (o es demasiado corto para saberlo).
    fn lengua_del_texto(&self, fs: &[Vec<Ficha>]) -> bool {
        let (mut e, mut a) = (0, 0);
        for f in fs {
            let (x, y) = marcas(f);
            e += x;
            a += y;
        }
        a <= e + e / 5
    }

    fn costumbre(&self, fs: &[Vec<Ficha>]) -> Costumbre {
        let lx = &self.datos.lexico;
        let (mut faltan, mut bien) = (0f32, 0f32);
        for f in fs.iter().flatten().filter(|f| f.palabra()) {
            let b = f.txt.to_lowercase();
            if lleva_tilde(&b) {
                if lx.busca(&b).is_some_and(|e| e.origen != Origen::Nombre) {
                    bien += 1.0;
                }
            } else if !empieza_mayuscula(&f.txt) && b.len() > 2 && self.falta_segura(&b).is_some() {
                faltan += 1.0;
            }
        }
        let u = self.datos.modelo.as_ref().map_or(3.0, |m| m.umbrales[0]);
        let r = (faltan + 0.12) / (faltan + bien + 1.8);
        let falta = (0.5 - r.ln()).clamp(0.5, u);
        // Se redondea, para que los párrafos ya revisados sigan valiendo mientras se escribe.
        let paso = (falta * 4.0).round();
        Costumbre { vista: if r >= 0.4 { Vista::SinTildes } else { Vista::Fiel }, falta: (paso / 4.0).min(u), cubo: paso as u8 | if r >= 0.4 { 64 } else { 0 } }
    }

    /// La forma con tilde, si lo escrito sin ella no existe y solo hay una.
    fn falta_segura(&self, b: &str) -> Option<String> {
        let lx = &self.datos.lexico;
        if lx.busca(b).is_some_and(|e| !matches!(e.origen, Origen::Vista | Origen::Nombre)) {
            return None;
        }
        let mut g = lx.gemelas(b);
        (g.len() == 1).then(|| g.remove(0))
    }

    fn propuestas(&self, w: &str) -> Rc<Vec<Propuesta>> {
        if let Some(p) = self.propuestas.borrow().get(w) {
            return p.clone();
        }
        let p = Rc::new(propone(&self.datos.lexico, w, 6));
        let mut m = self.propuestas.borrow_mut();
        if m.len() > TOPE * 4 {
            m.clear();
        }
        m.insert(w.into(), p.clone());
        p
    }

    fn parrafo(&self, p: &Parrafo, f: &[Ficha], cos: Costumbre, texto_es: bool) -> Vec<Hallazgo> {
        let lx = &self.datos.lexico;
        let mut muda = vec![false; f.len()];
        let mut o: Vec<Hallazgo> = vec![];
        let fr = frases(f);
        let (pe, pa) = marcas(f);
        let parrafo_es = if pe + pa == 0 { texto_es } else { texto_es && pa <= pe + pe / 4 || !texto_es && pe >= 3 && pe > pa * 2 };
        for r in &fr {
            let s = &f[r.clone()];
            let (e, a) = marcas(s);
            let n = s.iter().filter(|x| x.palabra()).count();
            let raras = s.iter().filter(|x| x.palabra() && self.rara(&x.txt)).count();
            let es = if e == 0 && a == 0 { parrafo_es && (n == 1 || raras * 2 < n || n < 4 && raras * 2 == n) } else { a <= e + usize::from(parrafo_es && e > 2) && (parrafo_es || e >= 3 && a == 0) && !(raras * 3 > n * 2 && e < 2) };
            for i in r.clone() {
                muda[i] = !es || !f[i].palabra();
            }
            // Un trozo en otra lengua dentro de la frase: tres palabras seguidas que no son españolas, o dos y una muy corriente ajena.
            let w: Vec<usize> = r.clone().filter(|i| f[*i].palabra()).collect();
            let mut i = 0;
            while i < w.len() {
                let mut j = i;
                let mut aj = 0;
                while j < w.len() && (self.rara(&f[w[j]].txt) || ajena(&f[w[j]].txt)) {
                    aj += usize::from(ajena(&f[w[j]].txt));
                    j += 1;
                }
                if j - i >= 2 && aj > 0 || j - i >= 4 {
                    for k in &w[i..j] {
                        muda[*k] = true;
                    }
                }
                i = j.max(i + 1);
            }
        }
        self.citas(f, &mut muda);
        let hueco = |x: &Ficha| x.tipo == Tipo::Intocable && x.txt.starts_with(crate::texto::HUECO);
        for (i, x) in f.iter().enumerate() {
            // Lo que no ocupa sitio solo estorba si parte una palabra.
            if x.txt.starts_with(crate::texto::NADA) && !x.sep && i > 0 && f.get(i + 1).is_some_and(|s| !s.sep && s.palabra()) && f[i - 1].palabra() {
                muda[i - 1] = true;
                muda[i + 1] = true;
            }
            // Pegado a un hueco solo hay un trozo de palabra.
            if i > 0 && !x.sep && hueco(&f[i - 1]) || f.get(i + 1).is_some_and(|s| !s.sep && hueco(s)) {
                muda[i] = true;
            }
            if self.ajustes.propias.contains(&x.txt.to_lowercase()) || i > 0 && matches!(f[i - 1].txt.as_str(), "@" | "#" | "/" | "\\") && !x.sep {
                muda[i] = true;
            }
        }
        for r in &fr {
            if muda[r.clone()].iter().all(|m| *m) {
                continue;
            }
            self.frase(&f[r.clone()], &muda[r.clone()], cos, &mut o);
        }
        o.extend(reglas::puntuacion(&p.letras, f, &muda));
        let _ = lx;
        self.ordena(o)
    }

    /// Calla en lo que se cita en otra lengua, entre comillas o paréntesis, y en los nombres científicos.
    fn citas(&self, f: &[Ficha], muda: &mut [bool]) {
        let lx = &self.datos.lexico;
        let falta = |w: &str| lx.busca(w).is_none_or(|e| e.origen == Origen::Vista);
        // Lo que parece una falta de una palabra española corriente no es de otra lengua.
        let cercana = |b: &str| self.falta_segura(b).is_some() || self.propuestas(b).iter().any(|p| p.coste <= 0.5 || p.coste <= 1.05 && p.frec >= 9);
        // 2: seguro que no es español; 1: quizá; 0: español o casi.
        let peso = |t: &str| {
            let b = t.to_lowercase();
            if ajena(&b) && !matches!(b.as_str(), "no" | "la" | "un" | "a" | "se" | "me") {
                2
            } else if es_sigla(t) || b.chars().count() < 3 || !falta(t) || !falta(&b) || derivada(lx, &b) || cercana(&b) {
                0
            } else if self.propuestas(&b).is_empty() || ["ss", "tt", "ff", "pp", "mm", "ph", "th", "ck", "w", "ç", "à", "è", "ì", "ò", "ù", "â", "ê", "î", "ô", "û"].iter().any(|x| b.contains(x)) {
                2
            } else {
                1
            }
        };
        let mut abre: Option<(usize, &str)> = None;
        for i in 0..f.len() {
            let t = f[i].txt.as_str();
            if let Some((a, cierra)) = abre && t == cierra {
                let w: Vec<usize> = (a + 1..i).filter(|j| f[*j].palabra()).collect();
                if w.len() > 1 && w.len() <= 12 && w.iter().map(|j| peso(&f[*j].txt)).sum::<usize>() >= w.len() {
                    muda[a + 1..i].fill(true);
                }
                abre = None;
            } else if let Some(c) = match t { "«" => Some("»"), "“" => Some("”"), "\"" => Some("\""), "(" => Some(")"), "‘" => Some("’"), _ => None } {
                abre = Some((i, c));
            }
            // «Zerynthia rumina», «A. simplex»: el segundo nombre va en minúscula y acaba como en latín.
            const LATIN: [&str; 14] = ["us", "a", "um", "is", "i", "ae", "ex", "ix", "ax", "ens", "er", "or", "e", "ops"];
            if i > 0 && f[i].palabra() && f[i].sep && t.chars().all(|c| c.is_ascii_lowercase()) && LATIN.iter().any(|x| t.ends_with(x)) && lx.busca(t).is_none() {
                let genero = f[i - 1].palabra() && empieza_mayuscula(&f[i - 1].txt) && LATIN.iter().any(|x| f[i - 1].txt.ends_with(x)) && peso(&f[i - 1].txt) > 0 && !cercana(t);
                let letra = i > 1 && f[i - 1].es(".") && f[i - 2].palabra() && f[i - 2].fin - f[i - 2].ini == 1 && empieza_mayuscula(&f[i - 2].txt);
                if genero || letra {
                    muda[i] = true;
                }
            }
        }
    }

    /// Quita lo apagado y lo que se pisa. Los signos de apertura se suman a la corrección de la palabra que los sigue.
    fn ordena(&self, mut o: Vec<Hallazgo>) -> Vec<Hallazgo> {
        o.retain(|h| !self.ajustes.apagadas.contains(h.regla));
        let pri = |h: &Hallazgo| match h.regla {
            LOCUCION | PEGADAS | TILDE_CONTEXTO => 0,
            PALABRA | NOMBRE | TILDE => 1,
            PARECIDA => 2,
            HABER | DEQUE | REPETIDA | CONTRACCION => 3,
            APERTURA => 9,
            _ => 5,
        };
        o.sort_by_key(|h| (pri(h), h.ini));
        let mut q: Vec<Hallazgo> = vec![];
        for h in o {
            match q.iter_mut().find(|x| h.ini < x.fin && x.ini < h.fin) {
                None => q.push(h),
                Some(x) if h.regla == APERTURA && x.ini == h.ini && !x.propuestas.is_empty() => {
                    let s = h.propuestas[0].chars().next().unwrap();
                    for y in &mut x.propuestas {
                        if !y.starts_with(['¿', '¡']) {
                            y.insert(0, s);
                        }
                    }
                    x.mensaje = format!("{} {}", x.mensaje, h.mensaje);
                }
                _ => {}
            }
        }
        q.sort_by_key(|h| h.ini);
        q
    }

    /// Palabra que no parece española, sin contar los nombres propios.
    fn rara(&self, w: &str) -> bool {
        !empieza_mayuscula(w) && self.datos.lexico.busca(w).is_none_or(|e| e.origen == Origen::Vista) && self.falta_segura(w).is_none() && !derivada(&self.datos.lexico, w)
    }

    fn frase(&self, f: &[Ficha], muda: &[bool], cos: Costumbre, o: &mut Vec<Hallazgo>) {
        let lx = &self.datos.lexico;
        let b: Vec<String> = f.iter().map(|x| x.txt.to_lowercase()).collect();
        let x = Frase { lx, f, b, muda: muda.to_vec() };
        let fijas = reglas::frase(&x);
        let grita = f.iter().filter(|x| x.palabra() && es_sigla(&x.txt)).count() * 2 > f.iter().filter(|x| x.palabra()).count();
        // El contexto. En las frases en mayúsculas no se mira.
        let mut sabidas: HashMap<usize, String> = HashMap::new();
        if !grita && let Some(m) = &self.datos.modelo {
            let t: Vec<&str> = f.iter().map(|x| x.txt.as_str()).collect();
            let du = dudas(lx, &t);
            if !du.is_empty() {
                let v = piezas(lx, &t, cos.vista);
                for u in du {
                    if (u.en..u.en + u.ancho).any(|i| muda[i]) || u.ancho == 2 && !f[u.en + 1].sep || fijas.iter().any(|h| h.ini < f[u.en + u.ancho - 1].fin && f[u.en].ini < h.fin && !matches!(h.regla, REPETIDA)) {
                        continue;
                    }
                    self.contexto(m, &x, &v, &u, cos, &mut sabidas, o);
                }
            }
        }
        for (i, w) in f.iter().enumerate() {
            if w.palabra() && !muda[i] {
                self.palabra(&x, i, grita, sabidas.get(&i), o);
            }
        }
        o.extend(fijas);
    }

    #[allow(clippy::too_many_arguments)]
    fn contexto(&self, m: &crate::contexto::Modelo, x: &Frase, v: &[crate::contexto::Pieza], u: &Duda, cos: Costumbre, sabidas: &mut HashMap<usize, String>, o: &mut Vec<Hallazgo>) {
        let ca = self.grupos.borrow().get(&u.grupo[0]).cloned();
        let ca = ca.unwrap_or_else(|| {
            let c = Rc::new(candidatas(&self.datos.lexico, &u.grupo));
            self.grupos.borrow_mut().insert(u.grupo[0].clone(), c.clone());
            c
        });
        let p = m.puntos(&ca, &rasgos(v, u.en, u.ancho));
        let Some(mejor) = (0..p.len()).max_by(|a, b| p[*a].total_cmp(&p[*b])) else { return };
        let bien = &u.grupo[mejor];
        let Some(esc) = u.grupo.iter().position(|g| *g == u.escrita) else {
            // Lo escrito no existe: el contexto dice cuál de las formas posibles va delante.
            sabidas.insert(u.en, bien.clone());
            return;
        };
        if esc == mejor {
            return;
        }
        let (ini, fin) = (x.f[u.en].ini, x.f[u.en + u.ancho - 1].fin);
        let escrito = x.f[u.en..u.en + u.ancho].iter().map(|f| f.txt.as_str()).collect::<Vec<_>>().join(" ");
        let caja = |w: &str| if empieza_mayuscula(&escrito) { mayuscula(w) } else { w.to_string() };
        let ventaja = p[mejor] - p[esc];
        let igual = sin_tilde(bien) == sin_tilde(&u.escrita);
        let (ant, sig) = (u.en.checked_sub(1).map_or("", |i| x.t(i)), x.t(u.en + u.ancho));
        let dos = match (u.escrita.as_str(), bien.as_str()) {
            // «Rió» se escribía así hasta 2010 y nada tiene que ver con los ríos.
            _ if matches!(x.t(u.en), "rió" | "lió" | "fió" | "crió" | "guió" | "pió" | "huí" | "guié" | "lié" | "crié") => return,
            // «Él» con tilde solo se discute delante de una palabra que pudiera ser su nombre.
            ("él", _) if !x.palabra(u.en + 1) || matches!(sig, "que" | "de" | "no" | "se" | "me" | "te" | "lo" | "la" | "le" | "y" | "también" | "mismo" | "a" | "en") => return,
            // «En él Apolo grababa…»: delante de un nombre propio no hace falta artículo.
            ("él", _) if matches!(ant, "en" | "con" | "por" | "para" | "de" | "a" | "sin" | "sobre" | "contra" | "hacia" | "ante" | "tras") && x.f.get(u.en + 1).is_some_and(|f| empieza_mayuscula(&f.txt)) => return,
            // «Se la practica», «te lo publico»: entre el pronombre y el nombre no cabe otro pronombre.
            _ if matches!(ant, "la" | "lo" | "las" | "los" | "le" | "les") && u.en > 1 && matches!(x.t(u.en - 2), "se" | "me" | "te" | "nos" | "os") && x.c(u.en).is_some_and(|c| c.verbal) && x.lx.clase(bien).is_none_or(|c| !c.verbal) => return,
            // «Él vino ayer»: antes que el nombre del vino está el verbo.
            ("él", _) if sig == "vino" => return,
            // «Bajó la voz» y «bajo la voz»: quien puso esa tilde quería el verbo.
            ("bajó", _) => return,
            // Detrás de una preposición no cabe «está».
            ("esta" | "estas" | "este", "está" | "estás" | "esté") if matches!(ant, "de" | "en" | "con" | "por" | "para" | "a" | "sin" | "sobre" | "entre" | "hacia" | "hasta" | "desde" | "según" | "contra") => return,
            // Husos, mazas y hondas existen: quien escribe la palabra rara sabe cuál quería.
            ("huso" | "husos" | "maza" | "mazas" | "caza" | "cazas" | "yerro" | "yerros" | "honda" | "hondas" | "ah", b) if !igual || b.is_empty() => return,
            // Una palabra sola entre comillas o paréntesis se está nombrando, no usando.
            _ if matches!(ant, "\"" | "“" | "«" | "(" | "'" | "‘") && matches!(sig, "\"" | "”" | "»" | ")" | "'" | "’") => return,
            // «Ola de calor», «la función de echo».
            ("ola", _) if matches!(sig, "de" | "del") && !matches!(x.t(u.en + 2), "nuevo" | "parte") => return,
            ("echo", "hecho") if ant == "de" => return,
            // El sobretodo que abriga.
            ("sobretodo", _) if matches!(ant, "un" | "el" | "su" | "mi" | "tu" | "del" | "al" | "este" | "ese" | "con") => return,
            ("super", _) => return,
            // «Practico yoga», «Trabajo en Lima»: al empezar, tanto puede hablar uno de sí mismo como de otro.
            (e, b) if ant.is_empty() && e.ends_with('o') && b.ends_with('ó') => 1.5,
            // «Se calló» y «se cayó», «ay de mí»: valen las dos.
            ("calló", _) if ant == "se" && !matches!(sig, "de" | "al" | "del" | "por" | "en") => return,
            ("ay", _) if sig == "de" => return,
            // «No había qué comer», «no tengo dónde ir».
            ("qué" | "quién" | "cómo" | "dónde" | "cuándo", _) if ["ar", "er", "ir"].iter().any(|f| sig.ends_with(f)) => return,
            // «¿Que qué quiero?»
            ("que", _) if lleva_tilde(sig) && matches!(sin_tilde(sig).as_str(), "que" | "quien" | "como" | "cuando" | "donde" | "cual" | "cuanto") => return,
            // «Me caso», «me retiro»: con «me», la primera persona es lo esperable.
            (e, b) if ant == "me" && e.ends_with('o') && b.ends_with('ó') => 2.0,
            ("tan bien", _) => 4.0,
            _ => 0.0,
        };
        // «Tan bien», «por que»: quien escribe dos palabras rara vez quería una.
        let suelta = dos + if u.escrita.contains(' ') && !bien.contains(' ') { 2.0 } else { 0.0 };
        const INTERROGA: [&str; 13] = ["qué", "quién", "quiénes", "cómo", "cuándo", "dónde", "cuál", "cuáles", "cuánto", "cuánta", "cuántos", "cuántas", "por qué"];
        let interroga = if INTERROGA.contains(&u.escrita.as_str()) { 2.0 } else { 0.0 };
        let (umbral, regla, mensaje) = if !igual {
            (m.umbrales[2] + suelta + interroga, PARECIDA, format!("Suenan igual, pero por la frase aquí parece que va «{bien}»."))
        } else if !lleva_tilde(&u.escrita) {
            (cos.falta + dos, TILDE_CONTEXTO, format!("Por la frase, aquí parece que va «{bien}», con tilde."))
        } else {
            let r = if lleva_tilde(bien) { format!("Por la frase, aquí parece que va «{bien}».") } else { format!("Por la frase, aquí parece que va «{bien}», sin tilde.") };
            // Nadie pone por descuido la tilde de «entré» o «tardó».
            (m.umbrales[1] + interroga + if u.escrita.ends_with(['é', 'ó']) && u.ancho == 1 && u.escrita.chars().count() > 3 { 1.5 } else { 0.0 }, TILDE_CONTEXTO, r)
        };
        if ventaja > umbral {
            o.push(Hallazgo { ini, fin, regla, mensaje, propuestas: vec![caja(bien)] });
        }
    }

    /// Una palabra suelta: si no existe y se sabe qué quiso decir, se avisa.
    fn palabra(&self, x: &Frase, i: usize, grita: bool, sabida: Option<&String>, o: &mut Vec<Hallazgo>) {
        let lx = &self.datos.lexico;
        let (t, b) = (x.f[i].txt.as_str(), x.b[i].as_str());
        let n = b.chars().count();
        let mut pon = |regla: &'static str, mensaje: String, propuestas: Vec<String>| o.push(Hallazgo { ini: x.f[i].ini, fin: x.f[i].fin, regla, mensaje, propuestas });
        if n < 2 || b.chars().any(|c| !matches!(c, 'a'..='z' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü' | 'ñ' | '-')) {
            return;
        }
        // Partículas de nombres extranjeros: «Andrea della Valle», «Van der Meer», «drag queen».
        if matches!(b, "della" | "dello" | "delle" | "degli" | "dei" | "der" | "den" | "queen" | "mater") {
            return;
        }
        let hay = lx.busca(b);
        let inicial = empieza_mayuscula(t);
        let sigla = es_sigla(t);
        if sigla || grita {
            // En mayúsculas solo se dice que falta la tilde cuando no hay duda.
            if n > 3 && let Some(s) = self.falta_segura(b).filter(|s| lx.busca(s).is_some_and(|e| e.frec >= 8)) && lx.busca(t).is_none() {
                pon(TILDE, "Las mayúsculas también llevan tilde.".into(), vec![como(t, &s)]);
            }
            return;
        }
        if let Some(e) = hay.filter(|e| e.origen != Origen::Nombre) {
            self.nombre_en_minuscula(t, b, Some(e), &mut pon);
            // «Vista» son palabras frecuentes fuera del diccionario; se dan por buenas salvo que solo les falte la tilde.
            if !(e.origen == Origen::Vista && self.falta_segura(b).is_some()) {
                return;
            }
        }
        let propio = lx.busca(t).or_else(|| lx.busca(&mayuscula(b)));
        if inicial {
            if let Some(e) = propio {
                // Paris → París: el mismo nombre con tilde es muchísimo más corriente, y no le sigue un apellido.
                let solo = x.f.get(i + 1).is_none_or(|s| !(s.palabra() && empieza_mayuscula(&s.txt))) && (i == 0 || !(x.f[i - 1].palabra() && empieza_mayuscula(&x.f[i - 1].txt)));
                let con: Vec<String> = crate::letras::con_tilde(t).filter(|w| lx.busca(w).is_some_and(|c| c.frec >= 11 && c.frec >= e.frec + 5)).collect();
                if solo && !lleva_tilde(t) && con.len() == 1 {
                    pon(TILDE, "A este nombre le falta la tilde.".into(), con);
                }
                return;
            }
            // Camila, iPhone, McDonald: mayúsculas en medio.
            if t.chars().skip(1).any(char::is_uppercase) {
                return;
            }
            let empieza = x.f[..i].iter().all(|f| f.tipo == Tipo::Signo);
            // Mexico → México, Garcia → García: nombres muy corrientes a los que les falta la tilde.
            let k = sin_tilde(b);
            let con: Vec<String> = crate::letras::con_tilde(&mayuscula(&k)).filter(|w| *w != t && lx.busca(w).is_some_and(|e| e.frec >= 10 && matches!(e.origen, Origen::Diccionario | Origen::Nombre))).collect();
            if con.len() == 1 && !lleva_tilde(b) {
                pon(TILDE, "A este nombre le falta la tilde.".into(), con);
                return;
            }
            if !empieza {
                // En medio de la frase, una mayúscula es casi siempre un nombre; solo se corrige si únicamente falta la tilde.
                if let Some(s) = self.falta_segura(b).filter(|s| lx.busca(s).is_some_and(|e| e.frec >= 9) && lx.clase(s).is_none_or(|c| c.verbo < 2)) {
                    pon(TILDE, "Le falta la tilde.".into(), vec![como(t, &s)]);
                }
                return;
            }
        }
        if self.nombre_en_minuscula(t, b, hay, &mut pon) {
            return;
        }
        if b == "super" && (x.palabra(i + 1) || x.t(i + 1) == "-") {
            return;
        }
        if let Some(s) = self.falta_segura(b) {
            // «Rue» no es «rúe»: una forma corta y rarísima no se propone.
            if n > 4 || lx.busca(&s).is_some_and(|e| e.frec >= 6) {
                pon(TILDE, "Le falta la tilde.".into(), vec![como(t, &s)]);
            }
            return;
        }
        if derivada(lx, b) || estirada(b) {
            return;
        }
        if b.contains('-') {
            // Compuestos: se mira cada parte.
            let mal: Vec<&str> = b.split('-').filter(|p| p.chars().count() > 3 && lx.busca(p).is_none() && !derivada(lx, p)).collect();
            if let [p] = mal[..] && let Some(s) = self.falta_segura(p) {
                pon(TILDE, "Le falta la tilde.".into(), vec![como(t, &b.replace(p, &s))]);
            }
            return;
        }
        let p = self.propuestas(b);
        let Some(una) = p.first() else { return };
        // Cuanto más corta o más ajena parece la palabra, más cerca tiene que estar la corrección.
        if !inicial && t.chars().any(char::is_uppercase) {
            return;
        }
        let raro = b.contains(['k', 'w']) || ["sh", "th", "tt", "ss", "ff", "pp", "oo", "ee", "ck", "ph", "mm", "gg", "bb", "dd"].iter().any(|s| b.contains(s)) || b.ends_with(['b', 'c', 'f', 'g', 'h', 'j', 'k', 'm', 'p', 't', 'v', 'w', 'y']);
        let max = match n {
            2 => 0.0,
            3 => 0.36,
            4 => 0.62,
            5 => 0.95,
            6 | 7 => 1.0,
            _ => 1.05,
        } - if raro { 0.35 } else { 0.0 } - if inicial { 0.3 } else { 0.0 };
        // Y cuanto más lejos, más corriente ha de ser la palabra que se propone.
        let vale = |q: &Propuesta| q.coste <= max && f32::from(q.frec) >= if q.coste <= 0.36 { 3.0 } else if q.coste <= 0.62 { 5.0 } else if n < 6 { 10.0 } else { 7.0 };
        if !p.iter().any(vale) || inicial && !p.iter().any(|q| q.coste <= 0.36 || vale(q) && n >= 7 && q.frec >= 9) {
            return;
        }
        let mut s: Vec<String> = sabida.map(|w| como(t, w)).into_iter().collect();
        for q in p.iter().filter(|q| q.nota <= una.nota + 0.9 && q.frec >= 3) {
            let w = como(t, &q.palabra);
            if !s.contains(&w) {
                s.push(w);
            }
        }
        s.truncate(4);
        if s.is_empty() {
            return;
        }
        let solo_tilde = sin_tilde(&s[0].to_lowercase()) == sin_tilde(b);
        let (regla, mensaje) = if solo_tilde {
            (TILDE, if lleva_tilde(&s[0]) { "La tilde va en otro sitio.".to_string() } else { "No lleva tilde.".to_string() })
        } else if s[0].contains(' ') {
            (PEGADAS, "Son dos palabras.".into())
        } else {
            (PALABRA, format!("«{t}» no está en el diccionario."))
        };
        pon(regla, mensaje, s);
    }

    /// España, Colombia, María… escritos en minúscula. Dice si ha avisado.
    fn nombre_en_minuscula(&self, t: &str, b: &str, hay: Option<Entrada>, pon: &mut impl FnMut(&'static str, String, Vec<String>)) -> bool {
        if t != b || b.contains('-') || b.chars().count() < 4 {
            return false;
        }
        let lx = &self.datos.lexico;
        let may = mayuscula(b);
        let k = sin_tilde(&may);
        let mejor = std::iter::once(may.clone()).chain(crate::letras::con_tilde(&k)).filter_map(|w| lx.busca(&w).map(|e| (e, w))).filter(|x| x.0.origen == Origen::Diccionario).max_by_key(|x| x.0.frec);
        let Some((e, w)) = mejor else { return false };
        let tope = hay.map_or(0, |h| if h.origen == Origen::Vista { 0 } else { h.frec + 8 });
        // Si sin tilde, o con ella, es también una palabra corriente, no se sabe.
        let comun = lx.gemelas(&sin_tilde(b)).iter().filter_map(|g| lx.busca(g)).map(|g| g.frec).max().unwrap_or(0);
        // La pera «perón» y la nariz «roma».
        if matches!(b, "perón" | "roma") {
            return false;
        }
        if e.frec < 10.max(tope) || comun + 8 > e.frec && comun > 0 {
            return false;
        }
        pon(NOMBRE, "Los nombres propios se escriben con mayúscula.".into(), vec![w]);
        true
    }
}

fn ajena(w: &str) -> bool {
    let b = w.to_lowercase();
    AJENAS.iter().any(|l| l.split(' ').any(|x| x == b)) && !ESPANOL.split(' ').any(|x| x == b)
}

/// Cuántas palabras muy corrientes del español hay, y cuántas de la otra lengua que más se le parezca.
fn marcas(f: &[Ficha]) -> (usize, usize) {
    let (mut e, mut a) = (0, [0usize; 7]);
    for x in f.iter().filter(|x| x.palabra()) {
        let b = x.txt.to_lowercase();
        let es = ESPANOL.split(' ').any(|y| y == b);
        e += usize::from(es);
        for (k, l) in AJENAS.iter().enumerate() {
            if l.split(' ').any(|y| y == b) {
                a[k] += 1;
            }
        }
    }
    (e, *a.iter().max().unwrap_or(&0))
}

/// Risas y letras alargadas: jajaja, holaaa, siii.
fn estirada(b: &str) -> bool {
    let c: Vec<char> = b.chars().collect();
    c.windows(3).any(|v| v[0] == v[1] && v[1] == v[2]) || c.iter().all(|x| "jae".contains(*x)) || c.iter().all(|x| "jei".contains(*x)) || c.iter().all(|x| "jo".contains(*x)) || c.iter().all(|x| "hm".contains(*x)) || !c.iter().any(|x| "aeiouáéíóúüy".contains(*x))
}

/// Palabras bien formadas que ningún diccionario enumera: casitas, buenísimo, superbién, antigripal.
fn derivada(lx: &Lexico, b: &str) -> bool {
    let buena = |w: &str| lx.busca(w).is_some_and(|e| matches!(e.origen, Origen::Diccionario | Origen::Unimorph));
    let con = |r: &str, f: &[&str]| f.iter().any(|x| buena(&format!("{r}{x}")));
    if let Some(r) = b.strip_suffix("mente") && buena(r) {
        return true;
    }
    if enclitico(lx, b) {
        return true;
    }
    let s = b.strip_suffix('s').unwrap_or(b);
    // Raíz con su última vocal quitada; la tilde del primitivo se pierde al derivar.
    let raiz = |r: &str| {
        let r2 = r.strip_suffix("qu").map(|x| format!("{x}c")).or_else(|| r.strip_suffix("gu").map(|x| format!("{x}g"))).or_else(|| r.strip_suffix('c').map(|x| format!("{x}z")));
        [Some(r.to_string()), r2].into_iter().flatten().any(|r| {
            r.chars().count() >= 2 && (con(&r, &["", "o", "a", "e", "os", "as"]) || crate::letras::con_tilde(&r).any(|t| con(&t, &["", "o", "a", "e"])))
        })
    };
    for f in ["ito", "ita", "illo", "illa", "ico", "ica", "ísimo", "ísima", "azo", "aza", "ote", "ota", "ón", "ona"] {
        if let Some(r) = s.strip_suffix(f) {
            let r1 = r.strip_suffix("ec").or_else(|| r.strip_suffix('c')).unwrap_or(r);
            if r.chars().count() >= 3 && (raiz(r) || r1.chars().count() >= 3 && raiz(r1)) {
                return true;
            }
        }
    }
    for p in ["anti", "auto", "archi", "contra", "electro", "entre", "extra", "foto", "hiper", "infra", "inter", "intra", "macro", "maxi", "mega", "micro", "mini", "mono", "motor", "moto", "multi", "narco", "neo", "neuro", "poli", "post", "pseudo", "psico", "radio", "requete", "retro", "semi", "seudo", "sobre", "socio", "sub", "super", "supra", "tele", "termo", "trans", "ultra", "video", "vice", "ciber", "euro", "eco", "bio", "geo", "pre", "ex", "bi", "tri", "hidro", "cardio", "afro", "agro", "aero", "petro"] {
        if let Some(r) = b.strip_prefix(p) {
            let r = r.strip_prefix('r').filter(|x| x.starts_with('r')).unwrap_or(r);
            if r.chars().count() >= 4 && lx.busca(r).is_some_and(|e| e.origen == Origen::Diccionario && e.frec >= 5) {
                return true;
            }
        }
    }
    false
}

/// Verbo con pronombres detrás: vérsele, mátame, llevátelo, habíanse. La tilde ha de estar donde toca.
fn enclitico(lx: &Lexico, b: &str) -> bool {
    const P: [&str; 11] = ["me", "te", "se", "nos", "os", "le", "les", "lo", "la", "los", "las"];
    let verbo = |w: &str| lx.busca(w).is_some_and(|e| e.origen != Origen::Vista) && lx.clase(w).is_some_and(|c| c.verbal);
    let mut r = b;
    for n in 1..=3 {
        let Some(x) = P.iter().filter_map(|p| r.strip_suffix(p)).min_by_key(|x| x.len()) else { return false };
        r = x;
        let k = sin_tilde(r);
        if r.chars().count() < 2 {
            return false;
        }
        let tilde = lleva_tilde(b);
        let bien = if k.ends_with("ar") || k.ends_with("er") || k.ends_with("ir") {
            verbo(&k) && tilde == (n > 1)
        } else if k.ends_with("ndo") {
            verbo(&k) && tilde
        } else {
            // Mandatos y formas literarias: amábase, dígame; con «vos», decime y contalo van sin tilde.
            (verbo(&k) && tilde) || (tilde && verbo(r)) || crate::letras::con_tilde(&k).any(|w| verbo(&w) && (tilde == (n > 1) || w == r))
        };
        if bien {
            return true;
        }
    }
    false
}
