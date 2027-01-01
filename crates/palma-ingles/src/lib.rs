//! El inglés de Palma. Revisa Harper (Automattic, Apache-2.0); aquí se decide qué se enseña de lo que encuentra y se le da la forma
//! de los avisos de Palma. Va en un módulo aparte porque pesa: solo se carga cuando aparece un texto en inglés.
use harper_core::linting::{Lint, LintGroup, LintKind, Suggestion};
use harper_core::parsers::{Parser, PlainEnglish};
use harper_core::spell::FstDictionary;
use harper_core::{Dialect, Document, Token, TokenKind, remove_overlaps_map};
use palma_core::texto_ingles::{HUECO, acaba_frase};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

pub mod cambios;
pub mod hondo;
mod informal;
mod reglas;
pub mod sinonimos;

/// Los grupos de los ajustes (sus títulos están en `palma-core/src/avisos.rs`) y cómo se pinta cada uno.
const GRUPOS: [(&str, &str); 6] = [("en-ortografia", "ortografia"), ("en-confusiones", "confusiones"), ("en-gramatica", "gramatica"), ("en-signos", "puntuacion"), ("en-mayuscula", "puntuacion"), ("en-estilo", "gramatica")];

/// Reglas de Harper que discuten una costumbre, no un error: van con el estilo.
const DE_ESTILO: &str = "UseEllipsisCharacter EllipsisLength NumericRangeEnDash Dashes OxfordComma NoOxfordComma LongSentences AvoidCurses OkToOkay ExpandTimeShorthands CurrencyPlacement ForYourInformation Excellent SpelledNumbers BoringWords HaveTakeALook AvoidContractions UseTitleCase Gotta PluralDecades DiscourseMarkers QuoteSpacing PreferIse HopHope UpdatePlaceNames UnclosedQuotes DisjointPrefixes CompoundNouns ExpandMemoryShorthands MissingPreposition MergeWords AsSoonAsPossible WrongNegative Tradeoff NoFrenchSpaces Gonna Wanna IDontKnow InMyOpinion ByTheWay ToBeHonest OhMyGod YeaToYeah YehToYeah VeryUnique SubjunctiveWasToWere FillerWords";

/// Reglas de Harper que, medidas en textos corregidos por personas, se equivocan más de lo que aciertan, o que ya hace mejor LanguageTool.
const APAGADAS: &str = "MassNouns NounVerbConfusion MissingTo OneOfTheSingular QuantifierNeedsOf PossessiveYour InflectedVerbAfterTo LetsConfusion RedundantThat QuiteQuiet WhomSubjectOfVerb HowTo Damages BuiltIn TheirToThere ModalBeAdjective FindOut HelloGreeting NeedToNoun GoodAt DoToDueTo ProgressiveNeedsBe HereAreACollection PronounContraction AdjectiveDoubleDegree ThereIsAgreement TheyToThem LookingForwardTo EnMasse Overall ThatThan HyphenateNumberDay AWhile ThatWhich";

/// Lo que dice la tarjeta de las reglas más corrientes, más corto y más claro que lo que dice Harper.
const MENSAJES: &[(&str, &str)] = &[
    ("AnA", "Use “a” before a consonant sound and “an” before a vowel sound."),
    ("CapitalizePersonalPronouns", "The pronoun “I” is always a capital letter."),
    ("SentenceCapitalization", "A sentence starts with a capital letter."),
    ("PronounVerbAgreement", "The verb does not agree with its subject."),
    ("ItsPossessive", "The possessive is “its”, with no apostrophe; “it’s” means “it is” or “it has”."),
    ("ItsContraction", "“It is” and “it has” shorten to “it’s”, with an apostrophe; “its” is the possessive."),
    ("ModalOf", "After “could”, “would” or “should” comes “have”, not “of”."),
    ("RepeatedWords", "This word is repeated."),
    ("Spaces", "There are too many spaces."),
    ("ThenThan", "Comparisons take “than”; “then” is about time."),
    ("PossessiveYour", "The possessive is “your”; “you’re” means “you are”."),
    ("ThereToTheir", "The possessive is “their”; “there” is about a place."),
    ("TheirToThere", "This should be “there”; “their” means “belonging to them”."),
    ("OrthographicConsistency", "Check the capital letters in this word."),
    ("Months", "Months start with a capital letter."),
];

/// Palabras corrientes, o bien escritas, que el diccionario de Harper no trae.
const BUENAS: &str = "copywriting copywriter copywriters savannah savannahs etc lol btw url urls xls pdf mins unix fulfilled fulfilling dreamed preorder preorders circularisation islamist islamists luv thanx cashout signoff omg idk imo afaik asap faq faqs wifi emoji emojis selfie selfies podcast podcasts blog blogs vlog admin admins login logout signup popup popups dropdown smartphone smartphones app apps ebook ebooks covid pls plz tho cuz ur dvd dvds atm atms gif gifs meme memes hella uncomfy strawman legit imma ppl hrs tbh ngl fyi tldr noob noobs nerf nerfed vibe vibes combo combos vs eg ie nd rd th";

const SALTO: u32 = 1 << 31;
/// Letras de texto que se recuerdan de una revisión a otra. Lo de la última se guarda siempre, por larga que sea.
const TOPE: usize = 400_000;

/// Lee como Harper, pero deja sin mirar lo que Palma ha tapado: código, direcciones, enlaces.
struct Lee;
impl Parser for Lee {
    fn parse(&self, source: &[char]) -> Vec<Token> {
        let mut o = PlainEnglish.parse(source);
        for t in &mut o {
            if source[t.span.start..t.span.end].iter().any(|c| HUECO.contains(c)) {
                t.kind = TokenKind::Unlintable;
            }
        }
        o
    }
}

