//! Más régimen, tras contar en textos reales qué preposición lleva cada verbo y cotejarlo con los diccionarios. Aquí también van horas, dobles negaciones y pronombres pegados al verbo.
use super::usos::PERSONA;
use super::*;

/// Delante de un infinitivo: los verbos, si van con pronombre, la preposición que llevan y las otras que admiten.
const INFINITIVO: &[(&str, bool, &str, &str)] = &[
    ("empezar comenzar aprender enseñar obligar ayudar invitar contribuir aspirar renunciar equivaler incitar acceder forzar autorizar tender condenar", false, "a", "con"),
    ("atrever negar dedicar resistir disponer limitar animar comprometer decidir apresurar prestar exponer acostumbrar oponer adaptar habituar poner arriesgar", true, "a", "con"),
    ("acabar dejar cesar tratar", false, "de", "con en"),
    ("encargar olvidar acordar arrepentir cansar ocupar abstener avergonzar jactar privar", true, "de", "en"),
    ("pensar consistir tardar insistir", false, "en", "de"),
    ("empeñar esforzar obstinar interesar centrar", true, "en", "con"),
    ("soñar", false, "con", "en"),
    ("amenazar", false, "con", ""),
    ("conformar contentar", true, "con", ""),
];
/// Con un nombre o un pronombre: las que no van, la que va, si es seguro.
const NOMBRE: &[(&str, bool, &str, &str, bool)] = &[
    ("despedir reír burlar olvidar acordar divorciar enamorar", true, "a", "de", true),
    ("preocupar", true, "a", "por", true),
    ("parecer", true, "de con", "a", true),
    ("pertenecer renunciar equivaler", false, "de con", "a", true),
    ("carecer depender prescindir", false, "a con", "de", true),
    ("deshacer apoderar arrepentir quejar", true, "con en", "de", false),
    ("asistir acudir", false, "en", "a", false),
    ("soñar convivir", false, "a de", "con", true),
    ("relacionar comparar", true, "de", "con", false),
    ("consistir radicar residir", false, "a con de", "en", true),
    ("convertir", true, "a", "en", true),
];
const ACTO: &str = "boda fiesta cumpleaños cena bautizo comunión comida inauguración concierto despedida reunión clase conferencia curso charla congreso";
const HORA: &str = "una dos tres cuatro cinco seis siete ocho nueve diez once doce";
/// Verbos que se le hacen a una persona, no una cosa.
const A_ALGUIEN: &str = "operar visitar enterrar detener atropellar despedir ingresar llamar ver encontrar acompañar invitar asesinar";

