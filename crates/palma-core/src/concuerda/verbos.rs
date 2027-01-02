//! Verbos que se confunden, que llevan otra preposición o que no concuerdan con lo que viene detrás. Las listas y los ejemplos son propios; la
//! norma, la de la Academia y la que recomienda la Fundéu.
use super::*;

/// El verbo que sobra, el que va, detrás de qué nombres, si es seguro.
const TROCADOS: &[(&str, &str, &str, bool)] = &[
    ("infringir", "infligir", "castigo derrota daño golpe pena tortura sufrimiento humillación herida dolor paliza correctivo", true),
    ("infligir", "infringir", NORMAS_LEMA, true),
    ("enjuagar", "enjugar", "déficit deuda pérdida", true),
    ("enjugar", "enjuagar", "ropa boca vajilla plato vaso pelo cabello arroz lechuga", true),
    ("señalizar", "señalar", "penalti falta córner gol infracción", true),
    ("obtener", "sufrir", "pérdida", true),
    ("afrentar", "afrontar", "problema reto dificultad situación crisis desafío futuro consecuencia peligro miedo pago gasto adversidad", true),
    ("absolver", "absorber", "agua líquido humedad ruido golpe impacto luz calor grasa tinta", true),
    ("absorber", "absolver", "acusado reo imputado pecador procesado", true),
    ("espiar", "expiar", "culpa pecado pena delito condena falta", true),
    ("expiar", "espiar", "vecino vecina conversación enemigo novio novia rival", true),
    ("rallar", "rayar", "puerta coche mesa cristal disco pared suelo pantalla carrocería mueble móvil", true),
    ("rayar", "rallar", "queso pan zanahoria tomate limón coco", true),
    ("rehusar", "reusar", "botella bolsa envase frasco papel ropa", true),
    ("votar", "botar", "pelota balón", true),
    ("botar", "votar", "candidato partido ley presupuesto propuesta moción", true),
    ("grabar", "gravar", "impuesto renta patrimonio herencia", true),
    ("gravar", "grabar", "vídeo video disco canción programa película conversación audio", true),
    ("herrar", "errar", "tiro camino pronóstico disparo penalti cálculo", true),
    ("aprehender", "aprender", "lección inglés idioma lengua oficio", true),
    ("rebelar", "revelar", "secreto misterio identidad verdad foto fotografía dato", true),
    ("cocer", "coser", "botón camisa pantalón vestido falda manga cremallera dobladillo", true),
    ("coser", "cocer", "patata arroz pasta huevo verdura carne garbanzo lenteja marisco", true),
    ("detentar", "ostentar", "récord título marca corona campeonato", true),
    ("prever", "proveer", "alimento víveres suministro", true),
    ("proveer", "prever", "consecuencia problema lluvia riesgo", true),
    ("vencer", "ganar", "partido encuentro torneo campeonato liga carrera copa", false),
];
const NORMAS_LEMA: &str = "ley norma normativa regla reglamento código constitución acuerdo contrato tratado derecho artículo orden";
/// Lo que se hace de golpe y en alto: ahí se «prorrumpe».
const PRORRUMPE: &str = "aplauso aplausos llanto llantos lágrimas sollozos carcajadas risas gritos vítores ovaciones abucheos exclamaciones";
const CUALIDADES: &str = "normal lógico natural necesario justo razonable posible imposible excesivo inaceptable intolerable importante imprescindible conveniente insuficiente";