/// Un aviso, con las posiciones en letras del trozo.
#[derive(Clone)]
pub struct Aviso {
    pub ini: usize,
    pub fin: usize,
    pub regla: String,
    pub clase: &'static str,
    pub mensaje: String,
    pub propuestas: Vec<String>,
    /// Las otras reglas que dicen lo mismo de lo mismo: se apagan con ella.
    pub tambien: Vec<String>,
}

impl Aviso {
    fn toca(&self, x: &Aviso) -> bool {
        self.ini < x.fin && x.ini < self.fin
    }

    /// Si `x`, de otra regla, dejaría el texto igual que este: «would of» → «would have» y «of» → «have».
    fn repite(&self, x: &Aviso, l: &[char]) -> bool {
        let (ini, fin) = (self.ini.min(x.ini), self.fin.max(x.fin));
        let queda = |a: &Aviso| a.propuestas.first().map(|p| l[ini..a.ini].iter().copied().chain(p.chars()).chain(l[a.fin..fin].iter().copied()).collect::<String>());
        let aparte = [&self.regla, "en:SpellCheck", "en:SentenceCapitalization"].contains(&x.regla.as_str()) || self.tambien.contains(&x.regla);
        self.toca(x) && !aparte && queda(self).is_some() && queda(self) == queda(x)
    }
}

#[wasm_bindgen]
pub struct Ingles {
    grupo: LintGroup,
    /// Las reglas de LanguageTool, que llegan aparte.
    reglas: Option<reglas::Reglas>,
    dic: Arc<FstDictionary>,
    /// Las palabras que más se escriben (`datos/idiomas/corrientes.py`).
    corrientes: HashSet<&'static str>,
    dialecto: Dialect,
    apagadas: HashSet<String>,
    /// Lo ya revisado, con la vuelta en que se usó por última vez.
    ya: HashMap<String, (Rc<Vec<Aviso>>, u32)>,
    guardado: usize,
    vuelta: u32,
    /// Las frases que esperan al modelo, cada una con el trozo del que sale.
    hondas: Vec<(usize, hondo::Frase)>,
    trozos: Vec<Trozo>,
    /// Solo cuando alguien pide un sinónimo.
    sinonimos: Option<sinonimos::Sinonimos>,
}

/// Un trozo de texto que se está revisando a fondo.
struct Trozo {
    letras: Vec<char>,
    sitios: Vec<u32>,
    avisos: Rc<Vec<Aviso>>,
}

fn grupo_de(regla: &str, k: LintKind) -> &'static str {
    use LintKind::*;
    if regla == "SentenceCapitalization" {
        return "en-mayuscula";
    }
    if DE_ESTILO.split(' ').any(|x| x == regla) {
        return "en-estilo";
    }
    match k {
        Spelling | Typo | BoundaryError => "en-ortografia",
        Eggcorn | Malapropism | WordChoice => "en-confusiones",
        Punctuation | Capitalization | Formatting | Repetition => "en-signos",
        Enhancement | Readability | Redundancy | Regionalism | Style => "en-estilo",
        _ => "en-gramatica",
    }
}

fn dialecto(d: &str) -> Dialect {
    match d {
        "US" => Dialect::American,
        "CA" => Dialect::Canadian,
        "AU" => Dialect::Australian,
        "IN" => Dialect::Indian,
        _ => Dialect::British,
    }
}

fn nombre(d: Dialect) -> &'static str {
    match d {
        Dialect::American => "American",
        Dialect::Canadian => "Canadian",
        Dialect::Australian => "Australian",
        Dialect::Indian => "Indian",
        Dialect::British => "British",
    }
}

fn motor(dic: &Arc<FstDictionary>, d: Dialect) -> LintGroup {
    let mut g = LintGroup::new_curated(dic.clone(), d);
    g.config.fill_with_curated();
    for r in APAGADAS.split(' ') {
        g.config.set_rule_enabled(r, false);
    }
    g
}

#[wasm_bindgen]
impl Ingles {
    /// `d`: GB, US, CA, AU o IN.
    #[wasm_bindgen(constructor)]
    pub fn nuevo(d: &str) -> Ingles {
        let dic = FstDictionary::curated();
        let dialecto = dialecto(d);
        Ingles { grupo: motor(&dic, dialecto), reglas: None, dic, corrientes: include_str!("corrientes.txt").lines().collect(), dialecto, apagadas: HashSet::new(), ya: HashMap::new(), guardado: 0, vuelta: 0, hondas: vec![], trozos: vec![], sinonimos: None }
    }

    /// `datos`: el contenido de `languagetool-en.dat`. Si no se puede leer, el inglés sigue sin él y lo dice.
    pub fn completa(&mut self, datos: &[u8]) -> Result<(), String> {
        self.reglas = Some(reglas::Reglas(palma_core::patrones::Patrones::lee(datos)?));
        self.ya.clear();
        self.guardado = 0;
        Ok(())
    }

    /// `apagadas`: grupos («en-estilo») y reglas sueltas («en:AnA»), una por línea.
    pub fn ajusta(&mut self, apagadas: &str, d: &str) {
        let x: HashSet<String> = apagadas.lines().map(String::from).collect();
        let d = dialecto(d);
        if x == self.apagadas && d == self.dialecto {
            return;
        }
        // Se parte siempre de lo que Harper trae encendido.
        self.grupo = motor(&self.dic, d);
        for r in x.iter().filter_map(|r| r.strip_prefix("en:")) {
            self.grupo.config.set_rule_enabled(r, false);
        }
        if x.contains("en-estilo") {
            for r in DE_ESTILO.split(' ') {
                self.grupo.config.set_rule_enabled(r, false);
            }
        }
        (self.apagadas, self.dialecto) = (x, d);
        self.ya.clear();
        self.guardado = 0;
    }

