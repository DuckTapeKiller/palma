//! La raya en los diálogos, según la «Ortografía» (3.4.7) y el «Libro de estilo» (O-166): dónde se abre y se cierra lo que dice el
//! narrador, qué signos lo acompañan y cuándo empieza con mayúscula.
use crate::avisos::{DIALOGO, TILDE_CONTEXTO};
use crate::letras::{empieza_mayuscula, mayuscula};
use crate::lexico::{Lexico, Origen};
use crate::patrones::Patrones;
use crate::reglas::{Hallazgo, en};
use crate::texto::{Ficha, Sitio, Tipo, es_abreviatura};

/// Verbos de lengua que no quieren decir otra cosa: «—Me voy —dijo Ana».
const DICE: &str = "decir exclamar preguntar contestar responder replicar murmurar susurrar gritar espetar musitar mascullar balbucear balbucir farfullar inquirir objetar afirmar asegurar añadir agregar insistir admitir confesar explicar comentar advertir ordenar suplicar rogar repetir proponer sugerir anunciar informar declarar protestar quejar tartamudear chillar vociferar bramar gruñir gemir sollozar bromear ironizar interrumpir intervenir prometer jurar reconocer concluir proseguir puntualizar matizar aclarar precisar opinar reflexionar saludar interrogar indagar rebatir aducir argumentar alegar sentenciar mentir aconsejar recomendar avisar amenazar maldecir reprochar recriminar regañar increpar reprender corregir rectificar implorar clamar aullar cuchichear sisear rezongar refunfuñar barbotar apostillar terciar argüir manifestar cuestionar retar apremiar exigir pedir contar pensar";
/// Dicen cómo se habla o qué se hace al hablar: valen las dos maneras, «—Sí —sonrió Ana» y «—Sí. —Sonrió».
const MANERA: &str = "sonreír reír suspirar asentir negar resoplar bufar jadear continuar seguir llamar leer cantar canturrear recitar dictar señalar indicar apuntar observar recordar animar tranquilizar consolar despedir saltar soltar lanzar burlar mofar conceder aceptar acceder convenir mandar cavilar dudar titubear vacilar invitar instar urgir rugir ladrar cortar atajar zanjar arrancar empezar comenzar terminar acabar rematar completar sorprender extrañar alarmar indignar disculpar excusar justificar defender lamentar felicitar agradecer presentar traducir citar rezar gesticular";
/// Lo que se hace con el cuerpo o con las cosas: nunca es una manera de hablar.
const HACE: &str = "cerrar abrir poner quitar coger agarrar sentar levantar encoger mirar girar caminar andar correr entrar salir acercar alejar apartar sacar meter guardar encender apagar tirar arrojar beber servir recoger cruzar bajar subir empujar golpear abrazar besar acariciar sostener sujetar enseñar mostrar entregar tender extender alargar volver dejar tomar asomar inclinar sacudir mover dar colgar descolgar colocar limpiar secar frotar rascar tocar apoyar dirigir marchar fruncir arquear alzar";
/// Con otro verbo detrás: «quiso saber Juan», «volvió a preguntar», «acertó a decir».
const AUXILIAR: &str = "querer volver acertar alcanzar lograr conseguir empezar comenzar atrever poder intentar";
const CLITICOS: &str = "me te se le les lo la los las nos os no ya casi";
/// Con ellas empieza una frase dentro de la del narrador: lo de detrás no dice qué hace.
const CORTA: &str = "que quien quienes si cuando donde como porque aunque cuyo cuya";
/// A quien habla un personaje. Un narrador casi nunca le habla a nadie.
const TU: &str = "te ti tú tu tus contigo os vosotros vosotras vuestro vuestra usted ustedes";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Clase {
    Dice,
    Manera,
    Hace,
    /// Otro verbo.
    Otro,
    Nada,
}

struct Dialogo<'a> {
    lx: &'a Lexico,
    p: &'a Patrones,
    l: &'a [char],
    f: &'a [Ficha],
    raya: &'static str,
    /// En el texto hay diálogos.
    hay: bool,
    fondo: bool,
    o: Vec<Hallazgo>,
    /// Lo que dicen los personajes, en letras del párrafo.
    habla: Vec<std::ops::Range<usize>>,
    /// Los incisos, con sus rayas, en fichas del renglón, y si en su lugar se hace una pausa.
    incisos: Vec<(std::ops::Range<usize>, bool)>,
}

/// Lo que dice el narrador detrás de una raya.
struct Narra {
    clase: Clase,
    /// El verbo es lo primero y detrás viene quién habla: «Dijo Carlos», no «Dijo esto sin mirarlo».
    quien: bool,
}

