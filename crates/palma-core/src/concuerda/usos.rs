//! El régimen de los verbos, los pronombres, los determinantes y las formas irregulares.
//! La norma sale del «Diccionario panhispánico de dudas» y de la «Nueva gramática»; las listas y los ejemplos son propios.
use super::*;

/// Personas: «la mujer que su hijo…», «conozco tu hermano».
pub(super) const PERSONA: &str = "hombre mujer chico chica niño niña señor señora persona amigo amiga hermano hermana padre madre hijo hija abuelo abuela primo prima tío tía vecino vecina novio novia marido esposa esposo compañero compañera jefe jefa profesor profesora alumno alumna cliente clienta muchacho muchacha sobrino sobrina nieto nieta cuñado cuñada suegro suegra médico médica director directora policía abogado abogada presidente presidenta periodista cura actor actriz ministro alcalde juez";
const NUMEROS: &str = "dos tres cuatro cinco seis siete ocho nueve diez once doce quince veinte treinta cuarenta cincuenta sesenta cien";
/// Adjetivos que dicen cómo está alguien: detrás de un nombre pueden ser de otro.
pub(super) const ESTADO: &str = "solo solitario contento harto listo vivo muerto enfermo borracho desnudo seguro tranquilo completo entero bastante junto igual sano salvo feliz descalzo despierto atento loco nervioso incluido excluido incluso presente único próximo anterior siguiente siguientes ambos sendos distinto diferente mismo propio cierto medio máximo mínimo alto claro";
pub(super) const LUGAR: &str = "taller playa cine casa escuela colegio instituto trabajo supermercado parque hospital universidad oficina piscina montaña campo pueblo ciudad mercado farmacia iglesia gimnasio biblioteca restaurante teatro museo aeropuerto estación tienda panadería peluquería bar discoteca médico dentista";

/// Verbos que piden una preposición y se oyen con otra: los verbos, si van con pronombre («me empeño»), la que sobra, la que va.
const CON_INFINITIVO: &[(&str, bool, &str, &str)] = &[
    ("empezar comenzar aprender ayudar enseñar obligar", false, "de", "a"),
    ("atrever negar dedicar resistir", true, "de", "a"),
    ("tratar", false, "a", "de"),
    ("acordar olvidar encargar arrepentir ocupar", true, "a", "de"),
    ("empeñar esforzar", true, "de", "en"),
    ("insistir consistir", false, "de", "en"),
    ("consistir insistir", false, "a", "en"),
];
/// Verbos que no llevan preposición delante de un infinitivo.
const SIN_PREPOSICION: &str = "querer poder desear intentar conseguir lograr prometer decidir pretender procurar soler preferir";
/// Con un nombre o un pronombre detrás.
const CON_NOMBRE: &[(&str, bool, &str, &str)] = &[
    ("acordar olvidar", true, "a", "de"),
    ("enamorar", true, "con a", "de"),
    ("discrepar", false, "a", "de"),
    ("consistir", false, "de", "en"),
    ("parecer", true, "con", "a"),
    ("burlar", true, "a", "de"),
    ("fiar", true, "en a", "de"),
    ("divorciar", true, "a", "de"),
    ("oponer", true, "contra", "a"),
    ("atentar", false, "a", "contra"),
];
/// «Tuvió», «escribido»: cómo acaba lo que no existe y cómo es de verdad.
const IRREGULAR: &[(&str, &str)] = &[
    ("tenió", "tuvo"), ("tenieron", "tuvieron"), ("tuvió", "tuvo"), ("tení", "tuve"), ("teniste", "tuviste"), ("teniera", "tuviera"),
    ("venió", "vino"), ("vinió", "vino"), ("venieron", "vinieron"), ("veniste", "viniste"), ("veniera", "viniera"),
    ("ponió", "puso"), ("pusió", "puso"), ("ponieron", "pusieron"), ("poniste", "pusiste"), ("poniera", "pusiera"),
    ("querió", "quiso"), ("quisió", "quiso"), ("querieron", "quisieron"), ("queriste", "quisiste"), ("queriera", "quisiera"),
    ("podió", "pudo"), ("pudió", "pudo"), ("podieron", "pudieron"), ("podiste", "pudiste"), ("podiera", "pudiera"),
    ("sabió", "supo"), ("supió", "supo"), ("sabieron", "supieron"), ("sabiste", "supiste"),
    ("cabió", "cupo"), ("cabieron", "cupieron"), ("estuvió", "estuvo"), ("hubió", "hubo"), ("anduvió", "anduvo"), ("hizió", "hizo"),
    ("facieron", "ficieron"), ("satisfació", "satisfizo"), ("satisfacieron", "satisficieron"),
    ("hació", "hizo"), ("hacieron", "hicieron"), ("haciste", "hiciste"),
    ("trayó", "trajo"), ("trajió", "trajo"), ("trayeron", "trajeron"), ("trajieron", "trajeron"), ("trajiera", "trajera"),
    ("dijió", "dijo"), ("dijieron", "dijeron"), ("dijiera", "dijera"), ("decieron", "dijeron"),
    ("dució", "dujo"), ("ducieron", "dujeron"), ("duciste", "dujiste"), ("ducimos", "ducimos"), ("dujieron", "dujeron"), ("dujiera", "dujera"), ("duco", "duzco"),
    ("volvido", "vuelto"), ("morido", "muerto"), ("ponido", "puesto"), ("scribido", "scrito"), ("abrido", "abierto"), ("cubrido", "cubierto"), ("rompido", "roto"), ("hacido", "hecho"), ("solvido", "suelto"), ("veído", "visto"), ("decío", "dicho"),
    ("conozo", "conozco"), ("parezo", "parezco"), ("sabo", "sé"), ("cuezca", "cueza"), ("freigo", "friego"), ("freiga", "friega"), ("freigan", "friegan"), ("freigas", "friegas"),
];
const ORDINALES: &[(&str, &str)] = &[("onceav", "undécim"), ("doceav", "duodécim"), ("treceav", "decimotercer"), ("catorceav", "decimocuart"), ("quinceav", "decimoquint"), ("dieciseisav", "decimosext"), ("diecisieteav", "decimoséptim"), ("dieciochoav", "decimoctav"), ("diecinueveav", "decimonoven"), ("veinteav", "vigésim"), ("treintav", "trigésim"), ("cuarentav", "cuadragésim"), ("cincuentav", "quincuagésim")];

