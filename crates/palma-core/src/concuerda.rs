//! Las reglas que necesitan saber de qué palabra viene cada forma: el sujeto con su verbo y su atributo, «le» y «les», y los modos del verbo.
//! El código es propio; los lemas y las formas salen del diccionario de LanguageTool (`patrones.rs`). Sin él, estas reglas callan.
//! Lo que tiene otra lectura posible solo se dice a fondo, como dudoso.
use crate::avisos::*;
use crate::letras::{empieza_mayuscula, sin_tilde};
use crate::patrones::Patrones;
use crate::reglas::{AMBOS, A_TONICA, DET, Frase, Hallazgo, en};
use crate::texto::Tipo;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

mod articulos;
mod casos;
mod epoca;
mod estilo;
mod lejos;
mod libro;
mod lleva;
mod repaso;
mod mas;
mod patron;
mod rige;
mod usos;
mod verbos;

/// Las formas de cada lema que ya se han buscado.
pub type Memoria = RefCell<HashMap<String, Rc<Vec<(String, String)>>>>;

/// Una lectura de una palabra como verbo conjugado.
#[derive(Clone, Debug)]
struct Verbo {
    lema: String,
    /// `M`, `A` o `S`: corriente, auxiliar o «ser».
    clase: char,
    /// `I`, `S` o `M`.
    modo: char,
    /// `P`, `I`, `F`, `S`, `C`.
    tiempo: char,
    persona: char,
    numero: char,
}

/// Un sujeto: dónde está, su género (si se sabe), su número y su persona.
#[derive(Clone, Debug)]
struct Sujeto {
    fin: usize,
    genero: Option<char>,
    numero: char,
    persona: char,
    /// El lema de su núcleo; vacío si son varios o es un pronombre.
    nucleo: String,
    /// Si lleva detrás «de los niños», «con sus hijos»: el verbo puede ir con eso.
    plural_dentro: bool,
    /// Lleva cualquier complemento: lo que venga detrás con «y» o «que» puede ser suyo o del complemento.
    compl: bool,
    /// Lleva «con sus hijos»: hay quien lo cuenta como si fueran varios.
    con: bool,
    /// El artículo y el nombre no van en el mismo número: manda el verbo.
    choca: bool,
    /// De una sola cosa no hay duda: «la gente», «mi hermano y yo».
    claro: bool,
}

const CLITICOS: &str = "no me te se le les nos os lo la los las";
const ADVERBIOS: &str = "ya nunca siempre también tampoco aún todavía casi apenas solo sólo además realmente hoy ayer ahora aquí allí ahí luego después entonces mucho poco más menos bien";
const GRADO: &str = "muy tan más menos bastante demasiado casi completamente totalmente realmente especialmente siempre también ya aún todavía bien";
/// Donde se rompe la oración: detrás ya no se sabe quién hace qué.
const CORTA: &str = "que qué si cuando cuándo donde dónde como cómo porque aunque mientras quien quién quienes cual cuales cuyo cuya según pues sino o u";
/// Lo que dice cuándo, cuánto o dónde pasa algo no es el sujeto: «los lunes trabaja», «dos kilómetros más allá está».
const TIEMPO: &str = "día vez año mes semana hora minuto segundo rato momento época tarde noche mañana madrugada mediodía lunes martes miércoles jueves viernes sábado domingo verano invierno otoño primavera siglo década temporada kilómetro metro milla paso fin puente navidad vacación instante tiempo vuelta edad ocasión jornada viaje curso trimestre enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre etapa periodo período festivo fecha víspera comienzo principio final lado modo manera forma hecho derecha izquierda euro dólar peso grado quilómetro víspera primero último";
/// Con «de» y un plural, el verbo puede ir en plural: «la mayoría de los niños juegan».
const CUANTIA: &str = "mayoría mitad parte resto serie número grupo montón docena tipo clase par conjunto cantidad centenar decena millar tercio cuarto porcentaje multitud infinidad puñado variedad minoría suma sinfín totalidad legión aluvión ristra exceso sarta oleada batería avalancha montonera puñado banda manada pareja ciento millón variante especie veintena treintena quincena cincuentena gama pandilla manojo combinación";
/// Una sola cosa hecha de muchas personas.
const COLECTIVO: &str = "gente equipo familia público policía gobierno grupo pareja ejército clase comité jurado pueblo orquesta tripulación plantilla empresa profesorado alumnado vecindario juventud";
const PSICO: &str = "gustar encantar faltar doler interesar molestar sobrar quedar importar apetecer preocupar fascinar aburrir asustar divertir agradar emocionar sorprender sentar";
/// Verbos que no llevan complemento directo: en «la gente que vinieron», «la gente» es quien viene.
const SIN_OBJETO: &str = "venir ir vivir trabajar llegar salir entrar estar ser nacer morir viajar volver quedar asistir acudir residir dormir existir participar pasear caer correr";
const COPULA: &str = "ser estar parecer quedar resultar seguir continuar permanecer";
const CASI_COPULA: &str = "salir bajar llegar volver venir ir andar sentir poner mostrar acabar";
/// Adjetivos que también dicen cómo se hace algo, o que no cambian con el sujeto.
const NO_ATRIBUTO: &str = "temprano tarde pronto claro solo sólo igual mejor peor lejos cerca medio todo bastante mucho poco demasiado dicho visto hecho junto rápido fuerte directo justo limpio primero último uno otro cara boca incluso sumo rato cierto mismo propio color fatal bien mal tanto cuanto regular genial harto sito oído sinónimo fruto ejemplo extra alerta aparte vista nada algo contra bajo";
/// Lo que puede ir detrás de un adjetivo que ya ha acabado.
const TRAS_ADJETIVO: &str = "y e o u de del que para por en con desde a al ni pero porque cuando si sin hoy ahora ayer mañana últimamente siempre también hasta tras entre aunque como conmigo contigo";

/// Cómo empiezan las formas de los verbos más irregulares, y de los que se forman con ellos: «mantener», «convenir».
const RAROS: &[(&str, &str)] = &[("ser", "s es er é fu"), ("ir", "v fu i"), ("haber", "h"), ("caber", "cab cup quep"), ("saber", "sab sep sup sé"), ("oler", "ol huel"), ("estar", "est"), ("dar", "d"), ("ver", "v"), ("tener", "ten tien tuv tén"), ("venir", "ven vien vin vén"), ("poner", "pon pus pues pón"), ("poder", "pod pued pud"), ("querer", "quer quier quis"), ("hacer", "hac hag hic hiz har hec haz hará"), ("decir", "dec dic dij dig dir dí"), ("traer", "tra"), ("satisfacer", "satisf"), ("andar", "and"), ("caer", "cae caí cay caig"), ("jugar", "jug jueg"), ("oír", "o"), ("errar", "err yerr")];

/// Los trozos por los que pueden empezar las formas de un lema: «cerrar» → «cer», «cier», «cir».
pub(crate) fn trozos(lema: &str) -> Vec<String> {
    let raro = RAROS.iter().find(|r| r.0 == lema).or_else(|| RAROS.iter().find(|r| r.0.len() > 4 && r.0 != "errar" && lema.ends_with(r.0)));
    if let Some((r, t)) = raro {
        let pre = &lema[..lema.len() - r.len()];
        return t.split(' ').map(|t| format!("{pre}{t}")).collect();
    }
    let l: Vec<char> = lema.chars().collect();
    let verbo = l.len() > 3 && l[l.len() - 1] == 'r' && matches!(l[l.len() - 2], 'a' | 'e' | 'i' | 'í');
    if !verbo {
        let n = if l.last().is_some_and(|c| "aeiou".contains(*c)) { 1 } else { 2 };
        return vec![l[..l.len().saturating_sub(n).max(1)].iter().collect()];
    }
    let r = &l[..l.len() - 2];
    // «Seguir», «distinguir»: esa u no suena, y cae en «siga».
    let r = if r.len() > 2 && r[r.len() - 1] == 'u' && matches!(r[r.len() - 2], 'g' | 'q') && l[l.len() - 2] != 'a' { &r[..r.len() - 1] } else { r };
    let vocal = |c: char| "aeiouáéíóúü".contains(c);
    let Some(v) = r.iter().rposition(|c| vocal(*c)) else { return vec![r.iter().collect()] };
    // La consonante del final puede cambiar («busqué», «llegue», «conozco»): solo se conserva si hay dos o no cambia.
    let fin = if r.len() > v + 2 || r.len() == v + 2 && !"cgzjlnyq".contains(r[v + 1]) { v + 2 } else { v + 1 };
    let (pre, cola): (String, String) = (r[..v].iter().collect(), r[v + 1..fin].iter().collect());
    let otras: &[&str] = match r[v] {
        'e' => &["e", "é", "ie", "i"],
        'o' => &["o", "ó", "ue", "u"],
        'u' => &["u", "ú"],
        'i' => &["i", "í", "ie"],
        'a' => &["a", "á"],
        _ => &[],
    };
    if otras.is_empty() { vec![r.iter().collect()] } else { otras.iter().map(|o| format!("{pre}{o}{cola}")).collect() }
}

struct Lector<'a> {
    x: &'a Frase<'a>,
    p: &'a Patrones,
    m: &'a Memoria,
    /// Dónde empiezan los avisos que ya han dado las otras reglas.
    ya: Vec<usize>,
    fondo: bool,
    /// Las lecturas de cada palabra, cuando se piden.
    v: Vec<OnceCell<Vec<(String, String)>>>,
    o: RefCell<Vec<Hallazgo>>,
}

/// Las reglas de este archivo. También ordena lo que ya ha dicho el artículo cuando la frase enseña cuál de las dos palabras está mal.
pub fn frase(x: &Frase, p: &Patrones, m: &Memoria, fondo: bool, fijas: &mut Vec<Hallazgo>) -> Vec<Hallazgo> {
    let ya = fijas.iter().map(|h| h.ini).collect();
    let l = Lector { x, p, m, fondo, ya, v: x.f.iter().map(|_| OnceCell::new()).collect(), o: RefCell::default() };
    l.articulos(fijas);
    let mut hasta = 0;
    for i in 0..x.f.len() {
        if !x.palabra(i) || x.muda[i] && !empieza_mayuscula(&x.f[i].txt) {
            continue;
        }
        if i >= hasta && l.empieza(i) && let Some(s) = l.sujeto(i) {
            hasta = s.fin;
            l.oracion(&s);
        } else if i >= hasta && i > 2 && l.es(i - 1, "y") && !l.es(i, "otros otras") && !(i > 3 && l.nombre(i - 2).is_some() && (l.es(i - 3, "de del en con") || l.es(i - 4, "de del en con"))) && !(0..i).any(|k| l.es_infinitivo(k)) && l.determinante(i).is_some_and(|d| d.1 == 'P' || l.es(i + 1, "gente")) && (0..i - 1).any(|k| l.es_verbo(k)) && let Some(s) = l.grupo(i).filter(|s| !s.choca && !en(&s.nucleo, TIEMPO)) {
            // «…y los camareros era muy lento», «…y la gente están enfadados».
            let k = l.salta(s.fin);
            if l.es_verbo(k) && l.verbos(k).iter().filter(|v| v.modo != 'M').all(|v| v.persona == '3') && !l.es(i, "la las los") | l.es(k, "era es está estaba tiene va son están estaban eran tienen van") | l.es(i + 1, "gente") {
                hasta = s.fin;
                l.predicado(&s, k, false);
            }
        }
        // «Los que llegaron tarde no pudo entrar», «lo que dicen mis padres no me importan».
        let todo = usize::from(l.es(i, "todo todos todas"));
        let k = i + todo;
        if i + 1 >= hasta && (i == 0 || x.f[i - 1].tipo == Tipo::Signo && !x.f[i - 1].es(",") || l.es(i - 1, "pero")) && l.es(k, "el la los las lo") && l.es(k + 1, "que") {
            let (g, n) = if l.es(k, "lo") { ('M', 'S') } else { l.determinante(k).unwrap_or(('M', 'S')) };
            let s = Sujeto { fin: k + 1, genero: Some(g), numero: n, persona: '3', nucleo: "que".into(), plural_dentro: false, compl: true, con: false, choca: false, claro: false };
            if let Some(v) = l.verbo_relativo(k + 2) {
                l.principal(&s, v);
            }
        }
        if x.t(i) == "gente" && i > 0 && x.t(i + 1) == "que" && l.determinante(i - 1).is_none() && !l.es(i - 1, "de del con por para en sin y") {
            l.oracion(&Sujeto { fin: i + 1, genero: Some('F'), numero: 'S', persona: '3', nucleo: "gente".into(), plural_dentro: false, compl: false, con: false, choca: false, claro: true });
        }
        l.le_articulo(i);
        l.cuantos(i);
        l.todos(i);
        l.pegado(i);
        l.les(i);
        l.gustar(i);
        l.sueltos(i);
        l.preposicion(i);
        l.subjuntivo(i);
        l.condicional(i);
        l.futuro(i);
        l.sueltas(i);
        l.usos(i);
        l.de_verbos(i);
        l.lleva(i);
        l.libro(i);
        l.epoca(i);
        l.lejos(i);
        l.repaso(i);
        l.estilo(i);
    }
    let mut o: Vec<Hallazgo> = l.o.take();
    // La primera que habla de una palabra es la que cuenta.
    let mut q: Vec<Hallazgo> = vec![];
    for h in o.drain(..) {
        if !l.sin_culpa(&h) && !q.iter().any(|y| h.ini < y.fin && y.ini < h.fin) {
            q.push(h);
        }
    }
    q
}

pub(crate) fn genero_numero(e: &str) -> Option<(char, char)> {
    let b = e.as_bytes();
    let (g, n) = match (b.first()?, b.get(1)?) {
        (b'N', b'C') => (*b.get(2)?, *b.get(3)?),
        (b'A', _) | (b'D', _) => (*b.get(3)?, *b.get(4)?),
        (b'V', _) if b.get(2) == Some(&b'P') => (*b.get(6)?, *b.get(5)?),
        _ => return None,
    };
    // Los participios llevan antes el número que el género.
    let (g, n) = if b[0] == b'V' { (b[6], b[5]) } else { (g, n) };
    let (g, n) = (char::from(g), char::from(n));
    let (g, n) = if matches!(g, 'S' | 'P') { (n, g) } else { (g, n) };
    Some((g, n))
}

