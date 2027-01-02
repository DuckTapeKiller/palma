//! Revisa un texto entero: junta la ortografía, el contexto y las reglas, y decide qué se dice y qué se calla.
use crate::avisos::*;
use crate::comillas;
use crate::concuerda;
use crate::contexto::{Candidata, Duda, Vista, candidatas, dudas, piezas, rasgos};
use crate::datos::Datos;
use crate::idioma::{Puntos, decide};
use crate::letras::{como, empieza_mayuscula, es_sigla, lleva_tilde, mayuscula, sin_tilde};
use crate::lexico::{Entrada, Lexico, Origen};
use crate::mensajes;
use crate::norma;
use crate::patrones::Patrones;
use crate::reglas::{self, Frase, Hallazgo};
use crate::posibles::imposibles;
use crate::sinonimos::Sinonimos;
use crate::sugerencias::{Propuesta, lejanas, propone};
use crate::hondo;
use crate::texto::{es_abreviatura, Ficha, Parrafo, Tipo, fichas, frases, parrafos_llanos, parrafos_markdown, sin_cifra};
use crate::variedad::{Variedad, de_vos, sin_vos};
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
    /// Quien no corrige español escribe en inglés: en la duda, es inglés.
    pub solo_ingles: bool,
    /// De dónde es el español que se escribe.
    pub variedad: Variedad,
    /// Empezar por las comillas inglesas, “así”, en lugar de por las angulares.
    pub inglesas: bool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { apagadas: REGLAS.iter().filter(|r| !r.encendida).map(|r| r.id.to_string()).collect(), propias: HashSet::new(), solo_ingles: false, variedad: Variedad::default(), inglesas: false }
    }
}

/// Lo revisado de un párrafo: los avisos, qué tramos de letras están en inglés y qué frases en español.
type Avisados = Rc<Revisado>;
#[derive(Default)]
struct Revisado {
    avisos: Vec<Hallazgo>,
    ingles: Vec<std::ops::Range<usize>>,
    /// Las frases españolas, en fichas, y cuáles de sus palabras no se miran.
    frases: Vec<(std::ops::Range<usize>, Vec<bool>)>,
}

/// Un trozo de texto en inglés, que revisa otro motor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ingles {
    /// Lo que no se revisa (direcciones, código) va como `HUECO`.
    pub texto: String,
    /// El sitio de cada letra en el original, en unidades UTF-16. Las que allí son un salto de línea llevan sumado `SALTO`.
    pub sitios: Vec<u32>,
    /// Palabras que se dan por buenas: las de la persona, y los nombres y las palabras con tilde o eñe que son españolas.
    pub buenas: Vec<String>,
}
pub const SALTO: u32 = 1 << 31;

/// Un trozo del texto, en unidades UTF-16, y lo que se pone en su lugar.
#[derive(Clone, Debug, PartialEq)]
pub struct Cambio {
    pub ini: u32,
    pub fin: u32,
    pub texto: String,
}

pub struct Palma {
    datos: Datos,
    /// Las reglas y el diccionario de LanguageTool, si su archivo está.
    patrones: Option<Patrones>,
    ajustes: Ajustes,
    grupos: RefCell<HashMap<String, Rc<Vec<Candidata>>>>,
    propuestas: RefCell<HashMap<String, Rc<Vec<Propuesta>>>>,
    lejanas: RefCell<HashMap<String, Rc<Vec<Propuesta>>>>,
    /// Lo que ya se revisó, con la vuelta en que se usó por última vez.
    parrafos: RefCell<HashMap<(String, u16, i8, bool), (Avisados, u64)>>,
    vuelta: Cell<u64>,
    /// Cuántos bytes de texto guarda `parrafos`.
    guardado: Cell<usize>,
    /// El texto habla de «vos», aunque la variedad elegida no lo use: es un diálogo o una cita, y se deja en paz.
    vosea: Cell<bool>,
    /// Las formas de los verbos y adjetivos que se han consultado.
    memoria: concuerda::Memoria,
    /// Se está haciendo la pasada a fondo, que también dice lo dudoso.
    fondo: Cell<bool>,
    /// En el texto hay diálogos.
    dialogos: Cell<bool>,
    /// Las frases que esperan al modelo pequeño, y los avisos que ya hay.
    hondas: RefCell<(Vec<hondo::Frase>, Vec<Aviso>)>,
    /// El tesauro, si su archivo está.
    sinonimos: Option<Sinonimos>,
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

/// La frase como la verá el modelo.
fn honda(p: &Parrafo, f: &[Ficha], muda: &[bool], nombres: Option<&crate::nombres::Nombres>) -> hondo::Frase {
    let grita = f.iter().filter(|x| x.palabra() && es_sigla(&x.txt)).count() * 2 > f.iter().filter(|x| x.palabra()).count();
    hondo::Frase {
        palabras: f.iter().map(|x| x.txt.clone()).collect(),
        escrito: f.iter().map(|x| x.txt.clone()).collect(),
        sitios: f.iter().map(|x| p.tramo(x.ini, x.fin)).collect(),
        mira: f.iter().zip(muda).map(|(x, m)| !m && !grita && x.palabra() && p.seguido(x.ini, x.fin)).collect(),
        junto: (0..f.len()).map(|i| i > 0 && f[i].ini == f[i - 1].fin + 1 && p.seguido(f[i - 1].ini, f[i].fin)).collect(),
        nombre: nombres.map_or_else(|| vec![false; f.len()], |n| n.conocidos(f)),
    }
}

impl Palma {
    pub fn nuevo(datos: Datos) -> Self {
        Palma { datos, patrones: None, ajustes: Ajustes::default(), grupos: RefCell::default(), propuestas: RefCell::default(), lejanas: RefCell::default(), parrafos: RefCell::default(), vuelta: Cell::new(0), guardado: Cell::new(0), vosea: Cell::new(false), memoria: RefCell::default(), fondo: Cell::new(false), dialogos: Cell::new(false), hondas: RefCell::default(), sinonimos: None }
    }
    /// Le da las reglas y el diccionario de LanguageTool.
    pub fn completa(&mut self, p: Patrones) {
        self.patrones = Some(p);
        self.parrafos.borrow_mut().clear();
        self.guardado.set(0);
    }
    /// Le da el tesauro.
    pub fn con_sinonimos(&mut self, s: Sinonimos) {
        self.sinonimos = Some(s);
    }
    /// Los sinónimos de la palabra que hay en `sitio` (en unidades UTF-16), ya en la forma que pide la frase, y esa palabra con su lugar.
    /// Cada opción dice qué trozo del texto sustituye: con «la casa» puede ser también el artículo.
    pub fn sinonimos(&self, texto: &str, markdown: bool, sitio: u32) -> Option<(Cambio, Vec<(String, Vec<Cambio>)>)> {
        let ps = if markdown { parrafos_markdown(texto) } else { parrafos_llanos(texto) };
        let (p, f, i) = ps.iter().find_map(|p| {
            let f = fichas(&p.letras);
            let toca = |x: &Ficha| x.palabra() && { let (a, b) = p.tramo(x.ini, x.fin); a <= sitio && sitio <= b };
            let i = f.iter().position(toca)?;
            Some((p, f, i))
        })?;
        let (ini, fin) = p.tramo(f[i].ini, f[i].fin);
        let palabra = Cambio { ini, fin, texto: f[i].txt.clone() };
        let (Some(s), Some(l)) = (&self.sinonimos, &self.patrones) else { return Some((palabra, vec![])) };
        let r = frases(&f).into_iter().find(|r| r.contains(&i))?;
        // En una frase inglesa, «come» no es de «comer».
        if self.datos.idiomas.as_ref().is_some_and(|d| decide(d.frase(&f[r.clone()]), 0.0) == Some(true)) || !p.seguido(f[i].ini, f[i].fin) {
            return Some((palabra, vec![]));
        }
        let gs = s.busca(&self.datos.lexico, l, &self.memoria, &f[r.clone()], i - r.start);
        let gs = gs.into_iter().filter_map(|g| {
            let o: Vec<Cambio> = g.opciones.into_iter().filter_map(|o| {
                let (a, b) = (f[r.start + o.ini].ini, f[r.start + o.fin - 1].fin);
                let (ini, fin) = p.tramo(a, b);
                p.seguido(a, b).then_some(Cambio { ini, fin, texto: o.texto })
            }).collect();
            (!o.is_empty()).then_some((g.lema, o))
        }).collect();
        Some((palabra, gs))
    }
    pub fn lexico(&self) -> &Lexico {
        &self.datos.lexico
    }
    pub fn ajusta(&mut self, a: Ajustes) {
        self.ajustes = a;
        self.propuestas.borrow_mut().clear();
        self.lejanas.borrow_mut().clear();
        self.parrafos.borrow_mut().clear();
        self.guardado.set(0);
    }
    pub fn ajustes(&self) -> &Ajustes {
        &self.ajustes
    }

