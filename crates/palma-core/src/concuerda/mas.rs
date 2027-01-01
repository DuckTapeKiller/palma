//! Lo que va delante del nombre, los partitivos, el régimen de verbos y adjetivos y otros usos.
//! La norma sale del «Diccionario panhispánico de dudas», la «Nueva gramática» y los diccionarios de construcciones; las listas y los ejemplos son propios.
use super::usos::PERSONA;
use super::*;

/// Delante de un infinitivo: los verbos, si van con pronombre, las que no van, la que va.
const INFINITIVO: &[(&str, bool, &str, &str)] = &[
    ("acostumbrar limitar disponer", true, "de con", "a"),
    ("arriesgar", true, "de", "a"),
    ("atrever negar dedicar resistir", true, "en con", "a"),
    ("tender aspirar renunciar", false, "de en", "a"),
    ("tardar", false, "a", "en"),
    ("amenazar soñar", false, "de a", "con"),
    ("alegrar avergonzar abstener olvidar acordar encargar arrepentir", true, "a en con", "de"),
    ("obstinar empeñar esforzar", true, "a con", "en"),
];
/// Falta la preposición: «empezó llover», «no me atrevo salir».
const FALTA: &[(&str, bool, &str)] = &[
    ("empezar comenzar", false, "a"),
    ("atrever negar dedicar acostumbrar", true, "a"),
    ("tratar acabar", false, "de"),
    ("olvidar acordar encargar arrepentir", true, "de"),
];
/// Con un nombre o un pronombre.
const NOMBRE: &[(&str, bool, &str, &str)] = &[
    ("depender carecer prescindir", false, "a en con", "de"),
    ("abusar desconfiar sospechar", false, "a en", "de"),
    ("arrepentir apoderar adueñar percatar enterar aprovechar", true, "a con", "de"),
    ("avergonzar cansar hartar", true, "a", "de"),
    ("tratar", false, "en", "de"), // solo de libros y películas
    ("confiar", false, "de", "en"),
    ("fijar", true, "a de con", "en"),
    ("influir participar", false, "a", "en"),
    ("centrar basar especializar", true, "a de", "en"),
    ("consistir", false, "a con", "en"),
    ("renunciar pertenecer aspirar", false, "de con", "a"),
    ("acostumbrar", true, "de", "a"),
    ("parecer", true, "de", "a"),
    ("oponer enfrentar referir", true, "de", "a"),
    ("casar", true, "a de", "con"),
    ("soñar", false, "de a", "con"),
    ("coincidir", false, "a de", "con"),
    ("enfadar enojar obsesionar encariñar reconciliar", true, "a", "con"),
];
/// Los adjetivos, detrás de «ser» o «estar».
const ADJETIVOS: &[(&str, &str, &str)] = &[
    ("capaz incapaz", "a en", "de"),
    ("acostumbrado", "con de en", "a"),
    ("parecido similar", "de", "a"),
    ("dispuesto", "de en", "a"),
    ("aficionado adicto alérgico inmune propenso ajeno", "de con en", "a"),
    ("orgulloso cansado harto", "a", "de"),
    ("enamorado", "a con", "de"),
    ("satisfecho contento compatible", "a", "con"),
    ("interesado", "a", "en"),
];
/// Van delante del nombre y cambian con él.
const DELANTE: &str = "nuevo viejo bueno malo buen mal último primero segundo tercero cuarto quinto primer tercer propio mismo único pequeño próximo antiguo largo pleno verdadero";

