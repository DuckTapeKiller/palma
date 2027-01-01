//! Usos de las preposiciones que no caben en una tabla: pronombres, fechas y horas, medios de transporte, locuciones a las que les falta «de» y personas a las que les falta «a».
use super::usos::{LUGAR, PERSONA};
use super::*;

const DIA: &str = "lunes martes miércoles jueves viernes sábado domingo";
const HORA: &str = "una dos tres cuatro cinco seis siete ocho nueve diez once doce";
const NUMERO: &str = "dos tres cuatro cinco seis siete ocho nueve diez doce quince veinte treinta cuarenta cincuenta sesenta setenta ochenta noventa cien ciento doscientos doscientas trescientos trescientas quinientos quinientas mil";
/// De una persona conocida se dice con «a».
const VE_A: &str = "ver conocer encontrar visitar saludar invitar llamar acompañar";

impl Lector<'_> {
    pub(super) fn libro(&self, i: usize) {
        self.con_pronombre(i);
        self.fechas(i);
        self.falta_de(i);
        self.falta_a(i);
        self.otros_usos(i);
    }

    /// Dónde empieza lo que acaba justo antes de `i`: «mi madre», «Marta», «él».
    fn antes(&self, i: usize) -> Option<usize> {
        let p = i.checked_sub(1)?;
        if self.persona_propia(p) || self.es(p, "mí ti él ella ellos ellas nosotros vosotros ustedes usted") {
            return Some(p);
        }
        (i.saturating_sub(4)..p).find(|k| self.determinante(*k).is_some() && self.grupo(*k).is_some_and(|s| s.fin == i && !s.choca))
    }

    /// «Para mi madre y mí», «con Laura y ti», «entre mí y mi primo».
    fn con_pronombre(&self, i: usize) {
        let j = i + 1;
        const MSG: &str = "Delante de «mí» y «ti» se repite la preposición.";
        if self.es(i, "y") && i > 1 && self.es(j, "mí ti yo") && !self.es(j + 1, "mismo misma") && let Some(a) = self.antes(i).filter(|a| *a > 0) {
            let p = self.t(a - 1);
            let fin = self.x.acaba(j + 1);
            if self.es(a - 1, "entre") && self.es(j, "mí ti") {
                return self.pon(true, j, j + 1, LE_LES, "Con «entre» van «yo» y «tú».", &[if self.es(j, "ti") { "tú" } else { "yo" }]);
            }
            let yo = self.es(j, "yo");
            if yo && !(self.x.f.get(j + 1).is_none_or(|f| f.es(".")) && self.es(a - 1, "para con") && !self.es(a, "él ella")) || !yo && !fin {
                return;
            }
            let ti = self.es(j, "ti");
            if p == "con" {
                self.pon(!yo, j, j + 1, LE_LES, MSG, &[if ti { "contigo" } else { "conmigo" }]);
            } else if self.es(a - 1, "para de a al del por en sin sobre contra hacia") {
                let p = match p { "al" => "a", "del" => "de", p => p };
                self.pon(!yo, j, j + 1, LE_LES, MSG, &[&format!("{p} {}", if ti { "ti" } else { "mí" })]);
            }
        }
        if self.es(i, "entre") && self.es(j, "mí") && self.es(j + 1, "y") {
            let k = j + 2;
            let b = if self.es(k, "ti tú") { Some(("tú".to_string(), k + 1)) } else if self.persona_propia(k) { Some((self.x.f[k].txt.clone(), k + 1)) } else { self.grupo(k).filter(|s| !s.choca && self.determinante(k).is_some()).map(|s| (self.x.f[k..s.fin].iter().map(|f| f.txt.as_str()).collect::<Vec<_>>().join(" "), s.fin)) };
            if let Some((b, fin)) = b {
                self.pon(true, j, fin, LE_LES, "Con «entre» van «yo» y «tú».", &[&format!("{b} y yo")]);
            }
        }
    }

    fn fechas(&self, i: usize) {
        let j = i + 1;
        // «La reunión es al jueves», «te llamaré al viernes».
        if self.es(i, "al") && self.es(j, DIA) && self.x.acaba(j + 1) && i > 0 && self.es_verbo(i - 1) && self.lema(i - 1, "ser llamar ver venir salir quedar") && !(0..i).any(|k| self.es(k, "de del desde entre")) && !self.x.f[..i].iter().any(|f| en(&f.txt.to_lowercase(), DIA)) {
            return self.pon(true, i, j, PATRON_GRAMATICA, "El día va con «el», sin preposición.", &["el"]);
        }
        // «A las seis en la mañana».
        if self.es(i, "en") && self.es(j, "la") && self.es(j + 1, "mañana tarde noche madrugada") && (self.x.acaba(j + 2) || self.es(j + 2, "y para con")) && i > 1 {
            let h = i - 1;
            let hora = |h: usize| h > 1 && self.es(h, HORA) && self.es(h - 1, "la las") && self.es(h - 2, "a sobre desde hasta");
            if hora(h) || h > 2 && self.es(h, "media cuarto") && self.es(h - 1, "y menos") && hora(h - 2) {
                return self.pon(true, i, j, PATRON_GRAMATICA, "Detrás de una hora se dice «de la mañana», «de la tarde»…", &["de"]);
            }
        }
        // «Estoy aquí de las ocho».
        if self.es(i, "de") && self.es(j, "las") && self.es(j + 1, HORA) && (self.x.acaba(j + 2) || self.es(j + 2, "de") && self.es(j + 3, "la") && self.x.acaba(j + 5)) && i > 0 && (self.es(i - 1, "aquí allí ahí despierto despierta levantado levantada esperando trabajando esperándote") || self.es_verbo(i - 1) && self.lema(i - 1, "esperar trabajar")) {
            self.pon(false, i, j, PATRON_GRAMATICA, "Cuando solo se dice el principio, va «desde».", &["desde"]);
        }
    }

    /// «Al lado la iglesia», «cerca cien personas», «más que la mitad».
    fn falta_de(&self, i: usize) {
        let j = i + 1;
        const FALTA: &str = "Aquí falta «de».";
        let w = self.t(i);
        let lado = self.es(i, "lado") && i > 0 && self.es(i - 1, "al");
        if lado || self.es(i, "cerca enfrente detrás delante debajo encima dentro alrededor") {
            let a = i - usize::from(lado);
            let grupo = self.determinante(j).is_some() && !self.es(j, "lo") && self.nombre(j + 1).is_some_and(|n| !en(&n.0, TIEMPO) && !en(&n.0, PERSONA)) && self.x.acaba(j + 2) && !self.x.f.get(j + 2).is_some_and(|f| f.es(","));
            // «Está cerca la estación»: lo que va detrás puede ser quien está.
            let v = (a.saturating_sub(4)..a).rev().find(|k| self.es_verbo(*k));
            let sujeto = v.is_some_and(|v| {
                let solo = self.lema(v, "vivir trabajar dormir sentar aparcar acampar jugar correr esperar");
                let medio = (v + 1..a).any(|k| self.nombre(k).is_some() && !self.participio(k));
                let delante = !self.lema(v, "tener llevar ver poner traer guardar dejar haber") && (1..=3.min(v)).any(|d| self.determinante(v - d).is_some() && self.grupo(v - d).is_some_and(|s| s.fin == v && !s.choca && self.verbos(v).iter().any(|x| x.numero == s.numero)) && !(v > d && self.es(v - d - 1, "de en a con")));
                let plural = self.verbos(v).iter().all(|x| x.numero == 'P' || x.persona != '3') && self.determinante(j).is_some_and(|d| d.1 == 'S');
                let vive = self.lema(v, "vivir trabajar dormir") && self.nombre(j + 1).is_some_and(|n| en(&n.0, LUGAR));
                let lo = v > 0 && self.es(v - 1, "lo la los las") && self.lema(v, "dejar poner colocar guardar esconder aparcar");
                medio && !self.lema(v, "estar") || delante || solo && plural || vive || lo
            });
            if grupo && sujeto && !(a > 0 && self.es(a - 1, "de por desde muy tan más lo y se me te")) {
                return self.pon(false, i, j, PATRON_GRAMATICA, FALTA, &[&format!("{w} de")]);
            }
        }
        // «Éramos cerca cincuenta invitados».
        if self.es(i, "cerca") && (self.es(j, NUMERO) && !self.es(j, "dos tres cuatro cinco") || self.x.f.get(j).is_some_and(|f| f.tipo == Tipo::Cifra)) && self.nombre(j + 1).is_some_and(|n| n.2 != 'S') && !(i > 0 && self.es(i - 1, "de muy más tan hay")) {
            return self.pon(true, i, j, PATRON_GRAMATICA, FALTA, &["cerca de"]);
        }
        // «Votó más que la mitad del pueblo», «tiene más que veinte años».
        if self.es(i, "más menos") && self.es(j, "que") && !(0..i).any(|k| self.es(k, "no nunca nadie nada ni sin tampoco")) {
            let mitad = self.es(j + 1, "la") && self.es(j + 2, "mitad") && (self.x.acaba(j + 3) || self.es(j + 3, "del") || self.es(j + 3, "de") && (self.es(j + 4, "la") || i > 0 && self.lema(i - 1, "ser")));
            let cuenta = (self.es(j + 1, NUMERO) || self.x.f.get(j + 1).is_some_and(|f| f.tipo == Tipo::Cifra)) && self.nombre(j + 2).is_some_and(|n| n.2 == 'P') && i > 0 && self.lema(i - 1, "tener haber costar durar medir pesar pasar");
            if mitad || cuenta {
                return self.pon(false, j, j + 1, PATRON_GRAMATICA, "Delante de una cantidad se dice «más de», «menos de».", &["de"]);
            }
        }
        // «Somos conscientes que queda poco», «nadie duda del hecho que mintió», «la idea que vengas».
        if self.es(j, "que") {
            let copula = |k: usize| self.lema(k, "ser estar") && !(k > 0 && self.determinante(k - 1).is_some());
            let consciente = self.es(i, "consciente conscientes") && i > 0 && (copula(i - 1) || i > 1 && self.es(i - 1, GRADO) && !self.es(i - 1, "más menos tan") && copula(i - 2));
            let k = j + 1 + usize::from(self.es(j + 1, "no"));
            let va = self.es_verbo(k) && self.lema(k, "venir ir volver mentir salir llegar marchar morir existir vivir dormir");
            let nombre = i > 0 && va && (self.es(i, "hecho") && self.es(i - 1, "el del") || self.es(i, "idea") && self.es(i - 1, "la") && self.verbos(k).iter().any(|v| v.modo == 'S'));
            if consciente || nombre {
                return self.pon(consciente, j, j + 1, DEQUE, "Aquí falta «de»: «de que».", &["de que"]);
            }
        }
        // «Tiene la costumbre fumar».
        if self.es(i, "costumbre manía intención posibilidad oportunidad necesidad obligación capacidad") && i > 0 && self.es(i - 1, "la") && self.es_infinitivo(j) && self.nombre(j).is_none() && self.x.f[j].sep && i > 1 && self.lema(i - 2, "tener dar perder") {
            self.pon(true, i, j, PATRON_GRAMATICA, FALTA, &[&format!("{w} de")]);
        }
    }

    /// «No vimos nadie», «invitaron Juan».
    fn falta_a(&self, i: usize) {
        let j = i + 1;
        const MSG: &str = "Cuando es una persona, lleva «a».";
        if !self.es_verbo(i) || !self.lema(i, VE_A) || i > 0 && self.es(i - 1, "me te se nos os lo la los las le les") {
            return;
        }
        let v = self.verbos(i);
        let no_es_el = v.iter().all(|v| v.persona != '3' || v.numero == 'P');
        if self.es(j, "nadie") && i > 0 && self.es(i - 1, "no") && (self.x.acaba(j + 1) || self.es(j + 1, "en de por desde hoy ayer aquí allí ahí")) && (no_es_el || self.lema(i, "conocer") && (i == 1 || !self.x.palabra(i - 2))) {
            return self.pon(no_es_el, i, j, PATRON_GRAMATICA, MSG, &[&format!("{} a", self.t(i))]);
        }
        if self.persona_propia(j) && self.x.f[j].sep && v.iter().all(|v| v.persona == '3' && v.numero == 'P') && (self.x.acaba(j + 1) && !self.x.f.get(j + 1).is_some_and(|f| f.es(",")) || self.es(j + 1, "a en para")) {
            self.pon(false, i, j, PATRON_GRAMATICA, MSG, &[&format!("{} a", self.t(i))]);
        }
    }

    fn otros_usos(&self, i: usize) {
        let j = i + 1;
        // «Viajamos por avión».
        if self.es(j, "por") && self.es(j + 1, "tren coche avión autobús barco moto metro taxi bicicleta") && self.lema(i, "ir venir viajar volver") && (self.conjugado(i) || self.es(i, "fui fue fuimos fueron voy vas va vamos van")) && (self.x.acaba(j + 2) || self.es(j + 2, "hasta a al desde")) {
            return self.prep(false, j, "en", "Se viaja «en» tren, «en» coche…".into());
        }
        // «Es una tierra rica de minerales».
        if self.es(i, "rico rica ricos ricas pobre pobres") && self.es(j, "de") && self.solo_cosa(j + 1, "proteína fibra vitamina hierro calcio mineral nutriente grasa azúcar recurso matiz detalle petróleo oxígeno magnesio potasio antioxidante contenido ingrediente") && !(i > 0 && self.es(i - 1, "más menos")) {
            return self.prep(false, j, "en", format!("Aquí va «en»: «{} en».", self.t(i)));
        }
        // «La obra consta con tres actos».
        if self.lema(i, "constar") && self.es_verbo(i) && self.es(j, "con") && self.es(j + 1, NUMERO) && self.nombre(j + 2).is_some() {
            return self.prep(true, j, "de", "Lo que tiene varias partes «consta de» ellas.".into());
        }
        // «En lugar a su jefe», «gracias de la lluvia».
        if self.es(i, "lugar vez") && i > 0 && self.es(i - 1, "en") && !(i > 1 && self.es(i - 2, "lugar vez")) && self.es(j, "a al") && (self.cosa(j + 1) || self.es(j, "al") && self.nombre(j + 1).is_some()) {
            return self.prep(true, j, "de", format!("Se dice «en {} de».", self.t(i)));
        }
        if self.es(i, "gracias") && self.x.abre(i) && self.es(j, "de del") && (self.es(j + 1, "la el tu su mi vuestra nuestra los las") && self.nombre(j + 2).is_some() && !self.es(j + 2, "parte") || self.es(j, "del") && self.nombre(j + 1).is_some()) && (j + 3..j + 7).take_while(|k| self.x.f.get(*k).is_some_and(|f| f.palabra() || f.es(","))).any(|k| self.es_verbo(k)) {
            return self.prep(false, j, "a", "Se dice «gracias a».".into());
        }
        // «Le robaron la cartera desde el bolso».
        if self.es(i, "desde") && self.es(j, "el la mi su") && self.nombre(j + 1).is_some_and(|n| en(&n.0, "bolso bolsillo mochila garaje cajón armario caja maleta")) && self.x.acaba(j + 2) && i > 2 && self.nombre(i - 1).is_some() && self.determinante(i - 2).is_some() && self.lema(i - 3, "robar quitar sacar") {
            return self.prep(false, i, "de", "Se roba algo «de» un sitio.".into());
        }
        // «Una novela por Galdós».
        if self.es(j, "por") && self.nombre(i).is_some_and(|n| en(&n.0, "novela libro cuadro poema canción película cuento sinfonía")) && i > 0 && self.es(i - 1, "un una") && self.x.f.get(j + 1).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) && self.p.lee_palabra(&self.x.f[j + 1].txt).iter().any(|(_, e)| e.starts_with("NP") && !e.contains('G')) && !(i > 1 && self.lema(i - 2, "cambiar dar pagar")) {
            self.prep(false, j, "de", "Del autor se dice «de»: «una novela de…».".into());
        }
    }

    fn solo_cosa(&self, k: usize, l: &str) -> bool {
        self.nombre(k).is_some_and(|n| en(&n.0, l))
    }
}