/// Mira cada renglón del párrafo. `corte` dice si delante de una ficha había un salto de línea.
pub(crate) fn mira(lx: &Lexico, p: &Patrones, l: &[char], f: &[Ficha], muda: &[bool], sitio: Sitio, corte: impl Fn(usize) -> bool, hay: bool, fondo: bool, o: &mut Vec<Hallazgo>) {
    if !f.iter().any(|x| matches!(x.txt.as_str(), "—" | "―" | "–" | "-")) {
        return;
    }
    let raya = if f.iter().any(|x| x.es("―")) && !f.iter().any(|x| x.es("—")) { "―" } else { "—" };
    let mut a = 0;
    for b in 1..=f.len() {
        // Un salto de línea solo separa si el renglón siguiente abre con raya.
        if b < f.len() && !(corte(b) && matches!(f[b].txt.as_str(), "—" | "―" | "–" | "-")) {
            continue;
        }
        let (r, m) = (&f[a..b], &muda[a..b]);
        let w = r.iter().filter(|x| x.palabra()).count();
        if r.iter().zip(m).filter(|(x, m)| x.palabra() && !**m).count() * 2 > w {
            let mut d = Dialogo { lx, p, l, f: r, raya, hay, fondo, o: vec![], habla: vec![], incisos: vec![] };
            d.renglon(sitio);
            // Un personaje habla en primera persona: «—No tardo nada» no es «tardó». Del narrador sí se dice: «—pregunto Ana».
            o.retain(|h| h.regla != TILDE_CONTEXTO || !h.propuestas.first().is_some_and(|p| p.ends_with(['ó', 'é'])) || !d.habla.iter().any(|x| x.contains(&h.ini)) || !d.primera(h.ini));
            o.append(&mut d.o);
        }
        a = b;
    }
}

/// Lo que dice el narrador en medio de lo que dice un personaje, con sus rayas: «—La casa —dijo Ana— es bonita» se lee «La casa es bonita».
pub(crate) fn incisos(lx: &Lexico, p: &Patrones, l: &[char], f: &[Ficha], corte: impl Fn(usize) -> bool, hay: bool) -> Vec<(std::ops::Range<usize>, bool)> {
    let linea = |i: usize| matches!(f[i].txt.as_str(), "—" | "―" | "–" | "-");
    let mut o = vec![];
    if (0..f.len()).filter(|i| linea(*i)).nth(1).is_none() {
        return o;
    }
    let mut a = 0;
    for b in 1..=f.len() {
        if b < f.len() && !(corte(b) && linea(b)) {
            continue;
        }
        let mut d = Dialogo { lx, p, l, f: &f[a..b], raya: "—", hay, fondo: false, o: vec![], habla: vec![], incisos: vec![] };
        d.renglon(Sitio::Llano);
        o.extend(d.incisos.into_iter().map(|(r, pausa)| (r.start + a..r.end + a, pausa)));
        a = b;
    }
    o
}

/// Si en el texto habla algún personaje: «-Ya voy -dijo Ana».
pub(crate) fn hay(lx: &Lexico, p: &Patrones, l: &[char], f: &[Ficha], corte: impl Fn(usize) -> bool) -> bool {
    let linea = |i: usize| matches!(f[i].txt.as_str(), "—" | "―" | "–" | "-");
    (0..f.len()).filter(|i| linea(*i) && (*i == 0 || corte(*i))).any(|a| {
        let b = (a + 1..f.len()).find(|i| corte(*i) && linea(*i)).unwrap_or(f.len());
        let d = Dialogo { lx, p, l, f: &f[a..b], raya: "—", hay: false, fondo: false, o: vec![], habla: vec![], incisos: vec![] };
        d.rayas(d.guion(0)).iter().any(|(i, k)| d.narra(i + k).clase == Clase::Dice)
    })
}

