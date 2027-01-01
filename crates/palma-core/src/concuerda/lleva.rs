//! Qué preposición lleva cada verbo, cada adjetivo y cada nombre, en una tabla.
//! Las combinaciones que se señalan se eligieron contando en textos reales, para no tocar las que se usan bien, y cotejándolas con los diccionarios. Lo que también puede ser tiempo, lugar o modo se queda fuera o en dudoso.
use super::usos::{LUGAR, PERSONA};
use super::*;

/// Qué es la palabra que lleva la preposición.
#[derive(Clone, Copy, PartialEq)]
enum Cabeza {
    Verbo,
    /// Con «me», «te», «se»…
    Pronominal,
    /// Detrás de «ser», «estar», «parecer», «sentirse».
    Adjetivo,
    /// Con «tener», «haber», «dar» o «sentir» delante, o con artículo.
    Nombre,
}
use Cabeza::{Adjetivo, Nombre, Pronominal, Verbo};

/// Las palabras, la preposición que llevan, las que no van delante de un infinitivo y las que no van delante de un nombre, y si es seguro.
const TABLA: &[(Cabeza, &str, &str, &str, &str, bool)] = &[
    (Verbo, "ayudar obligar enseñar invitar aprender contribuir aspirar renunciar acceder", "a", "de en", "", true),
    (Verbo, "tardar", "en", "de con", "", true),
    (Verbo, "terminar acabar", "de", "a", "", false),
    (Verbo, "confiar", "en", "con", "con", false),
    (Verbo, "influir participar intervenir", "en", "a", "", true),
    (Verbo, "optar", "por", "de con en", "", true),
    (Pronominal, "acordar olvidar", "de", "a con en por", "con", true),
    (Pronominal, "enterar ocupar encargar aprovechar apoderar adueñar desprender", "de", "a con en", "con", false),
    (Pronominal, "burlar fiar enamorar arrepentir avergonzar", "de", "a con en", "con en", false),
    (Pronominal, "disculpar", "por", "de", "", true),
    (Pronominal, "conformar contentar", "con", "en de a por", "en de", true),
    (Pronominal, "matricular inscribir", "en", "a", "a", false),
    (Pronominal, "apoyar", "en", "a", "a", false),
    (Pronominal, "acercar adaptar someter dirigir acostumbrar aproximar", "a", "de en con", "de", true),
    (Pronominal, "especializar centrar", "en", "a de con", "a de con", true),
    (Pronominal, "preocupar", "por", "a", "a", false),
    (Pronominal, "componer", "de", "", "por", false),
    (Adjetivo, "capaz incapaz partidario", "de", "a en con", "a", true),
    (Adjetivo, "fácil difícil sencillo complicado", "de", "en con", "", true),
    (Adjetivo, "harto cansado convencido orgulloso consciente enamorado", "de", "a en con", "a con", true),
    (Adjetivo, "responsable culpable", "de", "a en con", "a", false),
    (Adjetivo, "seguro", "de", "a en con", "en", false),
    (Adjetivo, "lleno", "de", "", "con", false),
    (Adjetivo, "parecido similar semejante idéntico", "a", "", "de con", false),
    (Adjetivo, "inferior superior ajeno", "a", "", "con", false),
    (Adjetivo, "adicto alérgico inmune", "a", "de en con", "de con", false),
    (Adjetivo, "obligado dispuesto decidido condenado destinado acostumbrado", "a", "de en con", "", true),
    (Adjetivo, "contento satisfecho casado enfadado", "con", "", "a", true),
    (Adjetivo, "amable cariñoso", "con", "", "a", false),
    (Adjetivo, "interesado experto", "en", "de a con", "a", false),
    (Nombre, "intención obligación posibilidad necesidad oportunidad capacidad costumbre", "de", "a en", "", true),
    (Nombre, "interés", "en", "a", "a", false),
];