    /// Se llama al acabar con todos los trozos de un texto: si hay demasiado guardado, se olvida lo que ese texto no ha usado.
    pub fn acaba(&mut self) {
        if self.guardado > TOPE {
            let v = self.vuelta;
            self.ya.retain(|_, x| x.1 == v);
            self.guardado = self.ya.keys().map(String::len).sum();
        }
        self.vuelta = self.vuelta.wrapping_add(1);
    }

    /// Los avisos de un trozo, en el mismo JSON que los de Palma y con las posiciones del texto original.
    /// `buenas`: palabras que se dan por buenas, una por línea.
    pub fn revisa(&mut self, texto: &str, sitios: &[u32], buenas: &str) -> String {
        let l: Vec<char> = texto.chars().collect();
        let v = self.mira(texto, &l, buenas);
        json(v.iter(), &l, sitios)
    }

    /// `grupos`: el contenido de `sinonimos-en.txt`. Solo hace falta para `sinonimos`.
    pub fn tesauro(&mut self, grupos: String) {
        self.sinonimos = Some(sinonimos::Sinonimos::lee(grupos));
    }

    /// Los sinónimos de la palabra que hay en `sitio`, en la forma que pide la frase, con el mismo JSON que los españoles.
    pub fn sinonimos(&self, texto: &str, sitios: &[u32], sitio: u32) -> Option<String> {
        self.sinonimos_json(texto, sitios, sitio)
    }

    /// Empieza una revisión a fondo.
    pub fn hondo_empieza(&mut self) {
        self.hondas.clear();
        self.trozos.clear();
    }

    /// Prepara para el modelo las frases de un trozo, con los mismos datos que `revisa`.
    pub fn hondo_prepara(&mut self, texto: &str, sitios: &[u32], buenas: &str) {
        let l: Vec<char> = texto.chars().collect();
        let avisos = self.mira(texto, &l, buenas);
        if let Some(r) = &self.reglas {
            let buenas = buenas.lines().map(str::to_lowercase).collect();
            let k = self.trozos.len();
            self.hondas.extend(hondo::frases(&l, &r.0, &avisos, &buenas).into_iter().map(|f| (k, f)));
            self.trozos.push(Trozo { letras: l, sitios: sitios.to_vec(), avisos });
        }
    }

    /// Las frases que esperan, una por línea, con las palabras separadas por un espacio.
    pub fn frases_hondas(&self) -> String {
        self.hondas.iter().map(|x| x.1.palabras.join(" ")).collect::<Vec<_>>().join("\n")
    }

    /// Lo que se saca de la respuesta del modelo a la frase `i`, en el mismo JSON que `revisa`.
    pub fn avisos_hondos(&self, i: usize, respuesta: &[f32]) -> String {
        let v = self.hondos(i, respuesta, hondo::SEGURO);
        self.hondas.get(i).map_or("[]".into(), |(k, _)| json(v.iter().map(|x| &x.0), &self.trozos[*k].letras, &self.trozos[*k].sitios))
    }
}

impl Ingles {
    /// Los avisos del modelo que no repiten los demás ni son de una regla apagada, con lo seguro que está.
    pub fn hondos(&self, i: usize, respuesta: &[f32], seguro: f32) -> Vec<(Aviso, f32)> {
        let (Some((k, f)), Some(r)) = (self.hondas.get(i), &self.reglas) else { return vec![] };
        let t = &self.trozos[*k];
        let mut v = hondo::avisos(&r.0, &self.corrientes, &t.letras, f, respuesta, seguro, |w| hondo::cerca(w, &self.corrientes));
        v.retain(|(a, _)| !t.avisos.iter().any(|b| a.toca(b)) && !self.apagadas.contains(&a.regla) && !hondo::REGLAS.iter().any(|r| r.0 == a.regla && self.apagadas.contains(r.1)));
        v
    }