    /// Los avisos de un texto, por orden de aparición y sin solaparse.
    pub fn revisa(&self, texto: &str, markdown: bool) -> Vec<Aviso> {
        self.revisa_todo(texto, markdown).0
    }

    /// Lo de siempre y, detrás de cada aviso, si es dudoso: lo que `revisa_todo` calla por no estar segura.
    pub fn revisa_a_fondo(&self, texto: &str, markdown: bool) -> (Vec<(Aviso, bool)>, Vec<Ingles>) {
        let (seguros, ingles) = self.revisa_todo(texto, markdown);
        self.hondas.take();
        self.fondo.set(true);
        let (todos, _) = self.revisa_todo(texto, markdown);
        self.fondo.set(false);
        let nuevos: Vec<Aviso> = todos.into_iter().filter(|d| !seguros.iter().any(|a| d.ini < a.fin && a.ini < d.fin || d.ini == a.ini)).collect();
        let mut o: Vec<(Aviso, bool)> = seguros.into_iter().map(|a| (a, false)).chain(nuevos.into_iter().map(|a| (a, true))).collect();
        o.sort_by_key(|a| a.0.ini);
        let mut h = self.hondas.borrow_mut();
        for f in &mut h.0 {
            f.arregla(&o);
        }
        h.1 = o.iter().map(|a| a.0.clone()).collect();
        drop(h);
        (o, ingles)
    }

    /// Lo que hay que enseñarle al modelo pequeño tras `revisa_a_fondo`: cada frase, con sus palabras y signos separados por espacios.
    pub fn frases_hondas(&self) -> Vec<String> {
        self.hondas.borrow().0.iter().map(|f| f.palabras.join(" ")).collect()
    }

    /// Los avisos que salen de lo que ha contestado el modelo a la frase `i`. Donde Palma ya decía algo, manda Palma.
    pub fn avisos_hondos(&self, i: usize, respuesta: &[f32]) -> Vec<(Aviso, f32)> {
        let h = self.hondas.borrow();
        let Some(f) = h.0.get(i) else { return vec![] };
        let lx = &self.datos.lexico;
        let cerca = |b: &str| self.propuestas(b).iter().filter(|p| p.coste <= 1.05 && p.frec >= 4).map(|p| p.palabra.clone()).collect::<Vec<_>>();
        let mut o = hondo::avisos(lx, f, respuesta, cerca);
        o.retain(|a| !self.ajustes.apagadas.contains(a.0.regla) && !h.1.iter().any(|x| {
            // «Vamos tener»: si Palma ya pone la «a» detrás de «vamos», el modelo no la pone delante de «tener».
            let al_lado = x.fin + 1 == a.0.ini && x.propuestas.iter().any(|p| p.contains(' '));
            a.0.ini < x.fin && x.ini < a.0.fin || a.0.regla == FALTA_O_SOBRA && al_lado
        }));
        o
    }

    /// Los avisos de lo que está en español, y los trozos en inglés.
    pub fn revisa_todo(&self, texto: &str, markdown: bool) -> (Vec<Aviso>, Vec<Ingles>) {
        let ps = if markdown { parrafos_markdown(texto) } else { parrafos_llanos(texto) };
        let fs: Vec<Vec<Ficha>> = ps.iter().map(|p| fichas(&p.letras)).collect();
        let vosea = fs.iter().flatten().any(|f| f.txt.eq_ignore_ascii_case("vos"));
        if self.vosea.replace(vosea) != vosea {
            self.propuestas.borrow_mut().clear();
            self.lejanas.borrow_mut().clear();
        }
        let cos = self.costumbre(&fs);
        let vuelta = self.vuelta.get() + 1;
        self.vuelta.set(vuelta);
        // Hacia qué lengua se inclina el texto entero: −1, español; 1, inglés.
        let tira = self.datos.idiomas.as_ref().map_or(0, |d| if self.ajustes.solo_ingles { 3 } else { fs.iter().map(|f| d.frase(f).ventaja(6.0)).sum::<f32>().clamp(-4.0, 4.0) as i8 / 4 });
        let (lengua, mezcla) = self.lengua_del_texto(&fs, tira);
        let dialogos = self.patrones.as_ref().is_some_and(|pt| ps.iter().zip(&fs).any(|(p, f)| crate::dialogo::hay(&self.datos.lexico, pt, &p.letras, f, |i| i > 0 && p.salto_entre(f[i - 1].fin, f[i].ini))));
        self.dialogos.set(dialogos);
        let mut o = vec![];
        let mut ing = vec![];
        for (p, f) in ps.iter().zip(&fs) {
            let clave = (p.huella(), u16::from(cos.cubo) | if lengua { 128 } else { 0 } | if vosea { 32 } else { 0 } | if mezcla { 256 } else { 0 } | if dialogos { 512 } else { 0 }, tira, self.fondo.get());
            let ya = self.parrafos.borrow_mut().get_mut(&clave).map(|x| {
                x.1 = vuelta;
                x.0.clone()
            });
            let h = ya.unwrap_or_else(|| {
                let h = Rc::new(self.parrafo(p, f, cos, lengua, mezcla, tira));
                self.guardado.set(self.guardado.get() + clave.0.len());
                self.parrafos.borrow_mut().insert(clave, (h.clone(), vuelta));
                h
            });
            for x in &h.avisos {
                let mut x = x.clone();
                // «**Pero**, ¿»: la palabra no cambia, así que basta con tocar lo que va detrás del formato.
                if x.regla == COMA && !p.seguido(x.ini, x.fin) && let [b] = &mut x.propuestas[..] {
                    let n = b.chars().zip(&p.letras[x.ini..x.fin]).take_while(|(a, c)| a == *c).count();
                    *b = b.chars().skip(n).collect();
                    x.ini += n;
                }
                if x.ini >= x.fin || !p.seguido(x.ini, x.fin) {
                    continue;
                }
                let (ini, fin) = p.tramo(x.ini, x.fin);
                o.push(Aviso { ini, fin, regla: x.regla, mensaje: x.mensaje, propuestas: x.propuestas, escrito: p.letras[x.ini..x.fin].iter().collect() });
            }
            if self.fondo.get() {
                self.hondas.borrow_mut().0.extend(h.frases.iter().map(|(r, muda)| honda(p, &f[r.clone()], muda, self.datos.nombres.as_ref())));
            }
            ing.extend(h.ingles.iter().map(|r| self.en_ingles(p, f, r)));
        }
        if self.guardado.get() > TOPE_TEXTO {
            let mut m = self.parrafos.borrow_mut();
            m.retain(|_, x| x.1 == vuelta);
            self.guardado.set(m.keys().map(|k| k.0.len()).sum());
        }
        o.sort_by_key(|a| a.ini);
        (o, ing)
    }