impl Lector<'_> {
    pub(super) fn mas_regimen(&self, i: usize) {
        self.verbo_y_preposicion(i);
        self.lugar(i);
        self.sobra_o_falta(i);
        self.horas(i);
        self.compara(i);
        self.persona_y_verbo(i);
        self.pegados(i);
        self.queismo(i);
    }

    pub(super) fn conjugado(&self, i: usize) -> bool {
        let nombre = self.nombre(i).is_some() || !self.adjetivos(i).is_empty();
        if nombre && i > 0 && (self.determinante(i - 1).is_some() && !self.es(i - 1, "la los las") || self.x.f[i].txt != self.t(i)) {
            return false;
        }
        self.es_verbo(i) || !self.verbos(i).is_empty() && (!nombre || i == 0 || self.es(i - 1, "no me te se nos os yo tú ya siempre")) || self.es_infinitivo(i) && !nombre || self.es_gerundio(i) || self.participio(i) && i > 0 && self.lee(i - 1).iter().any(|(l, _)| l == "haber")
    }

    fn verbo_y_preposicion(&self, i: usize) {
        if !self.lee(i).iter().any(|(_, e)| e.starts_with('V')) || !self.conjugado(i) || self.es(i, "ve enfrente") {
            return;
        }
        let w = self.t(i);
        let v = |l: &str| self.lee(i).iter().any(|(x, e)| e.starts_with('V') && en(x, l));
        let j = i + 1 + usize::from(self.es(i + 1, "mucho muchísimo siempre"));
        let msg = |b: &str| format!("Aquí va «{b}»: «{w} {b}».");
        let k = j + 1 + usize::from(self.es(j + 1, "no"));
        let cruzado = i > 0 && self.es(i - 1, "lo la los las") || i > 1 && self.es(i - 2, "lo la los las");
        if self.es(j, "a en de con") && self.es_infinitivo(k) && !self.lee(k).iter().any(|(_, e)| e.starts_with('N')) {
            for (l, pron, bien, vale) in INFINITIVO {
                if !v(l) || *pron && !self.pronominal(i) || self.es(j, bien) || self.es(j, vale) {
                    continue;
                }
                // «Lo dejó a deber», «empecé en agosto», «la ayuda de comer».
                if cruzado && v("dejar acabar") || v("dejar acabar tratar") && !self.es(j, "a") || self.es(j, "a") && self.es(k, "ver") || v("tratar") && !self.es_verbo(i) || v("pensar") && self.pronominal(i) {
                    return;
                }
                return self.prep(true, j, bien, msg(bien));
            }
        }
        let persona = self.es(j + 1, "ti mí él ella ellos ellas usted ustedes nosotros vosotros") || self.persona_propia(j + 1) || self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some_and(|n| en(&n.0, PERSONA)) || self.es(j + 1, "todos todas") && self.x.acaba(j + 2);
        if self.cosa(j + 1) || self.mala(j, "al del") && self.nombre(j + 1).is_some() {
            for (l, pron, mal, bien, firme) in NOMBRE {
                if self.mala(j, mal) && v(l) && (!pron || self.pronominal(i)) && !self.plazo(j + 1) && !self.luego(j + 1, bien) {
                    // «Se quejó a su jefe», «se despidió a gritos»: solo de personas o si no cabe otra cosa.
                    if v("despedir reír burlar olvidar acordar preocupar divorciar enamorar") && !persona || v("olvidar acordar") && !self.verbos(i).iter().all(|v| v.persona != '3') || v("disfrutar gozar comparar convivir quejar") && self.es(j, "con") || v("depender") && self.nombre(i).is_some() || v("despedir") && self.es(j + 1, "mí") || v("asistir acudir") && !self.nombre(j + 2).is_some_and(|n| en(&n.0, ACTO)) || v("convertir") && (j + 1..j + 3).any(|q| self.t(q).ends_with("ismo") || self.es(q, "fe islam religión causa iglesia")) {
                        return;
                    }
                    return self.prep(*firme, j, bien, msg(bien));
                }
            }
            // «Nos invitaron en su boda».
            if v("invitar") && self.es(j, "en") && self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some_and(|n| en(&n.0, ACTO)) {
                return self.prep(true, j, "a", msg("a"));
            }
        }
        // «Volví en casa», «viajaremos en Portugal».
        if self.es(j, "en") && self.es(j + 1, "casa") && v("volver regresar") && (self.x.acaba(j + 2) || self.es(j + 2, "muy tarde pronto a y")) {
            return self.prep(true, j, "a", msg("a"));
        }
        if self.es(j, "en") && v("viajar") && self.es_verbo(i) && self.verbos(i).iter().all(|v| matches!(v.tiempo, 'F' | 'S')) && self.x.f.get(j + 1).is_some_and(|f| empieza_mayuscula(&f.txt) && f.txt.chars().nth(1).is_some_and(char::is_lowercase)) && self.x.palabra(j + 1) {
            return self.prep(false, j, "a", msg("a"));
        }
        // «El tren sale en Barcelona a las tres».
        if self.es(j, "a") && v("conocer") && i > 0 && self.es(i - 1, "nos os") && self.x.f.get(j + 1).is_some_and(|f| empieza_mayuscula(&f.txt)) && self.x.acaba(j + 2) {
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, "El lugar donde pasa algo va con «en».", &["en"]);
        }
    }

    /// «Cerca a la estación», «al lado a la farmacia».
    fn lugar(&self, i: usize) {
        let j = i + 1;
        if !self.es(j, "a al") {
            return;
        }
        let lado = self.es(i, "lado") && i > 0 && self.es(i - 1, "al");
        if !(lado || self.es(i, "cerca lejos debajo detrás") && (i == 0 || !self.es(i - 1, "lo de por desde más mas muy tan"))) {
            return;
        }
        let k = j + usize::from(self.es(j, "a"));
        let n = k + usize::from(self.es(j, "al") || self.determinante(k).is_some());
        let Some((l, ..)) = self.nombre(n) else { return };
        if en(&l, TIEMPO) || en(&l, "derecha izquierda norte sur este oeste fondo altura vista mano punto") || !self.es(j, "al") && self.determinante(k).is_none() || self.es(k, HORA) || self.es(k + 1, HORA) {
            return;
        }
        self.prep(!self.es(i, "cerca"), j, "de", format!("Se dice «{} de».", self.t(i)));
    }

    fn sobra_o_falta(&self, i: usize) {
        let j = i + 1;
        // «Tengo que de estudiar», «hay de comprar leche».
        if self.es(i, "que") && self.es(j, "de") && i > 0 && self.lema(i - 1, "tener haber") && self.es_infinitivo(j + 1) {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Aquí sobra «de».", &["que"]);
        }
        if self.es(i, "hay") && (i == 0 || self.x.abre(i) || self.es(i - 1, "aunque no ya también solo siempre ahora")) && self.es(j, "de") && self.es_infinitivo(j + 1) && self.nombre(j + 1).is_none() && !self.es(j + 1, "comer beber cenar desayunar merendar elegir") && !(i > 0 && self.es(i - 1, "que lo")) {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, "La obligación se dice con «hay que».", &["que"]);
        }
        // «Nadie no me llamó», «nunca no he estado».
        if self.es(i, "nadie nunca tampoco jamás") && self.es(j, "no") && self.x.abre(i) && (self.es_verbo(j + 1) || self.es(j + 1, "me te se nos os le les lo la los las") && self.es_verbo(j + 2)) {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, format!("Con «{}» delante del verbo sobra «no».", self.t(i)), &[self.t(i)]);
        }
        // «Hay ni un hueco».
        if self.es(i, "hay había queda quedaba tengo") && (i == 0 || self.x.abre(i)) && self.es(j, "ni") && self.es(j + 1, "un una") {
            self.pon(true, i, j, PATRON_GRAMATICA, "Con la palabra negativa detrás, el verbo lleva «no».", &[&format!("no {}", self.t(i))]);
        }
        // «Busca a trabajo».
        if self.lema(i, "buscar encontrar necesitar") && self.conjugado(i) && self.es(j, "a") && self.es(j + 1, "trabajo empleo piso casa ayuda información alojamiento aparcamiento") && (self.x.acaba(j + 2) || self.es(j + 2, "desde en para de por")) {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Aquí sobra «a»: no es una persona.", &[self.t(i)]);
        }
        // «Mi cumpleaños es en el cinco de mayo», «nos vemos en el lunes».
        const MES: &str = "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre";
        if self.es(i, "en") && self.es(j, "el") && i > 0 {
            let fecha = self.lema(i - 1, "ser") && self.es(j + 2, "de") && self.es(j + 3, MES);
            let dia = self.es(j + 1, "lunes martes miércoles jueves viernes sábado domingo") && (self.x.acaba(j + 2) || self.es(j + 2, "por")) && self.lema(i - 1, "ver quedar llegar venir ir salir volver empezar");
            if fecha || dia {
                self.pon(true, i, j + 1, PATRON_GRAMATICA, "El día va sin «en».", &["el"]);
            }
        }
        // «Cada días».
        if self.es(i, "cada") && self.x.c(j).is_some_and(|c| c.solo(&["N"])) && self.nombre(j).is_some_and(|n| n.2 == 'P') {
            let w = self.t(j);
            let uno = [w.strip_suffix("es"), w.strip_suffix('s')].into_iter().flatten().find(|r| self.p.lee_palabra(r).iter().any(|(_, e)| e.starts_with("NC") && e.contains('S')));
            if let Some(b) = uno {
                self.pon(true, j, j + 1, ARTICULO, "Detrás de «cada», en singular.", &[b]);
            }
        }
        if self.es(i, "bastantes") && self.es(j, "hambre sed sueño frío calor miedo dinero tiempo gente ruido suerte paciencia trabajo") {
            self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &["bastante"]);
        }
    }

    fn horas(&self, i: usize) {
        let j = i + 1;
        let hora = |k: usize| self.es(k, "la las") && self.es(k + 1, HORA);
        // «A la una y medio».
        if self.es(i, "y") && self.es(j, "medio") && i > 1 && hora(i - 2) && (self.x.acaba(j + 1) || self.es(j + 1, "de en y del para por")) {
            self.pon(true, j, j + 1, ARTICULO, "Es media hora: «y media».", &["media"]);
        }
        // «Son la una», «es las tres».
        if hora(j) && (self.x.acaba(j + 2) || self.es(j + 2, "de y menos en ya pasadas")) && (i == 0 || self.x.abre(i) || self.es(i - 1, "ya que casi cuando")) {
            let una = self.es(j + 1, "una");
            let b = if una { [("son", "es"), ("eran", "era"), ("serán", "será")] } else { [("es", "son"), ("era", "eran"), ("será", "serán")] };
            if let Some((_, b)) = b.iter().find(|p| p.0 == self.t(i)) {
                self.pon(true, i, j, SUJETO, if una { "«Es la una», en singular." } else { "«Son las dos, las tres…», en plural." }, &[b]);
            }
        }
        // «Medio docena», «media kilo».
        if self.es(i, "medio") && self.es(j, "docena hora botella barra naranja pizza manzana mañana vida hectárea tonelada") || self.es(i, "media") && self.es(j, "kilo litro año siglo pollo limón minuto metro") {
            self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &[if self.es(i, "medio") { "media" } else { "medio" }]);
        }
    }

    fn compara(&self, i: usize) {
        let j = i + 1;
        let fin = |k: usize| {
            let f = if self.es(k, "yo tú él ella ellos ellas nosotros vosotros usted ustedes antes ayer siempre") { k + 1 } else { self.grupo(k).filter(|s| !s.choca).map_or(usize::MAX, |s| s.fin) };
            f != usize::MAX && self.x.acaba(f)
        };
        // «Mi casa es igual como la tuya».
        if self.es(i, "igual iguales") && self.es(j, "como") && (fin(j + 1) || self.es(j + 1, "el la los las") && self.es(j + 2, "mío mía míos mías tuyo tuya tuyos tuyas suyo suya suyos suyas nuestro nuestra") && self.x.acaba(j + 3)) {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, "Es «igual que».", &["que"]);
        }
        // «Tengo menos dinero como tú».
        if self.es(i, "más menos") && self.nombre(j).is_some() && self.adjetivos(j).is_empty() && self.es(j + 1, "como") && i > 0 && self.lema(i - 1, "tener ganar trabajar comer gastar") && self.es(j + 2, "yo tú él ella nosotros vosotros") && self.x.acaba(j + 3) {
            self.pon(false, j + 1, j + 2, PATRON_GRAMATICA, "Lo que se compara va con «que».", &["que"]);
        }
        // «Prefiero el té que el café».
        if self.lema(i, "preferir") && self.es_verbo(i) && let Some(s) = self.grupo(j).filter(|s| !s.choca) && self.es(s.fin, "que") && self.grupo(s.fin + 1).is_some_and(|t| self.x.acaba(t.fin)) {
            self.prep(true, s.fin, "a", "Se prefiere una cosa «a» otra.".into());
        }
        // «Lo sabes mejor que mí», «según ti».
        let compara = self.es(i, "que") && (0..i).any(|k| self.es(k, "más menos mejor peor mayor menor igual mismo misma")) || self.es(i, "como") && (0..i).any(|k| self.es(k, "tan tanto tanta tantos tantas"));
        if self.es(j, "mí ti mi") && (compara && self.x.acaba(j + 1) || self.es(i, "según") && !self.es(j, "mi")) {
            self.pon(true, j, j + 1, LE_LES, "Aquí va el pronombre de sujeto.", &[if self.es(j, "ti") { "tú" } else { "yo" }]);
        }
        // «Las razones por el que me fui».
        if self.es(i, "por") && self.es(j, "el la los las") && self.es(j + 1, "que") && i == 2 && let (Some((dg, dn)), Some((_, g, n)), Some((rg, rn))) = (self.determinante(0), self.nombre(1), self.determinante(j)) && dn == n && (dg == g || dg == 'C') && g != 'C' && (rg, rn) != (g, n) {
            let b = match (g, n) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "el", _ => "los" };
            self.pon(true, j, j + 1, ARTICULO, format!("Va con «{}».", self.t(1)), &[b]);
        }
    }

    fn persona_y_verbo(&self, i: usize) {
        let j = i + 1;
        // «A mi padre la operaron», «a mi madre lo vi ayer».
        if self.es(i, "a") && self.x.abre(i) && let Some(s) = self.grupo(j).filter(|s| !s.choca && !s.compl && en(&s.nucleo, PERSONA)) && let Some(g) = s.genero.filter(|g| *g != 'C') && self.es(s.fin, if g == 'F' { "lo los" } else { "la las" }) && self.lema(s.fin + 1, A_ALGUIEN) && self.es_verbo(s.fin + 1) {
            let b = match (g, s.numero) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "lo", _ => "los" };
            self.pon(true, s.fin, s.fin + 1, LE_LA, "El pronombre concuerda con la persona.", &[b]);
        }
        // «Las cartas lo escribió mi abuelo», «la verdad no lo sabe nadie».
        if i == 0 && self.es(0, "el la los las este esta estos estas") && let Some(s) = self.grupo(0).filter(|s| !s.choca && !s.compl) && let Some(g) = s.genero.filter(|g| *g != 'C') && !en(&s.nucleo, TIEMPO) && !en(&s.nucleo, PERSONA) {
            let k = s.fin + usize::from(self.es(s.fin, "no ya"));
            let c = [("lo", 'M', 'S'), ("la", 'F', 'S'), ("los", 'M', 'P'), ("las", 'F', 'P')].iter().find(|c| c.0 == self.t(k)).map(|c| (c.1, c.2));
            let sujeto = self.es(k + 2, "nadie todos alguien ella él ellos") || self.uno(k + 2).is_some_and(|q| en(&q.nucleo, PERSONA) && self.x.acaba(q.fin));
            if let Some(c) = c && c != (g, s.numero) && self.es_verbo(k + 1) && sujeto {
                let b = match (g, s.numero) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "lo", _ => "los" };
                self.pon(true, k, k + 1, LE_LA, "El pronombre concuerda con lo que repite.", &[b]);
            }
        }
        // «Os fuisteis sin despedirse», «me voy a acostarse».
        let w = self.t(i);
        if w.ends_with("rse") && self.lee(i).iter().any(|(_, e)| e.starts_with("VMN")) && i > 1 {
            let r = &w[..w.len() - 2];
            let k = i - 2;
            let unica = |k: usize| {
                let v: Vec<Verbo> = self.verbos(k).into_iter().filter(|v| v.modo == 'I').collect();
                let una = |p: char, n: char| self.es_verbo(k) && !v.is_empty() && v.iter().all(|v| v.persona == p && v.numero == n);
                if una('1', 'S') { "me" } else if una('2', 'S') { "te" } else if una('1', 'P') { "nos" } else if una('2', 'P') { "os" } else { "" }
            };
            let c = unica(k);
            if !c.is_empty() && self.es(i - 1, "sin") && self.lema(i, "despedir despertar mover quejar enterar preocupar duchar acordar levantar cansar sentar") {
                self.pon(true, i, j, LE_LES, "El pronombre va en la misma persona que el verbo.", &[&format!("{r}{c}")]);
            } else if !c.is_empty() && self.es(i - 1, "a") && k > 0 && self.t(k - 1) == c && self.lema(k, "ir") {
                self.pon(true, i, j, LE_LES, "El pronombre ya está delante del verbo.", &[r]);
            }
        }
        // «Ellos nos fueron de vacaciones».
        if self.es(i, "ellos ellas ustedes") && self.es(j, "nos me te os") && self.es(j + 1, "fueron van iban irán") && self.es(j + 2, "de") && self.es(j + 3, "vacaciones viaje compras casa fiesta allí aquí copas") {
            self.pon(true, j, j + 1, LE_LES, "El pronombre va en la misma persona que el verbo.", &["se"]);
        }
        // «Mañana he ido al dentista».
        if self.es(i, "mañana") && i == 0 && self.es(j, "he has ha hemos habéis han") && self.participio(j + 1) {
            let v = self.verbos(j).into_iter().find(|v| v.lema == "haber");
            let l = self.lee(j + 1).iter().find(|(_, e)| e.starts_with("VMP")).map(|x| x.0.clone());
            if let (Some(v), Some(l)) = (v, l) && let Some(b) = self.conjuga(&Verbo { lema: l, ..v.clone() }, 'I', 'F', v.persona, v.numero) {
                self.pon(false, j, j + 2, MODO, "«Mañana» aún no ha pasado.", &[&b]);
            }
        }
        // «Cuando era pequeño, juego mucho».
        if i == 0 && self.es(0, "cuando") && self.es(1, "era éramos tenía") && let Some(c) = (2..self.x.f.len()).find(|k| self.t(*k) == ",") && c < 8 {
            let k = self.salta(c + 1);
            if self.es_verbo(k) && !self.lema(k, "creer recordar saber pensar suponer decir ser") && self.verbos(k).iter().all(|v| v.modo != 'I' || v.tiempo == 'P' && v.persona == '1') && let Some(v) = self.verbos(k).into_iter().find(|v| v.modo == 'I') && let Some(b) = self.conjuga(&v, 'I', 'I', v.persona, v.numero) {
                self.pon(false, k, k + 1, MODO, "Se cuenta algo que pasaba entonces.", &[&b]);
            }
        }
    }

    /// «Dámelos las llaves», «siéntensen», «dígamen».
    fn pegados(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        let vale = |p: &str| self.p.lee_palabra(p).iter().any(|(_, e)| e.starts_with('V'));
        if w.len() > 6 && self.lee(i).iter().all(|(_, e)| !e.starts_with('V')) && !w.is_empty() && self.x.f[i].tipo == Tipo::Palabra {
            let b = if w.ends_with("nsen") { Some(w[..w.len() - 1].to_string()) } else { ["me", "le", "lo", "la"].iter().find_map(|c| w.strip_suffix(&format!("{c}n")).filter(|r| r.ends_with(['a', 'e'])).map(|r| format!("{r}n{c}"))) };
            if let Some(b) = b.filter(|b| vale(b)) {
                self.pon(true, i, j, PALABRA, "La «n» del plural va en el verbo, no en el pronombre.", &[&b]);
            }
        }
        for c in ["lo", "la", "los", "las"] {
            if let Some(r) = w.strip_suffix(c).filter(|r| r.ends_with("me") || r.ends_with("nos") || r.ends_with("te")) && self.determinante(j).is_some() && self.es(j, "el la los las mi tu su mis tus sus") && self.nombre(j + 1).is_some_and(|n| !en(&n.0, TIEMPO) && !en(&n.0, CUANTIA)) && self.x.acaba(j + 2) && self.lee(i).iter().any(|(_, e)| e.starts_with("VMM")) {
                let corto = sin_tilde(r);
                let b = if r.chars().filter(|c| "aeiouáéíóú".contains(*c)).count() == 2 { corto } else { r.to_string() };
                self.pon(false, i, j, LE_LA, "Lo que se da ya va detrás: sobra el pronombre.", &[&b]);
            }
        }
        // «Dale recuerdos a tus padres».
        if w.ends_with("le") && self.lee(i).iter().any(|(_, e)| e.contains(":PP3CSD00")) && let Some(k) = (j + 1..j + 4).take_while(|k| self.x.palabra(*k)).find(|k| self.es(*k, "a")) && self.nombre(k - 1).is_some() && self.grupo(k + 1).is_some_and(|s| s.numero == 'P' && !s.choca && en(&s.nucleo, PERSONA)) {
            self.pon(true, i, j, LE_LES, "Son varias personas: «les».", &[&format!("{w}s")]);
        }
        // «La compré un ramo de flores a mi madre».
        if self.es(i, "la las") && !(i > 0 && self.es(i - 1, "se me te nos os")) && self.lema(j, "comprar regalar dar enviar mandar enseñar llevar preparar contar") && self.es_verbo(j) && self.determinante(j + 1).is_some() && let Some(k) = (j + 2..j + 8).take_while(|k| self.x.palabra(*k)).find(|k| self.es(*k, "a")) && self.grupo(k + 1).is_some_and(|s| en(&s.nucleo, PERSONA)) {
            self.pon(true, i, j, LE_LA, "La persona a la que se le hace algo va con «le» o «les».", &[if self.es(i, "la") { "le" } else { "les" }]);
        }
        // «Me cae bien tus amigos», «le conviene esos horarios».
        if self.es(i, "me te le nos os les") && (self.es(j, "cae cayó") && self.es(j + 1, "bien mal genial fatal") || self.es(j, "conviene")) {
            let q = j + 1 + usize::from(!self.es(j, "conviene"));
            if self.determinante(q).is_some_and(|d| d.1 == 'P') && self.nombre(q + 1).is_some_and(|n| n.2 == 'P' && !en(&n.0, TIEMPO)) && self.x.acaba(q + 2) {
                self.pon(true, j, j + 1, SUJETO, format!("Va con «{}»: también en plural.", self.t(q + 1)), &[match self.t(j) { "cae" => "caen", "cayó" => "cayeron", _ => "convienen" }]);
            }
        }
    }

    fn queismo(&self, i: usize) {
        let j = i + 1;
        const FALTA: &str = "Aquí falta «de»: «de que».";
        let subjuntivo = |k: usize| self.verbo_de(k).is_some_and(|v| self.verbos(v).iter().any(|v| v.modo == 'S') && !self.verbos(v).iter().any(|v| v.modo == 'I'));
        if self.es(j, "que") {
            let tener = (1..4).any(|d| d <= i && self.lema(i - d, "tener dar haber quedar"));
            if self.es(i, "esperanza ilusión") && tener && !self.lema(j + 1, "tener dar quedar haber poner") && !self.es(j + 1, "me te le nos les se") {
                return self.pon(true, j, j + 1, DEQUE, FALTA, &["de que"]);
            }
            if self.es(i, "hecho") && i > 0 && self.es(i - 1, "el") && subjuntivo(j + 1) {
                return self.pon(true, j, j + 1, DEQUE, FALTA, &["de que"]);
            }
            let yo = self.pronominal(i) && self.verbos(i).iter().all(|v| v.persona != '3');
            if yo && self.lema(i, "conformar contentar") {
                return self.pon(true, j, j + 1, DEQUE, "Aquí va «con que».", &["con que"]);
            }
            if yo && self.lema(i, "enterar arrepentir") {
                return self.pon(true, j, j + 1, DEQUE, FALTA, &["de que"]);
            }
            if self.es(i, "olvidó") && self.pronominal(i) && !(i > 1 && self.es(i - 2, "no lo la los las")) && i == 1 {
                return self.pon(false, j, j + 1, DEQUE, FALTA, &["de que"]);
            }
            if self.lema(i, "tratar") && self.conjugado(i) && !self.participio(i) && !self.pronominal(i) && subjuntivo(j + 1) {
                return self.pon(true, j, j + 1, DEQUE, FALTA, &["de que"]);
            }
            if self.es_verbo(i) && self.lema(i, "insistir confiar") && self.verbo_de(j + 1).is_some() {
                return self.pon(true, j, j + 1, DEQUE, "Aquí va «en que».", &["en que"]);
            }
        }
        // «He oído de que», «nos contó de que», «es verdad de que».
        if self.es(j, "de") && self.es(j + 1, "que") && (!self.es_verbo(j + 2) || self.es(i, "oído verdad") || self.es(j + 2, "había hay está estaba era iba")) {
            let algo = (0..i).any(|k| self.es(k, "qué quién cómo nada algo mucho lo"));
            let he = self.es(i, "oído dicho contado pensado leído visto creído") && i > 0 && self.lema(i - 1, "haber") && !(i > 1 && self.es(i - 2, "se"));
            let dice = self.es_verbo(i) && self.lema(i, "contar decir explicar comentar pedir prometer recomendar aconsejar jurar proponer sugerir") && i > 0 && self.es(i - 1, "me te le nos os les");
            let cierto = self.es(i, "verdad mentira cierto obligatorio raro curioso increíble bueno malo mejor") && i > 0 && self.es(i - 1, "es era fue parece");
            if !algo && !(self.nombre(j + 2).is_some() && self.determinante(j + 2).is_none() && !self.es_verbo(j + 2)) && (he || dice || cierto) {
                self.pon(true, j, j + 2, DEQUE, "Aquí sobra «de».", &["que"]);
            }
        }
    }
}