/// Más, todas en dudoso. Se cotejaron contando: cada preposición señalada aparece ahí menos de una vez de cada veinte, y casi siempre diciendo cuándo, dónde o cómo.
const AMPLIA: &[(Cabeza, &str, &str, &str, &str, bool)] = &[
    (Verbo, "empezar comenzar", "a", "de en", "", false),
    (Verbo, "ayudar obligar aprender enseñar invitar contribuir aspirar renunciar acceder tender incitar inducir autorizar empujar equivaler instar destinar atinar", "a", "de en con", "", false),
    (Verbo, "forzar animar impulsar volver", "a", "en con", "", false),
    (Pronominal, "dedicar atrever negar limitar disponer animar decidir comprometer resistir arriesgar acostumbrar habituar ofrecer apresurar aventurar exponer oponer adaptar resignar prestar lanzar obligar aprestar precipitar", "a", "de en con", "", false),
    (Verbo, "dejar", "de", "en con", "", false),
    (Verbo, "tratar presumir alardear prescindir", "de", "a en con", "", false),
    (Verbo, "desistir", "de", "a con", "", false),
    (Pronominal, "encargar olvidar cansar alegrar abstener arrepentir acordar librar hartar jactar avergonzar fiar cuidar privar enorgullecer", "de", "a en con", "", false),
    (Pronominal, "ocupar", "de", "a con", "", false),
    (Verbo, "insistir persistir consistir", "en", "a de con", "", false),
    (Verbo, "pensar dudar", "en", "a con", "", false),
    (Pronominal, "empeñar centrar concentrar obstinar empecinar esmerar basar complacer esforzar", "en", "de con a", "", false),
    (Verbo, "bastar amenazar", "con", "a en", "", false),
    (Verbo, "soñar", "con", "a", "", false),
    (Pronominal, "conformar contentar", "con", "de en a", "", false),
    (Verbo, "optar", "por", "de en con", "", false),
    (Verbo, "luchar abogar", "por", "a en", "", false),
    (Pronominal, "caracterizar disculpar", "por", "de en", "", false),
    (Verbo, "pertenecer renunciar equivaler apelar", "a", "", "de en con", false),
    (Verbo, "recurrir", "a", "", "de en", false),
    (Verbo, "obedecer asistir", "a", "", "de con", false),
    (Verbo, "acudir", "a", "", "de", false),
    (Verbo, "acceder", "a", "", "de en", false),
    (Verbo, "aspirar sobrevivir contribuir", "a", "", "de", false),
    (Pronominal, "acostumbrar oponer adaptar aferrar habituar asemejar", "a", "", "de en con", false),
    (Pronominal, "resistir exponer", "a", "", "de con", false),
    (Pronominal, "unir acoger afiliar acercar dirigir aproximar parecer enfrentar", "a", "", "de", false),
    (Pronominal, "ajustar atener adherir anticipar dedicar someter sumar", "a", "", "de en", false),
    (Pronominal, "referir", "a", "", "de", false),
    (Verbo, "soñar convivir coincidir", "con", "", "de a", false),
    (Verbo, "simpatizar lidiar", "con", "", "de en a", false),
    (Pronominal, "conformar topar obsesionar encariñar solidarizar reconciliar familiarizar", "con", "", "de en a", false),
    (Pronominal, "contentar", "con", "", "de en", false),
    (Pronominal, "relacionar", "con", "", "de a", false),
    (Pronominal, "casar enfadar enojar ensañar", "con", "", "a de", false),
    (Pronominal, "comprometer", "con", "", "de", false),
    (Verbo, "carecer depender prescindir renegar", "de", "", "a en con", false),
    (Verbo, "provenir desconfiar", "de", "", "a en", false),
    (Verbo, "abusar", "de", "", "a con", false),
    (Verbo, "disponer", "de", "", "con", false),
    (Verbo, "gozar presumir", "de", "", "a", false),
    (Pronominal, "acordar olvidar apoderar adueñar burlar deshacer desprender apropiar percatar arrepentir apiadar avergonzar divorciar responsabilizar distanciar", "de", "", "a en con", false),
    (Pronominal, "alejar encargar aprovechar", "de", "", "a en", false),
    (Pronominal, "despedir", "de", "", "en", false),
    (Pronominal, "hartar", "de", "", "en con", false),
    (Pronominal, "enterar librar vengar reír separar", "de", "", "a", false),
    (Pronominal, "ocupar", "de", "", "a con", false),
    (Pronominal, "fiar enamorar", "de", "", "a con en", false),
    (Verbo, "influir incurrir incidir", "en", "", "a con de", false),
    (Verbo, "repercutir confiar", "en", "", "con de", false),
    (Verbo, "participar consistir", "en", "", "a con", false),
    (Verbo, "insistir", "en", "", "de", false),
    (Pronominal, "fijar centrar concentrar especializar inspirar", "en", "", "a de con", false),
    (Pronominal, "basar apoyar", "en", "", "a de", false),
    (Pronominal, "matricular inscribir", "en", "", "a", false),
    (Verbo, "optar", "por", "", "de con en", false),
    (Verbo, "apostar", "por", "", "con", false),
    (Pronominal, "preocupar", "por", "", "a", false),
    (Pronominal, "decantar", "por", "", "a de en", false),
    (Pronominal, "caracterizar", "por", "", "de en", false),
    (Adjetivo, "dispuesto obligado acostumbrado condenado destinado propenso reacio resignado decidido", "a", "de en con", "", false),
    (Adjetivo, "capaz", "de", "a con", "", false),
    (Adjetivo, "incapaz harto cansado digno partidario orgulloso consciente", "de", "a en con", "", false),
    (Adjetivo, "fácil difícil sencillo complicado imposible agradable", "de", "en con", "", false),
    (Adjetivo, "responsable", "de", "en", "", false),
    (Adjetivo, "interesado experto", "en", "de con", "", false),
    (Adjetivo, "parecido similar semejante idéntico ajeno adicto alérgico inmune propenso cercano favorable proporcional próximo", "a", "", "de con", false),
    (Adjetivo, "equivalente contrario superior inferior anterior posterior paralelo resistente", "a", "", "con", false),
    (Adjetivo, "leal fiel", "a", "", "de", false),
    (Adjetivo, "compatible incompatible amable cariñoso enfadado casado relacionado generoso cruel disgustado comprometido obsesionado", "con", "", "a de", false),
    (Adjetivo, "contento", "con", "", "a", false),
    (Adjetivo, "satisfecho encantado estricto paciente respetuoso severo", "con", "", "a", false),
    (Adjetivo, "responsable celoso", "de", "", "a en", false),
    (Adjetivo, "consciente orgulloso enamorado partidario digno culpable cansado harto ansioso merecedor incapaz", "de", "", "a en con", false),
    (Adjetivo, "capaz exento", "de", "", "a con", false),
    (Adjetivo, "pendiente", "de", "", "a", false),
    (Adjetivo, "repleto rodeado", "de", "", "con", false),
    (Adjetivo, "basado inmerso especializado centrado experto", "en", "", "de con a", false),
    (Adjetivo, "interesado", "en", "", "a", false),
    (Adjetivo, "preocupado", "por", "", "a", false),
    (Nombre, "posibilidad oportunidad intención obligación capacidad costumbre riesgo ocasión gana decisión privilegio deber lujo placer honor", "de", "a en con", "", false),
    (Nombre, "necesidad", "de", "a con", "", false),
    (Nombre, "impresión", "de", "en con", "", false),
    (Nombre, "tendencia", "a", "de en", "", false),
    (Nombre, "permiso", "para", "a en", "", false),
    (Nombre, "adicción alergia odio", "a", "", "con en", false),
    (Nombre, "aversión apego", "a", "", "de con en", false),
    (Nombre, "homenaje miedo derecho", "a", "", "con", false),
    (Nombre, "fe", "en", "", "con", false),
    (Nombre, "hincapié", "en", "", "a de con", false),
    (Nombre, "interés", "en", "", "a", false),
    (Nombre, "predilección", "por", "", "a", false),
    (Nombre, "culpa", "de", "", "en", false),
];