impl Lector<'_> {
    pub(super) fn usos(&self, i: usize) {
        self.irregulares(i);
        self.haber_plural(i);
        self.regimen(i);
        self.que_de_que(i);
        self.pronombres(i);
        self.relativos(i);
        self.tema(i);
        self.cantidades(i);
        self.apocopes(i);
        self.detras(i);
        self.grados(i);
        self.modos(i);
        self.oido(i);
        self.mas(i);
    }

    /// «Me callo bien tu primo», «no me dijo cuando volvería».
    fn oido(&self, i: usize) {
        let j = i + 1;
        // «Mi prima se quedó solo en casa».
        if self.es(j, "solo") && i > 1 && self.es(i - 1, "se") && self.lema(i, "quedar sentir") && (self.x.acaba(j + 1) || self.es(j + 1, "en y")) {
            let s = (0..i - 1).filter(|k| self.empieza(*k)).find_map(|k| self.sujeto(k).filter(|s| s.fin == i - 1));
            if s.is_some_and(|s| s.genero == Some('F') && s.numero == 'S' && !s.compl) {
                self.pon(true, j, j + 1, ADJETIVO, "No concuerda con el sujeto.", &["sola"]);
            }
        }
        // «Que le de el alta».
        if self.x.f[i].txt == "de" && i > 1 && (self.es(i - 1, "le les nos os te") || self.es(i - 1, "me se") && self.es(i - 2, "que")) && (self.determinante(j).is_some() || self.nombre(j).is_some()) && !self.es(i - 2, "se") {
            self.pon(true, i, j, TILDE_CONTEXTO, "«Dé», del verbo «dar», lleva tilde.", &["dé"]);
        }
        if self.es(i, "callo calló") && i > 0 && self.es(i - 1, "me te le nos os les") && self.es(j, "bien mal genial fatal simpático simpática") {
            self.pon(true, i, j, PARECIDA, "«Cayó», del verbo «caer», va con i griega y tilde.", &["cayó"]);
        }
        if self.es(i, "cuando donde quien") && i > 0 && self.lema(i - 1, "decir saber") && (1..4).any(|d| i > d && self.es(i - 1 - d, "no")) && let Some(k) = self.verbo_de(j) && self.verbos(k).iter().any(|v| matches!(v.tiempo, 'C' | 'F')) {
            let b = match self.t(i) { "cuando" => "cuándo", "donde" => "dónde", _ => "quién" };
            self.pon(true, i, j, TILDE_CONTEXTO, "Es una pregunta dentro de la frase: lleva tilde.", &[b]);
        }
    }

    pub(super) fn lema(&self, i: usize, l: &str) -> bool {
        self.lee(i).iter().any(|(x, e)| e.starts_with('V') && en(x, l))
    }
    /// Si alguna lectura del verbo es de esa persona y ese número.
    fn persona(&self, i: usize, p: char, n: char) -> bool {
        self.verbos(i).iter().any(|v| v.modo != 'M' && v.persona == p && v.numero == n)
    }
    /// Un nombre que no puede ser otra cosa.
    fn solo_nombre(&self, i: usize) -> Option<(String, char, char)> {
        self.nombre(i).filter(|_| self.x.c(i).is_some_and(|c| c.solo(&["N"])) && self.verbos(i).is_empty())
    }
    /// Un nombre, aunque también pudiera ser verbo, cuando lo que lleva delante no puede ser un pronombre.
    pub(super) fn nombre_firme(&self, i: usize) -> Option<(String, char, char)> {
        let det = i > 0 && !self.es(i - 1, "la las los lo") && (self.determinante(i - 1).is_some() || self.es(i - 1, NUMEROS) || self.cuantia(i - 1).is_some());
        if det { self.nombre(i) } else { self.nombre(i).filter(|_| self.x.c(i).is_some_and(|c| c.solo(&["N"]))) }
    }
    /// El pronombre que va con el verbo: «me» con «empeño».
    pub(super) fn pronominal(&self, i: usize) -> bool {
        const C: [(&str, char, char); 6] = [("me", '1', 'S'), ("te", '2', 'S'), ("nos", '1', 'P'), ("os", '2', 'P'), ("se", '3', 'S'), ("se", '3', 'P')];
        if i == 0 {
            return self.lee(i).iter().any(|(_, e)| e.contains(":PP"));
        }
        // «Me he enamorado», «me tengo que acordar».
        let mut k = i;
        while k > 0 && !self.es(k - 1, "me te se nos os") && i - k < 3 && (self.es(k - 1, "a que de") || !self.verbos(k - 1).is_empty()) {
            k -= 1;
        }
        k > 0 && (C.iter().any(|c| self.t(k - 1) == c.0 && self.persona(k, c.1, c.2)) || k < i && self.es(k - 1, "me te se nos os")) || self.lee(i).iter().any(|(_, e)| e.contains(":PP") && e.matches('P').count() < 5)
    }

    // ─── formas ───

    fn irregulares(&self, i: usize) {
        let w = self.t(i);
        let n = w.chars().count();
        // «Han decido que se casan».
        if w == "decido" && i > 0 && self.es(i - 1, "he has ha hemos habéis han había habían") {
            let que = self.es(i + 1, "que a");
            return self.pon(true, i, i + 1, MODO, "«Decido» es de «decidir», en presente.", if que { &["dicho", "decidido"] } else { &["decidido", "dicho"] });
        }
        if n < 4 || !self.x.palabra(i) || empieza_mayuscula(&self.x.f[i].txt) && i > 0 && self.x.f[i - 1].tipo != Tipo::Signo {
            return;
        }
        // «Prestastes».
        if w.ends_with("stes") && self.p.lee_palabra(w).is_empty() && self.p.lee_palabra(&w[..w.len() - 1]).iter().any(|(_, e)| e.ends_with("S2S0")) {
            return self.pon(true, i, i + 1, MODO, "La segunda persona del pasado no lleva ese.", &[&w[..w.len() - 1]]);
        }
        if !self.p.lee_palabra(w).is_empty() || self.x.lx.clase(w).is_some() {
            return;
        }
        // «He venio», «no ha tenio».
        if w.ends_with("io") && i > 0 && self.lema(i - 1, "haber") {
            let b = format!("{}do", &w[..w.len() - 1]);
            if !self.p.lee_palabra(&b).is_empty() {
                self.pon(true, i, i + 1, MODO, format!("El participio es «{b}»."), &[&b]);
            }
            return;
        }
        for (mal, bien) in IRREGULAR {
            // El participio también en femenino y en plural.
            let formas: Vec<(String, String)> = if mal.ends_with("ido") {
                ["o", "a", "os", "as"].iter().map(|f| (format!("{}{f}", &mal[..mal.len() - 1]), format!("{}{f}", &bien[..bien.len() - 1]))).collect()
            } else if mal.ends_with("iera") {
                ["", "s", "n"].iter().map(|f| (format!("{mal}{f}"), format!("{bien}{f}"))).collect()
            } else {
                vec![(mal.to_string(), bien.to_string())]
            };
            for (m, b) in &formas {
                let r = w.strip_suffix(m.as_str()).or_else(|| w.strip_suffix(sin_tilde(m).as_str()).filter(|_| m.ends_with('ó')));
                if let Some(r) = r {
                    let b = format!("{r}{b}");
                    if !self.p.lee_palabra(&b).is_empty() {
                        return self.pon(true, i, i + 1, MODO, format!("Es un verbo irregular: «{b}»."), &[&b]);
                    }
                }
            }
        }
        if empieza_mayuscula(&self.x.f[i].txt) || i > 0 && self.es(i - 1, "- – — / ca") || i > 0 && self.determinante(i - 1).is_some() && !self.es(i - 1, "la las los") || self.es(i, "aveces andie neva cities tendo menten dera here tien vien store more core") || !(self.x.palabra(i + 1) || self.x.acaba(i + 1)) {
            return;
        }
        // «Empezo» y «encontre» solo han perdido la tilde.
        if crate::letras::con_tilde(w).any(|t| self.p.lee_palabra(&t).iter().any(|(_, e)| e.starts_with("VMI"))) {
            return;
        }
        // «El agua herve», «piensamos»: el diptongo que falta o que sobra.
        for (a, b) in [("e", "ie"), ("o", "ue"), ("ie", "e"), ("ue", "o"), ("u", "ue")] {
            for (k, _) in w.match_indices(a) {
                if a == "e" && k > 0 && w[..k].ends_with('i') || a == "u" && w[k..].starts_with("ue") || k == 0 {
                    continue;
                }
                let c = format!("{}{b}{}", &w[..k], &w[k + a.len()..]);
                let e = self.p.lee_palabra(&c);
                let verbo = !e.is_empty() && e.iter().all(|(_, e)| e.starts_with('V') && matches!(e.as_bytes().get(2), Some(b'I' | b'S' | b'M')));
                if verbo && self.x.lx.busca(&c).is_some_and(|e| e.frec > 4) && w.chars().last() == c.chars().last() {
                    return self.pon(true, i, i + 1, MODO, format!("Esta forma del verbo es «{c}»."), &[&c]);
                }
            }
        }
    }

    // ─── «haber» y «hacer» ───

    /// «Habrán fuertes lluvias», «ojalá hubieran más parques», «hacen más de diez años».
    fn haber_plural(&self, i: usize) {
        const HAY: &[(&str, &str)] = &[("habían", "había"), ("hubieron", "hubo"), ("habrán", "habrá"), ("habrían", "habría"), ("hayan", "haya"), ("hubieran", "hubiera"), ("hubiesen", "hubiese")];
        if let Some((_, b)) = HAY.iter().find(|p| p.0 == self.t(i)) && !(i > 0 && self.es(i - 1, "se les nos los las lo le")) {
            let mut j = i + 1;
            if self.es(j, "una") && self.es(j + 1, "vez") {
                j += 2;
            }
            while j < i + 4 && (self.es(j, "más menos muy otros otras ya también siempre aún todavía solo sólo tan tantos tantas muchos muchas pocos pocas varios varias unos unas algunos algunas demasiados demasiadas") || self.es(j, NUMEROS) || self.adjetivos(j).iter().any(|a| a.1 == "AQ" && a.3 == 'P') && !self.participio(j) && self.nombre(j + 1).is_some()) {
                j += 1;
            }
            if j > i + 1 && !self.participio(j) && self.nombre(j).is_some_and(|n| n.2 == 'P') && self.x.c(j).is_some_and(|c| c.tiene("N") && c.verbo < 2) {
                self.pon(true, i, i + 1, HABER, "«Haber», cuando indica que algo existe u ocurre, va siempre en singular.", &[b]);
            }
        }
        const HACE: &[(&str, &str)] = &[("hacen", "hace"), ("hacían", "hacía"), ("hicieron", "hizo"), ("harán", "hará")];
        if let Some((_, b)) = HACE.iter().find(|p| p.0 == self.t(i)) && (self.x.abre(i) || self.es(i - 1, "ya no y mañana hoy ayer")) && !self.es(i + 1, "los las") {
            let mut j = i + 1;
            while j < i + 6 && (self.es(j, "ya casi más de como unos unas muchos muchas varios varias algunos algunas pocos") || self.es(j, NUMEROS) || self.x.f.get(j).is_some_and(|f| f.tipo == Tipo::Cifra)) {
                j += 1;
            }
            let tiempo = self.nombre(j).is_some_and(|n| n.2 != 'S' && en(&n.0, "año día mes semana hora siglo minuto década rato lustro"));
            let grados = self.nombre(j).is_some_and(|n| n.0 == "grado") && (self.x.acaba(j + 1) || self.es(j + 1, "a en bajo y de"));
            let plazo = tiempo && (self.es(j + 1, "que me te se nos y desde") || self.x.acaba(j + 1) || self.es_verbo(j + 1));
            let clima = tiempo && self.es(j + 1, "de") && self.es(j + 2, "mucho muchísimo calor frío sol lluvia") || tiempo && self.es(j + 1, "preciosos espléndidos buenísimos horribles fríos calurosos");
            if plazo || grados || clima {
                self.pon(true, i, i + 1, HABER, "«Hacer», cuando mide el tiempo o dice el que hace, va siempre en singular.", &[b]);
            }
        }
        // «Hay estudiar más».
        if self.es(i, "hay había habrá") && self.es_infinitivo(i + 1) && !self.lee(i + 1).iter().any(|(_, e)| e.starts_with('N')) && !(i > 0 && self.es(i - 1, "de por que")) {
            self.pon(true, i, i + 1, PATRON_GRAMATICA, "Para una obligación hace falta «que».", &[&format!("{} que", self.t(i))]);
        }
    }

    // ─── preposiciones ───

    fn regimen(&self, i: usize) {
        if self.es(i, "enfadado enfadada enfadados enfadadas enojado enojada casado casada casados casadas") && self.es(i + 1, "a") && self.es(i + 2, "mi tu su un una el la ti mí él ella") && !(i + 2..i + 5).any(|k| self.nombre(k).is_some_and(|n| en(&n.0, TIEMPO))) {
            return self.pon(true, i + 1, i + 2, PATRON_GRAMATICA, format!("Aquí va «con»: «{} con».", self.t(i)), &["con"]);
        }
        if self.es(i, "harto harta hartos hartas") && self.es(i + 1, "con") && self.determinante(i + 2).is_some() {
            return self.pon(false, i + 1, i + 2, PATRON_GRAMATICA, "Uno está harto «de» algo.", &["de"]);
        }
        if self.lee(i).iter().all(|(_, e)| !e.starts_with('V')) || self.nombre(i).is_some() && i > 0 && self.determinante(i - 1).is_some() && !self.es(i - 1, "la los las") {
            return;
        }
        let j = i + 1;
        let w = self.t(i);
        let conjugado = !self.verbos(i).is_empty() || self.es_infinitivo(i) || self.es_gerundio(i) || self.participio(i) && i > 0 && self.lee(i - 1).iter().any(|(l, _)| l == "haber");
        if !conjugado {
            return;
        }
        // «Trata a no llegar tarde».
        let v = j + 1 + usize::from(self.es(j + 1, "no"));
        if self.es_infinitivo(v) && !self.lee(v).iter().any(|(_, e)| e.starts_with('N')) {
            for (l, pron, mal, bien) in CON_INFINITIVO {
                if self.lema(i, l) && self.es(j, mal) && (!pron || self.pronominal(i)) && !(self.es(i, "comienzo empeño trato") && self.nombre(i).is_some() && !self.x.abre(i)) {
                    return self.pon(true, j, j + 1, PATRON_GRAMATICA, format!("Aquí va «{bien}»: «{w} {bien}»."), &[bien]);
                }
            }
            if self.lema(i, SIN_PREPOSICION) && self.es(j, "de") && (self.nombre(i).is_none() || i > 0 && self.es(i - 1, "yo no me te")) && (i == 0 || self.x.f[i].txt == self.t(i)) {
                return self.pon(true, i, j + 1, PATRON_GRAMATICA, "Este verbo no lleva «de» delante del infinitivo.", &[w]);
            }
            // «Dejó a fumar».
            if self.lema(i, "dejar") && self.es(j, "a") && self.es(j + 1, "fumar beber trabajar estudiar comer jugar hablar llorar llover funcionar existir ser") && !(i > 0 && self.es(i - 1, "lo la los las le les me te nos os")) {
                return self.pon(true, j, j + 1, PATRON_GRAMATICA, "Se deja «de» hacer algo.", &["de"]);
            }
            if self.lema(i, "quedar") && self.es(j, "de") && self.verbos(i).iter().all(|v| v.persona != '3' && v.modo != 'M') && !self.verbos(i).is_empty() {
                return self.pon(false, j, j + 1, PATRON_GRAMATICA, "En España se queda «en» hacer algo.", &["en"]);
            }
            if self.lema(i, "soñar") && self.es(j, "en") {
                return self.pon(false, j, j + 1, PATRON_GRAMATICA, "Se sueña «con» algo.", &["con"]);
            }
        }
        // Detrás, un nombre o un pronombre.
        let cosa = self.determinante(j + 1).is_some() && !self.es(j + 1, "la las los") || self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some() || self.es(j + 1, "ti mí él ella ellos ellas usted ustedes nosotros vosotros eso esto") || self.persona_propia(j + 1);
        let plazo = (j + 1..j + 4).any(|k| self.nombre(k).is_some_and(|n| en(&n.0, TIEMPO) || en(&n.0, LUGAR) || en(&n.0, "momento caso")));
        if cosa && !plazo {
            for (l, pron, mal, bien) in CON_NOMBRE {
                if self.lema(i, l) && !self.es(i, "atente atento atenta atentos atentas") && self.es(j, mal) && (!pron || self.pronominal(i)) {
                    let el = *bien == "de" && self.x.f.get(j + 1).is_some_and(|f| f.txt == "el") || *bien == "a" && self.x.f.get(j + 1).is_some_and(|f| f.txt == "el");
                    let (fin, b) = if el { (j + 2, if *bien == "de" { "del" } else { "al" }) } else { (j + 1, *bien) };
                    return self.pon(true, j, fin, PATRON_GRAMATICA, format!("Aquí va «{bien}»: «{w} {bien}»."), &[b]);
                }
            }
        }
        // «Cuenta a mi apoyo», «pienso de ti a menudo».
        if self.lema(i, "contar") && (i == 0 || self.es_verbo(i)) && self.es(j, "a") && self.es(j + 1, "mi tu su nuestro nuestra") && self.nombre(j + 2).is_some_and(|n| en(&n.0, "apoyo ayuda colaboración respaldo confianza amistad ayudar")) {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, "Se cuenta «con» algo.", &["con"]);
        }
        if self.lema(i, "pensar") && self.es_verbo(i) && self.persona(i, '1', 'S') && self.es(j, "de") && self.es(j + 1, "ti él ella ellos vosotros") && (self.x.acaba(j + 2) || self.es(j + 2, "a mucho siempre todo cada todos")) && !self.pregunta() && !(0..i).any(|k| self.es(k, "que qué lo")) {
            self.pon(false, j, j + 1, PATRON_GRAMATICA, "Se piensa «en» alguien.", &["en"]);
        }
        // «Vamos en la playa», «vengas en mi casa».
        if self.lema(i, "ir venir") && !self.participio(i) && self.es(j, "en") && !self.es(i, "ve fui fue fueron era fuera fueran fuese") {
            let k = j + 1 + usize::from(self.determinante(j + 1).is_some());
            if k > j + 1 && self.nombre(k).is_some_and(|n| en(&n.0, LUGAR)) && (self.x.acaba(k + 1) || self.es(k + 1, "todos cada los mañana el hoy a con")) {
                let el = self.x.f[j + 1].txt == "el";
                self.pon(false, j, j + 1 + usize::from(el), PATRON_GRAMATICA, "Se va «a» un lugar.", &[if el { "al" } else { "a" }]);
            }
        }
        // «Conozco tu hermano»: solo cuando el verbo ya dice que quien conoce no es el hermano.
        if self.lema(i, "ver conocer llamar visitar ayudar invitar saludar acompañar querer") && self.es_verbo(i) && self.verbos(i).iter().all(|v| v.persona != '3') && self.es(j, "mi tu su mis tus sus nuestro nuestra") && self.nombre(j + 1).is_some_and(|n| en(&n.0, PERSONA)) {
            self.pon(true, i, i + 1, PATRON_GRAMATICA, "Delante de una persona, este verbo lleva «a».", &[&format!("{w} a")]);
        }
    }

    // ─── «que» y «de que» ───

    fn que_de_que(&self, i: usize) {
        let j = i + 1;
        const FALTA: &str = "Aquí falta «de»: «de que».";
        if self.es(j, "que") && self.x.palabra(j + 1) {
            // «Tengo más ganas que tú», «da mejor sensación que las otras»: se comparan.
            if i > 0 && self.es(i - 1, "más menos mejor peor mayor menor misma mismas tanta tantas") || i > 1 && self.es(i - 2, "mejor peor más menos") {
                return;
            }
            let v = |l: &str| (i.saturating_sub(3)..i).any(|k| self.lema(k, l));
            // «Tengo la sensación que me ocultas algo», pero «la sensación que da», «la sensación que tuve».
            let relativa = self.lema(j + 1, "dar tener causar producir dejar haber ser estar transmitir provocar llevar sacar crear querer hacer correr") && !self.es(j + 1, "es son está están hay tengo") || self.es(j + 1, "me te le nos les se") && self.lema(j + 2, "dar tener causar producir dejar quedar transmitir provocar llevar entrar crear hacer venir");
            let nombre = self.es(i, "sensación impresión certeza convicción") && v("tener dar haber existir quedar") || self.es(i, "seguridad") && v("tener") || self.es(i, "ganas miedo") && v("tener haber") && !self.es(j + 1, "te") || self.es(i, "riesgo peligro") && v("correr haber existir") || self.es(i, "conclusión") && v("llegar sacar") || self.es(i, "casualidad") && v("dar") || self.es(i, "condición") && i > 0 && self.es(i - 1, "a la") || self.es(i, "caso") && i > 0 && self.es(i - 1, "en") || self.es(i, "vista") && i > 0 && self.es(i - 1, "en") || self.es(i, "duda dudas") && v("haber caber") && (0..i).any(|k| self.es(k, "no sin")) || self.es(i, "cuenta") && i > 1 && self.es(i - 1, "la") && self.es(i - 2, "en") && v("caer");
            if nombre && !relativa {
                return self.pon(!self.es(i, "miedo peligro"), j, j + 1, DEQUE, FALTA, &["de que"]);
            }
            let estar = i > 0 && (self.lema(i - 1, "estar") || self.es(i - 1, GRADO) && !self.es(i - 1, "más menos tan") && i > 1 && self.lema(i - 2, "estar"));
            if estar && self.es(i, "harto harta hartos hartas cansado cansada cansados cansadas orgulloso orgullosa orgullosos orgullosas contento contenta contentos seguro segura seguros seguras convencido convencida convencidos convencidas consciente conscientes") {
                return self.pon(true, j, j + 1, DEQUE, FALTA, &["de que"]);
            }
            const C: [(&str, char, char); 5] = [("me", '1', 'S'), ("te", '2', 'S'), ("nos", '1', 'P'), ("se", '3', 'S'), ("se", '3', 'P')];
            // «Me convencí que», «se quejan que»; también «me he convencido que».
            let he = i > 1 && self.participio(i) && self.lema(i - 1, "haber");
            let k = if he { i - 1 } else { i };
            let pron = k > 0 && C.iter().any(|c| self.t(k - 1) == c.0 && self.persona(k, c.1, c.2)) && !(k > 1 && self.es(k - 2, "lo la los las qué se"));
            if pron && self.lema(i, "fijar") {
                return self.pon(true, j, j + 1, DEQUE, "Uno se fija «en» algo: «en que».", &["en que"]);
            }
            if pron && (self.lema(i, "convencer quejar avergonzar percatar") || !self.es(k - 1, "se") && self.lema(i, "asegurar acordar olvidar encargar") && !self.verbos(k).iter().any(|v| v.persona == '3')) {
                return self.pon(true, j, j + 1, DEQUE, FALTA, &["de que"]);
            }
        }
        if self.es(j, "de") && self.es(j + 1, "que") && !self.es_verbo(j + 2) {
            let pron = i > 0 && self.es(i - 1, "me te se nos os");
            let duda = (0..i).any(|k| self.es(k, "qué quién cómo nada algo mucho"));
            // «Le pedí de que», «niega de que», «quiero de que».
            if self.es_verbo(i) && !pron && !duda && self.lema(i, "pedir negar sentir temer lamentar aconsejar recomendar querer desear permitir lograr conseguir prometer proponer sugerir evitar reconocer asegurar confirmar anunciar sospechar jurar aclarar ordenar rogar exigir preferir comprender admitir oír") && self.lee(i).iter().all(|(_, e)| !e.starts_with('N')) {
                return self.pon(true, j, j + 2, DEQUE, format!("«{}» no lleva «de» delante de «que».", self.t(i)), &["que"]);
            }
            if self.es(i, "posible probable importante necesario evidente obvio lógico normal imposible fundamental preferible conveniente") && (1..4).any(|d| d <= i && self.lema(i - d, "ser parecer ver")) && !self.es(i - 1, "lo el más") {
                return self.pon(true, j, j + 2, DEQUE, "Aquí sobra «de».", &["que"]);
            }
        }
    }

    // ─── pronombres ───

    fn pronombres(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        const FORMA: &str = "Detrás de una preposición cambia la forma del pronombre.";
        // «Eso es para tú», «con ti», «entre ti y yo».
        if self.x.f.get(j).is_some_and(|f| f.txt == self.t(j)) && self.es(i, "a de para por sin contra hacia sobre ante") && self.es(j, "tú yo") && (self.x.acaba(j + 1) || self.es(j + 1, "y ni pero porque que no")) && !self.es_infinitivo(j + 2) && !(self.es(j + 1, "que no") && self.es(i, "a de")) && !(w == "a" && i > 0 && self.es(i - 1, "tú")) {
            let b = if self.es(j, "tú") { "ti" } else { "mí" };
            self.pon(true, j, j + 1, LE_LES, FORMA, &[b]);
        }
        if w == "con" && self.es(j, "ti mí tú yo") && !self.es_infinitivo(j + 1) && !(self.es(j, "tú") && self.nombre(j + 1).is_some()) && !(self.es(j, "yo") && self.es(j + 1, "no")) {
            self.pon(true, i, j + 1, LE_LES, FORMA, &[if self.es(j, "ti tú") { "contigo" } else { "conmigo" }]);
        }
        if w == "entre" && self.es(j + 1, "y") && (self.es(j, "ti") && self.es(j + 2, "yo mí él ella") || self.es(j, "tú mí yo") && self.es(j + 2, "ti mí")) {
            let b = |k: usize| match self.t(k) { "ti" => "tú", "mí" => "yo", x => x }.to_string();
            self.pon(true, j, j + 3, LE_LES, "Detrás de «entre» van «tú» y «yo».", &[&format!("{} y {}", b(j), b(j + 2))]);
        }
        // «Cuando volví en sí».
        if w == "sí" && i > 1 && self.es(i - 1, "en") && self.lema(i - 2, "volver") {
            let b = if self.persona(i - 2, '1', 'S') && !self.persona(i - 2, '3', 'S') { "mí" } else if self.persona(i - 2, '2', 'S') { "ti" } else { "" };
            self.pon(true, i, j, LE_LES, "Va con quien vuelve: «volví en mí».", &[b]);
        }
        // «Nosotros se fuimos», «vosotros se equivocáis», «tú se pareces».
        if w == "se" && self.x.llana(j) && self.es_verbo(j) {
            let v: Vec<Verbo> = self.verbos(j).into_iter().filter(|v| v.modo != 'M').collect();
            let todos = |p: char, n: char| !v.is_empty() && v.iter().all(|v| v.persona == p && v.numero == n);
            let ant = |l: &str| i > 0 && (self.es(i - 1, l) || i > 1 && self.es(i - 1, "no ya nunca siempre también") && self.es(i - 2, l));
            const M: &str = "El pronombre va en la misma persona que el verbo.";
            if todos('1', 'P') && !ant("lo la ya") {
                self.pon(true, i, j, LE_LES, M, &["nos"]);
            } else if todos('2', 'P') && !ant("no ya lo") {
                self.pon(ant("vosotros vosotras"), i, j, LE_LES, M, &["os"]);
            } else if ant("yo") && v.iter().any(|v| v.persona == '1' && v.numero == 'S') && !v.iter().any(|v| v.persona == '3') {
                self.pon(true, i, j, LE_LES, M, &["me"]);
            } else if todos('2', 'S') && ant("tú") {
                self.pon(true, i, j, LE_LES, M, &["te"]);
            }
        }
        // «Vengo a despedirse de ti».
        if self.lee(i).iter().any(|(_, e)| e.contains("N0000:PP3CN000")) && w.ends_with("se") && i > 0 {
            let k = if self.es(i - 1, "a de que en") { i.wrapping_sub(2) } else { i - 1 };
            let auxiliar = "ir venir querer poder deber necesitar empezar volver acabar salir intentar decidir preferir pensar tener conseguir lograr";
            if k < i && self.es_verbo(k) && self.lema(k, auxiliar) && !(k > 0 && self.es(k - 1, "se lo la los las que le les me te nos os")) {
                let r = &w[..w.len() - 2];
                let v: Vec<Verbo> = self.verbos(k).into_iter().filter(|v| v.modo == 'I').collect();
                let todos = |p: char, n: char| !v.is_empty() && v.iter().all(|v| v.persona == p && v.numero == n);
                let b = if todos('1', 'S') { format!("{r}me") } else if todos('2', 'S') { format!("{r}te") } else if todos('1', 'P') { format!("{r}nos") } else { String::new() };
                self.pon(true, i, j, LE_LES, "El pronombre va en la misma persona que el verbo.", &[&b]);
            }
        }
        // «Hay que callarnos».
        if w.ends_with("nos") && i > 1 && self.es(i - 1, "que") && self.es(i - 2, "hay había") && self.lema(i, "callar esforzar ir acostar levantar quejar conformar resignar atrever duchar marchar") {
            self.pon(true, i, j, LE_LES, "«Hay que» no dice quién: el pronombre es «se».", &[&format!("{}se", &w[..w.len() - 3])]);
        }
        // «Se los dije a ellos».
        if w == "se" && self.es(j, "los las") && self.es_verbo(j + 1) && self.lema(j + 1, "decir contar explicar preguntar advertir agradecer comentar") && self.es(j + 2, "a") && (self.es(j + 3, "ellos ellas ustedes todos todas") || self.grupo(j + 3).is_some_and(|s| s.numero == 'P' && !en(&s.nucleo, TIEMPO))) {
            self.pon(true, j, j + 1, LE_LES, "Lo que se dice es una cosa: «se lo».", &[if self.es(j, "los") { "lo" } else { "la" }]);
        }
        self.laismo(i);
        // «Está detrás mío», «vive cerca nuestro».
        if self.es(i, "cerca detrás delante encima enfrente alrededor debajo lejos dentro") && self.es(j, "nuestro nuestra vuestro vuestra") && self.nombre(j + 1).is_none() {
            self.pon(true, i, j + 1, POSESIVO, "En la lengua culta se prefiere «de» y el pronombre.", &[&format!("{w} de {}", if self.t(j).starts_with('n') { "nosotros" } else { "vosotros" })]);
        }
    }

    /// «La dije a mi hermana que viniera», «la duele la cabeza», «lo di el libro».
    fn laismo(&self, i: usize) {
        if !self.es(i, "la las lo los") || i > 0 && self.es(i - 1, "se me te nos os a de en con por para todo toda todos todas") {
            return;
        }
        let mut k = i + 1;
        if !self.x.llana(k) || self.verbos(k).is_empty() || self.nombre(k).is_some() && !self.es_verbo(k) && !self.es(k, "duele") {
            return;
        }
        if self.lema(k, "haber") && self.participio(k + 1) {
            k += 1;
        }
        let v = self.verbos(i + 1);
        let hablo = !v.is_empty() && v.iter().filter(|v| v.modo != 'M').all(|v| v.persona != '3');
        let b = if self.es(i, "la lo") { "le" } else { "les" };
        const M: &str = "La persona a la que le pasa o se le hace algo va con «le» o «les».";
        if self.es(i, "la las") && self.lema(k, "doler apetecer") && !self.x.acaba(k + 1) {
            return self.pon(true, i, i + 1, LE_LA, M, &[b]);
        }
        let mut j = k + 1;
        // Lo que se da va detrás: «la di las llaves».
        let cosa = |j: usize| self.determinante(j).is_some() && self.nombre(j + 1).is_some_and(|n| !en(&n.0, TIEMPO) && !en(&n.0, CUANTIA) && !en(&n.0, "vez mismo primero único"));
        if hablo && self.lema(k, if self.es(i, "la las") { "dar regalar enseñar contar pedir quitar mandar prestar poner" } else { "dar regalar enseñar prestar" }) && cosa(j) {
            return self.pon(true, i, i + 1, LE_LA, M, &[b]);
        }
        if self.lema(k, "decir preguntar pedir contar") {
            let mut que = self.es(j, "que si");
            if self.es(j, "a") && let Some(s) = self.uno(j + 1).filter(|s| !en(&s.nucleo, TIEMPO)) {
                j = s.fin;
                que = self.es(j, "que si");
            }
            // «Esa frase la dijo, que yo sepa, Cervantes»: lo dicho es la frase.
            let dicho = self.es(j, "que") && self.es(j + 1, "yo") && self.es(j + 2, "sepa recuerde") || i > 0 && self.nombre(i - 1).is_some_and(|n| en(&n.0, "frase palabra mentira verdad pregunta historia cosa"));
            if que && !dicho && !(self.es(i, "lo los") && j == k + 1) {
                self.pon(true, i, i + 1, LE_LA, M, &[b]);
            }
        }
    }

    // ─── relativos ───

    fn relativos(&self, i: usize) {
        let j = i + 1;
        // «La ciudad en el que nací», «los amigos con las que salgo».
        if self.es(i, "en con") && self.es(j, "el la los las") && self.es(j + 1, "que cual cuales") && i > 1 && self.determinante(i - 2).is_some() && (i == 2 || self.x.abre(i - 2) || self.es_verbo(i - 3)) {
            let (dg, dn) = self.determinante(i - 2).unwrap_or(('C', 'S'));
            let (rg, rn) = self.determinante(j).unwrap_or(('C', 'S'));
            if let Some((l, g, n)) = self.nombre_firme(i - 1).or_else(|| self.nombre(i - 1).filter(|_| self.x.c(i - 1).is_some_and(|c| c.solo(&["N"])))) && n == dn && (g == dg || dg == 'C' && g != 'C' || en(self.t(i - 1), A_TONICA)) && rg != g && rn == n && l != "gente" {
                let b = match (g, n) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "el", _ => "los" };
                self.pon(true, j, j + 1, ARTICULO, format!("Va con «{}».", self.t(i - 1)), &[b]);
            }
        }
        // «Los hombres quien vinieron», «son ellos quien deben».
        if self.es(i, "quien") && i > 0 {
            let k = self.salta(j);
            let es = (0..i).any(|k| self.lema(k, "ser"));
            let plural = self.es_verbo(k) && self.verbos(k).iter().filter(|v| v.modo != 'M').all(|v| v.numero == 'P' && v.persona == '3');
            if plural && self.es(i - 1, "ellos ellas ustedes") {
                self.pon(true, i, j, ARTICULO, "Se refiere a varios: «quienes».", &["quienes"]);
            } else if !es && self.nombre(i - 1).is_some_and(|n| en(&n.0, PERSONA)) && self.es_verbo(k) && i > 1 && self.determinante(i - 2).is_some() {
                self.pon(true, i, j, ARTICULO, "Detrás de su nombre y sin coma va «que».", &["que"]);
            }
        }
        if !self.es(i, "que") || i < 2 || self.determinante(i - 2).is_none() {
            return;
        }
        let Some((_, g, n)) = self.nombre(i - 1).filter(|n| en(&n.0, PERSONA) && n.1 != 'C') else { return };
        // «El hombre que su hijo murió».
        if self.es(j, "su sus") && let Some((_, h, m)) = self.nombre(j + 1) && self.es_verbo(j + 2) {
            let b = match (h, m) { ('F', 'P') => "cuyas", ('F', _) => "cuya", (_, 'P') => "cuyos", _ => "cuyo" };
            self.pon(false, i, j + 1, ARTICULO, "«Que su» suele ser «cuyo».", &[b]);
        }
        // «La mujer que le robaron el bolso».
        if self.es(j, "le les") && self.es_verbo(j + 1) && self.verbos(j + 1).iter().all(|v| v.persona == '3' && v.numero == 'P') && self.determinante(j + 2).is_some() && n == 'S' {
            let b = if g == 'F' { "a la que" } else { "al que" };
            self.pon(false, i, j, ARTICULO, format!("La persona a la que le hacen algo lleva «a»: «{b}»."), &[b]);
        }
    }

    /// «Las llaves la tengo yo», «esa película ya lo he visto»: el pronombre repite lo que va delante.
    fn tema(&self, i: usize) {
        let a = usize::from(self.es(i, "a"));
        if !(i == 0 || self.x.f[i - 1].tipo == Tipo::Signo && !self.es(i - 1, ", ) »") || self.es(i - 1, "pero y")) {
            return;
        }
        let Some(s) = self.grupo(i + a) else { return };
        if s.choca || s.compl || en(&s.nucleo, TIEMPO) || en(&s.nucleo, CUANTIA) || en(&s.nucleo, "verdad gracia saludo cosa gente resto mundo todo asunto duda culpa persona ejemplo caso igual") || self.es(i + a, "todo toda") || a == 1 && !en(&s.nucleo, PERSONA) {
            return;
        }
        let Some(g) = s.genero.filter(|g| *g != 'C') else { return };
        let mut k = s.fin;
        while self.es(k, "no ya me te nos os también nunca siempre") {
            k += 1;
        }
        if !self.es(k, "lo la los las") || !self.es_verbo(k + 1) && !(self.adjetivos(k + 1).is_empty() && self.x.c(k + 1).is_none() && !self.verbos(k + 1).is_empty()) {
            return;
        }
        let Some((cg, cn)) = [("lo", 'M', 'S'), ("la", 'F', 'S'), ("los", 'M', 'P'), ("las", 'F', 'P')].iter().find(|c| c.0 == self.t(k)).map(|c| (c.1, c.2)) else { return };
        let v: Vec<Verbo> = self.verbos(k + 1).into_iter().filter(|v| v.modo != 'M').collect();
        if (cg, cn) == (g, s.numero) || v.is_empty() || v.iter().any(|v| v.persona == '3' || en(&v.lema, "ser estar parecer saber decir")) && !(self.es(i + a, "mis tus mi tu") && !en(&s.nucleo, PERSONA) && v.iter().any(|v| v.persona == '1' && v.modo == 'I' && v.numero == 'S')) || self.t(k + 1).strip_suffix('o').is_some_and(|r| self.p.lee_palabra(&format!("{r}ó")).iter().any(|(_, e)| e.starts_with('V'))) && !self.es(k + 2, "yo") || !self.es(i + a, "el la los las este esta estos estas ese esa esos esas mi tu mis tus su sus") {
            return;
        }
        let b = match (g, s.numero) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "lo", _ => "los" };
        self.pon(true, k, k + 1, LE_LA, "El pronombre concuerda con lo que repite.", &[b]);
    }

    // ─── determinantes y cantidades ───

    fn cantidades(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        let fin = |g: char, n: char| match (g, n) { ('F', 'S') => "a", ('F', _) => "as", (_, 'S') => "o", _ => "os" };
        // «Poco paciencia», «tanta ruido», «tanto cosas», «cuánto personas».
        const R: [&str; 5] = ["poc", "much", "tant", "demasiad", "cuánt"];
        if let Some(r) = R.iter().find(|r| w.strip_prefix(**r).is_some_and(|f| en(f, "o a os as"))) && let Some((_, g, n)) = self.nombre(j).filter(|n| n.1 != 'C' && n.2 != 'N' && self.x.c(j).is_some_and(|c| c.solo(&["N"]))) && !en(self.t(j), AMBOS) {
            let b = format!("{r}{}", fin(g, n));
            let v = self.verbos(j);
            let verbo = v.iter().any(|v| v.persona == '3') && w.ends_with('o') || r == &"cuánt" && !v.is_empty() || i > 0 && self.es(i - 1, "un una por muy") || w == "poco" && (self.nombre(j).is_some_and(|n| en(&n.0, PERSONA)) || !self.adjetivos(j).is_empty());
            let adverbio = verbo || w.ends_with('o') && (i > 0 && (self.es(i - 1, "un lo no tan muy") || self.es_verbo(i - 1) && !self.lema(i - 1, "haber tener hacer dar quedar necesitar comer beber ver comprar gastar poner perder")) || self.es(j + 1, "como que") || w == "tanto" && (j..self.x.f.len()).any(|k| self.es(k, "como")));
            let tonica = en(self.t(j), A_TONICA) || en(self.t(j), "calor color mar");
            if b != w && !tonica && !(n == 'S' && w.ends_with('s')) && !adverbio {
                return self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &[&b]);
            }
        }
        if self.es(i, "bastante suficiente") && self.solo_nombre(j).is_some_and(|n| n.2 == 'P') && self.adjetivos(j).is_empty() && !(i > 0 && self.lema(i - 1, "ser estar")) && !(i > 0 && self.es(i - 1, "lo")) {
            return self.pon(true, i, j, ARTICULO, format!("Va con «{}»: también en plural.", self.t(j)), &[&format!("{w}s")]);
        }
        // «Ambos partes».
        if w == "ambos" && self.es(j, "partes") {
            return self.pon(true, i, j, ARTICULO, "No concuerda con «partes».", &["ambas"]);
        }
        // «Con su regalos», «mi cosas».
        if self.es(i, "mi tu su") && self.nombre(j).is_some_and(|n| n.2 == 'P') && self.x.c(j).is_some_and(|c| c.tiene("N") && c.verbo < 2) && self.x.e(j).is_some_and(|e| e.numero == Some('p')) && !(w == "tu" && !self.verbos(j).is_empty()) {
            let v = self.salta(j + 1);
            let uno = self.empieza(i) && self.verbos(v).iter().any(|v| v.modo != 'M' && v.persona == '3' && v.numero == 'S') && !self.verbos(v).iter().any(|v| v.numero == 'P');
            if !uno {
                return self.pon(true, i, j, ARTICULO, format!("Va con «{}»: también en plural.", self.t(j)), &[&format!("{w}s")]);
            }
        }
        // «Un cuantas monedas».
        if self.es(i, "un una uno unos unas") && self.es(j, "cuantos cuantas cuanto cuanta") {
            let g = self.nombre(j + 1).map(|n| n.1).filter(|g| *g != 'C').unwrap_or(if self.t(j).contains("ta") { 'F' } else { 'M' });
            let b = if g == 'F' { "unas cuantas" } else { "unos cuantos" };
            return self.pon(true, i, j + 1, ARTICULO, "Las dos palabras concuerdan.", &[b]);
        }
        // «Vino con su tres hermanas», «mi zapatos».
        if self.es(i, "mi tu su") && self.es(j, NUMEROS) && self.nombre(j + 1).is_some_and(|n| n.2 == 'P') {
            return self.pon(true, i, j, ARTICULO, "Son varios: también en plural.", &[&format!("{w}s")]);
        }
        // «Todo la familia», «todo mi vida».
        if self.es(i, "todo toda") && self.es(j, "la el mi tu su esta este esa ese") && !(i > 0 && self.es(i - 1, "sobre ante del con lo la los las de es")) && !(0..i).any(|k| self.es(k, "lo")) && let Some((_, g, 'S')) = self.solo_nombre(j + 1).filter(|n| n.1 != 'C') && !en(self.t(j + 1), A_TONICA) && !en(self.t(j + 1), AMBOS) {
            let b = if g == 'F' { "toda" } else { "todo" };
            let det = self.determinante(j).map_or('C', |d| d.0);
            if b != w && (det == g || det == 'C') {
                return self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j + 1)), &[b]);
            }
        }
        // «Quinientos personas», «doscientas euros».
        if (w.ends_with("ientos") || w.ends_with("ientas")) && en(w, "doscientos trescientos cuatrocientos quinientos seiscientos setecientos ochocientos novecientos doscientas trescientas cuatrocientas quinientas seiscientas setecientas ochocientas novecientas") && let Some((_, g, 'P')) = self.nombre(j).filter(|_| self.x.c(j).is_some_and(|c| c.solo(&["N"]))) && g != 'C' && !en(self.t(j), AMBOS) {
            let r = &w[..w.len() - 2];
            return self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &[&format!("{r}{}", fin(g, 'P'))]);
        }
        // «Veintiuno años», «treinta y uno días», «veintiún personas».
        if (w == "veintiuno" || w == "uno" && i > 1 && self.es(i - 1, "y") && self.es(i - 2, "treinta cuarenta cincuenta sesenta setenta ochenta noventa")) && let Some((_, g, 'P')) = self.solo_nombre(j) {
            let r = if w == "uno" { "" } else { "veinti" };
            let b = if g == 'F' { format!("{r}una") } else if r.is_empty() { "un".into() } else { "veintiún".into() };
            return self.pon(true, i, j, ARTICULO, "Delante del nombre cambia la forma.", &[&b]);
        }
        // «Son la tres de la tarde», «a las una».
        let parte = |k: usize| self.es(k, "de") && self.es(k + 1, "la") && self.es(k + 2, "tarde mañana noche madrugada") || self.es(k, "y menos") && self.es(k + 1, "media cuarto diez cinco veinte veinticinco");
        if w == "la" && self.es(j, "dos tres cuatro cinco seis siete ocho nueve diez once doce") && parte(j + 1) {
            return self.pon(true, i, j, ARTICULO, "Las horas van en plural, salvo «la una».", &["las"]);
        }
        if w == "las" && self.es(j, "una") && (parte(j + 1) || self.x.acaba(j + 1)) {
            return self.pon(true, i, j, ARTICULO, "Con «una» va en singular: «la una».", &["la"]);
        }
        // «El onceavo capítulo».
        if let Some((r, b)) = ORDINALES.iter().find(|o| w.strip_prefix(o.0).is_some_and(|f| en(f, "o a os as"))) && i > 0 && self.determinante(i - 1).is_some() && self.nombre(j).is_some_and(|n| n.0 != "parte") {
            let f = &w[r.len()..];
            let f = if *b == "decimotercer" && f == "o" { "" } else { f };
            return self.pon(true, i, j, ORDINAL, "Con «-avo» se dicen las partes, no el orden.", &[&format!("{b}{f}")]);
        }
        // «Los libros son nuestro», «esta maleta es tuyo».
        const MIO: [&str; 5] = ["mí", "tuy", "suy", "nuestr", "vuestr"];
        if let Some(r) = MIO.iter().find(|r| w.strip_prefix(**r).is_some_and(|f| en(f, "o a os as"))) && i > 1 && self.x.acaba(j) && self.lema(i - 1, "ser") {
            let mut c = i - 1;
            while c > 0 && self.es(c - 1, "no ya también") {
                c -= 1;
            }
            let s = (0..c).filter(|k| self.empieza(*k)).find_map(|k| self.sujeto(k).filter(|s| s.fin == c));
            if let Some(s) = s && let Some(g) = s.genero && !s.compl && s.persona == '3' {
                let b = format!("{r}{}", fin(g, s.numero));
                self.pon(true, i, j, ADJETIVO, "No concuerda con el sujeto.", &[&b]);
            }
        }
    }

    /// «Un grande hombre», «ese chico es buen», «cualquiera persona».
    fn apocopes(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        let det = i > 0 && self.determinante(i - 1).is_some_and(|d| d.1 == 'S');
        let corto = match w {
            "grande" => "gran",
            "bueno" => "buen",
            "malo" => "mal",
            "primero" => "primer",
            "tercero" => "tercer",
            _ => "",
        };
        if !corto.is_empty() && det && self.solo_nombre(j).is_some_and(|n| n.2 == 'S' && (w == "grande" || n.1 == 'M')) && self.x.f[j].sep {
            return self.pon(true, i, j, ORDINAL, format!("Delante del nombre se dice «{corto}»."), &[corto]);
        }
        if w == "cualquiera" && self.solo_nombre(j).is_some_and(|n| n.2 == 'S') && !(i > 0 && self.nombre(i - 1).is_some()) {
            return self.pon(true, i, j, ORDINAL, "Delante del nombre se dice «cualquier».", &["cualquier"]);
        }
        let largo = match w {
            "buen" => "bueno",
            "gran" => "grande",
            "algún" => "alguno",
            "ningún" => "ninguno",
            "primer" => "primero",
            "tercer" => "tercero",
            _ => return,
        };
        if self.x.acaba(j) && self.x.f[i].txt == w && !self.x.f.get(j).is_some_and(|f| f.txt.starts_with("..") || f.es("…") || f.es(",") || f.es("(")) && i > 0 {
            self.pon(true, i, j, ORDINAL, format!("Si no sigue un nombre, se dice «{largo}»."), &[largo]);
        }
    }

    /// El adjetivo pegado al nombre: «ropa cómodo», «una tarta enorme y delicioso», «una casa muy bonito».
    fn detras(&self, i: usize) {
        let Some((nucleo, g, n)) = self.nombre_firme(i).filter(|x| x.1 != 'C' && x.2 != 'N') else { return };
        let uno = i > 0 && self.es(i - 1, "un una unos unas dos tres cuatro cinco seis esa ese esta este");
        if en(self.t(i), AMBOS) && !self.es(i, "tema") || en(&nucleo, TIEMPO) && !uno || en(&nucleo, CUANTIA) || en(&nucleo, "saludo gracia abrazo pulgada libra metro centímetro kilómetro grado litro puerta cilindro plaza caballo euro kilo válvula marcha gusto favor parte color tono estilo tipo nivel precio modo vez poco pelín opinión caso punto cielo base motor adjetivo término palabra expresión voz adverbio variante forma") || self.x.f[i].txt != self.t(i) {
            return;
        }
        let det = (i > 0).then(|| self.determinante(i - 1).or_else(|| self.cuantia(i - 1)).or_else(|| self.es(i - 1, NUMEROS).then_some(('C', 'P')))).flatten();
        // El artículo tiene que estar de acuerdo: si no, no se sabe cuál es la errata.
        if det.is_some_and(|d| d.1 != n || d.0 != 'C' && d.0 != g && !en(self.t(i), A_TONICA)) {
            return;
        }
        // «La puerta de la casa bonito»: con otro nombre delante, el adjetivo puede ser suyo.
        let a0 = i - usize::from(det.is_some());
        let otro = |k: usize| self.lee(k).iter().any(|(_, e)| e.starts_with("NC") || e.starts_with("AQ")) || self.es(k, "el la los las unos unas otros otras uno una nada algo") || k > 0 && self.x.f[k].txt != self.t(k);
        if a0 > 0 && self.es(a0 - 1, "de del y e o u en con por para sin a al entre como que ni") && (a0 > 1 && otro(a0 - 2) || self.es(a0 - 1, "como que y e o u ni")) || det.is_none() && (a0 > 0 && otro(a0 - 1) || !self.verbos(i).is_empty()) || (i.saturating_sub(6)..i).any(|k| self.es(k, "nada algo")) {
            return;
        }
        let grado = |k: usize| k + usize::from(self.es(k, "muy tan más bastante demasiado mejor peor recién bien"));
        let bueno = |k: usize| self.adjetivos(k).iter().any(|x| (x.2 == g || x.2 == 'C') && (x.3 == n || x.3 == 'N'));
        let mut a = grado(i + 1);
        let mut dos = false;
        // «Enorme y delicioso».
        if self.x.llana(a) && bueno(a) && self.x.c(a).is_some_and(|c| c.tiene("A") && c.verbo == 0) && self.es(a + 1, "y e") {
            a = grado(a + 2);
            dos = true;
        }
        let clasico = det.is_some() && a == i + 1 && (self.x.acaba(a + 1) || self.es(a, "favorito favorita") && self.es_verbo(a + 1)) && self.x.c(a).is_some_and(|c| c.nombre.starts_with('A')) && self.es(a, "clásico clásica público pública privado privada eléctrico eléctrica informático informática romántico romántica político política técnico técnica físico física químico química mecánico mecánica español española francés francesa inglés inglesa italiano italiana alemán alemana casero casera deportivo deportiva favorito favorita");
        // «Muy fríos», «una empresa grande y moderno»: no son nombres.
        let con_grado = self.es(a - 1, "muy tan bastante demasiado bien") && self.verbos(a).is_empty();
        let solo_adjetivo = con_grado || det.is_some() && self.verbos(a).is_empty() && self.x.c(a).is_some_and(|c| c.solo(&["A"]));
        if !self.x.llana(a) || !self.x.f[a].sep || bueno(a) || !clasico && !solo_adjetivo && self.nombre(a).is_some() && !self.es(a, "verde tinta tinto frío fría serio seria") && !(self.es(a, "lleno llena llenos llenas") && self.es(a + 1, "de")) {
            return;
        }
        let pagada = self.es(a - 1, "mejor peor recién bien");
        let ad: Vec<_> = self.adjetivos(a).into_iter().filter(|x| x.1 == "AQ" || pagada).collect();
        let Some((lema, _, ag, _)) = ad.first().cloned() else { return };
        const LLENO: &str = "lleno vacío sucio limpio tinto bonito cómodo frío serio verde";
        let puro = self.x.c(a).map_or_else(|| self.lee(a).iter().all(|(_, e)| e.starts_with('A')), |c| c.solo(&["A"])) && self.verbos(a).iter().all(|v| det.is_some() && v.persona == '1' && v.numero == 'S');
        let tranquilo = uno && a == i + 1 && lema == "tranquilo";
        // «La música clásico»: también es nombre, pero aquí acaba la frase.
        let doble = self.nombre(a).is_some() && (con_grado || !solo_adjetivo);
        let como_adverbio = en(&lema, "rápido lento caro barato nuevo viejo lógico bueno malo fácil difícil directo idéntico escaso suficiente paralelo normal superior inferior vario largo hondo duro raro fijo perfecto") && self.adjetivos(a).iter().any(|x| x.2 != 'F' && x.3 == 'S') && !(uno && a == i + 1);
        if en(&lema, ESTADO) && !tranquilo || self.es(a, "varia seria juntitos juntitas sata mediante") || en(&lema, "solito cabizbajo impasible estresado anulado ligerito") || en(&nucleo, TIEMPO) && (a != i + 1 || en(&lema, "mayor menor")) || lema == "lleno" && a0 > 0 && self.es(a0 - 1, "de por en a con") || self.t(a).starts_with("anti") || como_adverbio || lema == "cómodo" && a != i + 1 || !puro && !solo_adjetivo && !en(&lema, LLENO) && !clasico && !pagada || self.lee(a).iter().any(|(_, e)| e.starts_with('R')) {
            return;
        }
        let sigue = self.x.acaba(a + 1) || self.es(a + 1, "que y e en de para con por a del al pero cuando porque sin o como") || self.es_verbo(a + 1);
        if !sigue || self.es(a + 1, "que") && ag == 'M' && dos {
            return;
        }
        // «Los idiomas español y francés», «los sectores público y privado».
        if n == 'P' && self.es(a + 1, "y e o ,") && (ag == g || ag == 'C') && self.determinante(a + 2).is_none() {
            return;
        }
        if let Some(b) = self.declina(a, &lema, if pagada { ad[0].1 } else { "AQ" }, g, n) {
            // «Muchos miran la escena impasibles»: antes hay algo con lo que sí concuerda, y puede ser suyo.
            let ajeno = !clasico && (0..a0).rev().take(12).take_while(|k| self.x.f[*k].tipo != Tipo::Signo || self.es(*k, ",")).any(|k| self.lee(k).iter().filter(|(_, e)| e.starts_with("NC") || e.starts_with('P')).filter_map(|(_, e)| genero_numero(e)).any(|(g, n)| ad.iter().any(|x| (x.2 == g || x.2 == 'C') && x.3 == n)) && !self.es(k, "que se me te nos os le les la las los lo el un una"))
                // «Vimos la película muy divertidos»: los que la vieron.
                || (0..a0).any(|k| self.es_verbo(k) && self.verbos(k).iter().any(|v| v.persona != '3' && ad.iter().any(|x| x.3 == v.numero)));
            self.pon(det.is_some() && (!dos || self.x.acaba(a + 1)) && !tranquilo && !doble && !ajeno, a, a + 1, ADJETIVO, format!("No concuerda con «{}».", self.t(i)), &[&b]);
            // «Las manos frío y mojado».
            if self.es(a + 1, "y e") && self.x.llana(a + 2) && self.x.acaba(a + 3) && !bueno(a + 2) && let Some((l, c, _, _)) = self.adjetivos(a + 2).first().cloned() && let Some(b) = self.declina(a + 2, &l, c, g, n) {
                self.pon(det.is_some() && !dos && !tranquilo && !ajeno, a + 2, a + 3, ADJETIVO, format!("No concuerda con «{}».", self.t(i)), &[&b]);
            }
        }
    }

    // ─── grados y comparaciones ───

    fn grados(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        // «Hace muy calor», «tengo muy hambre».
        if w == "muy" && i > 0 && self.lema(i - 1, "hacer tener dar haber") && self.es(j, "calor frío sol viento hambre sed sueño miedo prisa suerte gracia cuidado éxito") && !(self.es(j, "frío") && self.x.palabra(j + 1) && !self.es(j + 1, "en hoy por aquí y")) {
            let b = if self.es(j, "sed prisa suerte gracia hambre") { "mucha" } else { "mucho" };
            self.pon(true, i, j, ARTICULO, "Delante de un nombre va «mucho» o «mucha».", &[b]);
        }
        // «Las ventanas estaban medias abiertas».
        if self.es(i, "media medias medios") && i > 0 && self.lema(i - 1, "estar quedar ir andar parecer ser") && self.adjetivos(j).iter().any(|a| a.2 != 'M' || a.3 == 'P') && self.nombre(j).is_none() && self.x.llana(j) {
            self.pon(true, i, j, ADJETIVO, "Delante de un adjetivo, «medio» no cambia.", &["medio"]);
        }
        // «Tan alto que su padre.», «tanto dinero que tú.»
        let termina = |k: usize| {
            let pron = self.es(k, "yo tú él ella ellos ellas nosotros vosotros usted ustedes antes ayer siempre");
            let f = if pron { k + 1 } else if let Some(s) = self.grupo(k).filter(|s| !s.compl) { s.fin } else { return false };
            self.x.acaba(f)
        };
        let q = if w == "tan" && (!self.adjetivos(j).is_empty() || self.lee(j).iter().any(|(_, e)| e.starts_with('R'))) { j + 1 } else if self.es(i, "tanto tanta tantos tantas") { j + usize::from(self.nombre(j).is_some()) } else { usize::MAX - 4 };
        if self.es(q, "que") && termina(q + 1) {
            self.pon(true, q, q + 1, PATRON_GRAMATICA, format!("Con «{w}», lo que se compara va con «como»."), &["como"]);
        }
        if w == "mismo" && i > 0 && self.es(i - 1, "lo") && self.es(j, "como") && termina(j + 1) && !self.es_verbo(j + 1) {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, "Es «lo mismo que».", &["que"]);
        }
        if self.es(i, "inferior superior inferiores superiores") && self.es(j, "que") && (self.determinante(j + 1).is_some() && !self.es(j + 1, "esta este") || self.x.f.get(j + 1).is_some_and(|f| f.tipo == Tipo::Cifra)) && i > 0 && !self.es_verbo(j + 2) {
            let el = self.x.f[j + 1].txt == "el";
            self.pon(true, j, j + 1 + usize::from(el), PATRON_GRAMATICA, format!("Es «{w} a»."), &[if el { "al" } else { "a" }]);
        }
        // «Cuánto más comes, más engordas».
        if self.es(i, "cuánto cuánta cuántos cuántas") && self.es(j, "más menos mejor antes") && (i == 0 || self.x.f[i - 1].tipo == Tipo::Signo && !self.x.f[i - 1].es("¿") && !self.x.f[i - 1].es("¡")) && (j + 1..self.x.f.len()).any(|k| self.t(k) == "," && (k + 1..k + 4).any(|q| self.es(q, "más menos mejor peor"))) && !self.pregunta() {
            self.pon(true, i, j, TILDE_CONTEXTO, "«Cuanto más…, más…» va sin tilde: no pregunta nada.", &[&sin_tilde(w)]);
        }
    }

    // ─── modos ───

    fn modos(&self, i: usize) {
        let j = i + 1;
        if !self.es(j, "que") {
            return;
        }
        let que = |t: &str| format!("Detrás de «{t} que», el verbo va en subjuntivo.");
        let v = self.verbos(i);
        let pasado = !v.is_empty() && v.iter().filter(|v| v.modo != 'M').all(|v| matches!((v.modo, v.tiempo), ('I', 'I' | 'S' | 'C') | ('S', 'I')));
        let tiempos = if pasado { "PISF" } else { "PF" };
        // «Me gusta que me dices la verdad», «me da pena que te vas».
        let clitico = i > 0 && self.es(i - 1, "me te le nos os les");
        let gusta = clitico && self.verbos(i).iter().any(|v| v.persona == '3' && v.numero == 'S') && self.lema(i, "gustar encantar alegrar molestar doler extrañar fastidiar apetecer entristecer sorprender preocupar");
        let da = i > 1 && self.es(i, "pena rabia miedo lástima vergüenza asco gracia") && self.lema(i - 1, "dar") && self.es(i - 2, "me te le nos os les");
        let mucho = i > 1 && self.es(i, "mucho muchísimo") && self.lema(i - 1, "sentir alegrar gustar molestar") && !(i > 1 && self.es(i - 2, "que"));
        let lamenta = self.es_verbo(i) && self.lema(i, "lamentar odiar detestar adorar") && !(i > 0 && self.es(i - 1, "se"));
        if gusta || da || mucho || lamenta {
            let p = if gusta || lamenta { pasado } else { self.verbos(i - 1).iter().all(|v| v.tiempo != 'P') };
            if let Some(k) = self.verbo_de(j + 1) {
                self.a_subjuntivo(!self.es(i, "preocupa sorprende"), k, p, if p { "PISF" } else { "PF" }, &que(self.t(i)));
            }
            return;
        }
        // «No dejan que salgo por la noche».
        if self.es_verbo(i) && self.lema(i, "dejar") && !self.es(i, "dejo dejamos") && self.x.c(i).is_some_and(|c| c.verbo > 0) {
            if let Some(k) = self.verbo_de(j + 1) {
                self.a_subjuntivo(true, k, pasado, tiempos, &que(self.t(i)));
            }
            return;
        }
        // «Puede que mañana llueve».
        if w_puede(self.t(i)) && (i == 0 || !self.es(i - 1, "se lo la le me te nos no") && self.x.abre(i) || self.es(i - 1, "y también")) {
            if let Some(k) = self.verbo_de(j + 1) {
                self.a_subjuntivo(true, k, pasado, tiempos, &que(self.t(i)));
            }
            return;
        }
        // «No hay nadie que me entiende», «no conozco a nadie que sabe».
        let niega = (i.saturating_sub(5)..i).any(|k| self.es(k, "no") && self.lema(k + 1, "haber conocer tener existir encontrar"));
        if self.es(i, "nadie nada") && niega && let Some(k) = self.verbo_de(j + 1) {
            self.a_subjuntivo(true, k, false, "PF", &que(self.t(i)));
            return;
        }
        // «No es verdad que soy rico».
        if self.es(i, "verdad cierto seguro evidente") && i > 1 && self.es(i - 1, "es") && self.es(i - 2, "no") && !self.pregunta() && let Some(k) = self.verbo_de(j + 1) {
            self.a_subjuntivo(false, k, false, "P", &format!("Detrás de «no es {} que», el verbo va en subjuntivo.", self.t(i)));
        }
    }
}

fn w_puede(w: &str) -> bool {
    en(w, "puede podría")
}