    /// El diccionario de LanguageTool, si está.
    pub fn patrones(&self) -> Option<&palma_core::patrones::Patrones> {
        self.reglas.as_ref().map(|r| &r.0)
    }
    pub fn corrientes(&self) -> &HashSet<&'static str> {
        &self.corrientes
    }

    /// Una cifra que se ha colado en una palabra: «proble4m».
    fn cifras(&self, l: &[char]) -> Vec<Aviso> {
        let mut o = vec![];
        let mut i = 0;
        while i < l.len() {
            let f = l[i..].iter().position(|c| !c.is_alphanumeric()).map_or(l.len(), |x| i + x);
            if f - i > 5 && l[i..f].iter().any(char::is_ascii_digit) {
                let mut p: Vec<String> = palma_core::texto::sin_cifra(&l[i..f].iter().collect::<String>()).into_iter().filter(|w| self.corrientes.contains(w.to_lowercase().as_str())).collect();
                p.truncate(3);
                if !p.is_empty() {
                    o.push(Aviso { ini: i, fin: f, regla: "en:SpellCheck".into(), clase: "ortografia", mensaje: "A digit has slipped into this word.".into(), propuestas: p, tambien: vec![] });
                }
            }
            i = f + 1;
        }
        o
    }

    pub fn mira(&mut self, texto: &str, l: &[char], buenas: &str) -> Rc<Vec<Aviso>> {
        let clave = format!("{buenas}\u{0}{texto}");
        if let Some(v) = self.ya.get_mut(&clave) {
            v.1 = self.vuelta;
            return v.0.clone();
        }
        let doc = Document::new(texto, &Lee, &self.dic);
        let mut por = self.grupo.organized_lints(&doc);
        let buenas: HashSet<String> = buenas.lines().map(str::to_lowercase).collect();
        // Lo que se deja partir en dos palabras inglesas, como «setlist», suele ser una compuesta que el diccionario no trae.
        let compuestas: HashSet<usize> = por.get("SplitWords").into_iter().flatten().map(|x| x.span.start).collect();
        // Entre las propuestas que quedan igual de cerca, primero las palabras corrientes.
        for x in por.get_mut("SpellCheck").into_iter().flatten() {
            let w = l[x.span.start..x.span.end].to_vec();
            x.suggestions.sort_by_cached_key(|s| match s {
                Suggestion::ReplaceWith(p) => distancia(&w, p) * 2 + usize::from(!corriente(p, &self.corrientes) && !variante(&w, p)) * 3,
                _ => usize::MAX,
            });
            if imposible(&w) && !matches!(x.suggestions.first(), Some(Suggestion::ReplaceWith(p)) if distancia(&w, p) <= 2) {
                x.suggestions.clear();
            }
        }
        // Palabras que el diccionario de LanguageTool sí trae: «histones», «clinicals».
        let conoce = |w: &str| self.reglas.as_ref().is_some_and(|r| r.0.conoce(w) || r.0.conoce(&w.to_lowercase()));
        por.retain(|r, v| {
            v.retain(|x| x.span.start < x.span.end && x.span.end <= l.len() && !self.apagadas.contains(grupo_de(r, x.lint_kind)) && vale(r, x, l, &buenas, &self.corrientes, &conoce) && !(r == "SpellCheck" && compuestas.contains(&x.span.start) && !casi(x, l)));
            !v.is_empty() && !self.apagadas.contains(&format!("en:{r}"))
        });
        remove_overlaps_map(&mut por);
        let d = self.dialecto;
        let mut o: Vec<Aviso> = por.into_iter().flat_map(|(r, v)| v.into_iter().filter_map(move |x| aviso(&r, x, l, d)).collect::<Vec<_>>()).collect();
        if !self.apagadas.contains("en-ortografia") && !self.apagadas.contains("en:SpellCheck") {
            let c = self.cifras(l);
            o.retain(|a| !c.iter().any(|b| a.ini < b.fin && b.ini < a.fin));
            o.extend(c);
        }
        // Tres miradas sobre lo mismo. Donde chocan, primero la que más sabe de ese sitio.
        let suyas = informal::mira(l, &self.apagadas, |w| self.corrientes.contains(w), |w| buenas.contains(w));
        let lt = self.reglas.as_ref().map_or(vec![], |r| r.mira(l, &self.apagadas, &buenas, &self.corrientes));
        let mut todos: Vec<Aviso> = vec![];
        let (mayusculas, suyas): (Vec<Aviso>, Vec<Aviso>) = suyas.into_iter().partition(|a| a.regla == "en:SentenceCapitalization");
        // La mayúscula del principio va la última: si la primera palabra ya tiene otro arreglo, se le pone a él.
        for a in ordena(suyas, lt, o).chain(mayusculas) {
            // Al ensanchar los que quitan una palabra, dos pueden tocarse.
            if !todos.iter().any(|b| a.toca(b)) {
                todos.push(a);
            } else if a.regla == "en:SentenceCapitalization" && let Some(b) = todos.iter_mut().find(|b| b.ini == a.ini) {
                b.propuestas.iter_mut().for_each(|p| *p = palma_core::letras::mayuscula(p));
            } else if let Some(b) = todos.iter_mut().find(|b| b.repite(&a, l)) {
                b.tambien.push(a.regla);
                b.tambien.extend(a.tambien);
            }
        }
        let mut o = todos;
        o.sort_by_key(|a| (a.ini, a.fin));
        let o = Rc::new(o);
        self.guardado += clave.len();
        self.ya.insert(clave, (o.clone(), self.vuelta));
        o
    }
}

fn ordena(suyas: Vec<Aviso>, lt: Vec<Aviso>, harper: Vec<Aviso>) -> impl Iterator<Item = Aviso> {
    suyas.into_iter().chain(lt).chain(harper)
}

