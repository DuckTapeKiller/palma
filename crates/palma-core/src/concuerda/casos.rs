//! Casos sueltos: expresiones hechas, personas del verbo, cifras y nombres que se quedan sin concordar. Las listas y los ejemplos son propios; la norma, la del «Diccionario panhispánico de dudas».
use super::usos::{ESTADO, PERSONA};
use crate::lexico::Origen;
use super::*;

/// Lo que se escribe mal, lo que se escribe bien, si es seguro.
const HECHAS: &[(&str, &str, bool)] = &[
    ("a boca jarro", "a bocajarro", true),
    ("a ojos vistos", "a ojos vistas", true),
    ("o séase", "o sea", true),
    ("más sin embargo", "sin embargo", true),
    ("sin en cambio", "en cambio", true),
    ("a grosso modo", "grosso modo", true),
    ("a groso modo", "grosso modo", true),
    ("de motu propio", "motu proprio", true),
    ("motu propio", "motu proprio", true),
    ("con el objeto que", "con el objeto de que", true),
    ("con el fin que", "con el fin de que", true),
    ("al objeto que", "al objeto de que", true),
    ("so pena que", "so pena de que", true),
    ("a condición que", "a condición de que", true),
    ("a cambio que", "a cambio de que", true),
    ("en contra mío", "en contra mía", true),
    ("en pos suyo", "en pos de él", false),
    ("gracias a por", "gracias por", true),
    ("en relación a", "en relación con", false),
];
const POCOS: &str = "dos tres cuatro cinco seis siete ocho nueve diez once doce quince veinte muchos varios unos";