impl Dialogo<'_> {
    /// Las rayas del renglón, sin la primera, y cuántas fichas ocupa cada una.
    fn rayas(&self, desde: usize) -> Vec<(usize, usize)> {
        let mut o = vec![];
        let mut i = desde;
        while i < self.f.len() {
            let k = self.guion(i);
            if k > 0 {
                o.push((i, k));
            }
            i += k.max(1);
        }
        o
    }
    fn t(&self, i: usize) -> &str {
        self.f.get(i).map_or("", |x| x.txt.as_str())
    }
    fn b(&self, i: usize) -> String {
        self.t(i).to_lowercase()
    }
    fn palabra(&self, i: usize) -> bool {
        self.f.get(i).is_some_and(Ficha::palabra)
    }
    /// Hay un espacio justo antes.
    fn sep(&self, i: usize) -> bool {
        self.f.get(i).is_none_or(|x| x.sep)
    }
    fn es_raya(&self, i: usize) -> bool {
        matches!(self.t(i), "—" | "―")
    }
    /// Cuántas fichas ocupa la raya que empieza en `i`, o el guion que hace de raya: 0 si no es ninguna de las dos cosas.
    fn guion(&self, i: usize) -> usize {
        if self.es_raya(i) {
            return 1;
        }
        let n = match self.t(i) {
            "–" => 1,
            "-" if self.t(i + 1) == "-" && !self.sep(i + 1) => 2,
            "-" => 1,
            _ => return 0,
        };
        // «-----», «:-)».
        let pega = |j: usize| self.f.get(j).is_some_and(|x| !x.sep);
        let linea = |j: usize| matches!(self.t(j), "-" | "–" | "—" | "_" | "=" | ">" | "*");
        if i > 0 && pega(i) && (linea(i - 1) || matches!(self.t(i - 1), ":" | ";") && pega(i + n)) || pega(i + n) && (linea(i + n) || matches!(self.t(i + n), ")" | "(")) {
            return 0;
        }
        // «Madrid-Sevilla», «10–12», «-5 grados»: ahí es un guion de verdad.
        let suelto = i == 0 || self.sep(i) || self.sep(i + n) || self.f[i - 1].tipo == Tipo::Signo || self.f[i + n].tipo == Tipo::Signo;
        if suelto && !(self.f.get(i + n).is_some_and(|x| x.tipo == Tipo::Cifra) && !self.sep(i + n)) { n } else { 0 }
    }
    fn punto(&self, i: usize) -> bool {
        self.t(i) == "." && !(i > 0 && !self.sep(i) && self.palabra(i - 1) && es_abreviatura(self.t(i - 1)) && !self.sep(i))
    }
    /// Cierra por sí solo lo que se dice: «?», «!», «…».
    fn entona(&self, i: usize) -> bool {
        matches!(self.t(i), "?" | "!" | "…" | "..." | "....")
    }
    fn lemas(&self, i: usize, l: &str) -> bool {
        let b = self.b(i);
        self.p.lee_palabra(&b).iter().any(|(x, e)| e.starts_with('V') && en(x, l))
    }
    fn conjugado(&self, i: usize) -> u8 {
        if self.palabra(i) { self.lx.clase(&self.b(i)).map_or(0, |c| c.verbo) } else { 0 }
    }
    /// «La», «Se», «Cerró»: con mayúscula solo porque empieza. Un nombre propio, no.
    fn corriente(&self, i: usize) -> bool {
        let (t, b) = (self.t(i), self.b(i));
        self.palabra(i) && empieza_mayuscula(t) && self.lx.busca(&b).is_some_and(|e| e.origen != Origen::Nombre && e.origen != Origen::Vista)
            && self.lx.clase(&b).is_some_and(|c| c.verbo > 0 || !c.tiene("N") && !c.tiene("A") || en(&b, CLITICOS))
    }

    /// La palabra que empieza en esa letra no lleva delante quién hace lo que dice: puede ser «yo».
    fn primera(&self, ini: usize) -> bool {
        let Some(i) = self.f.iter().position(|x| x.ini == ini) else { return false };
        // «No llegue tarde»: también se le manda a alguien.
        if self.t(i).ends_with('e') {
            return i > 0 && en(&self.b(i - 1), "no me te os lo la los las le les nos") && (i < 2 || !self.palabra(i - 2));
        }
        self.fondo || i == 0 || !self.palabra(i - 1) || en(&self.b(i - 1), "no me te os lo la los las le les ya y que")
    }

    /// Qué hace el narrador a partir de la ficha `n`.
    fn narra(&self, n: usize) -> Narra {
        let nada = Narra { clase: Clase::Nada, quien: false };
        let mut v = n;
        while self.palabra(v) && en(&self.b(v), CLITICOS) && v < n + 4 {
            v += 1;
        }
        if !self.palabra(v) {
            return nada;
        }
        let quien = |d: &Self, j: usize| {
            let b = d.b(j);
            !d.palabra(j) || empieza_mayuscula(d.t(j)) || en(&b, "él ella ellos ellas usted alguien") || b.ends_with("mente") || d.conjugado(j) == 0 && d.p.lee_palabra(&b).iter().any(|(_, e)| e.starts_with("AQ") || e.starts_with("VMP")) || en(&b, "el la los las un una mi su") && d.palabra(j + 1) && d.conjugado(j + 1) < 2
        };
        if self.conjugado(v) > 0 {
            if self.lemas(v, AUXILIAR) {
                let inf = (v + 1..v + 4).find(|j| self.palabra(*j) && self.p.lee_palabra(&self.b(*j)).iter().any(|(_, e)| e.starts_with("VMN")));
                if let Some(j) = inf.filter(|j| self.lemas(*j, DICE) || self.b(*j) == "saber") {
                    return Narra { clase: Clase::Dice, quien: quien(self, j + 1) };
                }
            }
            if self.lemas(v, DICE) {
                // Estos también se hacen sin hablar de nada: «Pidió la cuenta», «Contó el dinero».
                let pregunta = n > 1 && self.t(n - 2) == "?" && self.lemas(v, "preguntar");
                let cosa = !pregunta && self.lemas(v, "pedir contar añadir agregar repetir preguntar corregir pensar anunciar proponer interrumpir saludar regañar") && en(&self.b(v + 1), "el la los las un una mi su");
                let b = self.b(v + 1);
                let otra = en(&b, "por si qué cuándo dónde cómo quién cuál") || self.b(v + 2) == "hora";
                let a_alguien = n > 1 && self.entona(n - 2) && en(&b, "a al");
                return Narra { clase: Clase::Dice, quien: pregunta && !otra || (quien(self, v + 1) || a_alguien) && !cosa && !otra };
            }
            if self.lemas(v, MANERA) {
                return Narra { clase: Clase::Manera, quien: false };
            }
            if self.lemas(v, HACE) && self.conjugado(v) == 2 {
                return Narra { clase: Clase::Hace, quien: false };
            }
        }
        for j in n..n + 9 {
            if !self.palabra(j) && self.t(j) != "," || en(&self.b(j), CORTA) {
                return nada;
            }
            if self.conjugado(j) == 2 {
                // «Juan dijo»: quien habla va delante; es otra frase.
                let clase = if self.lemas(j, HACE) { Clase::Hace } else { Clase::Otro };
                return Narra { clase, quien: false };
            }
        }
        nada
    }

    /// Cambia el trozo que va de la ficha `a` a la `b`, las dos incluidas, por lo que dicen las propuestas.
    fn pon(&mut self, a: usize, b: usize, seguro: bool, mensaje: &str, propuestas: Vec<String>) {
        if !seguro && !self.fondo {
            return;
        }
        let (mut ini, mut fin) = (self.f[a].ini, self.f[b].fin);
        let era: Vec<char> = self.l[ini..fin].to_vec();
        let mut ps: Vec<Vec<char>> = propuestas.iter().map(|p| p.chars().collect()).collect();
        if ps.iter().any(|p| *p == era) {
            return;
        }
        // Si solo cambia la raya o una mayúscula, se señala solo eso.
        if let [q] = &mut ps[..] {
            let x = era.iter().zip(q.iter()).take_while(|(a, b)| a == b).count();
            let y = era[x..].iter().rev().zip(q[x..].iter().rev()).take_while(|(a, b)| a == b).count();
            let (v, n) = (&era[x..era.len() - y], &q[x..q.len() - y]);
            let guion = |l: &[char]| !l.is_empty() && l.iter().all(|c| matches!(c, '-' | '–' | '—' | '―' | ' ')) && l.iter().any(|c| *c != ' ');
            if guion(v) && guion(n) {
                (ini, fin) = (ini + x, fin - y);
                *q = n.to_vec();
            } else if v.len() == 1 && n.len() == 1 && v[0].is_alphabetic() {
                let k = (a..=b).find(|k| self.f[*k].ini <= ini + x && ini + x < self.f[*k].fin).unwrap_or(b);
                let (i, j) = (self.f[k].ini - ini, self.f[k].fin - ini);
                *q = q[i..j.min(q.len())].to_vec();
                (ini, fin) = (ini + i, ini + j);
            }
        }
        // Dos rayas seguidas comparten palabra («—dijo—»): la segunda empieza detrás de ella.
        if let Some(u) = self.o.last().filter(|u| u.fin > ini) {
            let k = u.fin - ini;
            if u.fin >= fin || ps.iter().any(|p| p.len() <= k || p[..k].iter().collect::<String>().to_lowercase() != era[..k].iter().collect::<String>().to_lowercase()) {
                return;
            }
            ini = u.fin;
            for p in &mut ps {
                p.drain(..k);
            }
        }
        self.o.push(Hallazgo { ini, fin, regla: DIALOGO, mensaje: mensaje.into(), propuestas: ps.into_iter().map(|p| p.into_iter().collect()).collect() });
    }

    fn renglon(&mut self, sitio: Sitio) {
        let n = self.f.len();
        let k0 = self.guion(0);
        let rayas = self.rayas(k0);
        if k0 == 0 {
            return self.cita(&rayas);
        }
        // Alguien dice algo, o lo dice en otro sitio del texto: es un diálogo. Con solo un guion delante puede ser una lista.
        let habla = rayas.iter().any(|(i, k)| match self.narra(i + k).clase {
            Clase::Dice => true,
            Clase::Manera | Clase::Hace => self.es_raya(0) || !empieza_mayuscula(self.t(i + k)),
            _ => false,
        });
        let pregunta = matches!(self.t(k0), "¿" | "¡") && !self.sep(k0);
        let frase = self.palabra(k0) && empieza_mayuscula(self.t(k0)) && (self.punto(n - 1) || self.entona(n - 1)) && n > k0 + 1;
        let raya = self.es_raya(0);
        let claro = habla || pregunta && (raya || self.hay) || frase && self.hay && !self.sep(k0);
        if !raya && !claro && !((pregunta || frase && !self.sep(k0)) && sitio == Sitio::Prosa) {
            return;
        }
        if k0 < n && !self.es_raya(k0) {
            let m = if raya { "En un diálogo, la raya va pegada a lo que se dice." } else { "Los diálogos se abren con raya (—), no con guion." };
            let bien = format!("{}{}", self.raya, self.t(k0));
            if !raya || self.sep(k0) && (claro || frase && self.hay) {
                self.pon(0, k0, claro, m, vec![bien]);
            }
        }
        if raya || claro {
            self.parejas(&rayas, true);
        }
    }

    /// Lo que se cita dentro de un párrafo: «Es urgente —señaló la alcaldesa— que…».
    fn cita(&mut self, rayas: &[(usize, usize)]) {
        if rayas.len() == 2 && rayas.iter().all(|(i, _)| self.es_raya(*i) && *i > 0) && matches!(self.narra(rayas[0].0 + 1).clase, Clase::Dice | Clase::Manera) {
            self.parejas(rayas, false);
        }
    }

    fn parejas(&mut self, rayas: &[(usize, usize)], dialogo: bool) {
        let mut j = 0;
        let mut desde = self.f[0].ini;
        while j < rayas.len() {
            let (a, k) = rayas[j];
            // Acaba en raya sin que nadie haya dicho nada: no se sabe qué se quiso hacer.
            if a + k >= self.f.len() {
                return;
            }
            let q = self.narra(a + k);
            // Cierra por delante y no abre por detrás, sin narrador: la cuenta de rayas se ha perdido.
            if q.clase == Clase::Nada && !self.sep(a) && (self.sep(a + k) || matches!(self.t(a + k), "." | "," | ";" | ":")) {
                return;
            }
            self.habla.push(desde..self.f[a].ini);
            let cierre = rayas.get(j + 1).copied();
            let abre = |d: &Self, c: usize, kc: usize| d.sep(c) && !d.sep(c + kc);
            // «—¿Y después? —Estaremos bien. —¿Seguro?»: varias intervenciones en un renglón. Esta raya empieza otra.
            if (self.punto(a - 1) || self.entona(a - 1)) && !matches!(q.clase, Clase::Dice | Clase::Manera | Clase::Hace)
                && (q.clase == Clase::Nada || cierre.is_some_and(|(c, kc)| abre(self, c, kc) && (self.punto(c - 1) || self.narra(c + kc).clase != Clase::Nada)))
                && (empieza_mayuscula(self.t(a + k)) || matches!(self.t(a + k), "¿" | "¡"))
            {
                j += 1;
                desde = self.f[a].ini;
                continue;
            }
            // «…raquítico, ¿no? —Su discurso era vehemente»: no cierra a ningún narrador.
            if cierre.is_some_and(|(c, kc)| self.entona(c - 1) && abre(self, c, kc)) {
                return;
            }
            if let Some((c, kc)) = cierre && self.muda_coma(a, k, c, kc, &q) {
                self.inciso(a, c + kc);
                desde = self.f[c].ini;
                j += 2;
                continue;
            }
            let (coma, sigue) = self.abre(a, k, &q, cierre, dialogo);
            self.aposicion(a + k, cierre.map_or(self.f.len(), |c| c.0), &q);
            let Some((c, kc)) = cierre else {
                if dialogo {
                    self.falta_cierre(a + k, &q);
                }
                return;
            };
            self.cierra(a, c, kc, &q, coma, sigue, dialogo);
            self.inciso(a, c + kc);
            desde = self.f[c].ini;
            j += 2;
        }
        self.habla.push(desde..self.f[self.f.len() - 1].fin);
    }

    fn inciso(&mut self, a: usize, d: usize) {
        // «-Si- dije- has ofendido a mi coche»: el «si» suelto es una respuesta.
        let suelta = a > 0 && en(&self.b(a - 1), "si sí no bueno claro vale") && (a == 1 || !self.palabra(a - 2));
        let corta = matches!(self.t(d), "¿" | "¡") || self.f.get(d).is_some_and(|x| x.tipo == Tipo::Cifra) || self.b(d) == "pero";
        let pausa = corta || self.palabra(d) && (suelta || a > 0 && self.falta_coma(a, d));
        self.incisos.push((a..d, pausa));
    }
    /// Entre lo que se dice antes de la ficha `a` y lo que sigue en la `n` hay que poner una coma: «No puede ser, tengo que llegar hoy».
    fn falta_coma(&self, a: usize, n: usize) -> bool {
        /// Lo que enlaza dos partes de una frase sin coma, o anuncia otra cosa que una oración nueva.
        const ENLAZA: &str = "que y e o u ni si cuando donde como porque aunque mientras quien quienes cual cuales cuyo cuya cuanto cuanta cuantos cuantas qué quién quiénes cuál cuáles cómo cuándo dónde cuánto cuánta cuántos cuántas a al de del en con sin por para hasta desde sobre entre hacia según contra tras ante bajo durante salvo excepto sino más menos tan";
        const RESPONDE: &str = "sí no claro bueno vale gracias perdona perdone perdón mira mire oye oiga hola adiós venga vamos tranquilo tranquila|por favor|de acuerdo|está bien|lo siento|muy bien|de nada|ya lo sé|buenos días|buenas tardes|buenas noches";
        let verbo = |j: usize| self.conjugado(j) == 2 || en(&self.b(j), "es era fue está estaba hay va vamos");
        let ini = (0..a).rev().find(|j| !self.palabra(*j) && self.t(*j) != "," && self.t(*j) != "«").map_or(0, |j| j + 1);
        if ini >= a || !self.palabra(a - 1) || !self.palabra(n) {
            return false;
        }
        let z = (n..self.f.len()).find(|j| !self.palabra(*j)).unwrap_or(self.f.len());
        let antes = (ini..a).map(|j| self.b(j)).collect::<Vec<_>>();
        let dice = antes.join(" ");
        let sola = antes.len() == 1 && en(&dice, RESPONDE.split('|').next().unwrap_or("")) || RESPONDE.split('|').skip(1).any(|r| r == dice);
        // «Quise ir, pero llovía».
        let hecho = (ini..a).any(verbo);
        if self.b(n) == "pero" {
            return hecho && (n + 1..z).take(6).take_while(|j| self.b(*j) != "que").any(verbo);
        }
        if self.b(n) == "así" && self.b(n + 1) == "que" {
            return hecho;
        }
        // Lo que sigue empieza por una oración entera: «tengo que llegar hoy», «no quiero», «yo me voy», «eso no es verdad».
        let Some(v) = (n..z.min(n + 4)).take_while(|j| !en(&self.b(*j), ENLAZA)).find(|j| verbo(*j)) else { return false };
        let delante = (n..v).all(|j| en(&self.b(j), CLITICOS) || en(&self.b(j), "yo tú él ella usted nosotros vosotros ustedes ellos ellas eso esto aquello ahora hoy mañana aquí allí nunca siempre también tampoco todo nadie"));
        if !delante {
            return false;
        }
        if sola {
            return true;
        }
        // Delante tiene que haber otra, y completa: en «Lo que quiero —dijo— es dormir» el verbo es de una subordinada, y detrás va el principal.
        let Some(u) = (ini..a).find(|j| verbo(*j)) else { return false };
        !(ini..a).any(|j| en(&self.b(j), "que quien quienes si cuando donde como porque aunque mientras cuanto cuantos cuyo cuya según")) && !en(&self.b(a - 1), ENLAZA) && !en(&self.b(a - 1), "el la los las un una me te se nos os mi tu su muy no")
            // «Creo —dijo— tienes razón», «Parece —dijo— está loco»: el verbo pide lo que sigue.
            && !(u == a - 1 && !(u > ini && en(&self.b(u - 1), "lo la los las")) && self.lemas(u, "creer parecer decir saber querer pensar ver ser estar poder deber suponer imaginar temer esperar"))
    }

    /// «—No, —dijo Ana— espera»: la coma pasa de delante de una raya a detrás de la otra. Es un solo cambio: a medias, se perdería la coma.
    fn muda_coma(&mut self, a: usize, k: usize, c: usize, kc: usize, q: &Narra) -> bool {
        let (n, d) = (a + k, c + kc);
        if a < 2 || !matches!(self.t(a - 1), "," | ";" | ":") || q.clase == Clase::Nada || c - n > 8 || !self.palabra(c - 1) || !self.palabra(d) || !self.palabra(a - 2) || empieza_mayuscula(self.t(d)) || (n..c).any(|i| self.f[i].tipo != Tipo::Palabra) {
            return false;
        }
        let dice: String = self.l[self.f[n].fin..self.f[c - 1].fin].iter().collect();
        let r = self.raya;
        let bien = format!("{} {r}{}{dice}{r}{} {}", self.t(a - 2), if self.conjugado(n) > 0 { self.b(n) } else { self.t(n).into() }, self.t(a - 1), self.t(d));
        self.pon(a - 2, d, true, "La coma no va delante de la raya, sino detrás de la raya de cierre.", vec![bien]);
        true
    }

    /// La raya que abre. Dice si se ha quitado una coma de delante y si el personaje sigue a mitad de frase.
    fn abre(&mut self, a: usize, k: usize, q: &Narra, cierre: Option<(usize, usize)>, dialogo: bool) -> (bool, bool) {
        let n = a + k;
        let u = a - 1;
        let (punto, entona) = (self.punto(u), self.entona(u));
        let coma = matches!(self.t(u), "," | ";" | ":") && u > 0;
        let grande = self.palabra(n) && empieza_mayuscula(self.t(n));
        // Detrás del cierre, sin ningún signo, el personaje sigue en minúscula: el narrador está en mitad de la frase.
        let medio = cierre.is_some_and(|(c, kc)| !matches!(self.t(c - 1), "." | "," | ";" | ":") && self.palabra(c + kc) && !empieza_mayuscula(self.t(c + kc)));
        let verbo = self.palabra(n) && (self.conjugado(n) > 0 || en(&self.b(n), CLITICOS));
        let baja = |d: &Self| if verbo || d.corriente(n) { d.b(n) } else { d.t(n).to_string() };
        let alta = |d: &Self| mayuscula(d.t(n));
        // Sin el signo de delante: «casa».
        let sin = if (punto || coma) && u > 0 { u - 1 } else { u };
        // «(Bien).» y «"Bien".» acaban en signo: vale igual.
        let ante = self.t(sin).to_string();
        let r = self.raya;
        let junto = |w: String| format!("{ante} {r}{w}");
        let con = |w: String| if punto { format!("{ante}. {r}{w}") } else if entona { format!("{ante} {r}{w}") } else { format!("{ante}. {r}{w}") };
        const DIJO: &str = "Lo que dice el narrador con un verbo como «dijo» va en minúscula y sin punto delante.";
        const HIZO: &str = "Si el narrador no dice cómo se habla, sino qué pasa, es otra frase: punto delante de la raya y mayúscula detrás.";
        const COMA_ANTES: &str = "Delante de la raya no va coma: si hace falta, va detrás de la raya de cierre.";
        const SITIO: &str = "La raya va separada de lo que tiene delante y pegada a lo que dice el narrador.";
        let bien = |w: String| if punto || coma { format!("{ante}{} {r}{w}", self.t(u)) } else { format!("{ante} {r}{w}") };
        let tal = self.t(n).to_string();
        let (mensaje, seguro, ps): (&str, bool, Vec<String>) = match q.clase {
            Clase::Dice if medio => (if coma { COMA_ANTES } else if punto || grande { DIJO } else { SITIO }, true, vec![junto(baja(self))]),
            Clase::Dice if coma => (COMA_ANTES, true, vec![junto(baja(self))]),
            // «—Sí. —Dijo esto sin mirarlo»: es otra frase.
            Clase::Dice if !q.quien && grande => (HIZO, true, vec![con(tal)]),
            Clase::Dice => (if punto || grande { DIJO } else { SITIO }, true, vec![junto(baja(self))]),
            _ if medio && grande && verbo => ("En mitad de una frase, lo que dice el narrador empieza en minúscula.", true, vec![junto(baja(self))]),
            _ if medio && coma => (COMA_ANTES, true, vec![junto(tal)]),
            Clase::Manera if punto && !grande => (DIJO, true, vec![junto(tal), con(alta(self))]),
            Clase::Manera if grande && !punto && !entona => (DIJO, true, vec![junto(baja(self)), con(tal)]),
            Clase::Manera if coma => (COMA_ANTES, true, vec![junto(tal)]),
            Clase::Hace | Clase::Otro if coma && dialogo => (HIZO, q.clase == Clase::Hace || grande, vec![con(alta(self))]),
            Clase::Hace | Clase::Otro if punto && !grande && self.palabra(n) => (HIZO, true, vec![con(alta(self))]),
            Clase::Hace if entona && !grande && dialogo => (HIZO, true, vec![con(alta(self))]),
            Clase::Hace | Clase::Otro if grande && !punto && !entona && dialogo && (self.corriente(n) || self.conjugado(n + 1) == 2) => (HIZO, true, vec![con(tal)]),
            Clase::Hace if !grande && !punto && !entona && dialogo && !medio => (HIZO, false, vec![con(alta(self))]),
            _ => (SITIO, true, vec![bien(tal)]),
        };
        // Los signos raros de delante (una cita, un hueco) se dejan como están.
        if self.f[sin].tipo != Tipo::Intocable && self.f[n].tipo != Tipo::Intocable {
            let guion = !self.es_raya(a);
            let (m, s) = if guion && mensaje == SITIO { ("En los diálogos, lo que dice el narrador va entre rayas (—), no entre guiones.", true) } else { (mensaje, seguro) };
            // Lo dudoso no tapa lo seguro: los espacios se corrigen igual.
            if !s {
                let tal = bien(self.t(n).to_string());
                self.pon(sin, n, true, SITIO, vec![tal]);
            }
            if s || self.o.last().is_none_or(|h| h.fin <= self.f[sin].ini) {
                self.pon(sin, n, s, m, ps);
            }
        }
        (coma, medio)
    }

    /// La raya que cierra.
    fn cierra(&mut self, a: usize, c: usize, kc: usize, q: &Narra, coma: bool, medio: bool, dialogo: bool) {
        const DENTRO: &str = "El signo va detrás de la raya de cierre, no delante.";
        let r = self.raya;
        let u = c - 1;
        let dentro = self.punto(u) || matches!(self.t(u), "," | ";" | ":");
        let sin = if dentro { u - 1 } else { u };
        if sin <= a || self.f[sin].tipo == Tipo::Intocable {
            return;
        }
        let ante = self.t(sin).to_string();
        let d = c + kc;
        let signo = self.f.get(d).filter(|x| matches!(x.txt.as_str(), "." | "," | ";" | ":")).map(|x| x.txt.clone());
        let n = d + usize::from(signo.is_some());
        let narrador = q.clase != Clase::Nada && (q.clase != Clase::Otro || a > 0 && (self.punto(a - 1) || self.entona(a - 1)));
        // «…con voz cansada—.»: nadie sigue hablando.
        if n >= self.f.len() {
            if narrador && dialogo {
                let fin = if self.entona(u) { ante } else { format!("{ante}.") };
                self.pon(sin, n - 1, true, "Si el personaje no sigue hablando, lo que dice el narrador no se cierra con raya.", vec![fin]);
            } else if dentro && dialogo {
                self.pon(sin, n - 1, true, DENTRO, vec![format!("{ante}{r}{}", self.t(u))]);
            }
            return;
        }
        let w = self.t(n).to_string();
        // Detrás de «¿» no hay espacio: la palabra que sigue entra para poder ponerle la mayúscula.
        let abre = matches!(w.as_str(), "¿" | "¡");
        let grande = if abre { empieza_mayuscula(self.t(n + 1)) } else { empieza_mayuscula(&w) || self.f[n].tipo == Tipo::Cifra };
        let (b, tras) = if abre && self.palabra(n + 1) { (n + 1, format!("{w}{}", self.t(n + 1))) } else { (n, w.clone()) };
        let alta = if abre { format!("{w}{}", mayuscula(self.t(n + 1))) } else { mayuscula(&w) };
        if self.f[b].tipo == Tipo::Intocable || !self.palabra(b) && !matches!(w.as_str(), "«" | "“" | "(" | "\"") && self.f[b].tipo != Tipo::Cifra {
            // «—…», «—)»: solo se arregla el guion.
            if !self.es_raya(c) {
                self.pon(c, d - 1, true, "Lo que dice el narrador se cierra con raya (—), no con guion.", vec![r.into()]);
            }
            return;
        }
        let acababa = a > 0 && self.punto(a - 1) && matches!(q.clase, Clase::Hace | Clase::Otro);
        let (mensaje, seguro, bien) = match (&signo, dentro) {
            (None, true) => {
                let s = self.t(u).to_string();
                if s == "." && !grande { (DENTRO, true, format!("{ante}{r}. {alta}")) } else { (DENTRO, true, format!("{ante}{r}{s} {tras}")) }
            }
            (Some(s), _) => (if dentro { DENTRO } else { "La raya de cierre va pegada a lo que dice el narrador y al signo que la sigue." }, true, format!("{ante}{r}{s} {tras}")),
            (None, false) if grande && (abre || self.corriente(n)) => ("Detrás de la raya de cierre falta el punto: el personaje empieza otra frase.", true, format!("{ante}{r}. {tras}")),
            (None, false) if coma => ("La coma va detrás de la raya de cierre.", true, format!("{ante}{r}, {tras}")),
            (None, false) if acababa && dialogo => ("El personaje empieza otra frase: detrás de la raya de cierre va punto, y luego mayúscula.", true, format!("{ante}{r}. {alta}")),
            (None, false) if abre && a > 0 && (self.punto(a - 1) || self.entona(a - 1)) && dialogo => ("El personaje empieza otra frase: detrás de la raya de cierre va punto, y luego mayúscula.", false, format!("{ante}{r}. {alta}")),
            (None, false) if abre && !medio && dialogo => ("Detrás de la raya de cierre falta un signo.", false, format!("{ante}{r}, {tras}")),
            (None, false) if medio && self.falta_coma(a, n) => ("Sin lo que dice el narrador, aquí haría falta una coma. Va detrás de la raya de cierre.", true, format!("{ante}{r}, {tras}")),
            _ => ("La raya de cierre va pegada a lo que dice el narrador y separada de lo que sigue.", true, format!("{ante}{r} {tras}")),
        };
        let mensaje = if !self.es_raya(c) && mensaje.starts_with("La raya de cierre va pegada") { "Lo que dice el narrador se cierra con raya (—), no con guion." } else { mensaje };
        self.pon(sin, b, seguro, mensaje, vec![bien]);
    }

    /// «—gritó Irene atenta a la tormenta»: lo que se añade sobre quien habla, y no sobre cómo habla, va entre comas.
    fn aposicion(&mut self, n: usize, z: usize, q: &Narra) {
        if !matches!(q.clase, Clase::Dice | Clase::Manera) {
            return;
        }
        let Some(i) = (n + 2..z.min(n + 7)).find(|i| {
            let b = self.b(*i);
            en(&b, "atento atenta atentos atentas ajeno ajena ajenos ajenas") && en(&self.b(i + 1), "a al") || en(&b, "incapaz incapaces consciente conscientes temeroso temerosa") && en(&self.b(i + 1), "de del")
        }) else { return };
        if !(n..i).all(|j| self.palabra(j)) || self.conjugado(i - 1) == 2 || en(&self.b(i - 1), "muy tan más casi siempre y") {
            return;
        }
        let bien = format!("{}, {}", self.t(i - 1), self.t(i));
        self.pon(i - 1, i, false, "Lo que se añade sobre quien habla va entre comas.", vec![bien]);
    }

    /// «—añadió Elvira. Te lo juro.»: si detrás se le habla a alguien, habla otra vez el personaje.
    fn falta_cierre(&mut self, n: usize, q: &Narra) {
        if !matches!(q.clase, Clase::Dice | Clase::Manera) {
            return;
        }
        let Some(p) = (n + 1..self.f.len().saturating_sub(1)).find(|i| self.punto(*i) || self.entona(*i)) else { return };
        if !self.punto(p) || p - n > 12 {
            return;
        }
        let z = (p + 1..self.f.len()).find(|i| self.punto(*i) || self.entona(*i)).unwrap_or(self.f.len());
        let abre = matches!(self.t(p + 1), "¿" | "¡");
        if !abre && !(p + 1..z).any(|i| en(&self.b(i), TU)) {
            return;
        }
        let b = if abre { p + 2 } else { p + 1 };
        if !self.palabra(b) || !self.palabra(p - 1) {
            return;
        }
        let tras = if abre { format!("{}{}", self.t(p + 1), self.t(b)) } else { self.t(b).to_string() };
        let bien = format!("{}{}. {tras}", self.t(p - 1), self.raya);
        self.pon(p - 1, b, false, "Si el personaje sigue hablando, lo que dice el narrador se cierra con raya.", vec![bien]);
    }
}