/// Si duda, calla.
fn vale(regla: &str, x: &Lint, l: &[char], buenas: &HashSet<String>, corrientes: &HashSet<&str>, conoce: &dyn Fn(&str) -> bool) -> bool {
    let sigue: String = l[x.span.end..].iter().skip_while(|c| c.is_whitespace()).take_while(|c| c.is_alphanumeric() || "'’".contains(**c)).collect();
    let w = &l[x.span.start..x.span.end];
    if w.iter().any(|c| HUECO.contains(c)) {
        return false;
    }
    let t: String = w.iter().collect();
    if t.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’').any(|p| buenas.contains(&p.to_lowercase())) && matches!(x.lint_kind, LintKind::Spelling | LintKind::Typo) {
        return false;
    }
    match regla {
        // Siglas de verdad como «ok» o «fyi» no compensan «wa → WA» o «na → Na».
        // Con mayúscula ya es un nombre, y cada uno se escribe como quiere: «Dupont», «Mego».
        "OrthographicConsistency" if w.len() < 4 || w[0].is_uppercase() => return false,
        // «Zsa Zsa», «very very».
        "RepeatedWords" if w[0].is_uppercase() && t.split_whitespace().all(|p| p.starts_with(char::is_uppercase)) || t.split_whitespace().all(|p| matches!(p, "very" | "really" | "so" | "bye" | "no" | "ha" | "had" | "that" | "blah" | "far" | "long" | "many")) => return false,
        // «drypoint» y «setlist» existen aunque el diccionario no las traiga. Pegada por error va una palabra muy corriente: «offersthat», «inthe».
        "SplitWords" if matches!(l[x.span.start..x.span.end].iter().collect::<String>().to_lowercase().as_str(), "wassup" | "whatcha" | "gotcha" | "tryna" | "finna") || !x.suggestions.iter().any(|s| matches!(s, Suggestion::ReplaceWith(p) if pegada(p))) => return false,
        "RegularIrregulars" if w[0].is_uppercase() => return false,
        // Solo dentro de un párrafo y detrás de un punto: un renglón, un título o un elemento de una lista pueden empezar en minúscula.
        "SentenceCapitalization" if !acaba_frase(&l[..x.span.start]) => return false,
        // «An SUV», «M&A», «(a)».
        "AnA" if sigue.chars().count() < 2 || sigue.chars().take(2).all(|c| c.is_uppercase() || c.is_ascii_digit()) || t == "A" && x.span.start > 0 && !acaba_frase(&l[..x.span.start]) || l.get(x.span.end).is_some_and(|c| ")-/".contains(*c)) => return false,
        // «(i)», «<i>».
        "CapitalizePersonalPronouns" if x.span.start > 0 && "(<[".contains(l[..x.span.start].iter().rfind(|c| !c.is_whitespace()).copied().unwrap_or(' ')) || l[x.span.end..].iter().find(|c| !c.is_whitespace()).is_some_and(|c| ")>]".contains(*c)) => return false,
        // «It's simple»: al principio casi siempre es «it is».
        "ItsPossessive" if x.span.start == 0 || acaba_frase(&l[..x.span.start]) => return false,
        // «To many people» sí; «in addition to many», no.
        "ToTwoToo" if t == "to" && !matches!(sigue.to_lowercase().as_str(), "many" | "much" | "late" | "early" | "expensive" | "slow" | "fast" | "often" | "hard" | "bad" | "tired" | "small" | "big") || l[..x.span.start].iter().collect::<String>().trim_end().rsplit(' ').next().is_some_and(|p| matches!(p.to_lowercase().as_str(), "addition" | "habitat" | "due" | "opposed" | "them" | "convert" | "set" | "similar" | "available" | "rise" | "led" | "lead" | "leads" | "according" | "thanks" | "back" | "belongs" | "belonged" | "appeal" | "appealed" | "appeals" | "known" | "access" | "next" | "close")) => return false,
        // «Copywriting» es escribir anuncios, no registrar derechos; «savannah», la sabana y no la ciudad.
        _ if t.eq_ignore_ascii_case("copywriting") || t == "savannah" || t == "savannahs" => return false,
        // «Common to many», «known to many».
        "ToTwoToo" if ["common", "known", "familiar", "unique", "important", "available", "useful"].contains(&l[..x.span.start].iter().collect::<String>().to_lowercase().trim_end().rsplit(' ').next().unwrap_or("")) => return false,
        // «Their adhering to…» está bien; «their going to be late», no.
        "TheirToTheyre" if !matches!(sigue.to_lowercase().as_str(), "going" | "gonna" | "not" | "coming" | "trying" | "getting" | "so" | "always" | "still" | "both") => return false,
        // «Axon» no es «ax on».
        "PhrasalVerbAsCompoundNoun" if !x.suggestions.iter().any(|s| matches!(s, Suggestion::ReplaceWith(p) if p.iter().collect::<String>().to_lowercase().split(' ').all(|p| corrientes.contains(p)))) => return false,
        // «The He flux»: el helio no es un pronombre.
        "PronounVerbAgreement" if l[..x.span.start].ends_with(&['H', 'e', ' ']) && x.span.start > 3 && !acaba_frase(&l[..x.span.start - 3]) => return false,
        // «I went there»: no le falta nadie que lo posea.
        "ThereToTheir" if l[..x.span.start].iter().collect::<String>().to_lowercase().trim_end().rsplit(|c: char| !c.is_alphanumeric()).next().is_some_and(|p| "go goes going went gone be been was were is are get got stay stayed live lived sit out up down over in from right back".split(' ').any(|y| y == p)) => return false,
        // «Where you are going?» es «Where are you going?».
        "WereWhere" if x.span.start == 0 || acaba_frase(&l[..x.span.start]) => return false,
        // «You guys» es correcto.
        "PronounVerbAgreement" if t == "guys" => return false,
        _ => {}
    }
    if matches!(regla, "SpellCheck" | "SplitWords") {
        let empieza = l[..x.span.start].iter().rev().find(|c| !c.is_whitespace() && !"\"'“‘«(*_-—".contains(**c)).is_none_or(|c| ".!?:…".contains(*c));
        // En medio de la frase, con mayúscula, suele ser un nombre; con mayúsculas dentro o con cifras, una marca o una sigla.
        if w[0].is_uppercase() && !empieza || w[1..].iter().any(|c| c.is_uppercase()) || w.iter().any(char::is_ascii_digit) || w.len() < 3 {
            return false;
        }
        // Lo que no puede ser una palabra se señala aunque no haya nada que proponer.
        // Una que abre comillas o paréntesis suele estar ahí por ser rara.
        if regla == "SpellCheck" && x.suggestions.is_empty() && imposible(w) {
            return x.span.start == 0 || !"\"'“‘«([/⟨".contains(l[x.span.start - 1]);
        }
        // Letras de otra lengua que nadie escribe por error en inglés.
        if w.iter().any(|c| !c.is_ascii() && *c != '’') {
            return false;
        }
        // Está en otro diccionario, y no es la forma de otra variedad del inglés.
        if !x.suggestions.iter().any(|s| matches!(s, Suggestion::ReplaceWith(p) if variante(w, p))) && conoce(&t) {
            return false;
        }
        if BUENAS.split(' ').any(|p| p.eq_ignore_ascii_case(&t)) {
            return false;
        }
        // Risas y letras alargadas.
        if w.windows(3).any(|v| v[0] == v[1] && v[1] == v[2]) || w.iter().all(|c| "haeHAE".contains(*c)) {
            return false;
        }
        // Si no se sabe qué quiso decir, no se dice nada.
        let tope = match w.len() {
            _ if w[0].is_uppercase() => 1,
            0..=5 => 1,
            6..=11 => 2,
            _ => 3,
        };
        if regla == "SpellCheck" && !x.suggestions.iter().take(1).any(|s| matches!(s, Suggestion::ReplaceWith(p) if distancia(w, p) <= tope)) {
            return false;
        }
        // Una palabra corta o con mayúscula puede ser cualquier cosa, un nombre o algo de otra lengua: solo si se queda a un paso de una muy corriente.
        // Si la que sobra es muy corriente, es que es de otra variedad del inglés: «color».
        if regla == "SpellCheck" && (w[0].is_uppercase() || w.len() < 6) && !corrientes.contains(t.to_lowercase().as_str()) && !x.suggestions.iter().take(if w[0].is_uppercase() { 1 } else { 5 }).any(|s| matches!(s, Suggestion::ReplaceWith(p) if corriente(p, corrientes) && distancia(w, p) <= 1 && !t.ends_with("'s") && !t.ends_with("’s"))) {
            return false;
        }
    }
    !x.suggestions.is_empty()
}