/// Y más, también en dudoso: verbos, adjetivos y nombres menos corrientes, contados y cotejados igual.
const COTEJO: &[(Cabeza, &str, &str, &str, &str, bool)] = &[
    (Verbo, "instar exhortar retar incitar conminar abocar", "a", "de en con", "", false),
    (Verbo, "eximir exonerar", "de", "a en con", "", false),
    (Verbo, "cesar", "de", "a en", "", false),
    (Verbo, "disuadir convencer", "de", "en con", "", false),
    (Verbo, "perseverar titubear", "en", "a de con", "", false),
    (Verbo, "vacilar", "en", "a", "", false),
    (Verbo, "estribar radicar", "en", "a de", "", false),
    (Verbo, "pugnar", "por", "a en de", "", false),
    (Verbo, "abocar", "a", "", "de en", false),
    (Verbo, "sucumbir aludir", "a", "", "de", false),
    (Verbo, "supeditar", "a", "", "de en con", false),
    (Verbo, "adolecer abominar", "de", "", "a en con", false),
    (Verbo, "ahondar profundizar estribar", "en", "", "a de", false),
    (Verbo, "radicar", "en", "", "a con", false),
    (Verbo, "consistir", "en", "", "de", false),
    (Verbo, "desembocar irrumpir prorrumpir", "en", "", "a", false),
    (Verbo, "rivalizar congeniar empatizar comulgar colindar", "con", "", "a de", false),
    (Verbo, "abogar", "por", "", "a", false),
    (Pronominal, "ceñir circunscribir amoldar", "a", "de en con", "de en", false),
    (Pronominal, "aficionar", "a", "de en con", "de en", false),
    (Pronominal, "aclimatar supeditar", "a", "", "de en con", false),
    (Pronominal, "resignar sobreponer", "a", "", "de en", false),
    (Pronominal, "plegar rendir remontar", "a", "", "de", false),
    (Pronominal, "cerciorar jactar vanagloriar ufanar preciar mofar desentender", "de", "a en con", "a en con", false),
    (Pronominal, "desvincular retractar", "de", "", "a en con", false),
    (Pronominal, "encaprichar cachondear pitorrear", "de", "", "a", false),
    (Pronominal, "codear cartear", "con", "", "a de", false),
    (Pronominal, "ensañar entrevistar", "con", "", "de", false),
    (Pronominal, "adentrar embarcar zambullir ratificar reafirmar", "en", "", "a de", false),
    (Pronominal, "enfrascar inmiscuir", "en", "", "a de con", false),
    (Pronominal, "transformar fundamentar sumergir", "en", "", "a", false),
    (Pronominal, "demorar", "en", "a de", "a de", false),
    (Pronominal, "obstinar empecinar empeñar esmerar", "en", "", "a de", false),
    (Pronominal, "afanar", "en", "a de", "", false),
    (Pronominal, "desvivir", "por", "a de", "a de en", false),
    (Pronominal, "regir", "por", "", "a de con", false),
    (Adjetivo, "proclive reacio reticente", "a", "de en con", "", false),
    (Adjetivo, "atribuible proclive reacio imputable achacable extrapolable perteneciente concerniente", "a", "", "de en con", false),
    (Adjetivo, "inherente insensible vulnerable", "a", "", "con", false),
    (Adjetivo, "oriundo carente", "de", "", "a en con", false),
    (Adjetivo, "exento ávido susceptible sospechoso temeroso indigno", "de", "a en con", "", false),
    (Adjetivo, "ávido conocedor", "de", "", "a en con", false),
    (Adjetivo, "sediento originario", "de", "", "a con", false),
    (Adjetivo, "temeroso", "de", "", "a en", false),
    (Adjetivo, "partícipe indigno representativo", "de", "", "a con", false),
    (Adjetivo, "procedente proveniente", "de", "", "a con", false),
    (Adjetivo, "sinónimo", "de", "", "a", false),
    (Adjetivo, "coherente consecuente condescendiente", "con", "", "a de", false),
    (Adjetivo, "pionero", "en", "a de con", "", false),
    (Adjetivo, "lento", "en", "a", "", false),
    (Adjetivo, "apto", "para", "a de en con", "a", false),
    (Adjetivo, "idóneo", "para", "a en", "a", false),
    (Nombre, "intento deseo sensación tentación imposibilidad probabilidad manía vicio afán pretensión propósito hábito", "de", "a en", "", false),
    (Nombre, "esperanza", "de", "a", "", false),
    (Nombre, "negativa predisposición propensión", "a", "de en", "", false),
    (Nombre, "reparo", "en", "de", "", false),
    (Nombre, "inconveniente empacho", "en", "a", "", false),
    (Nombre, "tardanza insistencia", "en", "a de", "", false),
    (Nombre, "retraso", "en", "a", "", false),
];