    fn en_ingles(&self, p: &Parrafo, f: &[Ficha], r: &std::ops::Range<usize>) -> Ingles {
        let lx = &self.datos.lexico;
        let mut l = p.letras[r.clone()].to_vec();
        let mut buenas = vec![];
        for (i, x) in f.iter().enumerate().filter(|(_, x)| r.contains(&x.ini)) {
            let b = x.txt.to_lowercase();
            let etiqueta = i > 0 && matches!(f[i - 1].txt.as_str(), "@" | "#" | "/" | "\\") && !x.sep;
            if x.tipo == Tipo::Intocable && (sin_cifra(&x.txt).is_empty() || self.ajustes.propias.contains(&b)) || etiqueta {
                l[x.ini - r.start..x.fin - r.start].fill(crate::texto::HUECO);
            } else if x.palabra() && x.txt != "I" && (self.ajustes.propias.contains(&b) || (empieza_mayuscula(&x.txt) || !b.is_ascii()) && (lx.busca(&x.txt).is_some() || lx.busca(&b).is_some())) && !buenas.contains(&x.txt) {
                buenas.push(x.txt.clone());
            }
            // «recieve-check»: el otro motor mira las dos mitades por separado.
            if x.palabra() && x.txt.contains('-') {
                buenas.extend(x.txt.split('-').filter(|m| self.ajustes.propias.contains(&m.to_lowercase())).map(String::from));
            }
        }
        Ingles { texto: l.into_iter().collect(), sitios: r.clone().map(|i| p.sitio(i)).collect(), buenas }
    }

    /// Si el texto está en español (o es demasiado corto para saberlo) y si lleva también inglés. Los párrafos en inglés se revisan aparte; si son más que los españoles, lo que no esté claro se deja en paz.
    fn lengua_del_texto(&self, fs: &[Vec<Ficha>], tira: i8) -> (bool, bool) {
        let (mut e, mut a, mut ing) = (0, 0, 0);
        for f in fs {
            if self.datos.idiomas.as_ref().is_some_and(|d| decide(d.frase(f), f32::from(tira)) == Some(true)) {
                ing += marcas(f).1.max(1);
                continue;
            }
            let (x, y) = marcas(f);
            e += x;
            a += y;
        }
        let ajeno = a > e + e / 5;
        (!ajeno && (ing == 0 || e > ing), !ajeno && ing > 0)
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
        let lx = &self.datos.lexico;
        let mut p = self.de_aqui(propone(lx, w, 6));
        // «Pensas» es «pensás» sin tilde: donde no hay «vos», «piensas».
        if self.ajustes.variedad.tutea() && !self.vosea.get() && let Some(vos) = crate::letras::con_tilde(w).find(|x| de_vos(lx, x).is_some()) {
            let aqui = sin_vos(lx, &vos, self.ajustes.variedad);
            p.retain(|x| x.palabra != vos && !aqui.contains(&x.palabra));
            let nota = p.first().map_or(0.0, |x| x.nota) - 0.01;
            p.splice(0..0, aqui.into_iter().map(|x| Propuesta { frec: lx.busca(&x).map_or(0, |e| e.frec), palabra: x, coste: 0.36, nota }));
        }
        let p = Rc::new(p);
        let mut m = self.propuestas.borrow_mut();
        if m.len() > TOPE * 4 {
            m.clear();
        }
        m.insert(w.into(), p.clone());
        p
    }

    /// Pone delante lo que se dice en la variedad elegida: «tenes» es «tienes» en España y «tenés» en Argentina.
    fn de_aqui(&self, mut p: Vec<Propuesta>) -> Vec<Propuesta> {
        let lx = &self.datos.lexico;
        let v = self.ajustes.variedad;
        for x in &mut p {
            let b = x.palabra.to_lowercase();
            if de_vos(lx, &b).is_some() {
                x.nota += if v == Variedad::Plata || self.vosea.get() { -0.25 } else if v.tutea() { 0.6 } else { 0.0 };
            } else if v != Variedad::Espana && (b.ends_with("áis") || b.ends_with("éis")) && lx.clase(&b).is_some_and(|c| c.verbo > 0) {
                x.nota += 0.6;
            }
        }
        p.sort_by(|a, b| a.nota.total_cmp(&b.nota));
        p
    }

    /// Una forma que se usa en otros países y no en el elegido.
    fn de_fuera(&self, t: &str, b: &str) -> Option<(String, Vec<String>)> {
        let v = self.ajustes.variedad;
        if let Some(w) = v.propia(b) {
            return Some((format!("En {} se escribe «{w}».", v.donde()), vec![como(t, w)]));
        }
        // «Tomás» y «Pará» son también nombres.
        if !v.tutea() || self.vosea.get() || self.datos.lexico.busca(&mayuscula(b)).is_some() {
            return None;
        }
        let s = sin_vos(&self.datos.lexico, b, v);
        (!s.is_empty()).then(|| (format!("«{t}» es la forma de «vos», que en {} no se usa.", v.donde()), s.iter().map(|w| como(t, w)).collect()))
    }

    fn lejanas(&self, w: &str) -> Rc<Vec<Propuesta>> {
        let mut m = self.lejanas.borrow_mut();
        if m.len() > TOPE * 4 {
            m.clear();
        }
        m.entry(w.into()).or_insert_with(|| Rc::new(self.de_aqui(lejanas(&self.datos.lexico, w, 6)))).clone()
    }

    /// Una cifra que se ha colado en una palabra corriente.
    fn cifra_dentro(&self, x: &Ficha) -> Option<Hallazgo> {
        if x.tipo != Tipo::Intocable || self.ajustes.propias.contains(&x.txt.to_lowercase()) {
            return None;
        }
        let lx = &self.datos.lexico;
        let frec = |w: &str| lx.busca(&w.to_lowercase()).map_or(0, |e| e.frec);
        let mut p: Vec<(u8, String)> = sin_cifra(&x.txt)
            .into_iter()
            .filter_map(|w| {
                let b = w.to_lowercase();
                match lx.busca(&b) {
                    Some(e) if e.frec >= 5 && !matches!(e.origen, Origen::Vista | Origen::Nombre) => Some(w),
                    _ => self.falta_segura(&b).filter(|s| lx.busca(s).is_some_and(|e| e.frec >= 5)).map(|s| como(&w, &s)),
                }
                // En «proble4ma» la cifra sobra; en «vide0s» ocupa el sitio de una letra: va delante lo más corriente.
                .map(|w| (frec(&w), w))
            })
            .collect();
        p.sort_by_key(|x| std::cmp::Reverse(x.0));
        let mut p: Vec<String> = p.into_iter().map(|x| x.1).collect();
        p.dedup();
        p.truncate(3);
        (!p.is_empty()).then(|| Hallazgo { ini: x.ini, fin: x.fin, regla: PALABRA, mensaje: "Se ha colado una cifra en la palabra.".into(), propuestas: p })
    }

    /// «¿Qué tal? the meeting is at noon»: dos frases de lengua distinta, aunque la segunda empiece en minúscula.
    fn separa_lenguas(&self, f: &[Ficha], fr: Vec<std::ops::Range<usize>>) -> Vec<std::ops::Range<usize>> {
        let Some(d) = &self.datos.idiomas else { return fr };
        let mut o = vec![];
        for r in fr {
            let cortes = r.clone().filter(|&i| matches!(f[i].txt.as_str(), "." | "…" | "..." | "?" | "!") && i + 1 < r.end && f[i + 1].palabra() && f[i + 1].sep && !(i > r.start && f[i - 1].palabra() && f[i].es(".") && es_abreviatura(&f[i - 1].txt)));
            let mut ini = r.start;
            let mut trozos = vec![];
            for i in cortes.map(|i| i + 1).chain([r.end]) {
                trozos.push((ini..i, decide(d.frase(&f[ini..i]), 0.0)));
                ini = i;
            }
            let hay = |l: bool| trozos.iter().any(|t| t.1 == Some(l));
            if !(hay(true) && hay(false)) {
                o.push(r);
                continue;
            }
            // Los de la misma lengua siguen juntos, y lo dudoso va con lo que lo precede.
            let mut antes: Option<bool> = None;
            for (t, l) in trozos {
                match o.last_mut() {
                    Some(u) if u.end == t.start && t.start > r.start && (l.is_none() || antes.is_none() || l == antes) => u.end = t.end,
                    _ => o.push(t),
                }
                antes = l.or(antes);
            }
        }
        o
    }