/// Letras juntas que no se dan ni en inglés ni en español: «sdkfjh».
fn imposible(w: &[char]) -> bool {
    w.iter().all(|c| c.is_lowercase()) && palma_core::posibles::imposibles(&w.iter().collect::<String>()) > 1
}

/// Si una palabra es de las que más se escriben, o una contracción.
fn corriente(p: &[char], corrientes: &HashSet<&str>) -> bool {
    let t: String = p.iter().flat_map(|c| c.to_lowercase()).collect();
    corrientes.contains(t.as_str()) || contraccion(&t)
}

fn contraccion(t: &str) -> bool {
    ["n't", "'re", "'ve", "'ll", "'d", "i'm", "that's", "there's", "he's", "she's", "what's", "who's", "let's"].iter().any(|f| t.ends_with(f))
}

/// Si solo cambia lo que separa a una variedad del inglés de otra: travelled y traveled, colour y color, centre y center, organise y organize.
fn variante(a: &[char], b: &[char]) -> bool {
    let n = |c: &[char]| c.iter().collect::<String>().to_lowercase().replace("ll", "l").replace("our", "or").replace("tre", "ter").replace("bre", "ber").replace('z', "s").replace("ce", "se");
    n(a) == n(b)
}

/// Si la primera propuesta está a una sola letra.
fn casi(x: &Lint, l: &[char]) -> bool {
    matches!(x.suggestions.first(), Some(Suggestion::ReplaceWith(p)) if distancia(&l[x.span.start..x.span.end], p) <= 1)
}

/// Si de las dos palabras que propone una es de las que más se escriben y la otra no es un resto.
fn pegada(p: &[char]) -> bool {
    let t: String = p.iter().flat_map(|c| c.to_lowercase()).collect();
    t.split_once(' ').is_some_and(|(a, b)| {
        let corriente = |x: &str| "the that this to of in and is it for with you be as at on my your his her their our was were are have has had not but from or if so when what which who will would can could a i we they he she".split(' ').any(|y| y == x);
        a.len() > 1 && b.len() > 1 && a.len() + b.len() > 4 && (corriente(a) || corriente(b)) || (a == "a" || b == "a") && a.len() + b.len() > 4
    })
}

/// Letras que hay que cambiar, quitar, poner o cruzar para pasar de una palabra a otra, sin mirar las mayúsculas.
fn distancia(a: &[char], b: &[char]) -> usize {
    let b_ = |c: &[char]| c.iter().flat_map(|c| c.to_lowercase()).collect::<Vec<char>>();
    let (a, b) = (b_(a), b_(b));
    let mut t = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            t[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut m = (t[i - 1][j] + 1).min(t[i][j - 1] + 1).min(t[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]));
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    m = m.min(t[i - 2][j - 2] + 1);
                }
                m
            };
        }
    }
    t[a.len()][b.len()]
}