impl Lector<'_> {
    pub(super) fn mas(&self, i: usize) {
        self.rige(i);
        self.adjetivo_rige(i);
        self.delante(i);
        self.partitivo(i);
        self.cliticos(i);
        self.numeros(i);
        self.negacion(i);
        self.otras(i);
        self.modo(i);
        self.mas_regimen(i);
        self.casos(i);
    }

    /// Lo que puede llevar una preposición: un pronombre, un nombre propio o un nombre con su artículo.
    pub(super) fn cosa(&self, k: usize) -> bool {
        self.es(k, "ti mí él ella ellos ellas usted ustedes nosotros vosotros nosotras todo nada nadie alguien algo eso esto") || self.determinante(k).is_some() && self.nombre(k + 1).is_some() || self.determinante(k).is_some() && self.nombre(k + 2).is_some() && !self.adjetivos(k + 1).is_empty() || self.persona_propia(k)
    }
    /// Tiempo o lugar: «confío, a estas alturas, en ti».
    pub(super) fn plazo(&self, k: usize) -> bool {
        (k..k + 3).any(|q| self.nombre(q).is_some_and(|n| en(&n.0, TIEMPO) || en(&n.0, "momento caso vez parte medida modo manera forma lado final principio favor cambio través altura fin función relación respecto partir menudo razón hora casa calle trabajo oficina ciudad país parte vuelta mano pie máximo mínimo cien"))) || self.es(k, "todo nada") && self.x.palabra(k + 1)
    }
    /// La preposición buena viene después: «depende en gran medida de ti».
    pub(super) fn luego(&self, k: usize, bien: &str) -> bool {
        (k..k + 9).take_while(|q| self.x.palabra(*q)).any(|q| self.t(q) == bien || bien == "de" && self.t(q) == "del" || bien == "a" && self.t(q) == "al" || self.es(q, "que cuando"))
    }
    /// Cambia una preposición por otra, con su artículo: «al» por «del», «de el» no.
    pub(super) fn prep(&self, firme: bool, j: usize, bien: &str, msg: String) {
        let el = self.x.f.get(j + 1).is_some_and(|f| f.txt == "el");
        let (w, b) = (self.t(j), bien);
        let junta = matches!(w, "al" | "del");
        // «Las cosas a las que se ha renunciado con la reforma»: la que lleva ya está delante. «No se puede comparar del todo».
        if (0..j).any(|k| (self.es(k, bien) && self.es(k + 1, "el la los las lo") || bien == "a" && self.es(k, "al") || bien == "de" && self.es(k, "del")) && (self.es(k + 1, "que cual") || self.es(k + 2, "que cual cuales")) || self.es(k, bien) && self.es(k + 1, "quien quienes")) || self.es(j, "del") && self.es(j + 1, "todo") {
            return;
        }
        let (fin, b) = match (b, junta || el) {
            ("a", true) => (j + 1 + usize::from(el), "al".to_string()),
            ("de", true) => (j + 1 + usize::from(el), "del".to_string()),
            (x, true) if junta => (j + 1, format!("{x} el")),
            (x, _) => (j + 1, x.to_string()),
        };
        self.pon(firme, j, fin, PATRON_GRAMATICA, msg, &[&b]);
    }
    pub(super) fn mala(&self, j: usize, mal: &str) -> bool {
        self.es(j, mal) || self.es(j, "al") && en("a", mal) || self.es(j, "del") && en("de", mal)
    }

    fn rige(&self, i: usize) {
        if !self.lee(i).iter().any(|(_, e)| e.starts_with('V')) || self.es(i, "ve enfrente") {
            return;
        }
        let nombre = self.nombre(i).is_some() || self.lee(i).iter().any(|(_, e)| e.starts_with("AQ"));
        if nombre && i > 0 && (self.es(i - 1, "el un mi tu su del al este ese") || self.x.f[i].txt != self.t(i)) {
            return;
        }
        let conjugado = self.es_verbo(i) || !self.verbos(i).is_empty() && (!nombre || i == 0 || self.es(i - 1, "no me te se nos os yo tú ya siempre")) || self.es_infinitivo(i) && !nombre || self.es_gerundio(i) || self.participio(i) && i > 0 && self.lee(i - 1).iter().any(|(l, _)| l == "haber");
        if !conjugado {
            return;
        }
        let (w, j) = (self.t(i), i + 1);
        let v = |l: &str| self.lee(i).iter().any(|(x, e)| e.starts_with('V') && en(x, l));
        let inf = |k: usize| self.es_infinitivo(k) && !self.lee(k).iter().any(|(_, e)| e.starts_with('N'));
        let msg = |b: &str| format!("Aquí va «{b}»: «{w} {b}».");
        let k = j + 1 + usize::from(self.es(j + 1, "no"));
        if inf(k) {
            for (l, pron, mal, bien) in INFINITIVO {
                if self.es(j, mal) && v(l) && (!pron || self.pronominal(i)) {
                    return self.prep(true, j, bien, msg(bien));
                }
            }
            // «Quiero a comprar una bicicleta».
            if self.es(j, "a") && self.es_verbo(i) && v("querer poder intentar conseguir lograr soler desear") && !(i > 0 && self.es(i - 1, "te lo la los las le les nos os me se")) && !self.participio(i) {
                return self.pon(true, i, j + 1, PATRON_GRAMATICA, "Este verbo no lleva «a» delante del infinitivo.", &[w]);
            }
        }
        if inf(j) && self.x.f[j].sep {
            for (l, pron, bien) in FALTA {
                let presente = l != &"tratar acabar" || self.verbos(i).iter().any(|v| matches!(v.tiempo, 'P' | 'I' | 'F')) && !self.participio(i) && !(i > 0 && self.es(i - 1, "se"));
                let impersonal = *pron && (1..3).any(|d| i >= d && self.es(i - d, "se"));
                if v(l) && presente && !impersonal && !self.participio(i) && (!pron || self.pronominal(i)) && !(self.nombre(i).is_some() && !self.es_verbo(i) && i > 0 && !self.es(i - 1, "yo no")) {
                    return self.pon(true, i, j, PATRON_GRAMATICA, format!("Aquí falta «{bien}»."), &[&format!("{w} {bien}")]);
                }
            }
            // «Voy comprar el pan».
            if self.es(i, "voy vas va vamos vais van iba ibas íbamos iban") {
                return self.pon(true, i, j, PATRON_GRAMATICA, "Delante del infinitivo falta «a».", &[&format!("{w} a")]);
            }
        }
        if self.cosa(j + 1) || self.mala(j, "al del") && self.nombre(j + 1).is_some() {
            for (l, pron, mal, bien) in NOMBRE {
                let trata = l != &"tratar" || i > 0 && self.nombre(i - 1).is_some_and(|n| en(&n.0, "película libro novela obra cuento historia serie documental canción charla artículo texto conferencia curso"));
                if trata && self.mala(j, mal) && v(l) && (!pron || self.pronominal(i)) && !self.es(i, "trato casa casas depende") | (self.t(i) == "depende") && !self.plazo(j + 1) && !self.luego(j + 1, bien) {
                    return self.prep(true, j, bien, msg(bien));
                }
            }
            if self.es(j, "a") && v("pensar") && self.es(j + 1, "ti mí él ella ellos ellas usted vosotros") {
                return self.prep(true, j, "en", msg("en"));
            }
        }
        // «Ayer visité mi abuela» ya lo ve el régimen; «nos vemos en las ocho» no.
        if self.es(j, "en") && self.es(j + 1, "las") && self.es(j + 2, "dos tres cuatro cinco seis siete ocho nueve diez once doce") && v("ver quedar llegar salir empezar terminar venir levantar acostar abrir cerrar") && (self.x.acaba(j + 3) || self.es(j + 3, "en de y")) && self.nombre(j + 3).is_none() {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, "La hora va con «a».", &["a"]);
        }
        // «Es una pena de que no vengas».
        if self.es(i, "es fue sería") && self.es(j, "una") && self.es(j + 1, "pena lástima suerte vergüenza alegría") && self.es(j + 2, "de") && self.es(j + 3, "que") {
            self.pon(true, j + 2, j + 4, DEQUE, "Aquí sobra «de».", &["que"]);
        }
    }

    fn adjetivo_rige(&self, i: usize) {
        let j = i + 1;
        if !self.es(j, "a en de con al del") || i == 0 {
            return;
        }
        // «Tengo ganas a verte».
        if self.es(i, "ganas intención necesidad oportunidad") && self.es(j, "a en") && self.es_infinitivo(j + 1) && self.nombre(j + 1).is_none() && (1..4).any(|d| d <= i && self.lema(i - d, "tener dar sentir haber")) {
            return self.prep(true, j, "de", format!("Aquí va «de»: «{} de».", self.t(i)));
        }
        let ser = |k: usize| self.lema(k, "ser estar parecer sentir");
        let q = if self.es(i - 1, GRADO) || self.es(i - 1, "ya no") { i.wrapping_sub(2) } else { i - 1 };
        if q >= i || !ser(q) {
            return;
        }
        for (l, mal, bien) in ADJETIVOS {
            if self.mala(j, mal) && self.adjetivos(i).iter().any(|a| en(&a.0, l)) || self.mala(j, mal) && self.es(i, "acostumbrado acostumbrada acostumbrados acostumbradas parecido parecida parecidos parecidas dispuesto dispuesta dispuestos dispuestas") && self.lee(i).iter().any(|(x, _)| en(x, "acostumbrar parecer disponer")) && l.starts_with(&self.t(i)[..6]) {
                let inf = self.es_infinitivo(j + 1);
                if !(inf || self.cosa(j + 1) || self.mala(j, "al del")) || self.plazo(j + 1) || self.luego(j + 1, bien) || !inf && l.starts_with("dispuesto") {
                    return;
                }
                let duda = l.starts_with("aficionado") && self.es(j, "de del");
                return self.prep(!duda, j, bien, format!("Aquí va «{bien}»: «{} {bien}».", self.t(i)));
            }
        }
        // «Es muy difícil de aprender chino»: con lo aprendido detrás, sobra «de».
        if self.es(i, "difícil fácil imposible") && self.es(j, "de") && self.es_infinitivo(j + 1) && self.es(q, "es era fue será") && (q == 0 || self.x.abre(q)) && (self.determinante(j + 2).is_some() && self.nombre(j + 3).is_some() || self.nombre(j + 2).is_some() && self.x.acaba(j + 3)) {
            self.pon(false, i, j + 1, PATRON_GRAMATICA, "Aquí sobra «de».", &[self.t(i)]);
        }
    }

    /// «Una nuevo casa», «los mismo zapatos», «el última vez».
    fn delante(&self, i: usize) {
        if i < 2 || self.x.f[i].txt != self.t(i) || self.x.f[i - 1].txt != self.t(i - 1) || !self.x.f[i].sep || !self.x.llana(i) || en(self.t(i), A_TONICA) || en(self.t(i), AMBOS) {
            return;
        }
        let Some((_, g, n)) = self.nombre(i).filter(|x| x.1 != 'C' && x.2 != 'N') else { return };
        if !self.x.c(i).is_some_and(|c| c.tiene("N") && c.verbo < 2 && !c.tiene("A")) || !self.adjetivos(i).is_empty() && !self.x.c(i).is_some_and(|c| c.solo(&["N"])) || self.es(i, "violín trompeta guitarra batería saxo saxofón") {
            return;
        }
        let a = i - 1;
        let w = self.t(a);
        let Some((lema, clase, ag, an)) = self.lee(a).iter().filter(|(l, e)| (e.starts_with("AQ") || e.starts_with("AO") || e.starts_with("VMP")) && en(l, DELANTE)).find_map(|(l, e)| genero_numero(e).map(|(g, n)| (l.clone(), &e[..2], g, n))) else { return };
        // «La última muestra el camino», «un buenos días».
        if en(&lema, "último primero segundo tercero cuarto quinto mismo único") && self.verbos(i).iter().any(|v| v.persona == '3') && !self.es(a, "primer tercer") || self.es(a, "buenos buenas") && self.es(i, "días tardes noches") {
            return;
        }
        let Some((dg, dn)) = self.determinante(a - 1).or_else(|| self.cuantia(a - 1)) else { return };
        if ag == 'C' || a > 1 && self.es(a - 2, "lo") || self.es(a - 1, "lo") {
            return;
        }
        let bien_a = ag == g && an == n;
        let bien_d = (dg == g || dg == 'C') && dn == n;
        // La forma que concuerda, corta delante de un masculino.
        let forma = || -> Option<String> {
            let corto = [("buen", "bueno"), ("mal", "malo"), ("primer", "primero"), ("tercer", "tercero")].iter().find(|x| w == x.0 || w.trim_end_matches('s').trim_end_matches(['o', 'a']) == x.0);
            if let Some((c, _)) = corto {
                return Some(match (g, n) { ('M', 'S') => c.to_string(), ('F', 'S') => format!("{c}a"), ('F', _) => format!("{c}as"), _ => format!("{c}os") });
            }
            self.declina(a, &lema, clase, g, n)
        };
        let fila = || {
            let d = self.t(a - 1);
            if self.es(a - 1, "mi tu su mis tus sus") {
                return Some(format!("{}{}", d.trim_end_matches('s'), if n == 'P' { "s" } else { "" }));
            }
            let col = usize::from(g == 'F') + 2 * usize::from(n == 'P');
            DET[..10].iter().find(|f| f.contains(&d)).map(|f| f[col].to_string()).filter(|x| !x.is_empty())
        };
        let msg = format!("No concuerda con «{}».", self.t(i));
        match (bien_a, bien_d) {
            (true, false) => {
                if let Some(b) = fila() {
                    self.pon(true, a - 1, a, ARTICULO, msg, &[&b]);
                }
            }
            (false, true) => {
                if let Some(b) = forma() {
                    self.pon(true, a, i, ADJETIVO, msg, &[&b]);
                }
            }
            (false, false) if n == dn && n == an => {
                if let (Some(d), Some(b)) = (fila(), forma()) {
                    self.pon(true, a - 1, i, ARTICULO, msg, &[&format!("{d} {b}")]);
                }
            }
            _ => {}
        }
    }

    /// «Uno de las sillas», «ninguno de mis hermanas».
    fn partitivo(&self, i: usize) {
        const M: &str = "uno alguno ninguno muchos pocos varios algunos";
        const F: &str = "una alguna ninguna muchas pocas varias algunas";
        let j = i + 1;
        if !self.es(j, "de") || i > 0 && (self.es(i - 1, "la el lo los las y") || self.determinante(i - 1).is_some()) {
            return;
        }
        let mio = if self.es(i, M) { 'M' } else if self.es(i, F) { 'F' } else { return };
        if i > 0 && self.nombre(i - 1).is_some() && !self.es_verbo(i - 1) || self.es(j + 1, "unos unas") {
            return;
        }
        let Some((dg, 'P')) = self.determinante(j + 1) else { return };
        let mut k = j + 2;
        if self.nombre(k + 1).is_some() && !self.adjetivos(k).is_empty() || self.es(k, "mejores peores mayores principales grandes") && self.nombre(k + 1).is_some() {
            k += 1;
        }
        let Some((l, g, 'P')) = self.nombre(k) else { return };
        if g == 'C' || dg != 'C' && dg != g || g == mio || en(self.t(k), AMBOS) || en(&l, TIEMPO) || en(&l, "víctima persona figura estrella promesa autoridad personalidad tipo especie clase") {
            return;
        }
        let w = self.t(i);
        let r = w.trim_end_matches('s').trim_end_matches(['o', 'a']);
        let b = format!("{r}{}{}", if g == 'F' { "a" } else { "o" }, if w.ends_with('s') { "s" } else { "" });
        self.pon(!en(&l, PERSONA) || self.es(j + 1, "mis tus sus nuestros nuestras") || g == 'F', i, j, ARTICULO, format!("No concuerda con «{}».", self.t(k)), &[&b]);
    }

    fn cliticos(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        // «Le lo expliqué».
        if self.es(i, "le les") && self.es(j, "lo la los las") && self.es_verbo(j + 1) && self.x.f[j].sep {
            self.pon(true, i, j, LE_LES, "Delante de «lo», «la», «los» y «las» se dice «se».", &["se"]);
        }
        // «Dile a tus padres que vengan».
        if w.ends_with("le") && self.lee(i).iter().any(|(_, e)| e.contains(":PP3CSD00")) && self.es(j, "a") && self.grupo(j + 1).is_some_and(|s| s.numero == 'P' && !s.choca && en(&s.nucleo, PERSONA)) {
            self.pon(true, i, j, LE_LES, "Son varias personas: «les».", &[&format!("{w}s")]);
        }
        // «Los pregunté dónde estaba».
        if self.es(i, "lo la los las") && self.lema(j, "preguntar") && self.es_verbo(j) && (self.es(j + 1, "si dónde cuándo cómo quién qué cuál cuánto cuánta cuántos") || self.es(j + 1, "por") && self.es(j + 2, "qué")) && !(i > 0 && self.es(i - 1, "se me te nos os")) {
            self.pon(true, i, j, LE_LA, "Preguntar algo a alguien: «le» o «les».", &[if self.es(i, "lo la") { "le" } else { "les" }]);
        }
        // «Ella mismo», «nosotros mismo».
        const P: [(&str, &str); 8] = [("él", "mismo"), ("ella", "misma"), ("ellos", "mismos"), ("ellas", "mismas"), ("nosotros", "mismos"), ("nosotras", "mismas"), ("vosotros", "mismos"), ("vosotras", "mismas")];
        if self.es(j, "mismo misma mismos mismas") && let Some((_, b)) = P.iter().find(|p| p.0 == w) && *b != self.t(j) && self.nombre(j + 1).is_none() {
            self.pon(true, j, j + 1, ADJETIVO, format!("No concuerda con «{w}»."), &[b]);
        }
        // «Solo piensas en sí mismo».
        if w == "sí" && self.es(j, "mismo misma") && i > 1 && self.es_verbo(i - 2) && self.es(i - 1, "a en de por para") {
            let v: Vec<Verbo> = (0..i).filter(|k| self.es_verbo(*k)).flat_map(|k| self.verbos(k)).filter(|v| v.modo != 'M').collect();
            let todos = |p: char| !v.is_empty() && v.iter().all(|v| v.persona == p && v.numero == 'S');
            let b = if todos('1') { "mí" } else if todos('2') { "ti" } else { "" };
            self.pon(true, i, j, LE_LES, "Va en la misma persona que el verbo.", &[b]);
        }
        // «Yo gusto el chocolate».
        if w == "yo" && self.es(j, "gusto") && self.determinante(j + 1).is_some() {
            let s = self.determinante(j + 1).is_some_and(|d| d.1 == 'P');
            self.pon(true, i, j + 1, SUJETO, "Lo que gusta es la cosa: «me gusta».", &[if s { "me gustan" } else { "me gusta" }]);
        }
        // «A mí me gustan el queso».
        if self.es(i, "gustan encantan interesan duelen faltan") && i > 0 && self.es(i - 1, "me te le nos os les") {
            let k = j + usize::from(self.es(j, "mucho muchísimo"));
            if self.es(k, "el la mi tu su este esta ese esa") && let Some((_, _, 'S')) = self.nombre(k + 1) && !self.es_verbo(k + 1) && (self.x.acaba(k + 2) && !self.x.f.get(k + 2).is_some_and(|f| f.es(",")) || self.es(k + 2, "de del con") && !self.x.f.iter().any(|f| f.es(",") || f.es("y") || f.es("e"))) && let Some(v) = self.verbos(i).into_iter().find(|v| v.numero == 'P') && let Some(b) = self.conjuga(&v, 'I', 'P', '3', 'S') {
                self.pon(true, i, j, SUJETO, format!("Va con «{}»: en singular.", self.t(k + 1)), &[&b]);
            }
        }
        // «Sois muy parecido», «estamos cansado».
        if self.es(i, "somos sois estamos estáis") {
            let k = j + usize::from(self.es(j, GRADO));
            let ad = self.adjetivos(k);
            if self.x.llana(k) && !self.es(k, "regular genial fatal") && self.nombre(k).is_none() && !ad.is_empty() && ad.iter().all(|a| a.3 == 'S') && !self.lee(k).iter().any(|(_, e)| e.starts_with('R')) && (self.x.acaba(k + 1) || self.es(k + 1, "de con por y para")) {
                let (l, c, g, _) = ad[0].clone();
                if let Some(b) = self.declina(k, &l, c, g, 'P') {
                    self.pon(true, k, k + 1, ADJETIVO, "Son varios: también en plural.", &[&b]);
                }
            }
        }
    }

    fn numeros(&self, i: usize) {
        let (w, j) = (self.t(i), i + 1);
        // «Cuyo hermana», «cuyos calles», «ciertas problemas».
        if let Some(r) = ["cuy", "ciert"].iter().find(|r| w.strip_prefix(**r).is_some_and(|f| en(f, "o a os as"))) && self.x.llana(j) && let Some((_, g, n)) = self.nombre(j).filter(|n| n.1 != 'C' && n.2 != 'N') && self.x.c(j).is_some_and(|c| c.tiene("N") && c.verbo < 2 && !c.tiene("A")) && !en(self.t(j), AMBOS) && !en(self.t(j), A_TONICA) && !(r == &"ciert" && i > 0 && (self.lema(i - 1, "ser") || self.es(i - 1, "lo por"))) {
            let b = format!("{r}{}{}", if g == 'F' { "a" } else { "o" }, if n == 'P' { "s" } else { "" });
            if b != w {
                self.pon(true, i, j, ARTICULO, format!("Concuerda con «{}».", self.t(j)), &[&b]);
            }
        }
        // «Ambos chicas», «muchos agua».
        if self.es(i, "ambos ambas") && self.x.c(j).is_some_and(|c| c.solo(&["N"])) && let Some((_, g, 'P')) = self.nombre(j) && g != 'C' && !en(self.t(j), AMBOS) {
            self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &[if g == 'F' { "ambas" } else { "ambos" }]);
        }
        if self.es(i, "muchos muchas pocos pocas tantos tantas demasiados demasiadas") && self.es(j, "agua dinero gente tiempo paciencia ruido trabajo calor frío hambre sed suerte sueño miedo comida ropa") {
            let r = w.trim_end_matches('s').trim_end_matches(['o', 'a']);
            self.pon(true, i, j, ARTICULO, format!("No concuerda con «{}».", self.t(j)), &[&format!("{r}{}", if self.es(j, "agua gente paciencia hambre sed suerte comida ropa") { "a" } else { "o" })]);
        }
        // «Cien veinte páginas», «ciento personas».
        const MENOS: &str = "uno una un dos tres cuatro cinco seis siete ocho nueve diez once doce trece catorce quince dieciséis diecisiete dieciocho diecinueve veinte veintiuno veintidós veintitrés veinticuatro veinticinco treinta cuarenta cincuenta sesenta setenta ochenta noventa";
        if w == "cien" && self.es(j, MENOS) && self.x.f[j].sep {
            self.pon(true, i, j, ORDINAL, "Seguido de otro número se dice «ciento».", &["ciento"]);
        }
        if w == "ciento" && self.x.c(j).is_some_and(|c| c.solo(&["N"])) && self.nombre(j).is_some_and(|n| n.2 == 'P') {
            self.pon(true, i, j, ORDINAL, "Delante del nombre se dice «cien».", &["cien"]);
        }
        // «Más alta como yo».
        let q = i + 2;
        if self.es(i, "más menos") && self.es(q, "como") && (!self.adjetivos(j).is_empty() || self.lee(j).iter().any(|(_, e)| e.starts_with('R'))) || self.es(i + 1, "mayor menor mejor peor") && self.es(q, "como") && !self.es(i, "el la los las lo") {
            let pron = self.es(q + 1, "yo tú él ella ellos ellas nosotros vosotros usted antes nunca siempre");
            let f = if pron { Some(q + 2) } else { self.grupo(q + 1).filter(|s| !s.compl).map(|s| s.fin) };
            if f.is_some_and(|f| self.x.acaba(f)) {
                self.pon(true, q, q + 1, PATRON_GRAMATICA, "Lo que se compara va con «que».", &["que"]);
            }
        }
    }

    /// «Hay nadie en la oficina», «tengo ninguna duda».
    fn negacion(&self, i: usize) {
        let j = i + 1;
        if !self.es(j, "nadie nada ningún ninguna ninguno") || self.es(i, "hace hacía") || !self.es_verbo(i) || self.pregunta() || self.lema(i, "ser") || self.es(j + 1, "menos más que y") {
            return;
        }
        let mut a = i;
        while a > 0 && self.es(a - 1, "me te se le nos os les lo la los las") {
            a -= 1;
        }
        let sujeto = a > 0 && self.es(a - 1, "yo aquí allí ahí ayer hoy") && a == 1;
        if !(a == 0 || sujeto || self.es(a - 1, "pero") && !self.x.f[..a].iter().any(|f| en(&f.txt.to_lowercase(), "no ni sin nunca"))) {
            return;
        }
        let trozo = self.x.b[a..=i].join(" ");
        self.pon(self.es(i, "hay había tengo tenía tenemos tiene tienen conozco veo sé"), a, j, PATRON_GRAMATICA, "Con la palabra negativa detrás, el verbo lleva «no».", &[&format!("no {trozo}")]);
    }

    fn otras(&self, i: usize) {
        let j = i + 1;
        // «Quien vinieron ayer se fueron pronto».
        if self.es(i, "quien") && self.x.abre(i) && self.es_verbo(j) && self.verbos(j).iter().filter(|v| v.modo != 'M').all(|v| v.persona == '3' && v.numero == 'P') {
            self.pon(true, i, j, ARTICULO, "Se refiere a varios: «quienes».", &["quienes"]);
        }
        // «Estoy de acuerdo que hay que cambiarlo».
        if self.es(i, "acuerdo") && i > 1 && self.es(i - 1, "de") && self.lema(i - 2, "estar") && self.es(j, "que") {
            self.pon(true, j, j + 1, DEQUE, "Se está de acuerdo «en» algo: «en que».", &["en que"]);
        }
    }

    fn modo(&self, i: usize) {
        let j = i + 1;
        // «Hasta que no terminas los deberes, no sales».
        if self.es(i, "hasta") && self.x.abre(i) && self.es(j, "que") && self.es(j + 1, "no") && let Some(k) = self.verbo_de(j + 2) && self.verbos(k).iter().all(|v| v.tiempo == 'P' && v.persona != '3') && self.x.f.iter().any(|f| f.es(",")) {
            self.a_subjuntivo(true, k, false, "P", "Si aún no ha pasado, aquí va el subjuntivo.");
        }
        // «Me alegro de que estás bien», «tengo miedo de que se cae».
        if self.es(i, "de") && self.es(j, "que") && i > 1 && (self.lema(i - 1, "alegrar") && self.pronominal(i - 1) || self.es(i - 1, "miedo ganas") && self.lema(i - 2, "tener dar")) && let Some(k) = self.verbo_de(j + 1) {
            let v = if self.lema(i - 1, "alegrar") { i - 1 } else { i - 2 };
            let pasado = self.verbos(v).iter().all(|v| matches!(v.tiempo, 'I' | 'S'));
            self.a_subjuntivo(!self.es(i - 1, "alegro") || !self.verbos(k).iter().any(|v| v.tiempo == 'S'), k, pasado, "PF", "Aquí el verbo va en subjuntivo.");
        }
        // «Busco a alguien que sabe cocinar».
        if self.es(i, "alguien") && self.es(j, "que") && i > 0 && (self.lema(i - 1, "buscar necesitar") || i > 1 && self.lema(i - 2, "buscar necesitar")) && let Some(k) = self.verbo_de(j + 1) {
            self.a_subjuntivo(false, k, false, "PF", "Si no se sabe quién es, va en subjuntivo.");
        }
        // «Creo que tenga razón».
        if self.es(i, "creo pienso sé supongo creemos") && self.es(j, "que") && (i == 0 || i == 1 && self.es(0, "yo")) && !self.pregunta() && let Some(k) = self.verbo_de(j + 1) {
            let v = self.verbos(k);
            if !self.es(k, "aveces") && v.iter().all(|v| v.modo != 'I') && let Some(v) = v.iter().find(|v| v.modo == 'S' && v.tiempo == 'P' && v.persona == '3').or(v.iter().find(|v| v.modo == 'S' && v.tiempo == 'P')) && let Some(b) = self.conjuga(v, 'I', 'P', v.persona, v.numero) {
                self.pon(true, k, k + 1, MODO, format!("Detrás de «{} que», el verbo no va en subjuntivo.", self.t(i)), &[&b]);
            }
        }
        // «La semana que viene fuimos a Roma».
        if self.es(i, "semana mes año lunes martes miércoles jueves viernes sábado domingo") && self.es(j, "que") && self.es(j + 1, "viene") {
            let k = self.salta(j + 2 + usize::from(self.x.f.get(j + 2).is_some_and(|f| f.es(","))));
            if self.es_verbo(k) {
                let v = self.verbos(k);
                if v.iter().all(|v| v.tiempo == 'S' && v.modo == 'I') && let Some(v) = v.iter().find(|v| v.lema == "ir").or(v.first()) && let Some(b) = self.conjuga(v, 'I', 'F', v.persona, v.numero) {
                    self.pon(true, k, k + 1, MODO, "Con algo que está por venir, el verbo no va en pasado.", &[&b]);
                }
            }
        }
    }
}