impl Lector<'_> {
    pub(super) fn lleva(&self, i: usize) {
        self.locuciones(i);
        // Casi ninguna palabra lleva detrás una preposición: lo primero es mirar eso.
        let mut j = i + 1;
        if self.es(j, "mucho muchísimo siempre bastante demasiado tanto") {
            j += 1;
        }
        if !self.es(j, "a en de con por al del") || self.x.f[i].tipo != Tipo::Palabra {
            return;
        }
        self.a_lugar(i, j);
        self.de_tabla(i, j);
        self.a_alguien(i, j);
    }

    /// «Ayudó a su madre en preparar la cena», «invitamos a los vecinos de cenar».
    fn a_alguien(&self, i: usize, j: usize) {
        if !self.es(j, "a al") || !self.lema(i, "ayudar obligar invitar enseñar animar forzar instar exhortar retar incitar conminar") || !self.conjugado(i) {
            return;
        }
        let k = if self.persona_propia(j + 1) { j + 2 } else if self.es(j, "al") { j + 2 } else { j + 3 };
        if self.persona_detras(j + 1) | (self.es(j, "al") && self.nombre(j + 1).is_some_and(|n| en(&n.0, PERSONA))) && self.es(k, "de en") && self.es_infinitivo(k + 1) {
            self.prep(false, k, "a", format!("Aquí va «a»: «{} a alguien a hacer algo».", self.t(i)));
        }
    }

    /// «Ayúdame», «acordándote»: el verbo con el pronombre pegado.
    fn lleva_pegado(&self, i: usize) -> bool {
        !self.lee(i).is_empty() && self.lee(i).iter().all(|(_, e)| e.starts_with('V') && e.contains(":PP")) && self.x.c(i).is_none_or(|c| !c.tiene("A") && !c.tiene("N"))
    }

    /// «Acordándome», «fiarse», no «aprovecharla».
    fn reflexivo_pegado(&self, i: usize) -> bool {
        self.lleva_pegado(i) && self.lee(i).iter().any(|(_, e)| e.contains(":PP1") || e.contains(":PP2") || e.contains(":PP3CN"))
    }

    /// Lo que no es la cosa de la que se habla, sino cuándo o cómo: «a los dos años», «de esa manera».
    fn cuando_o_como(&self, j: usize) -> bool {
        if self.mala(j, "en") {
            return self.plazo(j + 1) || (j + 1..j + 4).find(|k| self.nombre(*k).is_some()).is_some_and(|k| self.es(k, "vida futuro actualidad mitad acto momento todo presencia aspecto"));
        }
        let n = (j + 1..j + 4).take_while(|k| self.x.palabra(*k)).find_map(|k| self.nombre(k).map(|n| (k, n.0)));
        self.es(j + 1, "todo") && !self.es(j + 2, "el lo") || n.is_some_and(|(k, n)| en(&n, TIEMPO) && !en(&n, "curso viaje trimestre") || en(&n, "momento caso parte medida favor cambio través altura futuro actualidad mayoría práctica realidad extremo ocasiones absoluto acto todo vida ocasión costa calle función relación respecto menudo razón hora mano pie máximo mínimo par estilo perfección espalda grito volante maravilla contacto nivel mínima distancia alrededor ritmo igual resto paso fuerza gusto cargo nombre mediodía principios") || self.x.f.get(k.wrapping_sub(1)).is_some_and(|f| f.tipo == Tipo::Cifra))
    }

    fn de_tabla(&self, i: usize, j: usize) {
        let inf = self.es_infinitivo(j + 1) && !self.es(j + 1, "poder deber placer alquiler amanecer anochecer atardecer parecer pesar cantar") || self.es(j + 1, "no") && self.es_infinitivo(j + 2);
        let junta = self.es(j, "al del");
        // «Se embarcaron a las seis».
        if self.es(j, "a") && self.es(j + 1, "la las") && self.es(j + 2, "una dos tres cuatro cinco seis siete ocho nueve diez once doce") && self.nombre(j + 3).is_none() {
            return;
        }
        // «Desemboca al final», «se ciñe a lo largo».
        if self.es(j, "al") && self.es(j + 1, "cabo final mismo menos fin lado") || self.es(j, "a") && self.es(j + 1, "lo") && self.es(j + 2, "largo mejor sumo más") {
            return;
        }
        // «Al llegar» dice cuándo; «a ver», «a veces», también.
        if inf && junta || self.es(j + 1, "ver veces saber juzgar partir correr") && self.es(j, "a") || self.es(j, "a") && self.es(j + 1, "no") && self.es(j + 2, "ser") || self.es(i, "ocasión ocasiones") && (1..4).any(|d| d <= i && self.es(i - d, "en")) {
            return;
        }
        let suelto = self.solo_nombre_detras(j + 1) && (self.lema(i, "especializar conformar matricular inscribir burlar basar centrar") || self.es(i, "experto experta expertos expertas adicto adicta adictos adictas alérgico alérgica alérgicos alérgicas")) || self.es(j + 1, "lo") && self.es(j + 2, "que") || self.es(j + 1, "muy bastante") && self.es(j + 2, "poco");
        let suelto = suelto || self.solo_nombre_detras(j + 1) && (self.lema(i, "adolecer") && self.conjugado(i) || self.adjetivos(i).iter().any(|a| en(&a.0, "exento carente ávido sediento oriundo"))) || self.es(j + 1, "ello aquello") || self.es(j + 1, "el la los las") && self.es(j + 2, "otro otra otros otras demás") && self.x.acaba(j + 3) || self.es(j + 1, "dos tres cuatro cinco seis siete ocho varios varias muchos muchas") && self.nombre(j + 2).is_some() && self.lema(i, "consistir adolecer") || self.adjetivos(i).iter().any(|a| a.0 == "oriundo") && self.x.f.get(j + 1).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) || self.es(i, "carecemos carecen carece disponemos disponen dispone dispongo prescindimos prescinden abusan abusa") && self.solo_nombre_detras(j + 1) || self.determinante(j + 1).is_some() && (self.es(j + 2, "mío mía tuyo tuya suyo suya míos mías tuyos tuyas suyos suyas") || self.x.llana(j + 2) && self.lee(j + 2).iter().any(|(_, e)| e.starts_with("NC")) && !self.es_verbo(j + 2));
        let nom = !inf && (suelto || self.cosa(j + 1) || junta && self.nombre(j + 1).is_some()) && (!self.cuando_o_como(j) || self.lema(i, "remontar cerciorar"));
        if !inf && !nom {
            return;
        }
        let verbo = !self.es(i, "enfrente adentro uno una unos unas") && self.lee(i).iter().any(|(_, e)| e.starts_with('V')) && (self.conjugado(i) || self.lleva_pegado(i));
        let grado = usize::from(i > 0 && (self.es(i - 1, GRADO) || self.es(i - 1, "nada")));
        let copula = i > grado && self.lema(i - 1 - grado, "ser estar parecer sentir quedar") && self.nombre(i - 1 - grado).is_none();
        let tras_nombre = grado == 0 && i > 1 && self.nombre(i - 1).is_some() && (self.determinante(i - 2).is_some() || self.cuantia(i - 2).is_some()) && !self.x.f[i - 1].es(",");
        let con_tener = i > 0 && (self.determinante(i - 1).is_some() || (1..4).any(|d| d <= i && self.lema(i - d, "tener haber dar sentir mostrar perder")));
        if !verbo && !(con_tener && self.nombre(i).is_some()) && !((copula || tras_nombre) && !self.adjetivos(i).is_empty()) {
            return;
        }
        for (c, l, bien, mal_inf, mal_nom, firme) in TABLA.iter().chain(AMPLIA).chain(COTEJO) {
            if !self.mala(j, if inf { mal_inf } else { mal_nom }) {
                continue;
            }
            let es = match c {
                Verbo => verbo && self.lema(i, l),
                Pronominal => verbo && self.lema(i, l) && (!self.lleva_pegado(i) || self.reflexivo_pegado(i)) && (self.pronominal(i) && !self.es(i, "acerca") || i > 0 && self.es(i - 1, "me te se nos os") && self.pronominal(i) || self.reflexivo_pegado(i)),
                Adjetivo => (copula || tras_nombre && inf || tras_nombre && en(l.split(' ').next().unwrap_or(l), "capaz adicto obligado atribuible oriundo procedente")) && self.adjetivos(i).iter().any(|a| en(&a.0, l) || a.1 == "VM" && en(&self.masculino(i), l)),
                Nombre => con_tener && self.nombre(i).is_some_and(|n| en(&n.0, l)),
            };
            if !es {
                continue;
            }
            if !self.es(j + 1, "lo") && self.luego(j + 1, bien) && !inf || self.raro(i, j, *c, inf) {
                return;
            }
            return self.prep(*firme && (*c != Adjetivo || copula), j, bien, format!("Aquí va «{bien}»: «{} {bien}».", self.t(i)));
        }
        // «Está prohibido de fumar».
        if inf && copula && self.es(i, "prohibido permitido obligatorio necesario imprescindible recomendable aconsejable inútil") && self.es(j, "de") && self.verbos(i - 1 - grado).iter().any(|v| v.persona == '3' && v.numero == 'S') && !(0..i - 1 - grado).any(|k| self.nombre(k).is_some()) {
            self.pon(true, i, j + 1, PATRON_GRAMATICA, "Aquí sobra «de».", &[self.t(i)]);
        }
        // «Necesito de hablar contigo».
        if inf && verbo && self.es(j, "de") && self.es_verbo(i) && self.lema(i, "necesitar") && !self.es(i, "necesitad") && !self.pronominal(i) {
            self.pon(false, i, j + 1, PATRON_GRAMATICA, "Este verbo no lleva «de» delante del infinitivo.", &[self.t(i)]);
        }
    }

    /// «Cansada» → «cansado».
    fn masculino(&self, i: usize) -> String {
        let w = self.t(i);
        let r = w.strip_suffix('s').unwrap_or(w);
        r.strip_suffix('a').map_or_else(|| r.to_string(), |r| format!("{r}o"))
    }

    /// Lo que se usa bien aunque lo parezca: «se dirigió con paso firme», «el acceso de la finca».
    fn raro(&self, i: usize, j: usize, c: Cabeza, inf: bool) -> bool {
        let sig = self.nombre(j + 1).or_else(|| self.nombre(j + 2));
        if !inf && sig.as_ref().is_some_and(|n| en(&n.0, LUGAR) && !self.es(j, "con") || en(&n.0, "paso fuerza cuidado ojo cabeza cara sonrisa voz palabra gesto razón motivo idea intención ayuda coche tren moto avión llegada igual resto")) && self.es(j, "en con por a al") && c != Adjetivo && !self.lema(i, "comulgar") {
            return true;
        }
        // «Hombre que se precie», «esmerarte de una vez», «se codean de tú a tú», «puso todo su afán en ayudar», «la dieta idónea a seguir».
        if self.es(i, "precie precien") || self.es(j, "de") && (self.es(j + 1, "tu tú") || self.es(j + 1, "una") && (j + 2..j + 4).any(|k| self.es(k, "vez"))) || self.es(i, "afán") && (1..6).any(|d| d <= i && self.lema(i - d, "poner")) || c == Adjetivo && self.es(j, "a") && self.es(j + 1, "seguir tener") || self.es(j, "a") && self.es(j + 1, "no") && self.es(j + 2, "poder") || self.es(i, "inconveniente inconvenientes") && !(1..6).any(|d| d <= i && self.es(i - d, "no ningún sin")) {
            return true;
        }
        // «Se embarcaron a América».
        if self.lema(i, "embarcar") && self.x.f.get(j + 1).is_some_and(|f| empieza_mayuscula(&f.txt)) {
            return true;
        }
        // «Se alían para transformar al mundo»: ese «se» es del otro verbo.
        if c == Pronominal && self.es_infinitivo(i) && !self.lleva_pegado(i) && self.es(i - 1, "para por sin de") {
            return true;
        }
        // «Estoy seguro en mi casa», «el cuerpo se conforma de células».
        if !inf && self.es(i, "seguro segura seguros seguras") && !self.es(j + 1, "lo") || self.es(i, "conforma conforman") && self.es(j, "de") {
            return true;
        }
        // «Aprender a la fuerza», «el responsable a cargo».
        if c == Adjetivo && self.es(j, "a") && self.es(j + 1, "la las los") && !self.persona_detras(j + 1) && self.lema(i, "cansar") {
            return true;
        }
        // «Me ocupo con él de la tienda»: la buena puede ir más lejos, y «lo», «eso» suelen resumir.
        self.lema(i, "parar terminar acabar") && (self.es(j + 1, "comer cenar desayunar merendar") && self.lema(i, "parar") || i > 0 && self.es(i - 1, "lo la los las")) || self.es(i, "parte partes") || self.lema(i, "componer") && !self.es_verbo(i)
    }

    fn solo_nombre_detras(&self, k: usize) -> bool {
        self.nombre(k).is_some() && self.determinante(k).is_none() && !self.es_verbo(k)
    }

    fn persona_detras(&self, k: usize) -> bool {
        self.es(k, "ti mí él ella ellos ellas usted ustedes nosotros vosotros") || self.persona_propia(k) || self.determinante(k).is_some() && self.nombre(k + 1).is_some_and(|n| en(&n.0, PERSONA))
    }

    /// «Llegué en casa», «llegamos en Madrid», «volvió en su país».
    fn a_lugar(&self, i: usize, j: usize) {
        if !self.es(j, "en") || !self.lema(i, "llegar ir venir volver regresar viajar") || !self.conjugado(i) || self.participio(i) && !(i > 0 && self.lema(i - 1, "haber")) || self.es(i, "ve fui fue fueron fuera fueran") || (1..3).any(|d| d <= i && self.es(i - d, "me te le nos os les se")) && !(self.lema(i, "ir") && self.pronominal(i) && self.es_verbo(i) && self.verbos(i).iter().all(|v| v.persona != '3')) {
            return;
        }
        let k = j + 1;
        let llega = self.lema(i, "llegar volver regresar");
        let casa = self.es(k, "casa clase") && llega;
        let sitio = self.determinante(k).is_some() && self.nombre(k + 1).is_some_and(|n| en(&n.0, LUGAR) || en(&n.0, "país tierra barrio aldea hotel")) && llega;
        let ciudad = self.x.f.get(k).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) && self.p.lee_palabra(&self.x.f[k].txt).iter().any(|(_, e)| e.starts_with("NP") && e.contains('G'));
        let sigue = |q: usize| self.x.acaba(q) || self.es(q, "a al con y el la los cuando después antes muy por tarde pronto ayer hoy de mañana esta este hace sin para desde");
        if casa && sigue(k + 1) || sitio && sigue(k + 2) || ciudad && sigue(k + 1) {
            self.prep(ciudad && self.lema(i, "llegar") || casa, j, "a", format!("Se {} «a» un lugar.", if self.lema(i, "llegar") { "llega" } else { "va" }));
        }
    }

    fn locuciones(&self, i: usize) {
        let j = i + 1;
        let ant = |l: &str| i > 0 && self.es(i - 1, l);
        let cosa = |k: usize| self.cosa(k) && !self.cuando_o_como(k - 1);
        // «Delante a la puerta», «dentro a la caja».
        if self.es(i, "delante dentro alrededor") && self.es(j, "a al") && !ant("por de hacia más lo para") && (self.es(j, "al") && self.nombre(j + 1).is_some() || self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some()) && !self.plazo(j + 1) && !self.es(j + 1, "la") | !self.es(j + 2, "derecha izquierda vista vez") && !self.es(j + 1, "fondo lado final") {
            return self.prep(true, j, "de", format!("Se dice «{} de».", self.t(i)));
        }
        // «Cerca a la estación», «al lado a la farmacia», «encima a la mesa».
        let donde = self.es(i, "cerca detrás debajo") && !ant("de por") || self.es(i, "lejos") && i > 0 && (ant("muy") || self.lema(i - 1, "vivir estar quedar")) || self.es(i, "encima enfrente") && i > 0 && (self.lema(i - 1, "estar dejar poner vivir quedar sentar aparcar colocar") || self.nombre(i - 1).is_some());
        if (donde || self.es(i, "lado") && ant("al")) && self.es(j, "a al") && (self.es(j, "al") && self.nombre(j + 1).is_some() || cosa(j + 1)) {
            return self.prep(true, j, "de", format!("Se dice «{} de».", self.t(i)));
        }
        if (self.es(i, "favor través") && ant("a") || self.es(i, "contra") && ant("en") && i > 1 && self.lema(i - 2, "estar votar ir") || self.es(i, "aparte") && self.x.abre(i)) && self.es(j, "a al") && (self.es(j, "al") && self.nombre(j + 1).is_some() || cosa(j + 1)) {
            return self.prep(true, j, "de", format!("Se dice «{} de».", self.t(i)));
        }
        if self.es(i, "antes después además") && self.x.abre(i) && self.es(j, "a") && self.es_infinitivo(j + 1) && !self.es(j + 1, "ver pesar partir") && (j + 2..j + 8).take_while(|k| self.x.f.get(*k).is_some_and(|f| f.palabra() || f.es(","))).any(|k| self.es_verbo(k) || self.t(k) == ",") {
            return self.prep(true, j, "de", format!("Se dice «{} de».", self.t(i)));
        }
        if self.es(i, "debido") && self.es(j, "de del") && (self.x.abre(i) || i > 0 && self.t(i - 1) == ",") && (self.es(j, "del") || cosa(j + 1)) {
            return self.prep(true, j, "a", "Se dice «debido a».".into());
        }
        // «El gato está arriba la mesa».
        if self.es(i, "arriba encima debajo") && i > 0 && self.lema(i - 1, "estar") && self.es_verbo(i - 1) && self.determinante(j).is_some() && self.nombre(j + 1).is_some() && self.x.acaba(j + 2) {
            return self.pon(false, i, j, PATRON_GRAMATICA, "Aquí falta «de».", &[&format!("{} de", if self.es(i, "arriba") { "encima" } else { self.t(i) })]);
        }
        if self.es(i, "facilidad habilidad talento") && self.es(j, "a") && self.es(j + 1, "los las el la") && self.nombre(j + 2).is_some() && i > 0 && (1..3).any(|d| d <= i && self.lema(i - d, "tener")) {
            return self.prep(false, j, "para", "Se tiene facilidad «para» algo.".into());
        }
        // «Estoy en contra con esa ley», «gracias para tu ayuda», «nací al 3 de mayo», «estamos a verano».
        if self.es(i, "contra") && ant("en") && i > 1 && self.lema(i - 2, "estar votar ir") && self.es(j, "con") && cosa(j + 1) {
            return self.prep(true, j, "de", "Se está en contra «de» algo.".into());
        }
        if self.es(i, "gracias") && (self.x.abre(i) || ant("muchas mil")) && self.es(j, "para") && self.es(j + 1, "tu su vuestra la el todo los las tus") && !self.es(j + 2, "que") {
            return self.prep(false, j, "por", "Se dan las gracias «por» algo.".into());
        }
        if self.es_verbo(i) && self.lema(i, "nacer morir empezar llegar") && self.es(j, "al") && self.x.f.get(j + 1).is_some_and(|f| f.tipo == Tipo::Cifra) && self.es(j + 2, "de") {
            return self.pon(true, j, j + 1, PATRON_GRAMATICA, "La fecha va con «el».", &["el"]);
        }
        if self.es_verbo(i) && self.lema(i, "estar") && self.es(j, "a") && self.es(j + 1, "verano invierno primavera otoño") {
            return self.prep(true, j, "en", "Se está «en» verano.".into());
        }
        // «Voy en casa de mis abuelos», «se sentó sobre de la mesa», «sirve de abrir puertas».
        if self.es(i, "voy vas va vamos van iba iban íbamos fuimos fueron") && self.es(j, "en") && self.es(j + 1, "casa") && !self.es(j + 2, "y") {
            return self.prep(true, j, "a", "Se va «a» casa.".into());
        }
        if self.es(i, "sobre") && self.es(j, "de") && self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some() && !(i > 0 && self.determinante(i - 1).is_some()) {
            return self.pon(true, i, j + 1, PATRON_GRAMATICA, "«Sobre» no lleva «de».", &["sobre"]);
        }
        if self.es(i, "sirve sirven servía servían") && self.es(j, "de") && self.es_infinitivo(j + 1) {
            return self.prep(false, j, "para", "Una cosa sirve «para» algo.".into());
        }
        // «Discutió a su jefe», «hemos quedado a Marta», «se tropezó a una piedra».
        if self.es(j, "a al") && self.lema(i, "discutir charlar") && self.conjugado(i) && (j + 1..j + 4).find(|k| self.nombre(*k).is_some()).is_some_and(|k| self.x.acaba(k + 1)) && self.es(j, "al") | self.persona_detras(j + 1) && !self.cuando_o_como(j) && !(i > 0 && self.es(i - 1, "le les lo")) {
            return self.prep(false, j, "con", format!("Aquí va «con»: «{} con».", self.t(i)));
        }
        if self.es(j, "a") && self.lema(i, "quedar") && self.conjugado(i) && !self.pronominal(i) && self.persona_propia(j + 1) && !(i > 0 && self.es(i - 1, "le les se me te")) {
            return self.prep(false, j, "con", "Se queda «con» alguien.".into());
        }
        if self.es(j, "a al") && self.lema(i, "tropezar") && self.conjugado(i) && self.cosa(j + 1) | self.es(j, "al") && !self.cuando_o_como(j) {
            return self.prep(false, j, "con", "Se tropieza «con» algo.".into());
        }
        if self.es(j, "de") && self.lema(i, "luchar brindar") && self.conjugado(i) && self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some() && !self.cuando_o_como(j) {
            return self.prep(false, j, "por", format!("Aquí va «por»: «{} por».", self.t(i)));
        }
        if self.es(j, "en a") && self.lema(i, "reír burlar") && self.pronominal(i) && self.es(j + 1, "ti mí él ella nosotros vosotros ellos ellas usted ustedes") {
            return self.prep(true, j, "de", "Uno se ríe «de» alguien.".into());
        }
        // «Vivo a Madrid», «trabajo a una oficina».
        let sitio = |k: usize| self.determinante(k).is_some() && self.nombre(k + 1).is_some_and(|n| en(&n.0, LUGAR)) && !self.es(k + 1, "lado entrada salida");
        let ciudad = |k: usize| self.x.f.get(k).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)) && self.p.lee_palabra(&self.x.f[k].txt).iter().any(|(_, e)| e.starts_with("NP") && e.contains('G'));
        if self.es(j, "a") && self.lema(i, "vivir trabajar nacer residir estudiar veranear") && self.conjugado(i) | (self.x.abre(i) && self.verbos(i).iter().any(|v| v.persona == '1')) && (ciudad(j + 1) || sitio(j + 1)) && !self.es(i, "vivo viva vivos vivas") | self.x.abre(i) && !self.es_infinitivo(i) {
            return self.prep(false, j, "en", format!("Aquí va «en»: «{} en».", self.t(i)));
        }
        // «Está en la derecha del pasillo».
        if self.lema(i, "estar quedar girar") && self.es(j, "en") && self.es(j + 1, "la") && self.es(j + 2, "derecha izquierda") && self.es(j + 3, "de del") {
            return self.prep(false, j, "a", "Se dice «a la derecha» o «a la izquierda» de algo.".into());
        }
        // «Jugamos en las cartas», «se ha apuntado en clases de baile».
        if self.lema(i, "jugar") && self.es(j, "en con") && self.es(j + 1, "las el la al") && self.es(j + 2, "cartas ajedrez parchís dominó fútbol tenis baloncesto escondite lotería póquer oca damas") && self.es(j, "en") && self.conjugado(i) {
            return self.prep(false, j, "a", "Se juega «a» algo.".into());
        }
        if self.lema(i, "apuntar") && self.es(j, "en") && self.nombre(j + 1 + usize::from(self.determinante(j + 1).is_some())).is_some_and(|n| en(&n.0, "clase curso gimnasio academia excursión viaje")) {
            return self.prep(false, j, "a", "Uno se apunta «a» algo.".into());
        }
        // «Fuimos en la playa», «viajamos con tren», «vamos en pie».
        if self.es(i, "fuimos voy vamos iré iremos fueron iban íbamos") && self.es(j, "en") && sitio(j + 1) && !self.nombre(j + 2).is_some_and(|n| en(&n.0, "tren coche")) && (self.x.acaba(j + 3) || self.es(j + 3, "con y a ayer hoy mañana por el")) {
            return self.prep(false, j, "a", "Se va «a» un lugar.".into());
        }
        if self.lema(i, "ir venir viajar llegar volver") && self.conjugado(i) | self.es(i, "fui fue fuimos fueron voy vas va vamos van") {
            if self.es(j, "con") && self.es(j + 1, "tren coche avión autobús barco bicicleta moto metro taxi") && (self.x.acaba(j + 2) || self.es(j + 2, "hasta a al desde")) && !(self.es(i, "viene") && ant("que")) {
                return self.prep(false, j, "en", "Se viaja «en» tren, «en» coche…".into());
            }
            if self.es(j, "en") && self.es(j + 1, "pie") {
                return self.prep(false, j, "a", "Se va «a pie».".into());
            }
        }
        // «Estaba junto de la ventana», «frente de la oficina».
        if self.es(i, "junto") && self.es(j, "de del") && (self.es(j, "del") || cosa(j + 1)) && !ant("todo") {
            return self.pon(true, i, j + 1, PATRON_GRAMATICA, "Se dice «junto a».", &[if self.es(j, "del") { "junto al" } else { "junto a" }]);
        }
        if self.es(i, "frente") && self.es(j, "de del") && (i == 0 || self.x.abre(i) || self.es_verbo(i - 1)) && !self.lema(i.wrapping_sub(1), "ser tener hacer") && (self.es(j, "del") && self.nombre(j + 1).is_some() || cosa(j + 1)) {
            return self.prep(true, j, "a", "Se dice «frente a».".into());
        }
        // «Gracias de ti», «gracias de tu ayuda».
        if self.es(i, "gracias") && self.es(j, "de") && !ant("muchas") && (self.es(j + 1, "ti él ella ellos vosotros ustedes usted") && !self.es(j + 2, "todo")) {
            return self.prep(true, j, "a", "Se dice «gracias a».".into());
        }
        if self.es(i, "causa") && ant("a") && self.es(j, "por a al") && (self.es(j, "al") || cosa(j + 1)) {
            return self.prep(true, j, "de", "Se dice «a causa de».".into());
        }
        if self.es(i, "punto") && ant("a") && self.es(j, "a en por") && self.es_infinitivo(j + 1) {
            return self.prep(true, j, "de", "Se dice «a punto de».".into());
        }
        if self.es(i, "acuerdo") && ant("de") && self.es(j, "a en de") && self.persona_detras(j + 1) {
            return self.prep(true, j, "con", "Se está de acuerdo «con» alguien.".into());
        }
        if self.es(i, "cuidado") && (ant("ten tened tenga tengan mucho más") || self.x.abre(i)) && self.es(j, "a al") && (self.es(j, "al") && self.nombre(j + 1).is_some() && !self.es_infinitivo(j + 1) || cosa(j + 1)) {
            return self.prep(false, j, "con", "Se tiene cuidado «con» algo.".into());
        }
        if self.es(i, "vez lugar") && ant("en") && self.es(j, "a") && self.es_infinitivo(j + 1) {
            return self.prep(true, j, "de", format!("Se dice «en {} de».", self.t(i)));
        }
        if self.es(i, "pesar") && ant("a") && self.es(j, "a en") && cosa(j + 1) {
            return self.prep(true, j, "de", "Se dice «a pesar de».".into());
        }
        // «Hizo caso omiso a los consejos».
        if self.es(i, "omiso") && ant("caso") && self.es(j, "a al") && cosa(j + 1) | self.es(j, "al") {
            return self.prep(false, j, "de", "Se hace caso omiso «de» algo.".into());
        }
        // «Tiene derecho de una segunda oportunidad».
        if self.es(i, "derecho") && i > 0 && self.lema(i - 1, "tener") && self.es(j, "de") && self.es(j + 1, "un una") && self.cosa(j + 1) {
            return self.prep(false, j, "a", "Se tiene derecho «a» algo.".into());
        }
        // «Tengo miedo con las alturas», «es muy bueno a matemáticas».
        if self.es(i, "miedo") && self.es(j, "con") && i > 0 && self.lema(i - 1, "tener dar") && self.es(j + 1, "los las el la") && cosa(j + 1) {
            return self.prep(false, j, "a", "Se tiene miedo «a» o «de» algo.".into());
        }
        if self.es(i, "bueno buena buenos buenas malo mala") && self.es(j, "a") && self.es(j + 1, "matemáticas física química historia lengua inglés francés deportes fútbol ajedrez") && (1..3).any(|d| d <= i && self.lema(i - d, "ser")) {
            return self.prep(true, j, "en", "Se es bueno «en» algo.".into());
        }
        // «Se trata en un asunto delicado», «huele de quemado».
        if self.es(i, "trata trataba") && ant("se") && self.es(j, "en") && self.es(j + 1, "un una") && cosa(j + 1) && (i < 2 || self.x.abre(i - 1)) {
            return self.prep(false, j, "de", "«Se trata de» algo.".into());
        }
        if self.es_verbo(i) && self.lema(i, "oler saber") && self.es(j, "de") && self.es(j + 1, "quemado gas humedad tabaco limón fresa chocolate menta vainilla naranja café vino pescado ajo cebolla lejía perfume sal") && !(i > 0 && self.es(i - 1, "no nada mucho")) && (self.x.acaba(j + 2) || self.es(j + 2, "en pero y")) {
            return self.prep(false, j, "a", format!("Aquí va «a»: «{} a».", self.t(i)));
        }
        // «Cambió con opinión», «cambiar a idea».
        if self.lema(i, "cambiar") && self.es(j, "con en") && self.es(j + 1, "opinión idea tema ropa") && self.nombre(j + 2).is_none() && self.adjetivos(j + 2).is_empty() {
            return self.prep(true, j, "de", "Se cambia «de» algo.".into());
        }
        // «Es preferible esto que nada», «prefiero té que café».
        if self.es(i, "preferible") || self.es_verbo(i) && self.lema(i, "preferir") {
            let k = if self.es(j, "esto eso nada todo") || self.nombre(j).is_some() && self.determinante(j).is_none() { j + 1 } else { self.grupo(j).filter(|s| !s.choca).map_or(usize::MAX - 9, |s| s.fin) };
            let otra = |q: usize| self.es(q, "nada eso esto") && self.x.acaba(q + 1) || self.nombre(q).is_some() && self.determinante(q).is_none() && !self.es_verbo(q) && self.x.acaba(q + 1);
            if self.es(k, "que") && otra(k + 1) {
                return self.pon(true, k, k + 1, PATRON_GRAMATICA, "Se prefiere una cosa «a» otra.", &["a"]);
            }
        }
        // «Es menor a su hermana», «soy mayor a ti».
        if self.es(i, "mayor menor") && self.es(j, "a") && self.persona_detras(j + 1) && i > 0 && (self.lema(i - 1, "ser parecer") || i > 1 && self.es(i - 1, "mucho bastante algo") && self.lema(i - 2, "ser")) {
            return self.pon(true, j, j + 1, PATRON_GRAMATICA, format!("Se es {} «que» alguien.", self.t(i)), &["que"]);
        }
        // «Es inferior que lo que esperaba».
        if self.es(i, "inferior superior inferiores superiores") && self.es(j, "que") && self.es(j + 1, "lo") && self.es(j + 2, "que") {
            self.pon(true, j, j + 1, PATRON_GRAMATICA, format!("Es «{} a».", self.t(i)), &["a"]);
        }
    }
}