fn aviso(regla: &str, x: Lint, l: &[char], dialecto: Dialect) -> Option<Aviso> {
    let g = grupo_de(regla, x.lint_kind);
    let clase = GRUPOS.iter().find(|y| y.0 == g)?.1;
    let (mut ini, mut fin) = (x.span.start, x.span.end);
    let texto = |a: usize, b: usize| l[a..b].iter().collect::<String>();
    let mut propuestas: Vec<String> = vec![];
    if x.suggestions.iter().any(|s| matches!(s, Suggestion::Remove)) {
        // Quitar sin más dejaría un botón en blanco: se señala también la palabra vecina, que es la que queda.
        let blanco = |c: char| c.is_whitespace();
        let palabra = |c: char| !c.is_whitespace() && !HUECO.contains(&c);
        let mut a = ini;
        while a > 0 && blanco(l[a - 1]) {
            a -= 1;
        }
        let hasta = a;
        while a > 0 && palabra(l[a - 1]) {
            a -= 1;
        }
        if a < hasta {
            propuestas.push(texto(a, hasta));
            ini = a;
        } else {
            let mut b = fin;
            while b < l.len() && blanco(l[b]) {
                b += 1;
            }
            let desde = b;
            while b < l.len() && palabra(l[b]) {
                b += 1;
            }
            if b == desde {
                return None;
            }
            propuestas.push(texto(desde, b));
            fin = b;
        }
    } else {
        for s in &x.suggestions {
            let p = match s {
                Suggestion::ReplaceWith(c) => c.iter().collect::<String>(),
                Suggestion::InsertAfter(c) => texto(ini, fin) + &c.iter().collect::<String>(),
                Suggestion::Remove => continue,
            };
            // «dont» en medio de la frase es «don't», no «Don't».
            let p = if regla == "SpellCheck" && l[ini].is_lowercase() && !p.starts_with("I'") && contraccion(&p.to_lowercase()) { p.to_lowercase() } else { p };
            if !p.trim().is_empty() && p != texto(ini, fin) && !propuestas.contains(&p) && propuestas.len() < 5 {
                propuestas.push(p);
            }
        }
    }
    // «dont» es «don't» y nada más.
    if regla == "SpellCheck" && propuestas.first().is_some_and(|p| contraccion(&p.to_lowercase()) && p.replace(['\'', '’'], "").eq_ignore_ascii_case(&texto(ini, fin))) {
        propuestas.truncate(1);
    }
    let mensaje = if regla == "SpellCheck" {
        // En otra variedad quizá esté bien escrita («color»): se dice cuál se ha mirado.
        format!("“{}” is not in the {} English dictionary.", texto(ini, fin), nombre(dialecto))
    } else if let Some(m) = MENSAJES.iter().find(|m| m.0 == regla) {
        m.1.to_string()
    } else {
        comillas(&x.message)
    };
    Some(Aviso { ini, fin, regla: format!("en:{regla}"), clase, mensaje, propuestas, tambien: vec![] })
}

/// Harper marca las palabras con acentos graves; en la tarjeta van entre comillas inglesas.
fn comillas(m: &str) -> String {
    let mut abre = true;
    m.chars()
        .map(|c| {
            if c != '`' {
                return c;
            }
            abre = !abre;
            if abre { '”' } else { '“' }
        })
        .collect()
}

fn json<'a>(v: impl Iterator<Item = &'a Aviso>, l: &[char], sitios: &[u32]) -> String {
    let mut o = String::from("[");
    for a in v {
        // Solo se puede cambiar lo que en el original va seguido.
        let Some(s) = sitios.get(a.ini..a.fin).filter(|s| !s.is_empty()) else { continue };
        let junto = s.iter().all(|x| x & SALTO == 0) && s.windows(2).zip(&l[a.ini..]).all(|(p, c)| p[1] == p[0] + c.len_utf16() as u32);
        if !junto {
            continue;
        }
        if o.len() > 1 {
            o.push(',');
        }
        o.push_str(&format!("{{\"ini\":{},\"fin\":{},\"regla\":", s[0], s[s.len() - 1] + l[a.fin - 1].len_utf16() as u32));
        cadena(&mut o, &a.regla);
        o.push_str(&format!(",\"clase\":\"{}\",\"mensaje\":", a.clase));
        cadena(&mut o, &a.mensaje);
        o.push_str(",\"escrito\":");
        cadena(&mut o, &l[a.ini..a.fin].iter().collect::<String>());
        o.push_str(",\"propuestas\":[");
        for (i, p) in a.propuestas.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            cadena(&mut o, p);
        }
        o.push(']');
        if !a.tambien.is_empty() {
            o.push_str(",\"tambien\":[");
            for (i, r) in a.tambien.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                cadena(&mut o, r);
            }
            o.push(']');
        }
        o.push('}');
    }
    o.push(']');
    o
}