impl Lector<'_> {
    pub(super) fn de_verbos(&self, i: usize) {
        self.trocados(i);
        self.preposiciones_de_mas(i);
        self.concuerda_detras(i);
        self.de_caracter(i);
        self.millones(i);
    }

    /// La misma forma de otro verbo.
    pub(super) fn de_otro(&self, i: usize, de: &str, a: &str) -> Option<String> {
        if let Some(v) = self.verbos(i).into_iter().find(|v| v.lema == de) {
            return self.conjuga(&Verbo { lema: a.into(), ..v.clone() }, v.modo, v.tiempo, v.persona, v.numero);
        }
        let e = self.lee(i).iter().find(|(l, e)| l == de && e.starts_with("VM"))?.1.clone();
        self.formas(a).iter().find(|f| f.1 == e).map(|f| f.0.clone())
    }

    /// El nombre del complemento que empieza en `j`: «un duro castigo», «pérdidas», «el partido».
    fn complemento(&self, j: usize) -> Option<usize> {
        let mut k = j;
        for _ in 0..3 {
            if self.determinante(k).is_some() || self.cuantia(k).is_some() || !self.adjetivos(k).is_empty() && self.nombre(k + 1).is_some() && !self.x.c(k).is_some_and(|c| c.solo(&["N"])) {
                k += 1;
            }
        }
        self.nombre(k).map(|_| k)
    }

    fn trocados(&self, i: usize) {
        let j = i + 1;
        for (mal, bien, cosas, firme) in TROCADOS {
            if !self.lema(i, mal) {
                continue;
            }
            let Some(k) = self.complemento(j) else { return };
            if !self.nombre(k).is_some_and(|n| en(&n.0, cosas)) || *mal == "enjugar" && self.es(k, "pelo") {
                continue;
            }
            // «En las urnas venció el partido conservador»: ahí el partido es el que gana.
            if *mal == "vencer" && !(i > 0 && self.nombre(i - 1).is_some() && self.determinante(j).is_some() && (self.x.acaba(k + 1) || self.es(k + 1, "por contra ante con en"))) {
                continue;
            }
            let Some(b) = self.de_otro(i, mal, bien) else { return };
            let porque = match *bien {
                "infligir" => "Un daño se inflige; lo que se infringe es una norma.",
                "infringir" => "Una norma se infringe; lo que se inflige es un daño.",
                "enjugar" => "Una deuda se enjuga; lo que se enjuaga es la ropa o la boca.",
                "enjuagar" => "Con agua se enjuaga; enjugar es secar.",
                "señalar" => "El árbitro señala la falta; señalizar es poner señales.",
                "sufrir" => "Las pérdidas no se obtienen: se sufren o se tienen.",
                _ => "Un partido se gana; se vence al rival.",
            };
            return self.pon(*firme, i, j, PATRON_CONFUSION, porque, &[&b]);
        }
        if self.lema(i, "irrumpir") && self.es(j, "en") && self.es(j + 1, PRORRUMPE) && let Some(b) = self.de_otro(i, "irrumpir", "prorrumpir") {
            return self.pon(true, i, j, PATRON_CONFUSION, "En aplausos o en llanto se prorrumpe; se irrumpe en un lugar.", &[&b]);
        }
        if self.lema(i, "irrogar") && i > 0 && self.es(i - 1, "se") && self.complemento(j).is_some_and(|k| self.nombre(k).is_some_and(|n| en(&n.0, "autoridad derecho representación poder facultad mérito competencia potestad función título"))) && let Some(b) = self.de_otro(i, "irrogar", "arrogar") {
            return self.pon(true, i, j, PATRON_CONFUSION, "Uno se arroga una facultad; irrogar es causar un daño.", &[&b]);
        }
        // «La discusión desencadenó en una pelea», pero «la muerte del rey desencadenó en 1830 la guerra».
        if self.lema(i, "desencadenar") && self.es_verbo(i) && !(i > 0 && self.es(i - 1, "se")) && self.es(j, "en") && self.es(j + 1, "un una") && let Some(k) = self.complemento(j + 1) && self.x.acaba(k + 1) && let Some(b) = self.de_otro(i, "desencadenar", "desembocar") {
            self.pon(true, i, j, PATRON_CONFUSION, "Algo desemboca en una cosa o la desencadena, sin «en».", &[&b]);
        }
    }

    fn preposiciones_de_mas(&self, i: usize) {
        let j = i + 1;
        let w = self.t(i);
        // «Se incautó dos kilos».
        if self.lema(i, "incautar") && self.es_verbo(i) && i > 0 && self.es(i - 1, "se") && self.verbos(i).iter().all(|v| v.numero == 'S') && (self.determinante(j).is_some_and(|d| d.1 == 'P') || self.es(j, "dos tres cuatro cinco seis siete ocho nueve diez cien varios varias") || self.x.f.get(j).is_some_and(|f| f.tipo == Tipo::Cifra)) {
            return self.pon(true, i, j, PATRON_GRAMATICA, "Uno se incauta «de» algo, o lo incauta.", &[&format!("{w} de")]);
        }
        if self.lema(i, "propugnar") && self.es_verbo(i) && self.es(j, "por") && (self.determinante(j + 1).is_some() || self.es_infinitivo(j + 1)) {
            return self.pon(true, i, j + 1, PATRON_GRAMATICA, "Se propugna algo, sin «por».", &[w]);
        }
        if self.lema(i, "incumplir") && self.es_verbo(i) && self.es(j, "con") && self.determinante(j + 1).is_some() {
            return self.pon(false, i, j + 1, PATRON_GRAMATICA, "Se incumple algo, sin «con».", &[w]);
        }
        // «Tildar como de derechas».
        if self.lema(i, "tildar tachar") && self.es(j, "como") && self.es(j + 1, "de") {
            return self.pon(true, j, j + 2, PATRON_GRAMATICA, "Aquí sobra «como».", &["de"]);
        }
        if self.lema(i, "tildar") && self.es(j, "como") || self.lema(i, "tachar") && self.es(j, "como") && !self.adjetivos(j + 1).is_empty() && !self.es(j + 1, "si hecho hecha hechos hechas") {
            return self.pon(true, j, j + 1, PATRON_GRAMATICA, format!("Aquí va «de»: «{w} de»."), &["de"]);
        }
        // «El sistema urge de una reforma».
        if self.es(i, "urge urgen urgía urgían") && self.es(j, "de") && self.determinante(j + 1).is_some() && let Some(b) = self.de_otro(i, "urgir", "necesitar") {
            return self.pon(true, i, j + 1, PATRON_GRAMATICA, "Urge lo que hace falta, sin «de».", &[&b, w]);
        }
        if self.lema(i, "centrar") && self.pronominal(i) && self.es(j, "sobre") && self.determinante(j + 1).is_some() && !self.es(j + 2, "terreno") {
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, "Uno se centra «en» algo.", &["en"]);
        }
        if self.es(j, "entrelíneas") && self.lema(i, "leer") {
            return self.pon(true, j, j + 1, PEGADAS, "Son dos palabras.", &["entre líneas"]);
        }
        // «Lo nombraron como director»: el cargo va sin «como».
        if self.lema(i, "nombrar elegir designar proclamar") && self.es(j, "como") && self.nombre(j + 1).is_some_and(|n| en(&n.0, CARGOS)) && !self.es(j + 2, "más menos") && !self.es(i, "electo electa electos electas") {
            return self.pon(false, i, j + 1, PATRON_GRAMATICA, "El cargo va sin «como».", &[w]);
        }
        // «La ley atenta a los derechos de todos»: «atenta» también es «que atiende».
        if self.es(i, "atenta atentan atentó atentaba atentaban") && self.es(j, "a al") && (j + 1..j + 4).any(|k| self.es(k, "derecho derechos ley libertad libertades dignidad seguridad intimidad salud vida integridad moral principios convivencia democracia constitución")) && !self.x.acaba(i) && i > 0 && self.nombre(i - 1).is_some() {
            return self.prep(true, j, "contra", "Se atenta «contra» algo.".into());
        }
        // «El informe pone en relieve los fallos», pero «puso en relieve las letras de la portada».
        if self.es(i, "relieve") && i > 1 && self.es(i - 1, "en") && self.lema(i - 2, "poner") && (self.es(j, "que") || self.determinante(j).is_some() && !(j + 1..j + 3).any(|k| self.es(k, "letra letras título dibujo dibujos figura figuras imagen imágenes inscripción logotipo escudo mapa texto"))) {
            return self.pon(true, i - 1, j, LOCUCION, "Se dice «poner de relieve».", &["de relieve"]);
        }
        // «Iban de paisanos», «vestía de paisana».
        if self.es(i, "paisanos paisana paisanas") && i > 1 && self.es(i - 1, "de") && self.x.acaba(j) && (self.lema(i - 2, "vestir") || self.lema(i - 2, "ir estar trabajar actuar patrullar")) {
            self.pon(true, i, j, LOCUCION, "Se dice «de paisano», sin variar.", &["paisano"]);
        }
    }

    fn concuerda_detras(&self, i: usize) {
        let j = i + 1;
        // «No cabían esperar milagros», «caben recordar sus palabras».
        if self.lema(i, "caber") && self.es_infinitivo(j) && let Some(v) = self.verbos(i).into_iter().find(|v| v.lema == "caber" && v.persona == '3' && v.numero == 'P') && let Some(b) = self.conjuga(&v, v.modo, v.tiempo, '3', 'S') {
            return self.pon(true, i, j, SUJETO, "Delante de un infinitivo, «caber» va en singular.", &[&b]);
        }
        // «No son capaz de entenderlo».
        if self.es(j, "capaz") && self.lema(i, "ser") && self.verbos(i).iter().any(|v| v.numero == 'P') && self.verbos(i).iter().all(|v| v.numero == 'P') {
            return self.pon(true, j, j + 1, ADJETIVO, format!("Concuerda con «{}».", self.t(i)), &["capaces"]);
        }
        let plural = |k: usize| self.es(k, "los las sus mis tus nuestros nuestras estos estas esos esas aquellos aquellas") && self.nombre(k + 1).is_some_and(|n| n.2 == 'P');
        // «Tiene presente las peticiones».
        if self.es(j, "presente") && self.lema(i, "tener") && plural(j + 1) {
            return self.pon(true, j, j + 1, ADJETIVO, format!("Concuerda con «{}».", self.t(j + 2)), &["presentes"]);
        }
        // «Considera normal los elogios», pero «considera normal que…».
        if self.lema(i, "considerar ver creer juzgar encontrar") && self.es_verbo(i) && self.es(j, CUALIDADES) && plural(j + 1) {
            let n = self.nombre(j + 2).unwrap();
            // «Ve lógico las veces que haga falta» no lleva al nombre como complemento si detrás hay otro verbo.
            let Some((lema, clase, ..)) = self.adjetivos(j).into_iter().next() else { return };
            if let Some(b) = self.declina(j, &lema, clase, n.1, 'P') {
                self.pon(self.lema(i, "considerar juzgar"), j, j + 1, ADJETIVO, format!("Concuerda con «{}».", self.t(j + 2)), &[&b]);
            }
        }
    }

    /// «Productos de carácter políticos», «necesidades de tipo biológicas», «de índole político».
    fn de_caracter(&self, i: usize) {
        let j = i + 1;
        if !(i > 0 && self.es(i, "carácter tipo índole naturaleza color") && self.es(i - 1, "de")) || self.nombre(j).is_some() && !self.x.c(j).is_some_and(|c| c.tiene("A")) {
            return;
        }
        let (g, n) = (if self.es(i, "índole naturaleza") { 'F' } else { 'M' }, 'S');
        let a = self.adjetivos(j);
        if a.is_empty() || a.iter().any(|x| (x.2 == g || x.2 == 'C') && (x.3 == n || x.3 == 'N')) || !self.x.acaba(j + 1) && !self.es(j + 1, "y e o u que de en para por con como a") {
            return;
        }
        if let Some(b) = self.declina(j, &a[0].0, a[0].1, g, n) {
            self.pon(true, j, j + 1, ADJETIVO, format!("Concuerda con «{}».", self.t(i)), &[&b]);
        }
    }

    /// «Un millón personas».
    fn millones(&self, i: usize) {
        let j = i + 1;
        if self.es(i, "millón millones") && i > 0 && (self.es(i - 1, "un medio dos tres cuatro cinco seis siete ocho nueve diez once doce quince veinte treinta cuarenta cincuenta sesenta setenta ochenta noventa cien doscientos trescientos quinientos mil varios") || self.x.f[i - 1].tipo == Tipo::Cifra) && !self.es(j, "gracias") && self.x.llana(j) && self.nombre_firme(j).is_some_and(|n| n.2 == 'P') && !self.es_verbo(j) && !self.es(j, "cientos miles millones") {
            self.pon(true, i, j, PATRON_GRAMATICA, format!("Falta «de»: «{} de».", self.t(i)), &[&format!("{} de", self.t(i))]);
        }
    }
}
const CARGOS: &str = "miembro director directora presidente presidenta ministro ministra consejero consejera secretario secretaria alcalde alcaldesa rector rectora jefe jefa portavoz embajador embajadora capitán capitana delegado delegada coordinador coordinadora entrenador entrenadora candidato candidata gerente decano decana tesorero tesorera vicepresidente vicepresidenta gobernador gobernadora obispo juez jueza rey reina";