/// Adjetivos que también son nombres: «la opinión público», «la lengua culto».
const TAMBIEN_NOMBRE: &str = "cotidiano público culto clásico básico político técnico científico típico práctico físico químico eléctrico electrónico mecánico académico económico crítico místico romántico católico doméstico olímpico histórico deportivo colectivo positivo negativo";
impl Lector<'_> {
    pub(super) fn casos(&self, i: usize) {
        self.hechas(i);
        self.quien_habla(i);
        self.cifras(i);
        self.sin_concordar(i);
        self.a_personas(i);
        self.tiempos(i);
        self.articulo_raro(i);
        self.adjetivo_ajeno(i);
    }

    /// «Empece», «quejo»: con la tilde es otra persona del mismo verbo, y ahí lo que falta es la tilde.
    fn con_tilde(&self, k: usize) -> bool {
        let w = self.t(k);
        [('e', 'é'), ('o', 'ó')].iter().any(|(a, b)| w.strip_suffix(*a).is_some_and(|r| self.p.lee_palabra(&format!("{r}{b}")).iter().any(|(_, e)| e.starts_with('V'))))
    }

    fn hechas(&self, i: usize) {
        let j = i + 1;
        for (mal, bien, firme) in HECHAS {
            let p: Vec<&str> = mal.split(' ').collect();
            if p[0] == self.t(i) && p.iter().enumerate().all(|(k, w)| self.es(i + k, w)) {
                if p[0] == "más" && !self.x.abre(i) && !self.es(j, "sin") {
                    break;
                }
                return self.pon(*firme, i, i + p.len(), PATRON_GRAMATICA, format!("Se dice «{bien}»."), &[bien]);
            }
        }
        // «En función a sus horarios».
        if self.es(i, "función virtud aras") && i > 0 && self.es(i - 1, "en") && self.es(j, "a al") && !self.es_infinitivo(j + 1) {
            self.prep(true, j, "de", format!("Se dice «en {} de».", self.t(i)));
        }
        // «Íbamos a dentro».
        if self.es(i, "a") && self.es(j, "dentro fuera") && i > 0 && self.lema(i - 1, "ir venir salir entrar mirar llevar pasar correr volver") && !self.es(j + 1, "de") {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "En una sola palabra.", &[&format!("a{}", self.t(j))]);
        }
        // «Se dio de cuenta».
        if self.lema(i, "dar") && self.es(j, "de") && self.es(j + 1, "cuenta") {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Uno se da cuenta, sin «de».", &[self.t(i)]);
        }
        // «Vale la pena de verlo», «acordaron en firmar».
        if self.es(i, "pena") && i > 1 && self.lema(i - 2, "valer merecer") && self.es(j, "de") && self.es_infinitivo(j + 1) {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Aquí sobra «de».", &["pena"]);
        }
        if self.lema(i, "acordar") && self.es_verbo(i) && !(i > 0 && self.es(i - 1, "me te se nos os")) && self.es(j, "en") && self.es_infinitivo(j + 1) {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Se acuerda hacer algo, sin «en».", &[self.t(i)]);
        }
        // «Una poca de leche».
        if self.es(i, "una") && self.es(j, "poca") && self.es(j + 1, "de") {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Se dice «un poco de».", &["un poco"]);
        }
        // «Me recuerdo de aquel día».
        if self.lema(i, "recordar") && self.pronominal(i) && self.es(j, "de del") && !(i > 1 && self.es(i - 2, "lo la los las")) && let Some(v) = self.verbos(i).into_iter().find(|v| v.lema == "recordar" && v.modo == 'I') && let Some(b) = self.conjuga(&Verbo { lema: "acordar".into(), ..v.clone() }, 'I', v.tiempo, v.persona, v.numero) {
            self.pon(true, i, j, PATRON_GRAMATICA, "Uno recuerda algo o se acuerda de algo.", &[&b]);
        }
        // «Desde tres años», «esperando por una hora».
        if self.es(i, "desde") && self.es(j, POCOS) && self.nombre(j + 1).is_some_and(|n| n.2 == 'P' && en(&n.0, "día semana mes año hora minuto siglo")) && !self.es(j + 2, "antes después de atrás hasta acá") {
            self.pon(true, i, j, PATRON_GRAMATICA, "Con una cantidad de tiempo se dice «desde hace».", &["desde hace"]);
        }
        if self.es(i, "por") && i > 1 && self.es_gerundio(i - 1) && self.lema(i - 2, "llevar") && self.es(j, &format!("una {POCOS}")) && self.nombre(j + 1).is_some_and(|n| en(&n.0, "día semana mes año hora minuto")) {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Aquí sobra «por».", &[self.t(j)]);
        }
        // «Estoy listo de salir», «está lleno con gente».
        if i > 0 && self.lema(i - 1, "estar") {
            if self.es(i, "listo lista listos listas") && self.es(j, "de") && self.es_infinitivo(j + 1) {
                self.pon(true, j, j + 1, PATRON_GRAMATICA, "Se está listo «para» algo.", &["para"]);
            }
            if self.es(i, "lleno llena llenos llenas") && self.es(j, "con") && self.x.c(j + 1).is_some_and(|c| c.solo(&["N"])) {
                self.pon(false, j, j + 1, PATRON_GRAMATICA, "Se está lleno «de» algo.", &["de"]);
            }
        }
        if self.lema(i, "depender") && self.es_verbo(i) && self.es(j, "a al") && !self.luego(j + 1, "de") && (self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some() && self.x.acaba(j + 3) || self.es(j, "al") && self.x.acaba(j + 2)) {
            self.prep(true, j, "de", format!("Aquí va «de»: «{} de».", self.t(i)));
        }
    }

    /// «Ayer yo fue al mercado», «tú vino tarde», «ustedes os podéis sentar».
    fn quien_habla(&self, i: usize) {
        let j = i + 1;
        let (p, n) = match self.t(i) { "yo" => ('1', 'S'), "tú" => ('2', 'S'), "nosotros" | "nosotras" => ('1', 'P'), "ustedes" | "ellos" | "ellas" => ('3', 'P'), _ => ('0', '0') };
        if p != '0' && !(i > 1 && self.es(i - 1, "que") && self.es(i - 2, "yo igual más menos mismo mejor peor mayor menor")) && (self.x.abre(i) || self.es(i - 1, "ayer anoche hoy ahora mañana entonces pero porque aunque cuando")) {
            let k = j + usize::from(self.es(j, "no ya"));
            let v: Vec<Verbo> = self.verbos(k).into_iter().filter(|v| v.modo == 'I').collect();
            let vino = self.es(k, "vino") && (self.x.acaba(k + 1) || self.es(k + 1, "tarde pronto a de con ayer anoche muy sin solo"));
            if (self.es_verbo(k) || vino) && !v.is_empty() && v.iter().all(|v| (v.persona, v.numero) != (p, n)) && !v.iter().any(|v| v.persona == '3' && p == '1' && matches!(v.tiempo, 'I' | 'C')) && !en(&v[0].lema, "parecer hacer haber bastar poder depender creer") && !self.con_tilde(k) && !self.es(k, "es era jamas") && !(self.es(k, "creo pienso supongo imagino") && self.es(k + 1, "que")) && !self.verbos(k).iter().any(|v| v.modo != 'I' && v.persona == p && v.numero == n) {
                // «Yo fue»: ir, si detrás va el lugar.
                let ir = self.es(k + 1, "a al con");
                let w = v.iter().find(|v| v.lema == if ir { "ir" } else { "ser" }).unwrap_or(&v[0]);
                if let Some(b) = self.conjuga(w, 'I', w.tiempo, p, n) {
                    self.pon(true, k, k + 1, SUJETO, format!("Concuerda con «{}».", self.t(i)), &[&b]);
                }
            }
        }
        if self.es(i, "ustedes") && self.es(j, "os") && self.es_verbo(j + 1) && let Some(v) = self.verbos(j + 1).into_iter().find(|v| v.persona == '2' && v.numero == 'P' && v.modo == 'I') && let Some(b) = self.conjuga(&v, 'I', v.tiempo, '3', 'P') {
            self.pon(true, j, j + 2, LE_LES, "Con «ustedes» va la tercera persona.", &[&format!("se {b}")]);
        }
        // «Vosotros nos quejáis».
        if self.es(i, "nos me te se os") && self.es_verbo(j) && self.lema(j, "quejar arrepentir atrever suicidar") && let Some(v) = self.verbos(j).into_iter().find(|v| v.modo == 'I') && self.verbos(j).iter().filter(|x| x.modo == 'I').all(|x| (x.persona, x.numero) == (v.persona, v.numero)) {
            if self.con_tilde(j) {
                return;
            }
            let b = match (v.persona, v.numero) { ('1', 'S') => "me", ('2', 'S') => "te", ('1', _) => "nos", ('2', _) => "os", _ => "se" };
            if b != self.t(i) && !(self.es(i, "me te nos os") && i > 0 && self.es(i - 1, "se")) {
                self.pon(true, i, j, LE_LES, "El pronombre va en la misma persona que el verbo.", &[b]);
            }
        }
        // «Yo te se lo dije».
        if self.es(i, "te me") && self.es(j, "se") && self.es(j + 1, "lo la los las") {
            self.pon(true, i, j + 1, LE_LES, "Sobra un pronombre.", &[self.t(i)]);
        }
        // «Entre mí y él».
        if self.es(i, "entre") && self.es(j, "mí ti") && self.es(j + 1, "y") && self.es(j + 2, "él ella ellos ellas vosotros usted ustedes") {
            let yo = if self.es(j, "mí") { "yo" } else { "tú" };
            self.pon(true, j, j + 3, LE_LES, "Detrás de «entre» van «tú» y «yo».", &[&format!("{} y {yo}", self.t(j + 2))]);
        }
        // «Les dije a Ana que viniera».
        if self.es(i, "les") && self.es_verbo(j) && self.lema(j, "decir dar pedir preguntar regalar contar explicar enseñar") && !(j + 1..self.x.f.len()).any(|k| self.es(k, "y e ni ,")) {
            let mut k = j + 1;
            if self.determinante(k).is_some() && self.nombre(k + 1).is_some() {
                k += 2;
            }
            let una = self.es(k, "a") && (self.persona_propia(k + 1) || self.es(k + 1, "mi tu su el la") && self.nombre(k + 2).is_some_and(|n| n.2 == 'S' && en(&n.0, PERSONA) && !en(&n.0, "gente familia pareja equipo grupo")));
            if una {
                self.pon(true, i, j, LE_LES, "Es una sola persona: «le».", &["le"]);
            }
        }
    }

    /// «Los cambios de la vida cotidiano»: hay otros nombres antes, pero ninguno concuerda con el adjetivo, así que es de este.
    fn adjetivo_ajeno(&self, i: usize) {
        if i == 0 || self.x.f[i].txt != self.t(i) || en(self.t(i), AMBOS) {
            return;
        }
        let Some((nucleo, g, n)) = self.nombre_firme(i).filter(|x| x.1 != 'C' && x.2 != 'N') else { return };
        let Some((dg, dn)) = self.determinante(i - 1).or_else(|| self.cuantia(i - 1)) else { return };
        if dn != n || dg != 'C' && dg != g && !en(self.t(i), A_TONICA) || en(&nucleo, TIEMPO) || en(&nucleo, CUANTIA) || en(&nucleo, "saludo gracia abrazo litro puerta cilindro plaza caballo euro kilo válvula marcha caso color tono par gusto adjetivo término palabra expresión voz adverbio variante forma verbo sustantivo") {
            return;
        }
        let a = i + 1 + usize::from(self.es(i + 1, "muy tan más menos bastante demasiado"));
        if !self.x.llana(a) || !self.x.f[a].sep || !self.verbos(a).is_empty() || self.ya.contains(&self.x.f[a].ini) {
            return;
        }
        let ad = self.adjetivos(a);
        let va = |x: &(String, &str, char, char), g: char, n: char| (x.2 == g || x.2 == 'C' || g == 'C') && (x.3 == n || x.3 == 'N' || n == 'N');
        if ad.is_empty() || ad.iter().any(|x| x.1 != "AQ" || va(x, g, n)) || self.nombre(a).is_some() && !self.x.c(a).is_some_and(|c| c.solo(&["A"])) && !(en(&ad[0].0, TAMBIEN_NOMBRE) && !en(&nucleo, PERSONA)) || self.lee(a).iter().any(|(_, e)| e.starts_with('R')) {
            return;
        }
        let lema = ad[0].0.clone();
        // Cómo está alguien, o una palabra que también es adverbio.
        if en(&lema, ESTADO) || lema.starts_with("anti") || en(&lema, "capaz solito cabizbajo impasible estresado anulado ligerito descalzo sato fijo perfecto mediante otro mayor menor halal cognitivo semidesnudo rápido lento caro barato nuevo viejo lógico bueno malo fácil difícil directo idéntico escaso suficiente paralelo normal superior inferior vario largo hondo duro raro mismo solo junto claro medio cierto propio igual tranquilo serio seguro bastante cómodo quieto") || ["ado", "ido", "ente", "ante"].iter().any(|f| lema.ends_with(f)) {
            return;
        }
        // Lo que sigue: otro nombre dice que el adjetivo es suyo.
        let sig = a + 1;
        // «Los escritores católico-romanos».
        if ["-", "–", "—", "/"].contains(&self.t(sig)) && self.x.f.get(sig).is_some_and(|f| !f.sep) {
            return;
        }
        if self.nombre(sig).is_some() && !self.es_verbo(sig) && !self.adjetivos(sig).iter().any(|x| va(x, g, n)) || n == 'P' && (self.es(sig, "y e o u , ni") || self.x.llana(sig) && self.nombre(sig).is_none() && !self.adjetivos(sig).is_empty()) {
            return;
        }
        // «La lengua y la literatura españolas».
        let varios = ad.iter().all(|x| x.3 == 'P') && n == 'S';
        let mut k = i - 1;
        while k > 0 && k + 14 > i {
            k -= 1;
            if self.x.f[k].tipo == Tipo::Signo && !self.es(k, ",") {
                break;
            }
            if varios && self.es(k, "y e o u ni , con") {
                return;
            }
            let propio = self.x.f[k].palabra() && k > 0 && empieza_mayuscula(&self.x.f[k].txt);
            if propio && !varios || self.es(k, "él ella ellos ellas nosotros nosotras yo tú usted ustedes alguien nadie algo nada lo") && (!varios || self.es(k, "ellos ellas nosotros nosotras ustedes")) {
                return;
            }
            if self.lee(k).iter().filter(|(_, e)| e.starts_with("NC") && self.nombre(k).is_some() || e.starts_with('D') && e.len() > 5 || e.starts_with('P')).filter_map(|(_, e)| genero_numero(e)).any(|(g, n)| ad.iter().any(|x| va(x, g, n))) && !self.es(k, "que se me te nos os le les su sus mi tu mis tus la las los el un una de") {
                return;
            }
        }
        let relativo = ["ico", "ivo", "ario", "ano", "orio", "és", "al", "ar", "ble", "oso", "eno"].iter().any(|f| lema.ends_with(f));
        if let Some(b) = self.declina(a, &lema, "AQ", g, n) {
            self.pon(relativo && a == i + 1, a, sig, ADJETIVO, format!("No concuerda con «{}».", self.t(i)), &[&b]);
        }
    }

    /// «Un persiana», «el tijera», «los ciruela»: el nombre no trae el género en la lista corta, pero sí en la larga.
    fn articulo_raro(&self, i: usize) {
        let (d, j) = (self.t(i), i + 1);
        if !self.x.llana(j) || self.x.f[j].txt != self.t(j) || !self.x.f[j].sep || self.ya.contains(&self.x.f[i].ini) || !self.x.c(j).is_some_and(|c| c.solo(&["N"])) || !self.adjetivos(j).iter().all(|_| self.es(i, "un una")) {
            return;
        }
        let Some((_, g, n)) = self.nombre(j).filter(|x| x.1 != 'C') else { return };
        let w = self.t(j);
        // «Microevolución» está mal en el diccionario ajeno: con ese final siempre es femenino.
        let fin_f = ["ción", "sión", "dad", "tud", "eza"].iter().any(|f| w.ends_with(f)) && g != 'F';
        if fin_f || en(w, AMBOS) || en(w, A_TONICA) || (w.starts_with('a') || w.starts_with("ha") || w.starts_with('á')) && en(d, "el un del al") || !self.verbos(j).is_empty() && !self.es(i, "un una") || i > 0 && self.es(i - 1, "lo uno y") || self.lee(j).iter().any(|(_, e)| e.starts_with("NP")) {
            return;
        }
        let Some((fila, col)) = DET.iter().find_map(|f| f.iter().position(|y| *y == d && !y.is_empty()).map(|p| (f, p))) else { return };
        let (dg, dn) = (if col % 2 == 0 { 'M' } else { 'F' }, if col < 2 { 'S' } else { 'P' });
        // Lo que se dice de alguien o de otra cosa: «un gallina», «los camisas negras», «un berlina».
        const OTRO: &str = "mierda pedazo sobremesa berlina autómata modista botija brigada corneta gallina maula vaquilla tele fumata manito aleluya magneto dinamo asma camisa chaqueta fama mil miles ciento cientos boca pepito boli compraventa semioruga mosquita acuarela aguatinta aguafuerte contralto soprano rabieta gracia lumbrera marimacho minga micro meta tenia llorera sanguijuela barba bestia fiera figura rata víbora cabeza cara careta";
        let lema = self.nombre(j).map(|x| x.0).unwrap_or_default();
        if en(w, OTRO) || en(&lema, OTRO) || self.x.f.get(j + 1).is_some_and(|f| f.es("/") || f.es("-")) {
            return;
        }
        let pos = |n: char| fila[usize::from(g == 'F') + 2 * usize::from(n == 'P')];
        // «Los merendero», «unas lencería», «las cremallera».
        if n == 'S' && dn == 'P' {
            let cabe = !w.ends_with('s') && self.verbos(j).is_empty() && !(i > 0 && self.es(i - 1, "a") && self.es(j + 1, "de")) && self.x.e(j).is_some_and(|e| e.origen == Origen::Diccionario);
            if cabe && self.determinante(i).is_some() && !self.es(j, "tipo gama gin pelín bóxer sigma pixel diésel hertz spam láser póster máster euskera") && let Some(p) = self.plural_de(w) {
                let b = [if g == dg || dg == 'C' { format!("{d} {p}") } else { format!("{} {p}", pos('P')) }, format!("{} {w}", pos('S'))];
                self.pon(true, i, j + 1, ARTICULO, "El artículo y el nombre no concuerdan en número.", &[&b[0], &b[1]]);
            }
            return;
        }
        // «La enredaderas», «una hamburguesas».
        if n == 'P' && dn == 'S' {
            if g == dg && lema != w && w.ends_with(['s']) && !w.ends_with("ces") && self.p.lee_palabra(&lema).iter().any(|(_, e)| e.starts_with("NC")) && w.chars().zip(lema.chars()).take(4).all(|(a, b)| a == b) && lema.ends_with(['a', 'n']) {
                self.pon(true, i, j + 1, ARTICULO, "El artículo y el nombre no concuerdan en número.", &[&format!("{} {w}", pos('P'))]);
            }
            return;
        }
        let claro = if g == 'F' { lema.ends_with('a') } else { ["o", "ete", "ín", "aje", "or", "ón"].iter().any(|f| lema.ends_with(f)) };
        if n == dn && g != dg && claro && !pos(dn).is_empty() {
            self.pon(true, i, j + 1, ARTICULO, format!("«{w}» es {}.", if g == 'F' { "femenino" } else { "masculino" }), &[&format!("{} {w}", pos(dn))]);
        }
    }

    fn cifras(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        if self.es(j, "cientos cientas") && self.x.f[j].sep && self.es(i, "dos tres cuatro cinco seis siete ocho nueve") {
            let r = match w { "cinco" => "quinient", "siete" => "setecient", "nueve" => "novecient", _ => "" };
            let b = if r.is_empty() { format!("{w}{}", self.t(j)) } else { format!("{r}{}", if self.es(j, "cientos") { "os" } else { "as" }) };
            self.pon(true, i, j + 1, ORDINAL, "Las centenas se escriben en una palabra.", &[&b]);
        }
        if self.es(j, "por") && self.es(j + 1, "ciento") && (w == "veintiún" || w == "un" && i > 1 && self.es(i - 1, "y")) {
            self.pon(true, i, j, ORDINAL, "Delante de «por ciento», entero: «uno».", &[if w == "un" { "uno" } else { "veintiuno" }]);
        }
        // «Unos cien personas».
        const C: &str = "cien mil diez veinte treinta cuarenta cincuenta sesenta setenta ochenta noventa quince doce";
        if self.es(i, "unos unas") && self.es(j, C) {
            let k = j + 1 + usize::from(self.es(j + 1, "mil"));
            if self.x.c(k).is_some_and(|c| c.solo(&["N"])) && let Some((_, g, 'P')) = self.nombre(k) && g != 'C' && !en(self.t(k), AMBOS) {
                let b = if g == 'F' { "unas" } else { "unos" };
                if b != w {
                    self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(k)), &[b]);
                }
            }
        }
        // «Son demasiados grandes».
        if self.es(i, "demasiados demasiadas bastantes") && i > 0 && self.lema(i - 1, "ser estar parecer") && !self.adjetivos(j).is_empty() && self.x.c(j).is_some_and(|c| c.tiene("A")) && (self.x.acaba(j + 1) || self.es(j + 1, "para como")) {
            self.pon(true, i, j, ADJETIVO, "Delante de un adjetivo no cambia.", &[if w == "bastantes" { "bastante" } else { "demasiado" }]);
        }
    }

    fn plural_de(&self, w: &str) -> Option<String> {
        [format!("{w}s"), format!("{w}es")].into_iter().find(|p| self.p.lee_palabra(p).iter().any(|(_, e)| e.starts_with("NC") && e.contains('P')))
    }

    fn sin_concordar(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        // «Las primeras semana», «todos los persona».
        if i > 1 && self.x.c(i).is_some_and(|c| c.solo(&["N"])) && let Some((_, g, 'S')) = self.nombre(i) && g != 'C' && !en(w, AMBOS) && w != "respecto" && self.x.f[i].txt == w {
            let primeras = self.es(i - 1, "primeros primeras últimos últimas nuevos nuevas buenos buenas malos malas grandes mismos mismas próximos próximas") && self.determinante(i - 2).is_some_and(|d| d.1 == 'P');
            let todos = self.es(i - 2, "todos todas") && self.es(i - 1, "los las");
            if (primeras || todos) && !self.es(j, "y e") && self.adjetivos(j).iter().all(|a| a.3 != 'P') && let Some(p) = self.plural_de(w) {
                let bien = self.determinante(i - 1).is_some_and(|d| d.0 == g);
                if todos && !bien {
                    self.pon(true, i - 2, j, ARTICULO, "Las tres palabras concuerdan.", &[&format!("{} {p}", if g == 'F' { "todas las" } else { "todos los" })]);
                } else if primeras || bien {
                    self.pon(true, i, j, ARTICULO, format!("Va con «{}»: también en plural.", self.t(i - 1)), &[&p]);
                }
            }
        }
        // «La médico», «la primera ministro».
        if self.es(i, "médico técnico ministro abogado arquitecto ingeniero psicólogo bombero farmacéutico secretario") && i > 0 && (self.es(i - 1, "la una esta esa nuestra") || self.es(i - 1, "primera nueva") && i > 1 && self.es(i - 2, "la una nuestra")) && !self.x.f.get(j).is_some_and(|f| f.es("/")) && !self.x.f[i - 1..i].iter().any(|f| f.es("/")) {
            self.pon(false, i, j, ARTICULO, "Es una mujer: también cambia el nombre.", &[&format!("{}a", &w[..w.len() - 1])]);
        }
        // «El pequeña de la familia».
        if self.es(i, "el la") && !(i > 0 && self.es(i - 1, "de en a con por")) && self.es(j, "pequeño pequeña nuevo nueva guapo guapa listo lista alto alta bajo baja rubio rubia último última") && self.es(j + 1, "de del") && self.es(j + 2, "la familia clase grupo los mis casa mi") && self.t(i) != if self.t(j).ends_with('a') { "la" } else { "el" } {
            self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &[if self.t(j).ends_with('a') { "la" } else { "el" }]);
        }
        // «Me duele el cabeza», «la puente».
        if self.es(i, "el") && self.es(j, "cabeza") && self.x.acaba(j + 1) && i > 0 && self.lema(i - 1, "doler lavar romper perder girar levantar mover") {
            self.pon(true, i, j, ARTICULO, "No concuerda con «cabeza».", &["la"]);
        }
        if self.es(i, "la una esta esa") && self.es(j, "puente color calor") {
            let b = match w { "la" => "el", "una" => "un", "esta" => "este", _ => "ese" };
            self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &[b]);
        }
        // «El acta constitutivo», «el agua limpio».
        if en(w, A_TONICA) && !en(w, "arte ave habla ayuda") && i > 0 && self.es(i - 1, "el un del al") && self.x.llana(j) && (self.nombre(j).is_none() || self.x.c(j).is_none_or(|c| c.solo(&["A"]))) && (self.x.acaba(j + 1) || self.es_verbo(j + 1) || self.es(j + 1, "de del en para y que")) {
            let ad = self.adjetivos(j);
            if !ad.is_empty() && ad.iter().all(|a| a.2 == 'M' && a.3 == 'S') && !self.lee(j).iter().any(|(_, e)| e.starts_with('R') || e.starts_with("VMI")) && let Some(b) = self.declina(j, &ad[0].0.clone(), ad[0].1, 'F', 'S') {
                self.pon(true, j, j + 1, ADJETIVO, format!("«{w}» es femenino, aunque lleve «{}».", self.t(i - 1)), &[&b]);
            }
        }
        // «Encontré la puerta abierto», «dejó las luces encendida».
        if i > 1 && self.participio(j) && !self.es(j, "demasiado") && self.nombre(j).is_none() && self.x.f[j].sep && self.lema(i - 2, "encontrar dejar tener ver mantener llevar") && self.conjugado(i - 2) && let (Some((dg, dn)), Some((_, g, n))) = (self.determinante(i - 1), self.nombre(i)) && g != 'C' && dn == n && !en(&self.nombre(i).unwrap().0, CUANTIA) && !en(&self.nombre(i).unwrap().0, TIEMPO) && (dg == g || dg == 'C') && !en(w, AMBOS) && !en(w, A_TONICA) && (self.x.acaba(j + 1) || self.es(j + 1, "por de en con toda y")) {
            let ad = self.adjetivos(j);
            if !ad.is_empty() && !ad.iter().any(|a| a.2 == g && a.3 == n) && let Some(b) = self.declina(j, &ad[0].0.clone(), ad[0].1, g, n) {
                self.pon(true, j, j + 1, ADJETIVO, format!("No concuerda con «{w}»."), &[&b]);
            }
        }
        // «Se venden piso».
        if i == 0 && w == "se" && self.es(j, "venden alquilan buscan necesitan ofrecen compran") && self.x.c(j + 1).is_some_and(|c| c.solo(&["N"])) && self.nombre(j + 1).is_some_and(|n| n.2 == 'S') && !self.es(j + 2, "y e , o") && let Some(b) = self.t(j).strip_suffix('n') {
            self.pon(true, j, j + 1, SUJETO, format!("Va con «{}»: en singular.", self.t(j + 1)), &[b]);
        }
    }

    /// «Quiero mucho mis hijos», «echo de menos mi abuela».
    fn a_personas(&self, i: usize) {
        let j = i + 1;
        if !self.es(j, "mi tu mis tus nuestro nuestra nuestros nuestras") || !self.nombre(j + 1).is_some_and(|n| en(&n.0, PERSONA)) {
            return;
        }
        let quien = |k: usize| self.es_verbo(k) && self.verbos(k).iter().all(|v| v.persona != '3');
        if self.es(i, "mucho muchísimo") && i > 0 && self.lema(i - 1, "querer") && quien(i - 1) || self.es(i, "menos") && i > 1 && self.es(i - 1, "de") && self.lema(i - 2, "echar") {
            self.pon(true, i, j, PATRON_GRAMATICA, "Delante de una persona, este verbo lleva «a».", &[&format!("{} a", self.t(i))]);
        }
    }

    fn tiempos(&self, i: usize) {
        let j = i + 1;
        // «Te lo diré cuando lo sé».
        if self.es(i, "cuando") && i > 0 && !self.es(i - 1, "de desde ,") && !self.pregunta() {
            let f = (i.saturating_sub(2)..i).any(|k| self.es_verbo(k) && !self.lema(k, "saber ver ser estar depender") && self.verbos(k).iter().all(|v| v.modo == 'I' && v.tiempo == 'F') && !self.verbos(k).is_empty());
            if f && let Some(k) = self.verbo_de(j) && self.verbos(k).iter().all(|v| v.modo != 'I' || v.tiempo == 'P') && !self.es(k, "es soy eres son somos sois") {
                self.a_subjuntivo(true, k, false, "P", "Aún no ha pasado: detrás de «cuando», subjuntivo.");
            }
        }
        // «Tengo miedo a que me deja».
        if self.es(i, "miedo") && self.es(j, "a") && self.es(j + 1, "que") && let Some(k) = self.verbo_de(j + 2) {
            self.a_subjuntivo(true, k, false, "PF", "Detrás de «miedo a que», el verbo va en subjuntivo.");
        }
        // «Aunque llueva ayer».
        if self.es(i, "aunque") && let Some(k) = self.verbo_de(j) && self.es(k + 1, "ayer anoche") && let Some(v) = self.verbos(k).into_iter().find(|v| v.modo == 'S' && v.tiempo == 'P') && !self.verbos(k).iter().any(|v| v.modo == 'I') && let Some(b) = self.conjuga(&v, 'I', 'S', '3', v.numero) {
            self.pon(true, k, k + 1, MODO, "Ya pasó: el verbo va en pasado.", &[&b]);
        }
    }
}