fn cadena(o: &mut String, t: &str) {
    o.push('"');
    for c in t.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if c < ' ' || matches!(c, '\u{2028}' | '\u{2029}') => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn avisos(i: &mut Ingles, t: &str) -> String {
        let s: Vec<u32> = t.chars().scan(0, |p, c| Some(std::mem::replace(p, *p + c.len_utf16() as u32))).collect();
        i.revisa(t, &s, "")
    }

    // Un solo motor para todas: abrirlo es lo que tarda.
    #[test]
    fn ingles() {
        // La tarjeta de un error inglés habla en inglés.
        assert!(MENSAJES.iter().all(|m| m.1.is_ascii() || m.1.chars().all(|c| c.is_ascii() || "“”’".contains(c))));
        let mut i = Ingles::nuevo("GB");
        i.ajusta("en-estilo", "GB");
        for (t, que) in [
            ("I recieved your message.", "\"escrito\":\"recieved\",\"propuestas\":[\"received\""),
            ("I would of gone with you.", "would have"),
            ("She has a apple in the bag.", "\"propuestas\":[\"an\"]"),
            ("Then i went home.", "\"escrito\":\"i\",\"propuestas\":[\"I\"]"),
            ("They dont know it yet.", "\"propuestas\":[\"don't\""),
            ("I like that color a lot.", "colour"),
            ("We saw the the house.", "\"regla\":\"en:RepeatedWords\""),
        ] {
            let r = avisos(&mut i, t);
            assert!(r.contains(que), "{t}: {r}");
        }
        for t in ["The house is on the hill, and we fulfilled every promise.", "Please send the url to Zaeelii before lunch.", "You guys are very, very kind.", "", "😀 🎉"] {
            assert_eq!(avisos(&mut i, t), "[]", "{t}");
        }
        // Las posiciones son las del texto original, también detrás de un emoji.
        assert!(avisos(&mut i, "😀 I recieved it.").contains("\"ini\":5,\"fin\":13"));
        // Lo tapado no se mira, y lo que se da por bueno, tampoco.
        assert_eq!(avisos(&mut i, "Please open \u{FFFC}\u{FFFC}\u{FFFC} before lunch."), "[]");
        assert_eq!(i.revisa("They bought a zorblat.", &(0..22).collect::<Vec<_>>(), "zorblat"), "[]");
        // Lo que se da por bueno es la ortografía de la palabra, no lo demás.
        assert!(i.revisa("I think i saw it.", &(0..17).collect::<Vec<_>>(), "I").contains("CapitalizePersonalPronouns"));
        // Un aviso a caballo de un salto de línea no se puede corregir.
        let t = "We saw the the house.";
        let mut s: Vec<u32> = (0..t.len() as u32).collect();
        s[10] |= SALTO;
        assert_eq!(i.revisa(t, &s, ""), "[]");
        // Un punto que no termina la frase.
        for t in ["1. buy the milk before you come home", "There were approx. five people in the room.", "See fig. two for the details of the plan."] {
            assert!(!avisos(&mut i, t).contains("SentenceCapitalization"), "{t}");
        }
        assert!(avisos(&mut i, "It rained all day. they left early.").contains("SentenceCapitalization"));
        // Lo imposible, aunque no haya qué proponer.
        assert!(avisos(&mut i, "This is mariccaonç and nothing else matters.").contains("\"propuestas\":[]"));
        assert_eq!(avisos(&mut i, "He wrote \"sdkfjhe\" on the board and then he left the room."), "[]");
        // Una cifra colada; los códigos, no.
        assert!(avisos(&mut i, "That is a big proble4m for us.").contains("\"propuestas\":[\"problem\"]"));
        assert_eq!(avisos(&mut i, "Send the mp3 and the A4 paper with the H2O report."), "[]");
        // Otra variedad, y reglas apagadas: una suelta y un grupo.
        i.ajusta("en-estilo\nen:AnA\nen-ortografia", "US");
        assert_eq!(avisos(&mut i, "I like that color a lot, and a apple, and I recieved it."), "[]");
        i.ajusta("en-estilo", "US");
        assert!(avisos(&mut i, "I recieved a apple.").contains("en:AnA"));
        // Un texto roto no lo tumba.
        assert_eq!(i.revisa("She dont", &[], ""), "[]");
    }

    /// El motor como va en la extensión y en el plugin.
    fn completo() -> Ingles {
        let mut i = Ingles::nuevo("GB");
        i.completa(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/languagetool-en.dat")).unwrap()).unwrap();
        i
    }

    /// El texto con la primera propuesta de cada aviso puesta.
    fn arregla(i: &mut Ingles, t: &str) -> String {
        let l: Vec<char> = t.chars().collect();
        let mut o = l.clone();
        for a in i.mira(t, &l, "").iter().rev().filter(|a| !a.propuestas.is_empty()) {
            o.splice(a.ini..a.fin, a.propuestas[0].chars());
        }
        o.into_iter().collect()
    }

    #[test]
    fn mensajes() {
        let mut i = completo();
        i.ajusta("en-estilo", "GB");
        for (mal, bien) in [
            ("yo what do you mean= ?", "Yo, what do you mean?"),
            ("hey guys what are you doing", "Hey guys, what are you doing?"),
            ("im not sure what you mean", "I'm not sure what you mean"),
            ("People is happy.", "People are happy."),
            ("There is many problems here.", "There are many problems here."),
            ("Everybody know that.", "Everybody knows that."),
            ("What do you mean ?", "What do you mean?"),
        ] {
            assert_eq!(arregla(&mut i, mal), bien);
        }
        for t in ["Copywriting is hard work.", "The savannah is dry.", "This problem is common to many countries.", "Yo, what do you mean?", "x = ?", "What a day.", "No one knows.", "Well done, everyone.", "buy milk and bread", "Do or die.", "Hey Jude is a song by the Beatles.", "I know what you mean.", "Its colour is red, and it's better than its rival.", "Do it now.", "Do this first.", "Do it yourself.", "Don't you dare.", "Do these exercises every morning.", "So do it now.", "How is that for a start.", "Is this Disney+ ?", "Is this Google+ ?"] {
            assert_eq!(arregla(&mut i, t), t);
        }
        // Sin sus reglas, o con un archivo roto, sigue revisando.
        assert!(Ingles::nuevo("GB").completa(b"nada").is_err());
    }

    /// Lo que enseñan los ajustes se corrige de verdad, y con su regla: apagado su grupo, ya no.
    #[test]
    fn ejemplos() {
        let mut i = completo();
        for r in palma_core::avisos::REGLAS.iter().filter(|r| r.id.starts_with("en-")) {
            let (mal, bien) = r.ejemplo.split_once(" → ").unwrap();
            i.ajusta("", "GB");
            let v = i.mira(mal, &mal.chars().collect::<Vec<_>>(), "");
            let mut t = mal.to_string();
            for a in v.iter().rev() {
                t.replace_range(a.ini..a.fin, &a.propuestas[0]);
            }
            assert_eq!(t, bien, "{}", r.id);
            i.ajusta(r.id, "GB");
            assert!(i.mira(mal, &mal.chars().collect::<Vec<_>>(), "").len() < v.len(), "{}", r.id);
        }
    }
}