    fn parrafo(&self, p: &Parrafo, f: &[Ficha], cos: Costumbre, texto_es: bool, mezcla: bool, tira: i8) -> Revisado {
        let lx = &self.datos.lexico;
        let mut muda = vec![false; f.len()];
        let mut o: Vec<Hallazgo> = vec![];
        let fr = self.separa_lenguas(f, frases(f));
        let mut espanolas = vec![];
        // La lengua de cada frase, a la vista de las que la rodean.
        let puntos: Vec<Puntos> = self.datos.idiomas.as_ref().map_or(vec![], |d| fr.iter().map(|r| d.frase(&f[r.clone()])).collect());
        let suma: f32 = puntos.iter().map(|p| p.ventaja(4.0)).sum();
        let lenguas: Vec<Option<bool>> = puntos.iter().map(|p| decide(*p, ((suma - p.ventaja(4.0)) / 2.0 + f32::from(tira)).clamp(-3.0, 3.0))).collect();
        let mut ingles: Vec<std::ops::Range<usize>> = vec![];
        // Las frases inglesas no dicen nada de las demás.
        let en = |k: usize, s: &[Ficha]| lenguas.get(k) == Some(&Some(true)) && s.iter().any(Ficha::palabra) && !con_espanol(s);
        let (pe, pa) = fr.iter().enumerate().filter(|(k, r)| !en(*k, &f[(*r).clone()])).map(|(_, r)| marcas(&f[r.clone()])).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let hay_ingles = (0..fr.len()).any(|k| en(k, &f[fr[k].clone()]));
        let parrafo_es = if pe + pa == 0 { texto_es && !hay_ingles } else { texto_es && pa <= pe + pe / 4 || !texto_es && pe >= 3 && pe > pa * 2 };
        for (k, r) in fr.iter().enumerate() {
            let s = &f[r.clone()];
            if en(k, s) {
                muda[r.clone()].fill(true);
                match ingles.last_mut() {
                    // Dos frases inglesas seguidas van juntas: hay reglas que miran más de una.
                    Some(u) if k > 0 && u.end == f[fr[k - 1].end - 1].fin => u.end = s[s.len() - 1].fin,
                    _ => ingles.push(s[0].ini..s[s.len() - 1].fin),
                }
                continue;
            }
            let (e, a) = marcas(s);
            // Una frase española suelta entre inglés: la tabla de lenguas la reconoce y lleva alguna palabra que solo es española, o lo son todas.
            let parrafo_es = parrafo_es || (tira > 0 || hay_ingles || mezcla)
                && (lenguas.get(k) == Some(&Some(false)) && con_espanol(s) || a == 0 && puntos.get(k).is_some_and(|p| p.es > p.en + 5.0) && self.solo_espanolas(s));
            let n = s.iter().filter(|x| x.palabra()).count();
            let raras = s.iter().filter(|x| x.palabra() && self.rara(&x.txt)).count();
            let es = if e == 0 && a == 0 { parrafo_es && (n == 1 || raras * 2 < n || n < 4 && raras * 2 == n) } else { a <= e + usize::from(parrafo_es && e > 2) && (parrafo_es || e >= 3 && a == 0) && !(raras * 3 > n * 2 && e < 2) };
            // Tantas faltas que casi nada se reconoce: si las letras son las del español y no hay ninguna palabra ajena, es español.
            let es = es
                // «Nos falta dos sillas»: «nos» y «dos» también son portuguesas, pero todas las palabras son españolas.
                || (1..3).contains(&a) && e <= 2 && texto_es && n > 3 && raras == 0 && empieza_mayuscula(&s[0].txt) && matches!(s[s.len() - 1].txt.as_str(), "." | "!" | "?") && lenguas.get(k) != Some(&Some(true)) && !s.iter().skip(1).any(|x| empieza_mayuscula(&x.txt))
                || a == 0 && parrafo_es && n > 2 && (lenguas.get(k) == Some(&Some(false))
                    // O si casi todo lo que no se conoce tiene un arreglo claro y ninguna lengua gana de largo.
                    || puntos.get(k).is_some_and(|p| p.es + 1.0 > p.en.max(p.otra - 1.5)) && s.iter().filter(|x| x.palabra() && self.rara(&x.txt) && !self.arreglo_claro(&x.txt)).count() * 4 <= n);
            for i in r.clone() {
                muda[i] = !es || !f[i].palabra();
            }
            if es {
                espanolas.push(r.clone());
            }
            // Un trozo en otra lengua dentro de la frase: tres palabras seguidas que no son españolas, o dos y una muy corriente ajena.
            let w: Vec<usize> = r.clone().filter(|i| f[*i].palabra()).collect();
            let mut i = 0;
            while i < w.len() {
                let mut j = i;
                let mut aj = 0;
                // «Las redes an democratisado»: ese «an» es «han». «Has volvido»: ese «has» es nuestro.
                let an = |j: usize| matches!(f[w[j]].txt.to_lowercase().as_str(), "an" | "has") && w.get(j + 1).is_some_and(|q| f[*q].txt.ends_with("ado") || f[*q].txt.ends_with("ido"));
                while j < w.len() && (self.rara(&f[w[j]].txt) || ajena(&f[w[j]].txt)) {
                    aj += usize::from(ajena(&f[w[j]].txt) && !an(j));
                    j += 1;
                }
                let suena = || j - i < 7 && self.datos.idiomas.as_ref().is_some_and(|d| decide(d.frase(&f[w[i]..=w[j - 1]]), 0.0) == Some(false));
                if j - i >= 2 && aj > 0 || j - i >= 4 && !suena() {
                    for k in &w[i..j] {
                        muda[*k] = true;
                    }
                }
                i = j.max(i + 1);
            }
        }
        self.citas(f, &mut muda);
        let espanol_dudoso = espanolas.is_empty();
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
        for i in espanolas.into_iter().flatten() {
            let pegada = |x: &Ficha| hueco(x) || matches!(x.txt.as_str(), "@" | "#" | "/" | "\\");
            // Entre palabras que no se miran, como las de una cita en otra lengua, tampoco se mira.
            let calla = |j: usize| f[j].palabra() && (muda[j] || ajena(&f[j].txt) && self.rara(&f[j].txt));
            if i > 0 && (!f[i].sep && pegada(&f[i - 1]) || calla(i - 1)) || i + 1 < f.len() && (!f[i + 1].sep && pegada(&f[i + 1]) || calla(i + 1)) {
                continue;
            }
            o.extend(self.cifra_dentro(&f[i]));
        }
        let corte = |i: usize| i > 0 && p.salto_entre(f[i - 1].fin, f[i].ini);
        let incisos = self.patrones.as_ref().map_or(vec![], |pt| crate::dialogo::incisos(lx, pt, &p.letras, f, corte, self.dialogos.get()));
        for r in &fr {
            if muda[r.clone()].iter().all(|m| *m) {
                continue;
            }
            let dentro: Vec<&(std::ops::Range<usize>, bool)> = incisos.iter().filter(|(x, _)| r.start < x.start && x.end < r.end).collect();
            if dentro.is_empty() {
                self.frase(p, &f[r.clone()], &muda[r.clone()], cos, &mut o);
                continue;
            }
            // «—La casa —dijo Ana— es bonita»: lo que dice el personaje se lee entero, y lo que dice el narrador, aparte.
            let (mut g, mut m) = (vec![], vec![]);
            for i in r.clone() {
                match dentro.iter().find(|(x, _)| x.contains(&i)) {
                    None => {
                        g.push(f[i].clone());
                        m.push(muda[i]);
                    }
                    Some((x, true)) if x.start == i => {
                        g.push(Ficha { txt: ",".into(), tipo: Tipo::Signo, ..f[i].clone() });
                        m.push(true);
                    }
                    _ => {}
                }
            }
            let mut junto = vec![];
            self.frase(p, &g, &m, cos, &mut junto);
            // «—Se acabó —dijo Ana— Primero, el dinero»: ahí falta el punto, no sobra la mayúscula.
            junto.retain(|h| !dentro.iter().any(|(x, _)| h.ini < f[x.end - 1].fin && f[x.start].ini < h.fin || h.regla == "mayuscula-sobra" && h.ini == f[x.end].ini));
            o.append(&mut junto);
            for (x, _) in dentro {
                self.frase(p, &f[x.clone()], &muda[x.clone()], cos, &mut o);
            }
        }
        o.extend(reglas::puntuacion(&p.letras, f, &muda));
        norma::signos(&p.letras, f, &muda, &fr, &mut o);
        if let Some(pt) = &self.patrones {
            crate::dialogo::mira(lx, pt, &p.letras, f, &muda, p.sitio_en, corte, self.dialogos.get(), self.fondo.get(), &mut o);
        }
        crate::remate::mira(lx, p, f, &muda, fr.last(), fr.len(), self.fondo.get(), &mut o);
        // Lo que ya mira el otro motor no se señala dos veces.
        o.retain(|h| !ingles.iter().any(|r| h.ini < r.end && r.start < h.fin));
        for h in &mut o {
            let mut ya: Vec<String> = vec![];
            let mut ps = std::mem::take(&mut h.propuestas);
            if self.ajustes.variedad.tutea() && !self.vosea.get() && let Some(i) = ps.iter().position(|w| de_vos(lx, &w.to_lowercase()).is_some()) {
                // «Podes»: donde no hay «vos», es «puedes» o «podéis».
                let vos = ps.remove(i);
                let aqui: Vec<String> = sin_vos(lx, &vos.to_lowercase(), self.ajustes.variedad).iter().map(|w| como(&vos, w)).collect();
                ps.splice(0..0, aqui);
            }
            for w in ps {
                let w = self.ajustes.variedad.propia(&w.to_lowercase()).map_or(w.clone(), |b| como(&w, b));
                if !ya.contains(&w) {
                    ya.push(w);
                }
            }
            h.propuestas = ya;
        }
        let mut o = self.ordena(o);
        if !espanol_dudoso {
            let mut r = mensajes::mira(f, &muda, lx);
            r.retain(|r| !self.ajustes.apagadas.contains(r.regla) && !ingles.iter().any(|i| r.ini < i.end && i.start < r.hasta));
            mensajes::suma(&mut o, r, &p.letras);
        }
        for h in comillas::mira(&p.letras, f, &muda, &fr, self.ajustes.inglesas, |r| self.ajustes.apagadas.contains(r)) {
            if !o.iter().any(|x| h.ini < x.fin && x.ini < h.fin) {
                o.push(h);
            }
        }
        o.sort_by_key(|h| h.ini);
        let frases = fr.into_iter().filter(|r| r.clone().any(|i| !muda[i])).map(|r| (r.clone(), muda[r].to_vec())).collect();
        Revisado { avisos: o, ingles, frases }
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
            LOCUCION | PEGADAS | TILDE_CONTEXTO | MODO => 0,
            // Un nombre de varias palabras manda sobre lo que se diga de cada una.
            NOMBRE => -1,
            PALABRA | TILDE => 1,
            PARECIDA => 2,
            HABER | DEQUE | REPETIDA | CONTRACCION => 3,
            // Antes que la concordancia: en «si estas enfermo» no hay artículo que corregir.
            PATRON_TILDE | DIALOGO => 4,
            APERTURA => 9,
            PUNTO_FINAL => 10,
            ABREVIATURA => -1,
            MAYUSCULA_SOBRA => 6,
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

    /// Si todas las palabras de una propuesta existen: las reglas de LanguageTool componen algunas a ciegas («sushablantes»).
    fn existe(&self, p: &Patrones, t: &str) -> bool {
        let lx = &self.datos.lexico;
        fichas(&t.chars().collect::<Vec<_>>()).iter().filter(|f| f.txt.contains(char::is_alphabetic)).all(|f| {
            let b = f.txt.to_lowercase();
            f.palabra() && (f.txt.chars().count() < 2 || es_sigla(&f.txt) || lx.busca(&b).is_some_and(|e| e.origen != Origen::Vista) || lx.busca(&f.txt).is_some() || p.conoce(&f.txt) || p.conoce(&b) || p.conoce(&mayuscula(&b)) || derivada(lx, &b))
        })
    }

    /// La palabra que se quiso escribir está muy cerca y es muy corriente.
    fn arreglo_claro(&self, w: &str) -> bool {
        self.propuestas(&w.to_lowercase()).first().is_some_and(|p| p.coste <= w.chars().count() as f32 * 0.12 && p.frec >= 8 && !p.palabra.contains(' '))
    }

    /// Palabra que no parece española, sin contar los nombres propios.
    fn rara(&self, w: &str) -> bool {
        !empieza_mayuscula(w) && self.datos.lexico.busca(w).is_none_or(|e| e.origen == Origen::Vista) && self.falta_segura(w).is_none() && !derivada(&self.datos.lexico, w)
    }

    /// Tres palabras o más, y todas españolas, aunque estén mal escritas: «Mañana voi alli».
    fn solo_espanolas(&self, f: &[Ficha]) -> bool {
        let w: Vec<&Ficha> = f.iter().filter(|x| x.palabra()).collect();
        w.len() > 2 && w.iter().all(|x| {
            let b = x.txt.to_lowercase();
            !self.rara(&b) || self.propuestas(&b).first().is_some_and(|p| p.coste <= 0.5 && p.frec >= 8)
        })
    }

    fn frase(&self, p: &Parrafo, f: &[Ficha], muda: &[bool], cos: Costumbre, o: &mut Vec<Hallazgo>) {
        let lx = &self.datos.lexico;
        let b: Vec<String> = f.iter().map(|x| x.txt.to_lowercase()).collect();
        let x = Frase { lx, f, b, muda: muda.to_vec() };
        // Las formas recomendadas mandan sobre lo demás; las dudosas, solo donde nadie dice nada.
        let mut formas = crate::formas::mira(&x, |w| self.ajustes.propias.contains(w));
        formas.retain(|h| (h.firme || self.fondo.get()) && !self.ajustes.apagadas.contains(h.aviso.regla) && !(h.cruda && p.en_cursiva(h.aviso.ini)));
        let (firmes, dudosas): (Vec<_>, Vec<_>) = formas.into_iter().partition(|h| h.firme);
        let mut fijas = reglas::frase(&x);
        // Las que necesitan saber de qué palabra viene cada forma. Donde dicen algo, mandan.
        let mut mias = vec![];
        if let Some(p) = &self.patrones && !f.iter().any(|x| x.palabra() && es_sigla(&x.txt) && x.fin - x.ini > 5) {
            mias = concuerda::frase(&x, p, &self.memoria, self.fondo.get(), &mut fijas);
            mias.retain(|h| !self.ajustes.apagadas.contains(h.regla));
        }
        let pisa = |h: &Hallazgo| mias.iter().any(|m| m.ini < h.fin && h.ini < m.fin);
        fijas.retain(|h| !pisa(h));
        fijas.extend(mias.iter().cloned());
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
        // «Los ultimos decadas»: la propuesta ya lleva la tilde.
        o.retain(|h| h.regla != TILDE || !mias.iter().any(|m| m.ini <= h.ini && h.fin <= m.fin && m.fin - m.ini > h.fin - h.ini && m.propuestas.first().is_some_and(|p| crate::letras::lleva_tilde(p))));
        o.extend(fijas);
        if !grita && let Some(n) = &self.datos.nombres {
            n.frase(self.fondo.get(), lx, f, muda, |w| self.ajustes.propias.contains(w) || crate::vocabulario::sabida(w), o);
        }
        if !grita && let Some(p) = &self.patrones {
            o.extend(p.frase(f, muda, |h| {
                for w in &mut h.propuestas {
                    dobla_erre(lx, w);
                }
                h.propuestas.retain(|w| self.existe(p, w));
                // «El uso horario del gimnasio»: cuándo se usa, no el huso.
                if h.propuestas.first().is_some_and(|w| w == "huso") && f.iter().position(|x| x.ini == h.ini).and_then(|q| f.get(q + 2)).is_some_and(|x| x.es("del") || x.es("de") || x.es("para")) {
                    return false;
                }
                !h.propuestas.is_empty() && !self.ajustes.apagadas.contains(h.regla) && !pisa(h)
            }));
        }
        let libre = |h: &Hallazgo, l: &[Hallazgo]| !l.iter().any(|m| m.ini < h.fin && h.ini < m.fin);
        let firmes: Vec<Hallazgo> = firmes.into_iter().map(|h| h.aviso).collect();
        o.retain(|h| libre(h, &firmes));
        o.extend(firmes.into_iter().filter(|h| !h.propuestas.is_empty()));
        o.retain(|h| !h.propuestas.is_empty() || !dudosas.iter().any(|d| d.aviso.ini == h.ini && d.aviso.fin == h.fin));
        let dudosas: Vec<Hallazgo> = dudosas.into_iter().map(|h| h.aviso).filter(|h| libre(h, o)).collect();
        o.extend(dudosas);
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
        const INTERROGA: [&str; 13] = ["qué", "quién", "quiénes", "cómo", "cuándo", "dónde", "cuál", "cuáles", "cuánto", "cuánta", "cuántos", "cuántas", "por qué"];
        let dos = match (u.escrita.as_str(), bien.as_str()) {
            // «…quién lo castró ni cuándo, si fue decisión de un amo»: otra pregunta de la misma lista.
            ("si", "sí") if self.fondo.get() && matches!(ant, "," | ";" | "ni" | "y" | "o" | "tampoco") && (0..u.en).any(|k| INTERROGA.contains(&x.t(k))) && x.palabra(u.en + 1) => return,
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
            ("callaron" | "callaba" | "callaban", _) if !igual => return,
            // «Acabó de llegar hace un minuto».
            ("acabó", "acabo") if sig == "de" => return,
            ("huso" | "husos" | "maza" | "mazas" | "caza" | "cazas" | "yerro" | "yerros" | "honda" | "hondas" | "ah", b) if !igual || b.is_empty() => return,
            // Una palabra sola entre comillas o paréntesis se está nombrando, no usando.
            _ if matches!(ant, "\"" | "“" | "«" | "(" | "'" | "‘") && matches!(sig, "\"" | "”" | "»" | ")" | "'" | "’") => return,
            // «Ola de calor», «la función de echo».
            ("ola", _) if matches!(sig, "de" | "del") && !matches!(x.t(u.en + 2), "nuevo" | "parte") => return,
            ("echo", "hecho") if ant == "de" => return,
            // El sobretodo que abriga.
            ("sobretodo", _) if matches!(ant, "un" | "el" | "su" | "mi" | "tu" | "del" | "al" | "este" | "ese" | "con") => return,
            ("super", _) => return,
            // «No halla sitio»: sin un «que» delante es «hallar».
            ("halla" | "hallan", _) if ant == "no" && !(0..u.en).any(|k| matches!(x.t(k), "que" | "ojalá" | "quizá" | "quizás" | "cuando" | "aunque")) => return,
            // «En cuanto la termine, te llamaré»: con un futuro cerca, es subjuntivo.
            (e, b) if e.len() > 4 && e.ends_with('e') && b.ends_with('é') && (1..4).any(|d| u.en >= d && matches!(x.t(u.en - d), "cuanto" | "cuando")) && (0..x.f.len()).any(|k| ["aré", "eré", "iré", "dré", "ará", "erá", "irá", "drá", "remos", "rán", "rás"].iter().any(|f| x.t(k).ends_with(f))) => return,
            // «Una cara tan seria», «espera que te arreglo eso».
            ("seria" | "serias", _) if matches!(ant, "tan" | "muy" | "más" | "menos") => return,
            (e, b) if e.ends_with('o') && b.ends_with('ó') && u.en > 1 && (1..4).any(|d| u.en >= d && matches!(x.t(u.en - d), "espera" | "espérate" | "esperad" | "espere")) => return,
            // «Practico yoga», «Trabajo en Lima»: al empezar, tanto puede hablar uno de sí mismo como de otro.
            (e, b) if ant.is_empty() && e.ends_with('o') && b.ends_with('ó') => 1.5,
            // «No logro dormir»: igual que al empezar.
            (e, b) if ant == "no" && u.en == 1 && e.ends_with('o') && b.ends_with('ó') && ["ar", "er", "ir"].iter().any(|f| sig.ends_with(f)) => return,
            // «Se calló» y «se cayó», «ay de mí»: valen las dos.
            ("calló", _) if ant == "se" && !matches!(sig, "de" | "al" | "del" | "por" | "en") => return,
            ("ay", _) if sig == "de" => return,
            // «Las llaves del coche estaban perdidas».
            ("perdida" | "perdidas", _) if x.c(u.en.wrapping_sub(1)).is_some_and(|c| c.verbo == 2) && (ant.starts_with("est") || ant.starts_with("qued") || ant.starts_with("and") || ant.starts_with("parec") || matches!(ant, "es" | "son" | "era" | "eran" | "fue" | "fueron" | "sigue" | "siguen" | "seguía" | "seguían")) => return,
            // «No había qué comer», «no tengo dónde ir».
            ("qué" | "quién" | "cómo" | "dónde" | "cuándo", _) if ["ar", "er", "ir"].iter().any(|f| sig.ends_with(f)) => return,
            // «Dime cuanto te apetezca», «haz como quieras»: con subjuntivo es «todo lo que», no una pregunta.
            ("cuanto" | "cuanta" | "cuantos" | "cuantas" | "como" | "cuando" | "donde", _) if (1..4).map(|k| u.en + k).take_while(|k| x.palabra(*k)).find_map(|k| x.c(k).filter(|c| c.verbo > 0)).is_some_and(|c| c.tiene("VSPr")) => return,
            // «¿Que qué quiero?»
            ("que", _) if lleva_tilde(sig) && matches!(sin_tilde(sig).as_str(), "que" | "quien" | "como" | "cuando" | "donde" | "cual" | "cuanto") => return,
            // «Me caso», «me retiro»: con «me», la primera persona es lo esperable.
            (e, b) if ant == "me" && e.ends_with('o') && b.ends_with('ó') => 2.0,
            // «Yo se levanto»: lo que sobra es el «se».
            (e, b) if u.en > 1 && matches!(ant, "se" | "me") && x.t(u.en - 2) == "yo" && e.ends_with('o') && b.ends_with('ó') => return,
            // «Os llevo a los dos»: a vosotros os habla alguien.
            (e, b) if ant == "os" && e.ends_with('o') && b.ends_with('ó') => return,
            // «El cuchillo con el que corto el pan»: puede hablar uno de sí mismo.
            (e, b) if ant == "que" && e.ends_with('o') && b.ends_with('ó') && u.en > 2 && matches!(x.t(u.en - 2), "el" | "la" | "los" | "las") && matches!(x.t(u.en - 3), "con" | "en" | "de" | "por" | "para" | "a") => return,
            ("tan bien", _) => 4.0,
            _ => 0.0,
        };
        // «Tan bien», «por que»: quien escribe dos palabras rara vez quería una.
        let suelta = dos + if u.escrita.contains(' ') && !bien.contains(' ') { 2.0 } else { 0.0 };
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
        // A fondo basta con que gane por algo, y se dice que es dudoso. La tilde de «quién» o «cuándo» casi nadie la pone por descuido: ahí se exige lo mismo que al escribir.
        let umbral = if self.fondo.get() && interroga == 0.0 && !(u.escrita.ends_with(['é', 'ó']) && u.ancho == 1 && u.escrita.chars().count() > 3) { umbral.min(if igual && !lleva_tilde(&u.escrita) { 0.4 } else { 1.5 }) } else { umbral };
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
            // Con letras que no son españolas solo se señala lo imposible, no una palabra de otra lengua.
            if t == b && !entre_comillas(x, i) && imposibles(b) > 1 {
                pon(PALABRA, format!("«{t}» no está en el diccionario."), vec![]);
            }
            return;
        }
        // Un mensaje de una sola palabra no dice en qué lengua está: «hello» no es «ello».
        if x.b.len() == 1 && matches!(b, "hello" | "hey" | "hi" | "bye" | "thanks" | "thank" | "please" | "sorry" | "yes" | "yeah" | "okay" | "wow" | "nice" | "cool" | "great" | "sure" | "maybe" | "nothing" | "why" | "what" | "who" | "where" | "when" | "how" | "good" | "morning" | "night" | "welcome" | "love" | "done" | "right" | "exactly" | "agreed" | "congrats" | "congratulations" | "hiya" | "lol") {
            return;
        }
        // Partículas de nombres extranjeros: «Andrea della Valle», «Van der Meer», «drag queen».
        if matches!(b, "della" | "dello" | "delle" | "degli" | "dei" | "der" | "den" | "queen" | "mater") {
            return;
        }
        if self.ajustes.variedad.admite(b) || crate::vocabulario::sabida(b) {
            return;
        }
        let hay = lx.busca(b);
        let inicial = empieza_mayuscula(t);
        let sigla = es_sigla(t);
        // Con mayúscula en medio de la frase puede ser un apellido.
        if (!inicial || i == 0) && !sigla && !self.ajustes.apagadas.contains(PATRON_ORTOGRAFIA) && let Some(m) = self.patrones.as_ref().and_then(|p| p.mala(b)) {
            pon(PATRON_ORTOGRAFIA, format!("«{t}» no es la forma correcta."), m.iter().map(|w| como(t, w)).collect());
            return;
        }
        if sigla || grita {
            // En mayúsculas solo se dice que falta la tilde cuando no hay duda.
            if n > 3 && let Some(s) = self.falta_segura(b).filter(|s| lx.busca(s).is_some_and(|e| e.frec >= 8)) && lx.busca(t).is_none() {
                pon(TILDE, "Las mayúsculas también llevan tilde.".into(), vec![como(t, &s)]);
            }
            return;
        }
        if let Some(e) = hay.filter(|e| e.origen != Origen::Nombre) {
            if !self.nombre_en_minuscula(t, b, Some(e), &mut pon)
                && (!inicial || i == 0 || x.f[..i].iter().all(|f| f.tipo == Tipo::Signo))
                && !entre_comillas(x, i)
                && let Some((m, s)) = self.de_fuera(t, b)
            {
                pon(VARIEDAD, m, s);
                return;
            }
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
        // «Adecua» y «adecúa», «afrodisiaco» y «afrodisíaco»: valen las dos. «Treintaiuno» también, y otra regla dice cuál se prefiere.
        if crate::numeros::junto(b).is_some() || doble_acento(b, |w| lx.busca(w).is_some()) {
            return;
        }
        // «Nos las habemos con» viene de «habérselas».
        if b == "habemos" && i > 1 && x.t(i - 2) == "nos" && matches!(x.t(i - 1), "las" | "los" | "la" | "lo") {
            return;
        }
        if let Some(s) = self.falta_segura(b) {
            // «Rue» no es «rúe»: una forma corta y rarísima no se propone.
            if n > 4 || lx.busca(&s).is_some_and(|e| e.frec >= 6) {
                pon(TILDE, "Le falta la tilde.".into(), vec![como(t, &s)]);
            }
            return;
        }
        // Con la lista de palabras raras se sabe si alguien la escribe alguna vez.
        let nadie = self.datos.raras.as_ref().is_some_and(|r| !r.tiene(b) && !r.tiene(t));
        // «Nesecito» parece un diminutivo y «agas» está en los diccionarios grandes, pero nadie las escribe queriendo.
        let clara = |tope: f32, frec: u8| nadie && self.propuestas(b).first().is_some_and(|p| p.coste <= tope && p.frec >= frec && !p.palabra.contains(' '));
        if !clara(0.75, 7) && derivada(lx, b) || estirada(b) {
            // Sin vocales suele ser una abreviatura; si es larga y nada encaja, son teclas al azar.
            let distintas = b.chars().collect::<std::collections::HashSet<_>>().len();
            if n > 5 && distintas > 4 && !b.chars().any(|c| "aeiouáéíóúüy".contains(c)) && t == b && !entre_comillas(x, i) && imposibles(b) > 2 {
                pon(PALABRA, format!("«{t}» no está en el diccionario."), vec![]);
            }
            return;
        }
        // Lo que recoge el diccionario de LanguageTool se da por bueno, salvo que la misma palabra con otra tilde esté en el nuestro.
        if !clara(0.35, 4) && self.patrones.as_ref().is_some_and(|p| p.conoce(b)) && !crate::letras::con_tilde(&sin_tilde(b)).chain([sin_tilde(b)]).any(|w| w != b && lx.busca(&w).is_some_and(|e| e.origen != Origen::Nombre)) {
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
        let lejos = |pon: &mut dyn FnMut(&'static str, String, Vec<String>)| {
            // Al empezar la frase la mayúscula no dice nada, pero puede ser un apellido: hay que estar más seguro.
            if t != b && !(inicial && nadie && n > 6) || n < 5 || entre_comillas(x, i) && n < 7 {
                return;
            }
            // Lo que alguien usa solo se señala si no puede ser una palabra: «mariccaonç».
            let imposible = imposibles(b) > 1;
            if nadie || imposible && !entre_comillas(x, i) {
                // Lo que queda demasiado lejos no se ofrece: distraería más de lo que ayuda.
                let s: Vec<Propuesta> = self.lejanas(b).iter().filter(|p| p.coste <= (n as f32 * 0.2).max(1.2)).cloned().collect();
                // Una palabra corta que nadie conoce suele ser una abreviatura o una voz de la calle.
                let clara = s.first().is_some_and(|p| p.coste <= n as f32 * 0.13 && p.frec >= 6 || p.frec >= 9);
                let nueva = nueva(lx, b);
                if inicial && !((clara && s[0].coste <= n as f32 * 0.1 && s[0].frec >= 8 || n > 12 && !s.is_empty()) && !nueva && !forastera(b) || self.fondo.get() && !s.is_empty()) {
                    return;
                }
                if self.fondo.get() || clara && (!nueva || s[0].coste <= n as f32 * 0.1) || imposible || n > 5 && !s.is_empty() && !(nueva || forastera(b)) {
                    pon(PALABRA, format!("«{t}» no está en el diccionario."), s.iter().take(4).map(|p| como(t, &p.palabra)).collect());
                }
            }
        };
        // Una palabra rara que se ha visto varias veces no es una errata de otra que se le parece: «notte» no es «norte».
        if !nadie && self.datos.raras.is_some() && t == b && p.first().is_none_or(|p| p.coste > 0.5) {
            return lejos(&mut pon);
        }
        let Some(una) = p.first() else { return lejos(&mut pon) };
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
            return lejos(&mut pon);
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

/// Si una frase que suena a inglés tiene más palabras muy corrientes del español que del inglés: «No me gusta el marketing online».
fn con_espanol(f: &[Ficha]) -> bool {
    let (mut es, mut en) = (0, 0);
    for x in f.iter().filter(|x| x.palabra()) {
        let b = x.txt.to_lowercase();
        // Las que son de las dos lenguas no cuentan.
        if matches!(b.as_str(), "no" | "me" | "he" | "a" | "son" | "ha") {
            continue;
        }
        es += usize::from(ESPANOL.split(' ').any(|y| y == b));
        en += usize::from(b == "i" || AJENAS[0].split(' ').any(|y| y == b));
    }
    es > en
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

/// Una palabra que abre unas comillas o un paréntesis suele estar ahí por ser rara.
fn entre_comillas(x: &Frase, i: usize) -> bool {
    i > 0 && matches!(x.f[i - 1].txt.as_str(), "«" | "“" | "‘" | "\"" | "'" | "(" | "/" | "⟨" | "[")
}

/// «Pro ruso» junto es «prorruso»: entre vocales la erre se dobla.
fn dobla_erre(lx: &Lexico, w: &mut String) {
    let b = w.to_lowercase();
    let corte = ["pro", "anti", "auto", "contra", "semi", "ultra", "neo", "multi", "mini", "micro", "extra", "infra", "pre"].iter().find(|p| b.strip_prefix(**p).is_some_and(|r| r.len() > 4 && r.starts_with('r') && !r.starts_with("rr") && lx.busca(r).is_some()));
    if let Some(p) = corte && lx.busca(&b).is_none_or(|e| e.frec == 0) {
        w.insert(p.len(), 'r');
    }
}

/// Risas y letras alargadas: jajaja, holaaa, siii.
fn estirada(b: &str) -> bool {
    let c: Vec<char> = b.chars().collect();
    c.windows(3).any(|v| v[0] == v[1] && v[1] == v[2] && !"bcdflpqtvx".contains(v[0])) || c.iter().all(|x| "jae".contains(*x)) || c.iter().all(|x| "jei".contains(*x)) || c.iter().all(|x| "jo".contains(*x)) || c.iter().all(|x| "hm".contains(*x)) || !c.iter().any(|x| "aeiouáéíóúüy".contains(*x))
}

/// Palabras bien formadas que ningún diccionario enumera: casitas, buenísimo, superbién, antigripal.
fn derivada(lx: &Lexico, b: &str) -> bool {
    if crate::vocabulario::sabida(b) {
        return true;
    }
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

/// Tiene pinta de ser de otra lengua: *theologia*, *cruzensis*, *paysager*.
fn forastera(b: &str) -> bool {
    let c: Vec<char> = b.chars().collect();
    let v = |c: char| "aeiouáéíóúü".contains(c);
    b.contains(['k', 'w'])
        || !b.ends_with(['a', 'e', 'o', 'á', 'é', 'í', 'ó', 'ú', 'n', 's', 'r', 'l', 'd', 'z'])
        || ["us", "is", "ii", "ae", "um", "sh", "th", "yl", "ys"].iter().any(|f| b.ends_with(f)) && !b.ends_with("áis") && !b.ends_with("éis")
        || ["th", "ph", "sh", "gh", "ck", "oo", "ee", "aa", "uu", "ae", "sch", "tz", "yn", "yr", "ys"].iter().any(|f| b.contains(f))
        || c.first() == Some(&'s') && c.get(1).is_some_and(|x| !v(*x))
        || c.windows(2).any(|w| w[0] == w[1] && !v(w[0]) && !"lrcn".contains(w[0]))
}

/// Bien formada sobre una palabra conocida, aunque nadie la haya escrito: *adultismo*, *protocristianos*, *objetificación*.
fn nueva(lx: &Lexico, b: &str) -> bool {
    let hay = |w: &str, f: u8| lx.busca(w).is_some_and(|e| matches!(e.origen, Origen::Diccionario | Origen::Unimorph) && e.frec >= f);
    const DELANTE: &str = "a acro aero alo ambi amino angio anti archi auto bi bio cardio centro ciber circun co contra crio cripto cromo cuadri des di dis eco electro endo entre epi equi etno euro ex extra ferro filo fisio fito foto galacto gastro geo gluco hemi hemo hepato hetero hidro hiper hipo histo homo icono in infra inmuno inter intra iso leuco linfo lito macro mal maxi mega meta micro mili mini mono morfo multi nano necro neo neuro no octo oligo omni orto paleo pan para penta peri petro pluri pneumo poli post pre pro proto pseudo psico radio re retro rino semi seudo sobre socio sub super supra tecno tele termo tetra trans tras tri turbo ultra vice xeno zoo";
    let con_r = |r: &str| r.strip_prefix('r').filter(|x| x.starts_with('r')).unwrap_or(r).to_string();
    if DELANTE.split(' ').any(|p| b.strip_prefix(p).is_some_and(|r| r.chars().count() > 4 && (hay(&con_r(r), 3) || derivada(lx, &con_r(r))))) {
        return true;
    }
    // Las de la química y la medicina se forman sin fin: *fenileno*, *leucoencefalopatía*.
    const CIENCIA: &str = "ileno eno ilo ósido asa oide osis itis emia uria algia patía scopia tomía ectomía fobia filia logía grafía metría génico génica cracia plastia terapia ácido amina amida azol oxina micina cilina trofia tróficas plejía stomía";
    let uno = b.strip_suffix('s').unwrap_or(b);
    if b.chars().count() >= 8 && CIENCIA.split(' ').any(|f| b.ends_with(f) || uno.ends_with(f)) {
        return true;
    }
    let s = b.strip_suffix("es").filter(|x| x.ends_with(['n', 'd', 'l', 'r'])).or_else(|| b.strip_suffix('s')).unwrap_or(b);
    const DETRAS: &str = "ismo ista ización izacion izador izadora izar izado izada ificación idad edad able ible ero era ería oso osa ano ana iano iana ino ina eño eña ense al ear eo eada eado aje ivo iva dor dora ción logía lógico lógica grafía metría ésimo ésima ito ita ito iza izo ante iente ico ica";
    DETRAS.split(' ').any(|f| {
        // La tilde del derivado no es la del primitivo: «histón-ica», de «histona».
        s.strip_suffix(f).map(sin_tilde).is_some_and(|r| r.chars().count() > 3 && ["", "a", "o", "e", "ia", "io", "r", "ar", "er", "ir"].iter().any(|v| hay(&format!("{r}{v}"), 3) || crate::letras::con_tilde(&format!("{r}{v}")).any(|t| hay(&t, 5))))
    })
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

/// Las palabras en «-iaco» y los verbos en «-cuar», que admiten dos acentos. Aquí llegan las que no traen tilde.
fn doble_acento(b: &str, existe: impl Fn(&str) -> bool) -> bool {
    ["aco", "aca", "acos", "acas"].iter().any(|f| b.strip_suffix(f).and_then(|r| r.strip_suffix('i')).is_some_and(|r| existe(&format!("{r}í{f}")))) || ["adecu", "licu", "evacu", "colicu", "promiscu"].iter().any(|r| b.strip_prefix(r).is_some_and(|f| matches!(f, "a" | "as" | "an" | "o" | "e" | "es" | "en")))
}