impl Lector<'_> {
    // ─── consultar ───

    fn lee(&self, i: usize) -> &[(String, String)] {
        self.v.get(i).map_or(&[], |c| c.get_or_init(|| if self.x.palabra(i) {
            let w = &self.x.b[i];
            let l = self.p.lee_palabra(w);
            // «Dijistes» se lee como «dijiste».
            if l.is_empty() && w.ends_with("stes") { self.p.lee_palabra(&w[..w.len() - 1]) } else { l }
        } else { vec![] }).as_slice())
    }
    fn t(&self, i: usize) -> &str {
        self.x.t(i)
    }
    fn es(&self, i: usize, l: &str) -> bool {
        self.x.es(i, l)
    }
    fn formas(&self, lema: &str) -> Rc<Vec<(String, String)>> {
        if let Some(f) = self.m.borrow().get(lema) {
            return f.clone();
        }
        let f = self.p.familia(lema, &trozos(lema));
        let f = Rc::new(f);
        let mut m = self.m.borrow_mut();
        if m.len() > 600 {
            m.clear();
        }
        m.insert(lema.into(), f.clone());
        f
    }
    fn verbos(&self, i: usize) -> Vec<Verbo> {
        self.lee(i).iter().filter_map(|(l, e)| {
            let b: Vec<char> = e.chars().collect();
            (b.len() == 7 && b[0] == 'V' && matches!(b[2], 'I' | 'S' | 'M')).then(|| Verbo { lema: l.clone(), clase: b[1], modo: b[2], tiempo: b[3], persona: b[4], numero: b[5] })
        }).filter(|v| v.lema != "erar" && v.lema != "sonar" || !matches!(self.t(i), "era" | "eras" | "eran" | "son")).collect()
    }
    /// Un verbo conjugado, sin que pueda ser otra cosa.
    fn es_verbo(&self, i: usize) -> bool {
        if i >= self.x.f.len() {
            return false;
        }
        if !self.x.llana(i) && !((i == 0 || self.x.f[i - 1].es("¿") || self.x.f[i - 1].es("¡")) && self.x.palabra(i)) || self.es(i, "para entre sobre bajo como nada cara una uno encinta") || self.es(i, "van") && self.es(i + 1, "der den") {
            return false;
        }
        // «Los datos acerca de ella», «reinos fuera de él».
        if self.es(i, "acerca fuera") && self.es(i + 1, "de del") {
            return false;
        }
        let l = self.lee(i);
        let v = self.verbos(i);
        !v.is_empty() && (v.len() == l.len() || self.x.c(i).is_some_and(|c| c.verbo == 2) || self.es(i, "son era eran fue ha está fueron sea fuera"))
    }
    fn conjuga(&self, v: &Verbo, modo: char, tiempo: char, persona: char, numero: char) -> Option<String> {
        let f = self.formas(&v.lema);
        let vale = |clase: char| {
            let e: String = ['V', clase, modo, tiempo, persona, numero, '0'].iter().collect();
            let l: Vec<&String> = f.iter().filter(|x| x.1 == e).map(|x| &x.0).collect();
            // «Tuviera» antes que «tuviese», y la más corriente antes que la rara.
            l.iter().max_by_key(|w| (!(modo == 'S' && tiempo == 'I') || w.contains("ra"), self.x.lx.busca(w).map_or(0, |e| e.frec))).map(|w| w.to_string())
        };
        vale(v.clase).or_else(|| ['M', 'A', 'S'].into_iter().find_map(vale))
    }
    /// Lecturas de adjetivo o participio: lema, etiqueta, género y número.
    fn adjetivos(&self, i: usize) -> Vec<(String, &str, char, char)> {
        if self.es_gerundio(i) {
            return vec![];
        }
        self.lee(i).iter().filter(|(_, e)| e.starts_with("AQ") || e.starts_with("VMP") || e.starts_with("AO")).filter_map(|(l, e)| genero_numero(e).map(|(g, n)| (l.clone(), &e[..2], g, n))).collect()
    }
    fn declina(&self, i: usize, lema: &str, clase: &str, g: char, n: char) -> Option<String> {
        // «Escrito», «rotas»: los participios irregulares no empiezan como el verbo.
        if clase == "VM" {
            let w = self.t(i);
            let raiz = w.strip_suffix('s').unwrap_or(w);
            let bien = format!("{}{}{}", raiz.strip_suffix(['o', 'a'])?, if g == 'F' { 'a' } else { 'o' }, if n == 'P' { "s" } else { "" });
            return self.p.lee_palabra(&bien).iter().any(|(l, e)| l == lema && e.starts_with("VMP")).then_some(bien);
        }
        let f = self.formas(lema);
        let hay = |g: char| f.iter().filter(|(_, e)| e.starts_with(clase) && (clase != "VM" || e.starts_with("VMP")) && genero_numero(e) == Some((g, n))).map(|x| x.0.clone()).max_by_key(|w| self.x.lx.busca(w).map_or(0, |e| e.frec));
        hay(g).or_else(|| hay('C'))
    }
    fn es_infinitivo(&self, i: usize) -> bool {
        self.lee(i).iter().any(|(_, e)| e.starts_with("VMN") || e.starts_with("VSN") || e.starts_with("VAN"))
    }
    fn es_gerundio(&self, i: usize) -> bool {
        self.lee(i).iter().any(|(_, e)| e.starts_with("VMG") || e.starts_with("VAG") || e.starts_with("VSG"))
    }
    fn participio(&self, i: usize) -> bool {
        self.lee(i).iter().any(|(_, e)| e.as_bytes().get(2) == Some(&b'P') && e.starts_with('V'))
    }
    fn persona_propia(&self, i: usize) -> bool {
        self.x.f.get(i).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) && self.p.lee_palabra(&self.x.f[i].txt).iter().any(|(_, e)| e.starts_with("NP") && e.ends_with("SP0"))
    }
    fn nombre(&self, i: usize) -> Option<(String, char, char)> {
        // El diccionario también da «no», «las» o «que» como nombres: el de Palma, no.
        if !self.x.llana(i) || self.x.c(i).is_some_and(|c| !c.tiene("N")) && !self.es(i, "mayor mayores vecina vecinas vecino vecinos pendientes conocido conocidos") {
            return None;
        }
        let l: Vec<_> = self.lee(i).iter().filter(|(_, e)| e.starts_with("NC")).filter_map(|(l, e)| genero_numero(e).map(|(g, n)| (l.clone(), g, n))).collect();
        let mut n = l.first()?.clone();
        // «Modelo» o «guía» pueden ser él o ella.
        if l.iter().any(|x| x.1 != n.1) || en(self.t(i), AMBOS) {
            n.1 = 'C';
        }
        if l.iter().any(|x| x.2 != n.2) {
            n.2 = 'N';
        }
        Some(n)
    }
    /// «El Senado», «la Ley», «esta Comisión»: un nombre común con mayúscula.
    fn propio(&self, i: usize) -> Option<(String, char, char)> {
        let f = self.x.f.get(i)?;
        if f.txt.chars().nth(1).is_none_or(|c| !c.is_lowercase()) || self.x.f.get(i + 1).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) {
            return None;
        }
        let l = self.p.lee_palabra(&f.txt.to_lowercase());
        let l: Vec<_> = l.iter().filter(|(_, e)| !e.starts_with("NP")).collect();
        let (lema, e) = l.first()?;
        let (g, n) = genero_numero(e)?;
        (l.len() == 1 && e.starts_with("NC") && n == 'S' && g != 'C').then(|| (lema.clone(), g, n))
    }
    fn determinante(&self, i: usize) -> Option<(char, char)> {
        if self.es(i, "mi tu su") {
            return Some(('C', 'S'));
        }
        if self.es(i, "mis tus sus") {
            return Some(('C', 'P'));
        }
        let col = DET[..10].iter().find_map(|f| f.iter().position(|w| *w == self.t(i)))?;
        Some((if col % 2 == 0 { 'M' } else { 'F' }, if col < 2 { 'S' } else { 'P' }))
    }
    fn cuantia(&self, i: usize) -> Option<(char, char)> {
        [("mucha poca tanta bastante demasiada", 'F', 'S'), ("muchos pocos varios algunos bastantes demasiados", 'M', 'P'), ("muchas pocas varias algunas demasiadas", 'F', 'P')].iter().find(|l| self.es(i, l.0)).map(|l| (l.1, l.2)).filter(|l| l.1 == 'P' || self.es(i + 1, "gente"))
    }
    fn corta(&self, i: usize) -> bool {
        self.x.f.get(i).is_none_or(|f| f.tipo == Tipo::Signo) || self.es(i, CORTA)
    }
    fn pregunta(&self) -> bool {
        self.x.f.iter().any(|f| f.es("?") || f.es("¿"))
    }

    // ─── decir ───

    fn pon(&self, firme: bool, a: usize, b: usize, regla: &'static str, mensaje: impl Into<String>, bien: &[&str]) {
        let igual = |w: &str| w == self.x.b[a..b].join(" ");
        let bien: Vec<&str> = bien.iter().copied().filter(|w| !w.is_empty() && !igual(w)).collect();
        if (firme || self.fondo) && !bien.is_empty() {
            self.x.pon(&mut self.o.borrow_mut(), a, b, regla, mensaje, &bien);
        }
    }

    // ─── el sujeto ───

    /// Si aquí empieza una oración, también detrás de «ayer» o «además».
    fn empieza(&self, i: usize) -> bool {
        if self.x.abre(i) {
            // «Igual que su héroe»: es una comparación.
            return i == 0 || !self.x.f[i - 1].es("/") && !(i > 1 && self.es(i - 1, "que") && self.es(i - 2, "igual más menos mejor peor mismo misma mismos mismas mayor menor antes después"));
        }
        self.x.abre(i - 1) && self.es(i - 1, "ayer hoy ahora además también anoche entonces") || i == 1 && self.es(0, "y pero")
    }

    /// «Su pacifismo, su socialismo, su igualitarismo no eran»: uno más de una lista.
    fn de_lista(&self, i: usize) -> bool {
        if i == 0 || self.t(i - 1) != "," {
            return false;
        }
        let a = (0..i - 1).rev().find(|j| self.x.f[*j].tipo == Tipo::Signo && self.t(*j) != ",").map_or(0, |j| j + 1);
        !(a..i - 1).any(|j| self.es_verbo(j) || self.es(j, "ayer hoy ahora además también cuando si")) && !(a == 0 && self.es(0, "en a por desde para con según durante tras") && self.determinante(1).is_some() && i < 8 && self.determinante(i).is_some() && !(1..i - 1).any(|j| self.t(j) == ",") && self.nombre(i + 1).is_some() && self.es_verbo(i + 2) && !(i..self.x.f.len()).any(|j| self.t(j) == "," || self.es(j, "y e")))
    }

    /// Un artículo, un nombre y lo que lleva pegado.
    fn grupo(&self, i: usize) -> Option<Sujeto> {
        let mut j = i;
        let mut n_todo = None;
        if self.es(j, "todo toda todos todas") {
            n_todo = Some(());
            j += 1;
        }
        // «Todo el mundo».
        if n_todo.is_some() && self.es(j, "el") && self.es(j + 1, "mundo") {
            return Some(Sujeto { fin: j + 2, genero: Some('M'), numero: 'S', persona: '3', nucleo: "mundo".into(), plural_dentro: false, compl: false, con: false, choca: false, claro: true });
        }
        let (dg, mut dn) = self.determinante(j).or_else(|| self.cuantia(j))?;
        let de_quien = self.es(j, "mi tu su mis tus sus nuestro nuestra nuestros nuestras");
        j += 1;
        let mut cuenta = false;
        if self.es(j, "dos tres cuatro cinco seis siete ocho nueve diez otros otras mismos mismas") {
            // «Las tres casa son mías»: son tres, diga lo que diga el nombre.
            if !self.es(j, "otros otras mismos mismas") {
                dn = 'P';
                cuenta = true;
            }
            j += 1;
        }
        // «Los viejos amigos», pero «la mayor parte».
        const ANTES: &str = "mejor mejores peor mayor mayores menor menores gran grandes nuevo nueva nuevos nuevas viejo vieja viejos viejas buen buena buenos buenas pequeño pequeña pequeños pequeñas primer primera primeros primeras último última últimos últimas";
        if self.nombre(j + 1).is_some() && self.adjetivos(j).iter().any(|a| a.1 == "AQ" || a.1 == "AO") && (self.nombre(j).is_none() && !self.es_verbo(j) || self.es(j, ANTES)) {
            j += 1;
        }
        let mayus = self.x.f.get(j).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) && dn == 'S' && self.nombre(j).is_none();
        let (nucleo, ng, nn) = if mayus { self.propio(j)? } else { self.nombre(j)? };
        // «La canta», «lo cuento»: un pronombre y un verbo.
        if self.x.c(j).is_some_and(|c| c.verbo == 2) || en(&nucleo, "poco mucho todo señoría majestad excelencia alteza santidad") || self.lee(j).iter().any(|(_, e)| e.starts_with("DN")) {
            return None;
        }
        let tonica = en(self.t(j), A_TONICA);
        let genero = match (dg, ng) {
            _ if tonica => Some('F'),
            ('C', 'C') => None,
            ('C', g) | (g, 'C') => Some(g),
            (a, b) if a == b => Some(a),
            // «La problema»: no se sabe cuál de los dos está mal.
            _ => None,
        };
        let numero = if !cuenta && (nn == 'S' || nn == 'P') { nn } else { dn };
        let mut s = Sujeto { fin: j + 1, genero, numero, persona: '3', plural_dentro: false, compl: false, con: false, choca: numero != dn, claro: self.es(j, "gente") || de_quien, nucleo };
        // Adjetivos que concuerdan y complementos con «de», «del», «en», «con»…
        for _ in 0..4 {
            let k = s.fin;
            let pega = self.x.llana(k) && !self.es_verbo(k) && !en(self.t(k), CORTA) && self.adjetivos(k).iter().any(|a| (a.3 == s.numero || a.3 == 'N') && (s.genero.is_none_or(|g| g == a.2) || a.2 == 'C'));
            // «Los zapatos nuevo me hacen daño»: el adjetivo está mal, pero sigue siendo suyo.
            let suelta = self.x.llana(k) && !self.es_verbo(k) && self.adjetivos(k).iter().any(|a| a.1 == "AQ") && (self.es(k + 1, "me te se nos no") || self.es_verbo(k + 1)) && self.nombre(k).is_none();
            if pega || suelta {
                s.fin = k + 1;
            } else if self.es(k, "de del en con sin") || self.es(k, "sobre") && self.determinante(k + 1).is_some() {
                let sin = s.fin;
                let mut m = k + 1;
                if self.es(k, "de") && self.es(m, "aquí allí ahí arriba abajo enfrente hoy antes siempre ahora fuera dentro cerca") {
                    (s.fin, s.compl) = (m + 1, true);
                    continue;
                }
                if self.es(m, "al") && self.es(m + 1, "lado") {
                    (s.fin, s.compl) = (m + 2, true);
                    continue;
                }
                // «Su manera de hablar me recuerda a…».
                if self.es(k, "de") && self.es_infinitivo(m) && self.nombre(m).is_none() && (self.es(m + 1, "me te se nos os le les lo la no") && self.es_verbo(m + 2) || self.es_verbo(m + 1)) {
                    (s.fin, s.compl) = (m + 1, true);
                    continue;
                }
                let det = self.determinante(m);
                m += usize::from(det.is_some());
                m += usize::from(det.is_some_and(|d| d.1 == 'P') && self.es(m, "dos tres cuatro cinco seis siete ocho nueve diez"));
                if self.nombre(m).is_none() && self.es(m, "mi tu su el la") {
                    break;
                }
                let propio = self.x.f.get(m).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt));
                if let Some((_, g, n)) = self.nombre(m).filter(|_| !self.es_verbo(m)) {
                    s.plural_dentro |= n == 'P' || det.is_some_and(|d| d.1 == 'P');
                    s.con |= self.es(k, "con");
                    m += 1;
                    // El adjetivo que va con el nombre de dentro.
                    while self.x.llana(m) && !self.es_verbo(m) && !en(self.t(m), CORTA) && self.adjetivos(m).iter().any(|a| (a.3 == n || n == 'N') && (a.2 == g || a.2 == 'C' || g == 'C')) {
                        m += 1;
                    }
                    s.fin = m;
                } else if propio {
                    s.plural_dentro |= det.is_some_and(|d| d.1 == 'P');
                    while self.x.f.get(m).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) {
                        m += 1;
                    }
                    s.fin = m;
                } else {
                    break;
                }
                s.compl |= s.fin > sin;
            } else {
                break;
            }
        }
        Some(s)
    }

    /// Uno de los que forman «mi hermano y yo», «Ana y Luis».
    fn uno(&self, i: usize) -> Option<Sujeto> {
        let suelto = |g: Option<char>, p: char, n: char| Sujeto { fin: i + 1, genero: g, numero: n, persona: p, nucleo: String::new(), plural_dentro: false, compl: false, con: false, choca: false, claro: true };
        match self.t(i) {
            "yo" => return Some(suelto(None, '1', 'S')),
            "tú" => return Some(suelto(None, '2', 'S')),
            "él" => return Some(suelto(Some('M'), '3', 'S')),
            "ella" => return Some(suelto(Some('F'), '3', 'S')),
            "ellos" => return Some(suelto(Some('M'), '3', 'P')),
            "ellas" => return Some(suelto(Some('F'), '3', 'P')),
            "nosotros" => return Some(suelto(Some('M'), '1', 'P')),
            "nosotras" => return Some(suelto(Some('F'), '1', 'P')),
            _ => {}
        }
        let solo = |fin: usize, g: Option<char>, dentro: bool| Sujeto { fin, genero: g, numero: 'S', persona: '3', nucleo: "cada".into(), plural_dentro: dentro, compl: dentro, con: false, choca: false, claro: true };
        // «Alguien han dejado la puerta abierta», «cada alumno tienen que traer su libro».
        if self.es(i, "alguien nadie") {
            return Some(solo(i + 1, None, false));
        }
        if self.es(i, "cada") && !self.es(i + 1, "vez") && let Some((l, g, 'S')) = self.nombre(i + 1) && !en(&l, TIEMPO) {
            return Some(solo(i + 2, Some(g).filter(|g| *g != 'C'), false));
        }
        // «Ninguno de mis hermanos quieren», «uno de los niños se cayeron».
        let k = i + usize::from(self.es(i, "cada"));
        if self.es(k, "uno una ninguno ninguna alguno alguna cualquiera") && self.es(k + 1, "de") && (self.es(k + 2, "ellos ellas ustedes nosotros vosotros") || self.determinante(k + 2).is_some_and(|d| d.1 == 'P') && self.nombre(k + 3).is_some_and(|n| n.2 == 'P' && !en(&n.0, TIEMPO))) {
            let fin = k + 3 + usize::from(!self.es(k + 2, "ellos ellas ustedes nosotros vosotros"));
            return Some(solo(fin, Some(if self.t(k).ends_with('a') && !self.es(k, "cualquiera") { 'F' } else { 'M' }), true));
        }
        // «Toda» también es un nombre propio.
        if self.persona_propia(i) && !self.es(i, "toda") {
            let g = self.p.lee_palabra(&self.x.f[i].txt).iter().find(|(_, e)| e.starts_with("NP")).and_then(|(_, e)| e.chars().nth(2)).filter(|g| matches!(g, 'M' | 'F'));
            let g = g.filter(|g| *g == 'M' || self.t(i).ends_with('a') || self.t(i).len() > 4);
            let mut s = suelto(g, '3', 'S');
            while self.x.f.get(s.fin).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) {
                s.fin += 1;
            }
            return Some(s);
        }
        self.grupo(i)
    }

    fn sujeto(&self, i: usize) -> Option<Sujeto> {
        let a = self.uno(i)?;
        if self.es(a.fin, "y e") && let Some(b) = self.uno(a.fin + 1) {
            // «La historia de los incas y los aztecas fue»: el segundo puede ir con «de». «Ramón y Cajal» es uno.
            if a.compl || self.de_lista(i) || self.es(a.fin + 1, "cajal gasset pelayo") || !(a.claro && b.claro) && (i > 0 && self.x.f[i - 1].tipo != Tipo::Signo) {
                return None;
            }
            // «El lunes y el martes trabaja»; «yo y mi casa».
            if en(&a.nucleo, TIEMPO) || en(&b.nucleo, TIEMPO) || self.es(b.fin, "y e ,") {
                return None;
            }
            let persona = if a.persona == '1' || b.persona == '1' { '1' } else if a.persona == '2' || b.persona == '2' { return None } else { '3' };
            let genero = match (a.genero, b.genero) {
                (Some('F'), Some('F')) => Some('F'),
                (Some('M'), _) | (_, Some('M')) => Some('M'),
                _ => None,
            };
            return Some(Sujeto { fin: b.fin, genero, numero: 'P', persona, nucleo: String::new(), plural_dentro: false, compl: false, con: false, choca: false, claro: a.claro && b.claro });
        }
        // «Yo» y «tú» solos los mira otra regla; un nombre propio solo, no dice nada nuevo.
        const VAGO: &str = "algún alguna ningún ninguna otro otra tal cualquier";
        if a.numero == 'S' && a.nucleo != "cada" && (self.de_lista(i) || self.es(i, VAGO)) || self.es(i + 1, "mismo misma mismos mismas") {
            return None;
        }
        (matches!(a.persona, '3') || a.numero == 'P').then_some(a).filter(|a| !(a.nucleo.is_empty() && a.persona == '3' && a.numero == 'S' && !self.es(i, "él ella")))
    }

    // ─── el verbo y el atributo ───

    fn salta(&self, mut j: usize) -> usize {
        let a = j;
        while j < a + 5 && (self.es(j, CLITICOS) || self.es(j, ADVERBIOS) || self.t(j).ends_with("mente")) {
            j += 1;
        }
        j
    }

    /// «La gente que vinieron a la fiesta estaban contentos».
    fn oracion(&self, s: &Sujeto) {
        if en(&s.nucleo, TIEMPO) {
            // «Esta noche ha sido muy larga».
            if self.verbos(s.fin).iter().any(|v| v.lema == "ser") && self.es(s.fin + 1, "muy") || self.es(s.fin, "ha han") && self.es(s.fin + 1, "sido") && self.es(s.fin + 2, "muy") {
                self.atributo(&Sujeto { claro: true, ..s.clone() }, s.fin);
            }
            return;
        }
        // «Toda su vida ha sido malo», «la verdad que está complicado».
        if s.nucleo == "vida" && s.fin > 2 && (1..4).any(|d| s.fin > d && self.es(s.fin - 1 - d, "toda")) || s.nucleo == "verdad" && self.es(s.fin, "que") {
            return;
        }
        // «La gente mayores».
        if s.nucleo == "gente" && self.x.llana(s.fin) && !self.es_verbo(s.fin) && let Some(a) = self.adjetivos(s.fin).iter().find(|a| a.3 == 'P') {
            if let Some(b) = self.declina(s.fin, &a.0, a.1, 'F', 'S') {
                self.pon(true, s.fin, s.fin + 1, ADJETIVO, "«La gente» es singular: el adjetivo también.", &[&b]);
            }
            return self.oracion(&Sujeto { fin: s.fin + 1, ..s.clone() });
        }
        if s.nucleo == "ejército" && s.plural_dentro {
            return;
        }
        // «La mayoría de los niños»: vale en singular y en plural. «La mayor parte del equipo», no.
        if s.numero == 'S' && en(&s.nucleo, CUANTIA) && (s.plural_dentro || !s.compl && !en(&s.nucleo, "pareja grupo serie clase multitud") || en(&s.nucleo, "mayoría mitad parte minoría") && self.verbos(s.fin).iter().any(|v| v.lema == "ser")) || s.nucleo == "resto" && (s.plural_dentro || !s.compl) {
            return;
        }
        // «El director, con sus ayudantes, llegaron tarde», «mi vecino, que tiene tres perros, nunca los sacan».
        if self.t(s.fin) == "," && self.es(s.fin + 1, "que quien quienes junto con además como cuyo cuya") {
            if let Some(q) = (s.fin + 2..s.fin + 16).take_while(|q| self.x.palabra(*q) || self.t(*q) == ",").find(|q| self.t(*q) == ",") {
                let k = self.salta(q + 1);
                if self.es_verbo(k) && !self.es(q + 1, "y e o") {
                    let mio = Sujeto { claro: false, con: true, ..s.clone() };
                    let junto = self.es(s.fin + 1, "junto con además");
                    let ajeno = self.es(k - 1, "se") && self.nombre(k + 1).is_some_and(|n| n.2 == 'P');
                    if !ajeno && self.otro_sujeto(&Sujeto { fin: q + 1, ..mio.clone() }, k) == 0 && self.verbos(k).iter().filter(|v| v.modo != 'M').all(|v| v.persona == '3') {
                        self.numero(&mio, k, !junto && s.numero == 'S' && !en(&s.nucleo, CUANTIA));
                    }
                }
            }
            return;
        }
        // «El restaurante donde cenamos han cerrado», «el chico al que le robaron las maletas estaban llorando».
        let mut r = s.fin;
        let prep = self.es(r, "a al de del en con por para sin");
        r += usize::from(prep);
        let det = prep && self.es(r, "el la los las");
        r += usize::from(det);
        if self.es(s.fin, "donde") || det && self.es(r, "que cual cuales") || prep && self.es(r, "quien quienes") || self.es(s.fin, "al del") && self.es(r, "que cual") {
            if let Some(v) = self.verbo_relativo(r + 1) {
                self.principal(&Sujeto { claro: false, ..s.clone() }, v);
            }
            return;
        }
        if !self.es(s.fin, "que") {
            self.predicado(s, self.salta(s.fin), false);
            return;
        }
        // Una relativa: primero su verbo y luego el principal.
        let mut j = self.salta(s.fin + 1);
        let a = j;
        // «Que vino a la fiesta»: detrás de «que», «vino» no es la bebida.
        // «La señora que limpia las escaleras»: tampoco es un adjetivo.
        let limpia = self.x.llana(a) && self.verbos(a).iter().any(|v| v.modo == 'I') && self.determinante(a + 1).is_some();
        let verbo = |j: usize| self.es_verbo(j) || j == a && limpia || j == a && self.x.llana(j) && !self.verbos(j).is_empty() && self.adjetivos(j).is_empty() && !self.es(j, "para entre sobre bajo como nada cara una uno");
        while j < a + 4 && !verbo(j) && !self.corta(j) {
            j += 1;
        }
        if !verbo(j) {
            return;
        }
        let v = self.verbos(j);
        // «La gente que están cansados», «las niñas que vino», «gente que no querían entrar».
        let quiere = self.es_infinitivo(j + 1) || self.es(j + 1, "a") && self.es_infinitivo(j + 2);
        let q = j + 1 + usize::from(self.es(j + 1, "a"));
        let solo = v.iter().any(|v| en(&v.lema, SIN_OBJETO)) && !quiere || quiere && (self.lee(q).iter().any(|(l, _)| en(l, SIN_OBJETO)) || s.nucleo == "gente" && self.nombre(q + 1).is_some());
        // «Las personas que tiene perros»: ya hay quien es tenido.
        let objeto = s.numero == 'P' && self.nombre(j + 1).is_some_and(|n| n.2 == 'P') && self.x.c(j + 1).is_some_and(|c| c.tiene("N")) && self.determinante(j + 1).is_none();
        let libre = !self.es(s.fin + 1, "me te le nos os lo la los las les") && !self.es_gerundio(j + 1) && !s.compl && self.otro_sujeto(&Sujeto { fin: s.fin + 1, ..s.clone() }, j) == 0;
        if j == a && !s.choca && libre {
            if solo || objeto {
                self.numero(s, j, s.claro || s.numero == 'S' || objeto);
            } else if v.iter().any(|v| en(&v.lema, "ladrar cantar gritar llorar reír bailar maullar jugar")) && (self.x.acaba(j + 1) || self.es(j + 1, "mucho poco bien mal en desde")) {
                self.numero(s, j, false);
            }
            // «La gente que compran aquí».
            if s.nucleo == "gente" && !solo && (self.es(j + 1, "aquí allí mucho poco muy desde") || en(self.t(j), "fuman beben roban mienten conducen fuma")) {
                self.numero(s, j, false);
            }
            if v.iter().any(|v| en(&v.lema, "ser estar")) {
                self.atributo(s, j);
            }
        } else if j == a && !s.choca && s.numero == 'P' && self.es(s.fin + 1, "me te nos") && v.iter().any(|v| v.lema == "dar") && self.es(j + 1, "clase clases") {
            self.numero(s, j, false);
        }
        self.principal(s, j);
    }

    /// El primer verbo de la relativa que empieza en `i`.
    fn verbo_relativo(&self, i: usize) -> Option<usize> {
        let j = self.salta(i);
        (j..j + 6).take_while(|k| !self.corta(*k)).find(|k| self.es_verbo(*k) || *k == j && self.x.llana(*k) && !self.verbos(*k).is_empty() && self.determinante(*k + 1).is_some())
    }

    /// El verbo principal, detrás del de la relativa (`j`): «la gente que viene come».
    fn principal(&self, s: &Sujeto, j: usize) {
        let mut k = j + 1;
        while k < j + 9 && !self.corta(k) && !self.es(k, "y e ni pero") {
            if self.es_verbo(k) && !self.determinante(k - 1).is_some_and(|_| !self.es(k - 1, "la las los")) && !self.es(k - 1, "a de en con por para sin") {
                // «Lo que más me gustan son los perros»: ahí manda lo que sigue.
                // «Lo que ocurre es que los inversores se preocupan»: ya hay otro sujeto.
                let otro = s.nucleo == "que" && (j + 1..k).any(|q| self.determinante(q).is_some_and(|d| d.1 != s.numero) && self.nombre(q + 1).is_some_and(|n| n.2 != s.numero) && !self.es(q.wrapping_sub(1), "a de en con por para"));
                if !otro && !(s.nucleo == "que" && self.verbos(k).iter().any(|v| v.lema == "ser") && !self.adjetivos(k + 1).iter().any(|a| a.1 == "AQ")) {
                    self.predicado(s, k, true);
                }
                return;
            }
            k += 1;
        }
    }

    /// El verbo en `k` con su sujeto. Dice si estaba mal, o `None` si no se sabe.
    fn numero(&self, s: &Sujeto, k: usize, firme: bool) -> Option<bool> {
        let (w, sig) = (self.t(k), k + 1);
        let quien = match s.persona {
            '1' => "nosotros",
            _ if s.numero == 'P' => "ellos",
            _ => "él",
        };
        let pon = |bien: &str| {
            let m = if s.nucleo == "gente" { "«La gente» es singular: el verbo también.".to_string() } else if s.numero == 'S' { "El sujeto es singular: el verbo también.".into() } else if s.persona == '1' { "El verbo va con «nosotros».".into() } else { format!("El sujeto es plural: el verbo va con «{quien}».") };
            self.pon(firme, k, k + 1, SUJETO, m, &[bien]);
            Some(true)
        };
        // «Mi jefe y su mujer a venido», «mi abuelo esta enfermo».
        let ido = self.lee(sig).iter().any(|(_, e)| e.starts_with('V') && e.ends_with("P00SM")) && !(self.es(sig, "dicho") && self.nombre(sig + 1).is_some());
        if ido && self.es(k, "a ha han") && s.persona == '3' {
            let bien = if s.numero == 'P' { "han" } else { "ha" };
            return if w == bien { Some(false) } else { pon(bien) };
        }
        if self.es(k, "esta estas") && s.persona == '3' && (self.es_gerundio(sig) || self.es(sig, GRADO) || self.adjetivos(sig).iter().any(|a| a.2 == 'M' || a.3 != if w == "esta" { 'S' } else { 'P' })) {
            return pon(if s.numero == 'P' { "están" } else { "está" });
        }
        // «Mi madre y yo cocina»: detrás de «yo», «cocina» no es un nombre.
        // «Mis abuelos vino a comer»: tras un plural, tampoco «vino».
        let tras = s.numero == 'P' && self.es(k, "vino cuenta gana") && self.es(sig, "a al con de en para por ayer hoy mucho poco muy")
            // «Las dos películas dura más de tres horas».
            || s.numero == 'P' && self.es(sig, "más mucho poco muy tres dos una un") && self.nombre(k).is_none() && self.adjetivos(k).iter().all(|a| a.3 == 'S') && self.verbos(k).iter().any(|v| v.modo == 'I');
        if !self.es_verbo(k) && !((s.persona == '1' || tras) && k == s.fin && self.x.llana(k) && !self.corta(k)) {
            return None;
        }
        let v: Vec<Verbo> = self.verbos(k).into_iter().filter(|v| v.modo != 'M').collect();
        if v.iter().any(|v| v.persona == s.persona && v.numero == s.numero) {
            return Some(false);
        }
        // «Llego tarde» por «llegó tarde».
        let sin = v.iter().any(|v| v.persona == '1' && v.numero == 'S' && v.modo == 'I' && v.tiempo == 'P') && w.ends_with('o') && s.persona == '3' && s.numero == 'P' && self.x.lx.busca(&format!("{}ó", w.trim_end_matches('o'))).is_some();
        if sin {
            let l = v[0].lema.clone();
            let bien = self.conjuga(&Verbo { lema: l, clase: 'M', modo: 'I', tiempo: 'S', persona: '3', numero: 'P' }, 'I', 'S', '3', 'P')?;
            return pon(&bien);
        }
        // Con «nosotros» vale cualquier otra persona; si no, tiene que ser la tercera.
        let mal = v.iter().find(|v| if s.persona == '1' { true } else { v.persona == '3' && v.numero != s.numero })?;
        let bien = self.conjuga(mal, mal.modo, mal.tiempo, s.persona, s.numero)?;
        pon(&bien)
    }

    /// Si el verbo en `k` puede tener otro sujeto o ninguno: 0, no; 1, quizá; 2, sí.
    fn otro_sujeto(&self, s: &Sujeto, k: usize) -> u8 {
        let sig = k + 1;
        let lemas = self.verbos(k);
        let l = |x: &str| lemas.iter().any(|v| en(&v.lema, x));
        let mut c = k;
        while c > s.fin && (self.es(c - 1, CLITICOS) || self.es(c - 1, ADVERBIOS)) {
            c -= 1;
        }
        let antes = |x: &str| (c..k).any(|j| self.es(j, x));
        // «Los libros los compró Ana», «los niños me gusta verlos», «los precios hace años eran», «los niños parece que», «los detalles da igual», «las tardes llueve».
        let plazo = (sig..sig + 3).any(|j| self.nombre(j).is_some_and(|n| en(&n.0, TIEMPO)));
        // «Mis padres creo que podrían», «ese motor dicen que gasta»; «las medidas puede tomarlas»; «las lijas es recomendable que».
        let alguien = s.persona == '3' && !lemas.iter().any(|v| v.persona != '3') && (s.claro || en(&s.nucleo, usos::PERSONA));
        let opina = !alguien && l("creer decir suponer pensar imaginar opinar comentar") && self.es(sig, "que") && !lemas.iter().any(|v| v.persona == s.persona && v.numero == s.numero);
        let detras = (sig..sig + 3).take_while(|j| !self.corta(*j)).any(|j| (self.es_infinitivo(j) || self.es_gerundio(j)) && [("lo", 'M', 'S'), ("la", 'F', 'S'), ("los", 'M', 'P'), ("las", 'F', 'P')].iter().any(|(f, g, n)| (s.numero == 'P' || *n == 'S' && s.genero.is_none_or(|x| x == *g)) && (self.t(j).ends_with(&format!("r{f}")) || self.t(j).ends_with(&format!("ndo{f}")))));
        let a = sig + usize::from(self.es(sig, GRADO));
        let impersonal = s.numero == 'P' && l("ser parecer resultar ver") && self.adjetivos(a).iter().any(|x| x.2 != 'F' && x.3 == 'S') && (self.es(a + 1, "que si") || self.es_infinitivo(a + 1));
        // «Deberían ustedes», «estas cosas tenía yo», «pocas ambiciones tuvo».
        let suyo = (sig..sig + 3).take_while(|j| !self.corta(*j)).any(|j| self.es(j, if s.numero == 'P' { "yo tú él ella usted" } else { "ustedes ellos ellas nosotros vosotros" }));
        let objeto = s.numero == 'P' && !s.claro && l("tener hacer decir ver querer") && self.x.acaba(sig);
        if opina || detras || impersonal || suyo || objeto || self.es(k, "hay") {
            return 2;
        }
        if if s.numero == 'S' && s.persona == '3' && !lemas.iter().any(|v| v.numero == 'S') { antes("lo la") } else { antes("lo la los las") }
            || l(PSICO) && (self.es_infinitivo(sig) || self.es(sig, "que"))
            || l("hacer") && plazo
            || l("parecer") && self.es(sig, "que")
            || l("dar") && self.es(sig, "igual lo")
            || l("llover nevar bastar caber convenir") || l("tocar") && s.numero == 'P'
            || self.es(k, "hay había hubo habrá habría haya") && !self.participio(sig)
            || l("haber") && self.es(sig, "sido") && (self.determinante(sig + 1).is_some() || self.x.f.get(sig + 1).is_some_and(|f| empieza_mayuscula(&f.txt)))
            || self.es(sig, "casi") && self.es(sig + 1, "todos todas")
            || self.x.f.get(sig).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt))
        {
            return 2;
        }
        // «El precio fueron mil euros».
        if l("ser") && (self.x.f.get(sig).is_some_and(|f| f.tipo == Tipo::Cifra) || self.lee(sig).iter().any(|(_, e)| e.starts_with("DN"))) {
            return 2;
        }
        // «El problema son que no tengo respuesta», «una opción son la contratación de un banco».
        if l("ser") && s.numero == 'S' && s.persona == '3' && !lemas.iter().any(|v| v.numero == 'S') {
            let mut q = sig;
            if self.t(q) == "," && let Some(f) = (q + 1..q + 6).find(|f| self.t(*f) == ",") {
                q = f + 1;
            }
            while self.es(q, "hoy aquí allí también siempre ya poco algo mucho bastante más menos muy tan cada día vez simplemente solo solamente todavía aún casi únicamente normalmente") && q < sig + 9 {
                q += 1;
            }
            let varios = (q..self.x.f.len()).take_while(|j| !self.es(*j, "que . ; :")).any(|j| self.es(j, "y e , ni"));
            let uno = self.es(q, "un una uno el la este esta ese esa mi tu su") && !self.nombre(q + 1).is_some_and(|n| n.2 == 'P');
            let ad = self.adjetivos(q);
            if self.es(q, "que") || ad.iter().any(|a| a.3 == 'S') && !ad.iter().any(|a| a.3 == 'P') && self.determinante(q).is_none() || uno && !varios || self.es_infinitivo(q) && self.nombre(q).is_none() && !varios {
                return 0;
            }
            if uno {
                return 1;
            }
        }
        // «El problema son los niños», «los miserables es una novela». «Las cosas era mentiras», no: todo es plural.
        let va = self.es(k, "fue fueron fuera fueran") && self.es(sig, "a al con por hacia de");
        if l("ser") && !va && !self.es(sig, GRADO) && !self.participio(sig) && !self.adjetivos(sig).iter().any(|a| a.1 == "AQ") && !(s.numero == 'P' && self.nombre(sig).is_some_and(|n| n.2 == 'P')) && !(s.numero == 'S' && self.es(sig, "un una") && self.nombre(sig + 1).is_some_and(|n| n.2 == 'S')) && !(s.numero == 'S' && self.solo_singular(sig)) {
            return 2;
        }
        let nombre = self.nombre(sig).is_some() && self.adjetivos(sig).is_empty();
        if antes("le les") && !l(PSICO) || antes("me te nos os") && (self.es_infinitivo(sig) || self.es(sig, "que")) || s.numero == 'P' && antes("me te nos os se") && nombre {
            return 1;
        }
        let det = self.determinante(sig);
        let otro = if s.numero == 'S' {
            det.is_some_and(|d| d.1 == 'P') || self.es(sig, "ellos ellas ustedes quienes dos tres cuatro cinco seis varios varias muchos muchas algunos algunas unos unas todos todas")
        } else {
            self.es(sig, "él ella usted quien yo tú") || s.persona == '3' && det.is_some_and(|d| d.1 == 'S')
        };
        u8::from(otro)
    }

    /// «No son verdad»: un nombre en singular, sin más.
    fn solo_singular(&self, i: usize) -> bool {
        self.nombre(i).is_some_and(|n| n.2 == 'S') && self.x.acaba(i + 1)
    }

    /// El verbo, lo que se dice del sujeto y los verbos que siguen con «y». `relativa`: viene detrás de «que…».
    fn predicado(&self, s: &Sujeto, k: usize, relativa: bool) {
        if self.le_cuesta(k) {
            return;
        }
        let colectivo = en(&s.nucleo, COLECTIVO) || s.nucleo == "mundo";
        let mut firme = !s.con && (s.claro || !s.nucleo.is_empty() && (!relativa || k < s.fin + 7) || colectivo);
        let mut s = s.clone();
        if s.choca {
            // «La casas de la playa son»: el verbo dice que «casas» está bien.
            if !self.verbos(k).iter().any(|v| v.modo != 'M' && v.persona == '3' && v.numero == s.numero) {
                return;
            }
            firme = true;
        }
        let otro = self.otro_sujeto(&s, k);
        let mal = if otro == 2 {
            match self.verbos(k).iter().any(|v| v.persona == s.persona && v.numero == s.numero && v.modo != 'M') {
                true => false,
                false => return,
            }
        } else {
            firme &= otro == 0;
            match self.numero(&s, k, firme) {
                Some(m) => m,
                None => return,
            }
        };
        if en(&s.nucleo, CUANTIA) && s.nucleo != "grupo" && s.compl {
            s.genero = None;
        }
        self.atributo(&s, k);
        // «…y termina a las dos», «…y nunca se quejan».
        let mut j = k + 1;
        let mut lleva = mal;
        while j < k + 14 {
            if self.x.f.get(j).is_none_or(|f| f.tipo == Tipo::Signo) {
                return;
            }
            // «No saben lo que quieren».
            if (lleva || s.nucleo == "gente") && self.es(j, "lo") && self.es(j + 1, "que") && self.x.acaba(j + 3) && self.es_verbo(j + 2) {
                self.numero(&s, j + 2, false);
                return;
            }
            // «…porque está cansados».
            if self.es(j, "porque") && self.verbos(j + 1).iter().any(|v| en(&v.lema, "ser estar")) && self.adjetivos(j + 2).iter().any(|a| a.3 == s.numero) && !self.adjetivos(j + 2).iter().any(|a| a.3 != s.numero) {
                self.numero(&s, j + 1, firme);
                return;
            }
            // «…porque a ganado el partido».
            if lleva && self.es(j, "porque") && self.es(j + 1, "a ha") && self.participio(j + 2) && s.persona == '3' {
                self.numero(&s, j + 1, firme);
                return;
            }
            if self.es(j, CORTA) {
                return;
            }
            if self.es(j, "y e pero ni") {
                let v = self.salta(j + 1);
                let sigue = self.es_verbo(v) || self.es(v, "a ha") && self.participio(v + 1) || self.es(v, "esta") && !self.adjetivos(v + 1).is_empty();
                if sigue {
                    let bien = self.verbos(v).iter().any(|v| v.persona == s.persona && v.numero == s.numero && v.modo != 'M');
                    // «…y estaba muy pálida», «…y me habían invitado»: es de otro.
                    let b = v + 1 + usize::from(self.es(v + 1, GRADO));
                    let otra_cosa = !lleva && (de_estar(self, v) && self.adjetivos(b).iter().any(|a| a.3 == otro_numero(s.numero)) || s.numero == 'S' && (j..v).any(|q| self.es(q, "me te nos os le les lo la los las")));
                    let ajeno = otra_cosa || self.es(v, "hay había hubo hace") || self.es(v + 1, "él ella el la los las quien") || self.x.f.get(v + 1).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt));
                    // Con el primero bien, el segundo puede ser de otro: «hacen ruido y no me deja dormir» es del ruido.
                    let otro = if s.numero == 'S' { 'P' } else { 'S' };
                    let hay = |n: char| (k + 1..j).any(|q| self.nombre(q).is_some_and(|x| (x.2 == n || x.2 == 'N') && !en(&x.0, TIEMPO)) && !self.lee(q).iter().any(|(_, e)| e.starts_with("DN")));
                    // «Fue arrasada y murieron miles de personas»: el sujeto va detrás. «…y se descubrió»: no es de nadie.
                    let detras = (v + 1..v + 8).take_while(|q| !self.corta(*q)).any(|q| self.nombre(q).is_some_and(|x| x.2 == otro && !en(&x.0, TIEMPO)));
                    let tiempo = self.verbos(k).iter().any(|a| self.verbos(v).iter().any(|b| (a.modo, a.tiempo) == (b.modo, b.tiempo)));
                    // «Traen comida», «nunca se quejan», «y estaba cansado»: aquí no caben esas lecturas.
                    let de = |x: &str| self.lee(v).iter().chain(self.lee(v + 1).iter().filter(|_| self.es(v, "a ha han"))).any(|(l, e)| e.starts_with('V') && en(l, x));
                    let detras = detras && !de("traer tener comprar hacer comer beber ver llevar vender leer escribir");
                    let tiempo = tiempo || self.es(v, "a ha han") || de("estar");
                    let suyo = lleva || !hay(otro) && !detras && tiempo && (de("quejar reír enfadar marchar") || !(j..v).any(|q| self.es(q, "se"))) && self.verbos(v).iter().all(|v| v.numero == otro) && self.otro_sujeto(&Sujeto { fin: j + 1, ..s.clone() }, v) == 0 && !(k + 1..j).any(|q| self.x.f[q].palabra() && empieza_mayuscula(&self.x.f[q].txt));
                    if !bien && (!suyo || ajeno || self.numero(&s, v, firme && lleva) != Some(true)) {
                        return;
                    }
                    lleva |= !bien;
                    if lleva {
                        self.atributo(&s, v);
                    } else if !hay(s.numero) {
                        // «Llegaron tarde y estaban cansados», de unas primas: dudoso, porque puede haber cambiado de sujeto.
                        self.atributo(&Sujeto { claro: false, plural_dentro: true, ..s.clone() }, v);
                    }
                    j = v;
                }
            } else if self.es_verbo(j) {
                return;
            }
            j += 1;
        }
    }

    /// Lo que se dice del sujeto detrás de «ser», «estar», «parecer»…: «el agua está muy fría».
    fn atributo(&self, s: &Sujeto, k: usize) {
        let l = |i: usize, x: &str| self.verbos(i).iter().any(|v| en(&v.lema, x));
        let lema_inf = |i: usize, x: &str| self.lee(i).iter().any(|(l, e)| en(l, x) && e.as_bytes().get(2) == Some(&b'N'));
        let mut a = k + 1;
        let mut copula = l(k, COPULA) || self.es(k, "esta estas");
        let casi = !copula && l(k, CASI_COPULA);
        if (l(k, "haber") || self.es(k, "a")) && self.es(a, "sido estado parecido resultado quedado") {
            (a, copula) = (a + 1, true);
        } else if l(k, "ir") && self.es(a, "a") && lema_inf(a + 1, "ser estar parecer quedar") {
            (a, copula) = (a + 2, true);
        } else if l(k, "poder deber soler") && lema_inf(a, "ser estar parecer quedar") {
            (a, copula) = (a + 1, true);
        } else if casi && self.es(a, "a") {
            return;
        }
        if !copula && !casi || l(k, "parecer") && self.es(a, "que") {
            return;
        }
        // «Lo volvió muy observador».
        if casi && (s.fin..k).any(|j| self.es(j, "lo la los las")) {
            return;
        }
        let estar = l(k, "estar") || self.es(k, "esta estas");
        let b = a;
        while a < b + 3 && (self.es(a, GRADO) || estar && self.es(a, "algo") || self.t(a).ends_with("mente") || self.es(a, "un") && self.es(a + 1, "poco") || self.es(a, "poco") && a > b && self.es(a - 1, "un")) {
            a += 1;
        }
        let grado = (b..a).any(|j| self.es(j, "muy tan más menos bastante demasiado"));
        for _ in 0..2 {
            // «Filosófica y éticamente cuestionable».
            if self.es(a + 1, "y e o") && self.t(a + 2).ends_with("mente") {
                return;
            }
            let cuando = self.determinante(a + 1).is_some() && self.nombre(a + 2).is_some_and(|n| en(&n.0, TIEMPO));
            if !self.x.llana(a) || self.es(a, NO_ATRIBUTO) || estar && self.es(a, "alto altos") || !(self.x.acaba(a + 1) || self.es(a + 1, TRAS_ADJETIVO) || cuando) {
                return;
            }
            let ad = self.adjetivos(a);
            let ad: Vec<_> = if ad.iter().any(|x| x.1 == "AQ") { ad.into_iter().filter(|x| x.1 == "AQ").collect() } else { ad };
            // «Es médico», «son amigos»: un nombre no tiene por qué concordar. «Quedó prohibido entrar», tampoco.
            let clase = self.x.c(a);
            let nombre = clase.is_some_and(|c| c.solo(&["N"]) && !(self.participio(a) && self.es(a + 1, "por")) || casi && (c.tiene("N") || c.verbo > 0 || c.tiene("ADV")));
            // «Mi prima es médico»: hay quien lo dice así.
            let oficio = !grado && l(k, "ser") && !self.es(a, "grande grandes joven jóvenes") && (self.lee(a).iter().any(|(_, e)| e.starts_with("NCC")) || self.es(a, "músico técnico crítico político químico físico matemático mecánico ingeniero abogado"));
            let adverbio = oficio || casi && self.lee(a).iter().any(|(_, e)| e.starts_with('R'));
            if ad.is_empty() || nombre && !grado && !estar && !self.es(a, "simpáticos trabajadores listos") || adverbio || self.es(a + 1, "que si") && !self.es(b, "tan") && !(grado && self.es(a - 1, "y e")) && ad.iter().all(|x| x.2 == 'M' && x.3 == 'S') || self.es_infinitivo(a + 1) {
                return;
            }
            // «Ha salido», «está comiendo»: los participios de los tiempos compuestos no llegan aquí.
            // «Sus víctimas fueron vagabundos», «esos idiomas son catalán y gallego»: también son nombres.
            let tambien = l(k, "ser") && !grado && self.lee(a).iter().any(|(_, e)| e.starts_with("NC")) && !self.es(a, "simpáticos trabajadores listos");
            let vale = |x: &(String, &str, char, char)| (s.genero.is_none_or(|g| g == x.2) || x.2 == 'C') && (x.3 == s.numero || x.3 == 'N');
            if !ad.iter().any(vale) {
                let (lema, clase, g, _) = &ad[0];
                let Some(bien) = self.declina(a, lema, clase, s.genero.unwrap_or(*g), s.numero) else { return };
                let firme = copula && !tambien && (s.claro || !s.nucleo.is_empty() && !s.plural_dentro);
                self.pon(firme, a, a + 1, ADJETIVO, "No concuerda con el sujeto.", &[&bien]);
            }
            // «Altos y rubios».
            if !self.es(a + 1, "y e") {
                return;
            }
            a += 2;
        }
    }

    // ─── el artículo y el adjetivo ───

    /// «La casas de la playa son», «una pantalones nuevos», «muchos comida»: el nombre está bien y la errata es el artículo.
    /// «Un toma y daca», «poco a poco verás», «demasiado cara», «un chuleta»: parecen mal concordados y no lo están.
    fn sin_culpa(&self, h: &Hallazgo) -> bool {
        let Some(i) = self.x.f.iter().position(|f| f.ini == h.ini).filter(|_| h.regla == ARTICULO || h.regla == ADJETIVO) else { return false };
        let j = i + 1;
        let persona = |k: usize| self.es(k, "chuleta plumilla coleta gafa cerebrito caraja gorrilla rata cabra notas cocinilla cabecilla borde electro");
        (i..i + 3).any(|k| self.es(k, "toma") && self.es(k + 1, "y") && self.es(k + 2, "daca"))
            || self.es(i, "poco") && i > 1 && self.es(i - 1, "a") && self.es(i - 2, "poco")
            || self.es(i, "demasiado poco") && !self.adjetivos(j).is_empty() && !self.es(j, "gente")
            || self.es(i, "un una el la al del ese este otro los don") && persona(j)
            || self.es(i, "el al del un") && self.es(j, "manos") && self.es(j + 1, "libres")
            || self.es(i, "los") && self.es(j, "don")
            // «Tu aludes» es «tú aludes».
            || self.es(i, "tu") && self.verbos(j).iter().any(|v| v.persona == '2' && v.numero == 'S' && v.modo == 'I')
            || self.es(i, "un el al del ese este los unos estos esos nuevo buen gran verdadero") && (i..i + 3).any(|k| self.es(k, "gasolina diésel híbrido") || self.es(k, "clase serie") && self.x.f.get(k + 1).is_some_and(|f| f.tipo == Tipo::Cifra || f.palabra() && f.txt.chars().count() == 1 && !en(&f.txt, "y e o a")))
            // «Los azul marino», «las gris perla».
            || self.es(i, "los las unos unas") && self.es(j, "azul gris verde rojo marrón amarillo rosa") && self.es(j + 1, "marino cielo perla claro oscuro botella sangre pálido chillón limón turquesa")
            || self.es(i, "puro pura") && self.es(j, "y") && self.t(j + 1).ends_with("mente")
    }

    fn articulos(&self, fijas: &mut Vec<Hallazgo>) {
        fijas.retain(|h| !self.sin_culpa(h));
        for h in fijas.iter_mut().filter(|h| h.regla == ARTICULO && h.propuestas.len() > 1) {
            let Some(i) = self.x.f.iter().position(|f| f.ini == h.ini) else { continue };
            let j = i + 1;
            let (Some((dg, dn)), Some((_, g, n))) = (DET.iter().find_map(|f| f.iter().position(|w| *w == self.t(i))).map(|c| (if c % 2 == 0 { 'M' } else { 'F' }, if c < 2 { 'S' } else { 'P' })), self.nombre(j)) else { continue };
            if n == dn || n == 'N' {
                continue;
            }
            let adj = self.adjetivos(j + 1).iter().any(|a| a.3 == n) && !self.adjetivos(j + 1).iter().any(|a| a.3 == dn);
            let verbo = (j + 1..j + 9).take_while(|k| !self.corta(*k)).find(|k| self.es_verbo(*k)).is_some_and(|k| {
                let v: Vec<Verbo> = self.verbos(k).into_iter().filter(|v| v.persona == '3' && v.modo != 'M').collect();
                self.empieza(i) && !v.is_empty() && v.iter().all(|v| v.numero == n)
            });
            // «La llaves», «mi cosas»: lo que se olvida es la ese del artículo.
            let olvido = n == 'P' && !(j + 1..j + 6).take_while(|k| !self.corta(*k)).find(|k| self.es_verbo(*k)).is_some_and(|k| self.empieza(i) && self.verbos(k).iter().any(|v| v.modo != 'M' && v.numero == 'S'));
            // «Estas ejercicio son»: el verbo ya dice que son varios.
            let varios = dn == 'P' && (j + 1..j + 4).take_while(|k| !self.corta(*k)).find(|k| self.es_verbo(*k)).is_some_and(|k| self.verbos(k).iter().all(|v| v.numero == 'P'));
            if !varios && (g != 'C' && g != dg || adj || verbo || olvido) && !self.es(i, "muchos muchas pocos pocas demasiados demasiadas tantos tantas varios varias") {
                let fin = format!(" {}", self.t(j));
                h.propuestas.sort_by_key(|p| !p.to_lowercase().ends_with(&fin));
            }
        }
    }

    /// «Demasiado coches», «mucho perros».
    fn cuantos(&self, i: usize) {
        if self.es(i, "mucho muchos tanto tantos demasiado demasiados") && self.es(i + 1, "hambre") {
            let r = self.t(i).trim_end_matches(['o', 's']);
            return self.pon(true, i, i + 1, ARTICULO, "«Hambre» es femenino, aunque se diga «el hambre».", &[&format!("{r}a")]);
        }
        if !self.es(i, "demasiado demasiada mucho mucha") || self.es(i, "mucho") && i > 0 && self.es(i - 1, "lo") {
            return;
        }
        let j = i + 1;
        let Some((_, g, 'P')) = self.nombre(j) else { return };
        if g == 'C' || !self.lee(j).iter().all(|(_, e)| e.starts_with("NC")) || !self.x.c(j).is_some_and(|c| c.solo(&["N"])) {
            return;
        }
        let r = self.t(i).trim_end_matches(['o', 'a']);
        self.pon(true, i, i + 1, ARTICULO, format!("Va con «{}»: también en plural.", self.t(j)), &[&format!("{r}{}", if g == 'F' { "as" } else { "os" })]);
    }

    /// «Todos las noches», «ambos hermanas».
    fn todos(&self, i: usize) {
        if self.es(i, "ambos ambas") && let Some((_, g, 'P')) = self.nombre(i + 1) && self.x.c(i + 1).is_some_and(|c| c.solo(&["N"])) && g != 'C' {
            self.pon(true, i, i + 1, ARTICULO, format!("No concuerda con «{}».", self.t(i + 1)), &[if g == 'F' { "ambas" } else { "ambos" }]);
        }
        if !self.es(i, "todo toda todos todas") || i > 0 && self.es(i - 1, "sobre ante del con lo la los las de") || !self.es(i + 1, "el la los las mis tus sus nuestros nuestras estos estas esos esas") {
            return;
        }
        let (Some((dg, dn)), Some((_, g, n))) = (self.determinante(i + 1), self.nombre(i + 2)) else { return };
        if self.es_verbo(i + 2) || en(self.t(i + 2), A_TONICA) || n != dn || dn == 'S' && self.t(i).ends_with('s') || g != 'C' && dg != 'C' && g != dg || dn == 'S' && self.t(i).ends_with('o') || (0..i).any(|k| self.es(k, "lo")) {
            return;
        }
        let g = if dg == 'C' { g } else { dg };
        let bien = match (g, dn) { ('F', 'S') => "toda", ('F', _) => "todas", ('M', 'S') => "todo", ('M', _) => "todos", _ => return };
        self.pon(true, i, i + 1, ARTICULO, format!("No concuerda con «{} {}».", self.t(i + 1), self.t(i + 2)), &[bien]);
    }

    /// «La mano derecho», «una casa preciosos»: solo adjetivos que dicen cómo es la cosa, no cómo está alguien.
    fn pegado(&self, i: usize) {
        const FIRMES: &str = "derecho izquierdo precioso bonito bueno malo feo nuevo viejo largo corto ancho estrecho caro barato moderno antiguo blanco negro rojo amarillo pequeño hermoso maravilloso estupendo magnífico famoso peligroso sabroso rico delicioso redondo cuadrado grueso delgado oscuro español francés inglés italiano alemán";
        let Some((dg, dn)) = self.determinante(i) else { return };
        let (j, a) = (i + 1, i + 2);
        if i > 0 && self.es(i - 1, "de del con en sin a por para al y o entre desde hacia sobre tan más muy") && i > 1 && (self.nombre(i - 2).is_some() || !self.adjetivos(i - 2).is_empty()) {
            return;
        }
        let Some((_, g, n)) = self.nombre(j) else { return };
        // «Unas películas muy divertidos».
        if self.es(i, "un una unos unas") && self.es(a, "muy") && n == dn && g == dg && self.x.acaba(a + 2) {
            let ad = self.adjetivos(a + 1);
            if !ad.is_empty() && !ad.iter().any(|x| (x.2 == g || x.2 == 'C') && (x.3 == n || x.3 == 'N')) && let Some(b) = self.declina(a + 1, &ad[0].0, ad[0].1, g, n) {
                self.pon(false, a + 1, a + 2, ADJETIVO, format!("No concuerda con «{}».", self.t(j)), &[&b]);
            }
        }
        if !self.x.llana(a) || self.x.c(j).is_some_and(|c| c.verbo > 0) || !(self.x.acaba(a + 1) || self.es(a + 1, TRAS_ADJETIVO) || self.es(a + 1, CLITICOS) || self.es_verbo(a + 1)) || en(self.t(j), AMBOS) || n != dn || dg != 'C' && g != dg && !en(self.t(j), A_TONICA) || g == 'C' {
            return;
        }
        let ad: Vec<_> = self.adjetivos(a).into_iter().filter(|x| x.1 == "AQ").collect();
        let Some((lema, _, _, _)) = ad.iter().find(|x| en(&x.0, FIRMES)) else { return };
        // «Los idiomas español y francés».
        if ad.iter().any(|x| (x.2 == g || x.2 == 'C') && (x.3 == n || x.3 == 'N')) || n == 'P' && self.es(a + 1, "y e o") || self.es(j, "color tono par") || en(self.t(j), TIEMPO) {
            return;
        }
        if let Some(b) = self.declina(a, lema, "AQ", g, n) {
            self.pon(true, a, a + 1, ADJETIVO, format!("No concuerda con «{}».", self.t(j)), &[&b]);
        }
    }

    // ─── «le» y «les» ───

    /// «A mis padres le gusta», «le dije a mis amigos».
    fn les(&self, i: usize) {
        const M: &str = "Se refiere a varios: «les».";
        if self.es(i, "a") && (i == 0 || self.x.abre(i) || self.es(i - 1, "y pero pues")) {
            let varios = if self.es(i + 1, "ellos ellas ustedes todos todas ambos ambas") { Some(i + 2) } else { self.grupo(i + 1).filter(|s| s.numero == 'P' && !s.choca && !en(&s.nucleo, TIEMPO)).map(|s| s.fin) };
            if let Some(mut j) = varios {
                while self.es(j, "no ya nunca siempre también tampoco solo sólo") {
                    j += 1;
                }
                if self.es(j, "le") && self.es_verbo(j + 1) {
                    self.pon(true, j, j + 1, LE_LES, M, &["les"]);
                }
            }
        }
        const DATIVO: &str = "decir dar contar pedir preguntar gustar encantar regalar enseñar comprar mandar escribir explicar ofrecer prometer quitar robar prestar devolver enviar entregar doler pasar parecer interesar molestar importar comunicar recordar agradecer deber exigir permitir prohibir servir traer hacer poner";
        const SE: &str = "caer romper olvidar perder escapar ocurrir morir acabar estropear hacer pasar";
        if self.es(i, "le") && self.x.palabra(i + 1) && (self.es_verbo(i + 1) || self.x.c(i + 1).is_some_and(|c| c.verbo > 0)) {
            let mut k = i + 1;
            // «Le he dicho a mis padres».
            if self.verbos(k).iter().any(|v| v.lema == "haber") && self.participio(k + 1) {
                k += 1;
            }
            if !self.lee(k).iter().any(|(l, e)| e.starts_with('V') && (en(l, DATIVO) || en(l, SE) && i > 0 && self.es(i - 1, "se"))) {
                return;
            }
            let mut j = k + 1;
            if !self.es(j, "a") && self.determinante(j).is_some() && self.nombre(j + 1).is_some() {
                j += 2;
            }
            if !self.es(j, "a") {
                return;
            }
            let Some(s) = self.grupo(j + 1).filter(|s| s.numero == 'P' && !s.choca && !en(&s.nucleo, TIEMPO)) else { return };
            // «A las tres», «a los dos días», «a mis espaldas».
            if self.nombre(j + 2).is_none() || en(&s.nucleo, "espalda orden anchas") {
                return;
            }
            self.pon(true, i, i + 1, LE_LES, M, &["les"]);
        }
        // «Me se cayó».
        if self.es(i, "me te") && self.es(i + 1, "se") && self.es_verbo(i + 2) {
            let w = self.t(i);
            self.pon(true, i, i + 2, LE_LES, format!("El orden es «se {w}»."), &[&format!("se {w}")]);
        }
    }

    /// «Nos falta dos sillas», «las canciones me encanta».
    fn gustar(&self, i: usize) {
        if !self.es(i, "me te le nos os les") {
            return;
        }
        let k = i + 1;
        // «Nos hace falta dos personas».
        if self.es(k, "hace hacía hizo hará") && self.es(k + 1, "falta") && (self.es(k + 2, "dos tres cuatro cinco seis siete ocho nueve diez muchos muchas varios varias") || self.determinante(k + 2).is_some_and(|d| d.1 == 'P')) && self.nombre(k + 3).is_some_and(|n| n.2 == 'P') {
            let b = match self.t(k) { "hace" => "hacen", "hacía" => "hacían", "hizo" => "hicieron", _ => "harán" };
            self.pon(true, k, k + 1, SUJETO, "Lo que hace falta es plural: el verbo también.", &[b]);
        }
        // «No me gusta los lunes.»: sin nada detrás, los lunes son lo que gusta.
        let solo = (i == 0 || i == 1 && self.es(0, "no")) && self.es(k, "gusta encanta") && self.determinante(k + 1).is_some_and(|d| d.1 == 'P') && self.nombre(k + 2).is_some() && self.x.acaba(k + 3) && self.t(k + 3) != ",";
        // «Me gustan cocinar».
        if self.es_infinitivo(k + 1) && !self.lee(k + 1).iter().any(|(_, e)| e.starts_with('N')) && !(i > 0 && self.es(i - 1, "que")) && let Some(v) = self.verbos(k).into_iter().find(|v| v.persona == '3' && v.numero == 'P' && v.modo == 'I' && en(&v.lema, "gustar encantar apetecer molestar divertir fascinar")) && let Some(b) = self.conjuga(&v, 'I', v.tiempo, '3', 'S') {
            return self.pon(true, k, k + 1, SUJETO, "Lo que gusta es hacer algo: el verbo va en singular.", &[&b]);
        }
        let Some(v) = self.verbos(k).into_iter().find(|v| v.persona == '3' && v.numero == 'S' && v.modo == 'I' && en(&v.lema, PSICO)) else { return };
        let conj = || self.conjuga(&v, 'I', v.tiempo, '3', 'P');
        // «No me queda ganas de discutir».
        if self.es(k + 1, "ganas fuerzas") && en(&v.lema, "quedar faltar sobrar") && let Some(b) = conj() {
            return self.pon(true, k, k + 1, SUJETO, format!("Va con «{}»: también en plural.", self.t(k + 1)), &[&b]);
        }
        // «Me encanta los días de lluvia», «a todos nos gusta las vacaciones», «te queda muy bien esos pantalones».
        let mut q = k + 1;
        while q < k + 3 && self.es(q, "muy mucho bien mal genial fatal tan") {
            q += 1;
        }
        if self.determinante(q).is_some_and(|d| d.1 == 'P') && let Some((l, _, 'P')) = self.nombre(q + 1) && !self.es_verbo(q + 1) {
            let de = self.es(q + 2, "de") && self.nombre(q + 3).is_some();
            let infinitivo = (q + 2..q + 8).take_while(|j| self.x.palabra(*j)).any(|j| self.es_infinitivo(j) || self.es(j, "que") && !self.es(q, "los las"));
            let gusta = en(&v.lema, "gustar encantar") && (!en(&l, TIEMPO) || de && en(&l, "día tarde noche mañana")) && !infinitivo;
            let queda = en(&v.lema, "quedar sentar") && q > k + 1 && !en(&l, TIEMPO);
            if (gusta || queda) && let Some(b) = conj() {
                return self.pon(true, k, k + 1, SUJETO, format!("Lo que {} es plural: el verbo también.", self.t(k)), &[&b]);
            }
        }
        // «Os sobra motivos».
        if en(&v.lema, "sobrar faltar") && self.x.c(k + 1).is_some_and(|c| matches!(c.nombre.as_str(), "NMP" | "NFP")) && !self.es_verbo(k + 1) && let Some(b) = conj() {
            return self.pon(true, k, k + 1, SUJETO, format!("Va con «{}»: también en plural.", self.t(k + 1)), &[&b]);
        }
        if self.es(k, "gusta") && !solo && !self.es(k + 1, "dos tres cuatro mucho muchísimo tanto") {
            return;
        }
        let j = k + 1 + usize::from(self.es(k + 1, "mucho muchísimo tanto solo sólo aún todavía ya también"));
        let cifra = self.es(j, "dos tres cuatro cinco seis siete ocho nueve diez veinte muchos muchas pocos pocas varios varias algunos algunas");
        if !cifra && self.determinante(j).is_none_or(|d| d.1 != 'P') {
            return;
        }
        let Some((nucleo, _, 'P' | 'N')) = self.nombre(j + 1) else { return };
        let plazo = en(&nucleo, TIEMPO) && !en(&v.lema, "faltar quedar sobrar");
        // «Me importa los precios que pongan», «me preocupa dos cosas»: el sujeto es lo que sigue, salvo que haya un infinitivo o un «que».
        let otro = v.lema != "doler" && (j + 2..j + 7).take_while(|q| self.x.palabra(*q)).any(|q| self.es_infinitivo(q) && !(cifra && self.es(q - 1, "para por"))) || self.es(k + 1, "que") || en(&v.lema, "quedar") && plazo && !cifra;
        // «Le importa tres pimientos».
        if plazo && !solo || otro || (j..j + 4).any(|q| self.es(q, "pimientos pepinos cojones huevos narices pares")) || self.x.c(j + 1).is_some_and(|c| c.verbo == 2) {
            return;
        }
        if let Some(b) = self.conjuga(&v, 'I', v.tiempo, '3', 'P') {
            self.pon(true, k, k + 1, SUJETO, format!("Lo que {} es plural: el verbo también.", self.t(k)), &[&b]);
        }
    }

    /// «A ella la gusta bailar», «todos los días viene muchos turistas».
    fn sueltos(&self, i: usize) {
        if self.es(i, "la las") && self.verbos(i + 1).iter().any(|v| v.lema == "gustar") && self.es_verbo(i + 1) {
            self.pon(true, i, i + 1, LE_LA, "La persona a la que le gusta algo va con «le» o «les».", &[if self.es(i, "la") { "le" } else { "les" }]);
        }
        if !self.es_verbo(i) || !(self.es(i + 1, "muchos muchas varios varias pocos pocas algunos algunas demasiados demasiadas mis tus sus nuestros nuestras unos unas dos tres cuatro cinco") || self.es(i + 1, "los las estos estas esos esas") && self.nombre(i + 2).is_some_and(|n| en(&n.0, usos::PERSONA))) || i > 0 && self.es(i - 1, "lo la los las que quien él ella") {
            return;
        }
        let Some(v) = self.verbos(i).into_iter().find(|v| v.persona == '3' && v.numero == 'S' && v.modo == 'I' && en(&v.lema, "venir llegar salir entrar existir asistir acudir aparecer morir nacer ocurrir suceder surgir desaparecer faltar sobrar")) else { return };
        // «El tren llega dos horas tarde», «Juan viene unos días»: ya hay quien viene.
        let desde = (0..i).rev().find(|k| self.corta(*k) || self.es(*k, "y e pero")).map_or(0, |k| k + 1);
        let hay = (desde..i).any(|k| self.nombre(k).is_some_and(|n| n.2 == 'S' && !en(&n.0, TIEMPO)) || k > 0 && empieza_mayuscula(&self.x.f[k].txt)) && !self.es(i + 1, "muchos muchas");
        if !hay && self.nombre(i + 2).is_some_and(|n| n.2 == 'P' && !en(&n.0, TIEMPO)) && let Some(b) = self.conjuga(&v, v.modo, v.tiempo, '3', 'P') {
            self.pon(true, i, i + 1, SUJETO, format!("El sujeto es «{} {}»: el verbo va en plural.", self.t(i + 1), self.t(i + 2)), &[&b]);
        }
    }

    // ─── preposiciones ───

    fn preposicion(&self, i: usize) {
        let lema = |l: &str| self.lee(i).iter().any(|(x, e)| x == l && e.starts_with('V'));
        let j = i + 1;
        const DET1: &str = "el la los las un una mi mis tu tus su sus nuestro nuestra este esta estos estas ese esa eso esto lo";
        let de = |k: usize| if self.x.f.get(k).is_some_and(|f| f.txt == "el") { (k + 1, "del".to_string()) } else { (k, "de".into()) };
        if lema("depender") && self.es(j, "en") && (self.es(j + 1, DET1) || self.es(j + 1, "ti mí él ella ellos nosotros si")) && !self.es(j + 2, "medida parte mayoría actualidad caso fondo") {
            let (fin, b) = de(j + 1);
            self.pon(true, j, fin.max(j + 1), PATRON_GRAMATICA, "Se depende «de» algo.", &[&b]);
        }
        if lema("casar") && self.es(j, "a") && self.es(j + 1, "un una mi su otro otra") && (self.nombre(j + 2).is_some_and(|n| !en(&n.0, TIEMPO)) || !self.adjetivos(j + 2).is_empty()) && i > 0 && self.es(i - 1, "me te se nos os") {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, "Alguien se casa «con» otra persona.", &["con"]);
        }
        if lema("llegar") && self.es(j, "en") && self.x.f.get(j + 1).is_some_and(|f| f.palabra() && self.p.lee_palabra(&f.txt).iter().any(|(_, e)| e.starts_with("NP") && e.ends_with("G00"))) {
            self.pon(false, j, j + 1, PATRON_GRAMATICA, "Se llega «a» un lugar.", &["a"]);
        }
        if self.es(j, "que") && !(i > 0 && self.determinante(i - 1).is_some()) {
            if lema("insistir") || lema("confiar") && self.es_verbo(i) && !(i > 0 && self.es(i - 1, "lo la los las le les")) {
                let f = self.t(i).to_string();
                self.pon(true, j, j + 1, DEQUE, format!("Falta «en»: «{f} en que»."), &["en que"]);
            }
            // «Me enteré que», con el pronombre en la misma persona.
            let cual = [("me", '1', 'S'), ("te", '2', 'S'), ("nos", '1', 'P'), ("se", '3', 'S'), ("se", '3', 'P')];
            if i > 0 && (lema("enterar") || lema("alegrar") && !self.es(i - 1, "se") || lema("arrepentir")) && self.verbos(i).iter().any(|v| cual.contains(&(self.t(i - 1), v.persona, v.numero))) && !(i > 1 && self.es(i - 2, "lo la los las qué")) {
                self.pon(true, j, j + 1, DEQUE, "Aquí falta «de»: «de que».", &["de que"]);
            }
        }
        if self.es(i, "acuerdo") && i > 0 && self.es(i - 1, "de") && self.es(j, "de del") && (self.es(j, "del") || self.es(j + 1, DET1)) && !self.es(j + 1, "antemano entrada") && (0..i).any(|q| self.verbos(q).iter().any(|v| v.lema == "estar")) {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, "Se está de acuerdo «con» algo.", &[if self.es(j, "del") { "con el" } else { "con" }]);
        }
        // «Vi Juan en la plaza»: solo cuando el verbo ya dice que quien ve soy yo.
        if self.es_verbo(i) && self.persona_propia(j) && !(i > 0 && self.es(i - 1, "me te se nos os lo la le")) {
            let v = self.verbos(i);
            if v.iter().any(|v| en(&v.lema, "ver conocer llamar visitar ayudar invitar saludar encontrar buscar esperar querer acompañar")) && v.iter().all(|v| v.modo == 'I' && (v.persona != '3')) && !(self.lema(i, "visitar conocer ver") && self.p.lee_palabra(&self.x.f[j].txt).iter().any(|(_, e)| e.starts_with("NP") && e.contains('G'))) {
                self.pon(false, i, j + 1, PATRON_GRAMATICA, "Delante de una persona, este verbo lleva «a».", &[&format!("{} a {}", self.t(i), self.x.f[j].txt)]);
            }
        }
    }

    // ─── tiempos y modos ───

    /// El verbo de lo que sigue a «que», saltando un sujeto corto: «quiero que mi hermana viene».
    fn verbo_de(&self, i: usize) -> Option<usize> {
        let mut j = i;
        let salta = |mut j: usize| {
            while self.es(j, CLITICOS) && !(self.es(j, "la los las") && self.nombre(j + 1).is_some() && !self.es_verbo(j + 1)) || self.es(j, "ya nunca siempre también hoy mañana aquí todos todo encima") {
                j += 1;
            }
            j
        };
        j = salta(j);
        if !self.es_verbo(j) && let Some(s) = self.uno(j) {
            j = salta(s.fin);
        } else if self.es(j, "usted ustedes nadie alguien esto eso vosotros") {
            j = salta(j + 1);
        } else if j > i && self.es(j - 1, "la los las") && self.lee(j).iter().any(|(_, e)| e.starts_with("NC")) && (self.es_verbo(j + 1) || self.es_verbo(j + 2)) {
            // «Sin que la llama suba».
            j = if self.es_verbo(j + 1) { j + 1 } else { j + 2 };
        }
        // Detrás de «me», «ayudas» no es un nombre.
        let tras = j > i && self.es(j - 1, "me te se le nos os les no") && self.x.llana(j) && !self.verbos(j).is_empty();
        // «Quiere que limpio mi cuarto».
        let tras = tras || j == i && self.x.llana(j) && self.determinante(j).is_none() && self.determinante(j + 1).is_some() && !self.verbos(j).is_empty() && !self.es(j, "como para entre sobre bajo una uno");
        ((self.es_verbo(j) || tras) && j < i + 9).then_some(j)
    }

    /// Pasa a subjuntivo el verbo de `j`, si solo puede ser indicativo. `pasado`: «quería que vinieras».
    fn a_subjuntivo(&self, firme: bool, j: usize, pasado: bool, tiempos: &str, porque: &str) {
        let v = self.verbos(j);
        // «Espero que halla sitio» es «haya».
        // «Creo que hace un año».
        if self.es(j, "cuesta") && self.es(j + 1, "arriba abajo") || self.es(j, "así aveces") {
            return;
        }
        if self.es(j, "hace hacía") && (j + 1..j + 4).any(|k| self.nombre(k).is_some_and(|n| en(&n.0, TIEMPO))) {
            return;
        }
        // «Seria» es «sería», no de «seriar».
        if self.es(j, "seria serias") {
            return;
        }
        if v.iter().any(|v| v.modo == 'S') || self.es(j, "halla hallan") || self.x.c(j).is_some_and(|c| c.tiene("VS")) {
            return;
        }
        let ind: Vec<&Verbo> = v.iter().filter(|v| v.modo == 'I' && tiempos.contains(v.tiempo)).collect();
        if ind.is_empty() {
            return;
        }
        let mut bien: Vec<String> = ind.iter().filter_map(|v| self.conjuga(v, 'S', if pasado { 'I' } else { 'P' }, v.persona, v.numero)).collect();
        bien.sort_by_key(|w| std::cmp::Reverse(self.x.lx.busca(w).map_or(0, |e| e.frec)));
        bien.dedup();
        let bien: Vec<&str> = bien.iter().map(String::as_str).take(2).collect();
        self.pon(firme, j, j + 1, MODO, porque, &bien);
    }

    fn subjuntivo(&self, i: usize) {
        let tras_nombre = i > 0 && (self.determinante(i - 1).is_some() && (!self.es(i - 1, "la los las") || self.nombre(i).is_some()) || self.es(i - 1, "el un del al gran toda de sin ninguna que tanto como varias algunas muchas") || self.nombre(i).is_some() && (!self.adjetivos(i - 1).is_empty() || self.es(i, "duda dudas") && !self.es(i - 1, "no nadie")))
            // «Espera que cojo las llaves».
            || self.es(i, "espera espérate esperate espere esperad esperen logro") && !(i > 0 && self.es(i - 1, "se me lo no"));
        let v = self.verbos(i);
        let l = |x: &str| self.lee(i).iter().any(|(l, e)| e.starts_with('V') && (e.as_bytes().get(2) != Some(&b'P') || i > 0 && self.lee(i - 1).iter().any(|h| h.0 == "haber")) && en(l, x));
        let pasado = !v.is_empty() && v.iter().filter(|v| v.modo != 'M').all(|v| matches!((v.modo, v.tiempo), ('I', 'I' | 'S' | 'C') | ('S', 'I')));
        if self.es(i, "ojalá") {
            let j = i + 1 + usize::from(self.es(i + 1, "que"));
            if let Some(j) = self.verbo_de(j) {
                let c = self.verbos(j).iter().any(|v| v.tiempo == 'C');
                self.a_subjuntivo(true, j, c, "PFC", "Detrás de «ojalá», el verbo va en subjuntivo.");
            }
            return;
        }
        // «Antes de que llega», «para que viene».
        let nexo = [("antes de que", true), ("a menos que", true), ("con tal de que", true), ("a fin de que", true), ("en caso de que", true), ("sin que", true), ("para que", false)].into_iter().find(|(n, _)| n.split(' ').enumerate().all(|(k, w)| self.t(i + k) == w));
        if let Some((n, firme)) = nexo && !self.pregunta() {
            let j = i + n.split(' ').count();
            let saber = i > 0 && self.lee(i - 1).iter().any(|(l, e)| en(l, "saber preguntar entender ver") || en(l, "decir explicar") && !(e.starts_with("VMI") && i > 1 && self.es(i - 2, "lo la")));
            if !saber && let Some(k) = self.verbo_de(j) && !(n == "para que" && self.es(k, "es son sirve sirven quiere quieres")) {
                self.a_subjuntivo(firme || k > j, k, self.verbos(k).iter().all(|v| matches!(v.tiempo, 'I' | 'S')), "PFSI", &format!("Detrás de «{n}», el verbo va en subjuntivo."));
            }
            return;
        }
        if self.es(i, "importante necesario posible imposible probable conveniente preferible fundamental esencial imprescindible mejor normal lógico raro extraño lástima pena") && self.es(i + 1, "que") {
            let ser = (1..4).filter(|d| *d <= i).map(|d| i - d).find(|k| self.es(*k, "es era sería fue será parece resulta sea veo")) ;
            // «Es tan importante que merece…» dice lo que pasa.
            if (1..3).any(|d| i >= d && self.es(i - d, "tan")) {
                return;
            }
            if let Some(k) = ser && (k + 1..i).all(|q| self.es(q, GRADO) || self.es(q, "no una lo") && self.es(i, "lástima pena normal lógico raro extraño mejor") && !self.es(q, "lo")) && let Some(j) = self.verbo_de(i + 2) {
                self.a_subjuntivo(!self.es(i, "mejor lástima pena normal lógico raro extraño"), j, self.es(k, "era sería fue"), "PF", &format!("Detrás de «{} que», el verbo va en subjuntivo.", self.t(i)));
            }
            return;
        }
        if !self.es(i + 1, "que") || tras_nombre || self.x.muda[i] {
            return;
        }
        let j = i + 2;
        let que = |t: &str| format!("Detrás de «{t} que», el verbo va en subjuntivo.");
        let quiere = l("querer desear preferir necesitar pedir exigir permitir impedir evitar recomendar aconsejar lograr conseguir esperar rogar suplicar dudar") || self.es(i, "falta") && i > 0 && self.lee(i - 1).iter().any(|(l, _)| l == "hacer");
        if quiere && !(l("dudar") && (self.niega(i) || self.pregunta() || (0..i).any(|k| self.es(k, "no nadie nunca")))) && !(l("pedir") && self.es(i, "pida")) {
            let Some(k) = self.verbo_de(j) else { return };
            // «Quería decir que» no es querer; «espero que vendrá» se admite.
            let seguro = l("querer desear preferir necesitar exigir permitir impedir evitar esperar pedir dudar") || self.es(i, "falta");
            self.a_subjuntivo(seguro, k, pasado, if pasado { "PISF" } else { "P" }, &que(self.t(i)));
            return;
        }
        if l("creer pensar parecer") && self.niega(i) && !self.pregunta() && v.iter().any(|v| v.modo == 'I' && en(&v.lema, "creer pensar parecer")) {
            let Some(k) = self.verbo_de(j) else { return };
            let yo = v.iter().any(|v| v.modo == 'I' && v.tiempo == 'P' && v.persona == '1' && v.numero == 'S');
            self.a_subjuntivo(yo, k, pasado, if pasado { "IS" } else { "P" }, &format!("Detrás de «no {} que», el verbo va en subjuntivo.", self.t(i)));
        }
    }

    fn niega(&self, i: usize) -> bool {
        i > 0 && self.es(i - 1, "no tampoco") || i > 1 && self.es(i - 1, "me te le nos") && self.es(i - 2, "no tampoco")
    }

    /// «Si tendría dinero, viajaría».
    fn condicional(&self, i: usize) {
        let antes = (0..=i).any(|k| self.t(k) == "¿") || !self.x.f.iter().any(|f| f.es("¿")) && self.pregunta();
        if !self.es(i, "si") || antes || self.es(i + 1, "bien acaso") {
            return;
        }
        let Some(j) = self.verbo_de(i + 1) else { return };
        // «Si mañana lloverá, nos quedamos en casa», «si tenga dinero, iré».
        let al_principio = i == 0 || self.x.f[i - 1].tipo == Tipo::Signo && !self.es(i - 1, ", ( « ¿") || (self.es(i - 1, "que") && self.verbos(j).iter().any(|v| v.modo == 'S') || self.es(i - 1, "pero y")) && self.t(j) != "será";
        let todas = self.verbos(j);
        let futuro = !todas.is_empty() && todas.iter().all(|v| v.modo == 'I' && v.tiempo == 'F');
        let presente = !todas.is_empty() && todas.iter().all(|v| v.modo == 'S' && v.tiempo == 'P' || v.modo == 'M') && todas.iter().any(|v| v.modo == 'S');
        if self.x.f.iter().any(|f| f.es("¡")) {
            return;
        }
        if futuro || presente {
            let coma = (j + 1..self.x.f.len()).find(|k| self.t(*k) == ",");
            let sigue = coma.is_some_and(|c| (c + 1..self.x.f.len()).any(|k| self.es_verbo(k) || !self.verbos(k).is_empty()) && !(c + 1..self.x.f.len()).any(|k| self.lee(k).iter().any(|(l, e)| e.starts_with('V') && en(l, "saber ignorar preguntar dudar depender decir ver"))));
            let sabe = (0..i).any(|k| self.lee(k).iter().any(|(l, e)| e.starts_with('V') && en(l, "saber preguntar dudar ver decir averiguar pensar")));
            if al_principio && sigue && !sabe && let Some(v) = todas.iter().find(|v| v.modo != 'M' && v.persona == '3').or(todas.iter().find(|v| v.modo != 'M')) && !(futuro && j == i + 2 && self.es(i + 1, "no")) && let Some(b) = self.conjuga(v, 'I', 'P', v.persona, v.numero) {
                self.pon(true, j, j + 1, MODO, format!("Detrás de «si» no va «{}»: va «{b}».", self.t(j)), &[&b]);
            }
            return;
        }
        let c: Vec<Verbo> = self.verbos(j).into_iter().filter(|v| v.modo == 'I' && v.tiempo == 'C').collect();
        let Some(v) = c.iter().find(|v| v.persona == '3').or(c.first()) else { return };
        let empieza = i == 0 || self.x.f[i - 1].tipo == Tipo::Signo && !self.x.f[i - 1].es("«") || self.es(i - 1, "como");
        // «No sé si tendría»: es una pregunta por dentro.
        let pregunta = (0..i).any(|k| self.lee(k).iter().any(|(l, e)| e.starts_with('V') && en(l, "saber preguntar dudar decidir ver averiguar imaginar pensar ignorar decir discutir plantear cuestionar entender comprobar consultar estudiar analizar valorar debatir")) || self.es(k, "duda pregunta cuestión incógnita"));
        let otra = (0..self.x.f.len()).any(|k| k != j && self.verbos(k).iter().any(|v| v.tiempo == 'C'));
        if pregunta && !(empieza && otra) || !empieza && (!otra || (0..i).any(|k| self.es(k, "claro seguro")) || self.es(i - 1, "o y")) {
            return;
        }
        if let Some(b) = self.conjuga(v, 'S', 'I', v.persona, v.numero) {
            self.pon(empieza && !self.es(i + 1, "no") && (otra || self.es(i.wrapping_sub(1), "como")), j, j + 1, MODO, format!("Detrás de «si» no va «{}»: va «{b}».", self.t(j)), &[&b]);
        }
    }

    /// «Cuando seré mayor», «ayer voy al cine».
    fn futuro(&self, i: usize) {
        let nexo = if self.es(i, "cuando") { 1 } else if self.es(i, "en") && self.es(i + 1, "cuanto") && !self.es(i + 2, "a") || self.es(i, "hasta") && self.es(i + 1, "que") { 2 } else { 0 };
        if nexo > 0 && !self.pregunta() && let Some(j) = self.verbo_de(i + nexo) && self.verbos(j).iter().all(|v| v.tiempo == 'F' && v.modo == 'I') {
            let n = self.x.f.len();
            let empieza = self.x.abre(i) && (i == 0 || self.x.f[i - 1].tipo == Tipo::Signo);
            // Hace falta otra oración que diga qué pasará: «no sé cuando vendrá» es otra cosa.
            let coma = (j + 1..n).find(|k| self.t(*k) == ",").is_some_and(|k| !(j + 1..k).any(|q| self.es_verbo(q)) && (k + 1..n).any(|q| self.lee(q).iter().any(|(_, e)| e.starts_with('V') && !e.starts_with("VMP"))));
            let antes = (0..i).any(|k| self.verbos(k).iter().any(|v| v.tiempo == 'F' && v.lema != "ser")) && !(0..i).any(|k| self.lee(k).iter().any(|(l, e)| e.starts_with('V') && en(l, "saber decir preguntar ver")));
            if empieza && coma || antes {
                self.a_subjuntivo(empieza, j, false, "F", "Para hablar del futuro, aquí va el subjuntivo.");
            }
        }
        // «Te aviso en cuanto lo sabré», «hasta que vendrá».
        if nexo == 2 && !(self.es(i, "hasta") && i > 0 && self.es(i - 1, "creo")) && let Some(j) = self.verbo_de(i + nexo) && self.verbos(j).iter().all(|v| v.tiempo == 'F' && v.modo == 'I') && !(i + nexo..j).any(|k| self.verbos(k).iter().any(|v| v.modo == 'S')) {
            self.a_subjuntivo(true, j, false, "F", "Para hablar del futuro, aquí va el subjuntivo.");
        }
        // «Mañana fui al médico».
        if self.es(i, "mañana") && i == 0 && self.es_verbo(i + 1) && self.verbos(i + 1).iter().all(|v| v.modo == 'I' && v.tiempo == 'S') {
            let v = self.verbos(i + 1);
            let v = v.iter().find(|v| en(&v.lema, "ir")).or(v.first()).cloned();
            if let Some(v) = v && let Some(b) = self.conjuga(&v, 'I', 'F', v.persona, v.numero) {
                self.pon(false, i + 1, i + 2, MODO, "Con «mañana», el verbo no va en pasado.", &[&b]);
            }
        }
        if self.es(i, "ayer anoche anteayer") && self.x.abre(i) && !self.es(i + 1, "que") {
            let mut j = i + 1;
            while self.es(j, CLITICOS) || self.es(j, "yo") {
                j += 1;
            }
            let v = self.verbos(j);
            // «Ayer compre»: le falta la tilde.
            let con = self.t(j).strip_suffix('e').map(|r| format!("{r}é")).filter(|w| self.p.lee_palabra(w).iter().any(|(_, e)| e.starts_with("VMIS1S")));
            if let Some(b) = con && !v.is_empty() && v.iter().all(|v| v.modo != 'I') {
                self.pon(true, j, j + 1, TILDE_CONTEXTO, format!("«{b}», en pasado, lleva tilde."), &[&b]);
            } else if self.es_verbo(j) && v.iter().all(|v| v.modo == 'I' && v.tiempo == 'P' && v.persona == '1' && v.numero == 'S' && v.lema != "haber") && !(j + 1..self.x.f.len()).any(|k| (self.es_verbo(k) || self.es(k - 1, "me te se")) && self.verbos(k).iter().any(|v| v.modo == 'I' && v.tiempo == 'P')) && let Some(b) = self.conjuga(&v[0], 'I', 'S', '1', 'S') {
                self.pon(false, j, j + 1, MODO, format!("Con «{}», el verbo suele ir en pasado.", self.t(i)), &[&b]);
            }
        }
    }

    // ─── palabras y giros ───

    fn sueltas(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        let empieza = i == 0 || self.x.f[i - 1].tipo == Tipo::Signo && !self.x.f[i - 1].es(")");
        // «Haber qué dice», «halla tú».
        if w == "haber" && empieza && self.es(j, "qué quién cómo cuándo dónde cuánto cuál") {
            self.pon(true, i, j + 1, PARECIDA, "«A ver», de mirar o comprobar, va separado y con uve.", &[&format!("a ver {}", self.t(j))]);
        }
        if self.es(i, "halla haya") && empieza && self.es(j, "tú él ella ellos ellas ustedes vosotros") && !self.es(j + 1, "y") && !(j + 1..self.x.f.len()).any(|k| self.es(k, "sido estado hecho dicho")) {
            self.pon(w == "halla", i, j, PARECIDA, "«Allá tú» lleva elle y tilde.", &["allá"]);
        }
        // «Voy haber qué pasa».
        if self.es(i, "voy vas va vamos vais van iba iban") && self.es(j + usize::from(self.es(j, "a")), "haber") {
            let k = j + usize::from(self.es(j, "a")) + 1;
            if self.es(k, "qué que si cómo cuándo dónde quién cuánto cuántos cuál") && !(self.es(k, "que")) && !(k > j + 1 && self.es(k, "si")) {
                self.pon(true, i, k + 1, PARECIDA, "«A ver», de mirar o comprobar, va separado y con uve.", &[&format!("{w} a ver {}", self.t(k))]);
            }
        }
        // «No se que hacer»: con un infinitivo, siempre es una pregunta.
        if self.es(i, "se sé") && i > 0 && self.es(i - 1, "no") && self.es(j, "que") && self.es_infinitivo(j + 1) {
            self.pon(true, i, j + 1, TILDE_CONTEXTO, "«Sé», de saber, y «qué», en una pregunta, llevan tilde.", &["sé qué"]);
        }
        // «Iva a llamarte», «tengo comprar pan».
        if w == "iva" && self.x.f[i].txt != "IVA" && self.es(j, "a") && self.es_infinitivo(j + 1) && !(i > 0 && self.es(i - 1, "el del un sin con de más")) {
            self.pon(true, i, j, PARECIDA, "«Iba», del verbo «ir», va con be.", &["iba"]);
        }
        if self.es(i, "tengo tienes tenemos tenéis tienen tenía teníamos tenían tuve tuvo tuvimos tuvieron tendré tendrá tendremos") && self.es_infinitivo(j) && !self.lee(j).iter().any(|(_, e)| e.starts_with('N')) && !self.es(j, "haber") {
            self.pon(true, i, j, PATRON_GRAMATICA, "Para una obligación hace falta «que».", &[&format!("{w} que")]);
        }
        // «Andé», «andaron», «andara».
        const ANDAR: &[(&str, &str)] = &[("andé", "anduve"), ("andaste", "anduviste"), ("andó", "anduvo"), ("andaron", "anduvieron"), ("andara", "anduviera"), ("andaras", "anduvieras"), ("andaran", "anduvieran"), ("andáramos", "anduviéramos"), ("andase", "anduviese"), ("andasen", "anduviesen")];
        if let Some((_, b)) = ANDAR.iter().find(|p| p.0 == w) {
            self.pon(true, i, j, MODO, "«Andar» es irregular.", &[b]);
        }
        // «Yo conducí» → «conduje»; «yo no cabo» → «quepo».
        let yo = i > 0 && self.es(i - 1, "yo") || i > 1 && self.es(i - 1, "no lo la los las me") && self.es(i - 2, "yo");
        if let Some(r) = sin_tilde(w).strip_suffix("ci") && ["condu", "tradu", "redu", "produ", "introdu", "dedu", "sedu", "indu", "reprodu"].contains(&r) && (yo || w.ends_with('i') || (0..self.x.f.len()).any(|k| self.es(k, "ayer anoche anteayer pasado pasada"))) {
            self.pon(true, i, j, MODO, "En pasado, los verbos en «-ducir» hacen «-duje».", &[&format!("{r}je")]);
        }
        if w == "cabo" && (yo || i > 0 && self.es(i - 1, "no ya")) && (self.es(j, "en por aquí ahí allí dentro") || self.x.acaba(j)) {
            self.pon(true, i, j, MODO, "De «caber», yo «quepo».", &["quepo"]);
        }
        // «Sentaros aquí»: la orden es «sentaos». «Iros» se admite.
        if empieza && ["aros", "eros", "iros"].iter().any(|t| w.ends_with(t)) && w != "iros" && self.lee(i).iter().any(|(_, e)| e.starts_with("VMN") && e.contains(":PP2CP")) && !self.es(i, "deciros comentaros contaros recordaros preguntaros agradeceros haberos informaros avisaros pediros daros") && !(j..self.x.f.len()).take_while(|k| self.x.palabra(*k)).any(|k| self.es_verbo(k) && !self.verbos(k).iter().any(|v| v.persona == '2' && v.numero == 'P')) {
            let r = &w[..w.len() - 3];
            let r = if r.ends_with('i') { format!("{}í", &r[..r.len() - 1]) } else { r.to_string() };
            self.pon(true, i, j, MODO, "Para mandar algo a varios se dice sin erre.", &[&format!("{r}os")]);
        }
        // «Habían mucha gente», «debieron haber muchas quejas».
        let cosa = |k: usize| self.es(k, "muchos muchas pocos pocas varios varias algunos algunas unos unas tantos tantas demasiados demasiadas dos tres cuatro cinco") && !self.participio(k + 1) || self.x.c(k).is_some_and(|c| matches!(c.nombre.as_str(), "NMP" | "NFP"));
        const M: &str = "«Haber», cuando indica que algo existe u ocurre, va siempre en singular.";
        const HAY: &[(&str, &str)] = &[("habían", "había"), ("hubieron", "hubo"), ("habrán", "habrá"), ("habrían", "habría"), ("hayan", "haya"), ("hubieran", "hubiera")];
        if let Some((_, b)) = HAY.iter().find(|p| p.0 == w || p.1 == w) && self.es(j, "mucha tanta poca bastante demasiada gente") && self.nombre(j + usize::from(!self.es(j, "gente"))).is_some() {
            if w != *b {
                self.pon(true, i, j, HABER, M, &[b]);
            }
            // «…y no se podían entrar».
            if let Some(k) = (j..j + 8).find(|k| self.es(*k, "se") && self.es(k + 1, "podían") && self.es_infinitivo(k + 2) && self.x.acaba(k + 3)) {
                self.pon(true, k + 1, k + 2, SUJETO, "«Se podía», sin nadie que lo haga, va en singular.", &["podía"]);
            }
        }
        const AUX: &[(&str, &str)] = &[("debieron", "debió"), ("pudieron", "pudo"), ("debían", "debía"), ("podrán", "podrá"), ("deberán", "deberá"), ("deberían", "debería"), ("pudieran", "pudiera"), ("iban", "iba"), ("van", "va")];
        if let Some((_, b)) = AUX.iter().find(|p| p.0 == w) {
            let k = j + usize::from(self.es(j, "de a"));
            if self.es(k, "haber") && cosa(k + 1) {
                self.pon(true, i, j, HABER, M, &[b]);
            }
        }
        // «Hecha sal a la sopa», «hecha un vistazo».
        if self.es(i, "hecha hecho") && empieza && self.x.llana(j) {
            let cae = self.nombre(j).is_some() && self.x.c(j).is_some_and(|c| c.solo(&["N"])) && self.es(j + 1, "a al en") && !self.es(j, "polvo añicos pedazos trizas cenizas mano medida");
            let giro = self.es(j, "un una") && self.es(j + 1, "vistazo ojeada mano cable siesta");
            if cae || giro {
                let b = if w == "hecho" { "echo" } else { "echa" };
                self.pon(true, i, j, PARECIDA, format!("«{b}», del verbo «echar», no lleva hache."), &[b]);
            }
        }
        // «El te está frío»: la bebida.
        if w == "te" && i > 0 && self.es(i - 1, "el un del este") && (self.es(j, "verde negro rojo helado caliente frío") || self.es(j, "está es estaba") && self.adjetivos(j + 1 + usize::from(self.es(j + 1, "muy demasiado"))).iter().any(|a| a.2 != 'F' && a.3 == 'S') && self.x.acaba(j + 2 + usize::from(self.es(j + 1, "muy demasiado")))) {
            self.pon(true, i - 1, j, TILDE_CONTEXTO, "«Té», la bebida, lleva tilde.", &[&format!("{} té", self.t(i - 1))]);
        }
        // «Creo que esta enfermo».
        if w == "esta" && i > 0 && self.es(i - 1, "que") && self.adjetivos(j).iter().any(|a| a.2 == 'M' && a.3 == 'S') && !self.lee(j).iter().any(|(_, e)| e.starts_with("NCF") || e.starts_with("AQ0F")) {
            let duda = i > 1 && self.lee(i - 2).iter().any(|(l, e)| e.starts_with('V') && en(l, "querer esperar dudar pedir preferir")) || i > 2 && self.es(i - 3, "no");
            let b = if duda { "esté" } else { "está" };
            self.pon(true, i, j, TILDE_CONTEXTO, format!("«{b}», del verbo «estar», lleva tilde."), &[b]);
        }
    }
}

fn otro_numero(n: char) -> char {
    if n == 'S' { 'P' } else { 'S' }
}
fn de_estar(l: &Lector, i: usize) -> bool {
    l.verbos(i).iter().any(|v| en(&v.lema, "ser estar parecer quedar resultar"))
}
