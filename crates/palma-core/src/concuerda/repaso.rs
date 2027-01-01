//! Repaso de lo que se escapaba: «las últimas décadas», «les» por «los», «a la gente la cuesta», «convencidos que», «una novela histórico».
//! El código, las listas y los ejemplos son propios.
use super::usos::{ESTADO, PERSONA};
use super::*;

/// Lo que le pasa a alguien: esa persona va con «le» o «les».
const LE_PASA: &str = "convenir costar importar quedar gustar doler apetecer faltar sobrar corresponder bastar urgir ocurrir suceder";
/// Lo que se le hace a alguien con una cosa: la persona va con «le» o «les».
const SE_LE: &str = "pedir negar dar decir regalar ofrecer quitar robar exigir prohibir permitir contar explicar prometer conceder cobrar entregar recortar preguntar";
/// Solo llevan complemento directo: «los vigilan».
const SOLO_LO: &str = "vigilar apilar inspeccionar condenar detener arrestar encarcelar perseguir expulsar visitar admirar odiar contratar entrevistar proteger rescatar secuestrar asesinar abandonar encerrar almacenar destruir reciclar transportar escuchar seguir";
/// Delante del nombre y cambian con él.
const RAICES: &[(&str, &str)] = &[("ultim", "últim"), ("últim", "últim"), ("primer", "primer"), ("segund", "segund"), ("tercer", "tercer"), ("proxim", "próxim"), ("próxim", "próxim"), ("mism", "mism"), ("nuev", "nuev"), ("viej", "viej"), ("otr", "otr"), ("pequeñ", "pequeñ"), ("antigu", "antigu"), ("propi", "propi"), ("verdader", "verdader")];
const ANIMO: &str = "triste serio callado quieto furioso nervioso orgulloso ansioso silencioso temeroso curioso desnudo borracho enfermo sereno pensativo satisfecho agotado cansado sentado parado dormido herido absorto inmóvil resuelto dispuesto decidido seguro rápido rojo claro preciso debido barato caro alto bajo fuerte duro hondo limpio seco lleno directo justo exacto único mutuo juntos junto";

impl Lector<'_> {
    pub(super) fn repaso(&self, i: usize) {
        self.ultimas(i);
        self.han(i);
        self.que_y_quien(i);
        self.les_por_los(i);
        self.a_quien_la(i);
        self.les_cuesta(i);
        self.sobra_o_falta_de(i);
        self.nombre_y_adjetivo(i);
        self.del_verbo(i);
        self.giros(i);
    }

    /// «Los ultimos decadas», «un nuevo casa»: el artículo y el adjetivo van juntos, y con el nombre no.
    fn ultimas(&self, i: usize) {
        let (j, k) = (i + 1, i + 2);
        let Some((fila, c)) = DET[..5].iter().find_map(|f| f.iter().position(|w| *w == self.t(i)).map(|c| (f, c))) else { return };
        let w = self.t(j);
        let Some((r, f)) = ["os", "as", "o", "a"].iter().find_map(|f| w.strip_suffix(f).map(|r| (r, *f))) else { return };
        let Some((_, bien)) = RAICES.iter().find(|x| x.0 == r) else { return };
        // «Decadas», sin tilde, también es un nombre.
        let sin = || {
            let (c, b) = (self.x.llana(k) && self.lee(k).is_empty(), crate::letras::con_tilde(self.t(k)).find(|q| self.p.conoce(q))?);
            self.p.lee_palabra(&b).iter().find(|(_, e)| c && e.starts_with("NC")).and_then(|(l, e)| Some((l.to_string(), e.chars().nth(2)?, e.chars().nth(3)?)))
        };
        let Some((_, g, n)) = self.nombre(k).filter(|_| self.x.c(k).is_some_and(|c| c.solo(&["N"]))).or_else(sin) else { return };
        // «Uno a la playa y el otro montaña».
        if *bien == "otr" && i > 0 && self.es(i - 1, "y e") || self.es(i, "la") && *bien == "primer" && i > 0 && self.es(i - 1, "a de") {
            return;
        }
        let (dg, dn) = (if c % 2 == 0 { 'M' } else { 'F' }, if c < 2 { 'S' } else { 'P' });
        let (ag, an) = (if f.starts_with('o') { 'M' } else { 'F' }, if f.len() == 2 { 'P' } else { 'S' });
        if !matches!(g, 'M' | 'F') || g == dg || (ag, an) != (dg, dn) || n != dn || en(self.t(k), AMBOS) || en(self.t(k), A_TONICA) || sin_tilde(self.t(k)).starts_with("ha") || self.t(k).starts_with(['a', 'á']) || self.es(k + 1, "y e") {
            return;
        }
        let fin = match (g, n) { ('M', 'S') if matches!(*bien, "primer" | "tercer") => "", ('M', 'S') => "o", ('M', _) => "os", (_, 'S') => "a", _ => "as" };
        let d = fila[usize::from(g == 'F') + 2 * usize::from(n == 'P')];
        self.pon(true, i, k, ARTICULO, format!("No concuerda con «{}».", self.t(k)), &[&format!("{d} {bien}{fin}")]);
    }

    /// «Las empresas an digitalisado», «la prensa y la radio a cambiado».
    fn han(&self, i: usize) {
        const M: &str = "Es el verbo «haber», con hache.";
        let w = self.t(i + 1);
        let hecho = self.participio(i + 1) && w.ends_with('o');
        if self.es(i, "an") && (hecho || w.len() > 5 && (w.ends_with("ado") || w.ends_with("ido"))) {
            return self.pon(true, i, i + 1, PARECIDA, M, &["han"]);
        }
        if !self.es(i, "a") || !hecho || self.nombre(i + 1).is_some() && !self.es(i + 2, "el la los las un una a en de") {
            return;
        }
        // Dos nombres con su artículo y una «y» en medio, al empezar la frase.
        for p in i.saturating_sub(5)..i {
            if !self.es(p, "y e") || self.determinante(p + 1).is_none() || !(1..=2).contains(&(i - p - 2)) {
                continue;
            }
            for d in [2, 3] {
                let Some(a) = p.checked_sub(d) else { continue };
                if self.determinante(a).is_some() && (a == 0 || self.x.f[a - 1].tipo == Tipo::Signo) && (a + 1..i).all(|q| self.x.palabra(q) && !self.es_verbo(q)) {
                    return self.pon(true, i, i + 1, PARECIDA, "Es el verbo «haber», y son dos: «han».", &["han"]);
                }
            }
        }
    }

    /// «No está claro de que depende», «no sabe a quien llamar».
    fn que_y_quien(&self, i: usize) {
        let antes = |l: &str| (i.saturating_sub(9)..i).any(|k| self.lema(k, l)) && !(i.saturating_sub(5)..i).any(|k| self.lema(k, "encontrar buscar tener haber"));
        if self.es(i, "que") && i > 2 && self.es(i - 1, "de en con a por") && self.es(i - 2, "claro") && (0..i - 2).any(|k| self.es(k, "no tampoco nunca")) && self.es_verbo(i + 1) {
            return self.pon(false, i, i + 1, TILDE_CONTEXTO, "Es una pregunta dentro de la frase: «qué», con tilde.", &["qué"]);
        }
        if self.es(i, "quien quienes") && i > 0 && self.es(i - 1, "a de con por para en") && self.es_infinitivo(i + 1) && antes("saber decidir preguntar ignorar averiguar aclarar dudar") {
            let b = if self.es(i, "quien") { "quién" } else { "quiénes" };
            self.pon(false, i, i + 1, TILDE_CONTEXTO, format!("Es una pregunta dentro de la frase: «{b}», con tilde."), &[b]);
        }
    }

    /// De qué género es el último nombre en plural antes de `i`.
    fn plural_antes(&self, i: usize) -> Option<char> {
        (0..i).rev().find_map(|k| self.nombre(k).filter(|n| n.2 == 'P' && n.1 != 'C' && !en(&n.0, TIEMPO) && !self.es_verbo(k)).map(|n| n.1))
    }

    /// «Nadie les vigila», «los jefes les guardan bajo llave», «en vez de repartirles entre las aulas».
    fn les_por_los(&self, i: usize) {
        const M: &str = "Si es a quien o lo que se vigila, se guarda o se sigue, va con «los» o «las».";
        if (0..self.x.f.len()).any(|k| self.es(k, "usted ustedes")) {
            return;
        }
        let j = i + 1;
        if self.es(i, "les") && !(i > 0 && self.es(i - 1, "se me te nos os")) {
            if self.verbos(j).is_empty() || !self.verbos(j).iter().any(|v| v.persona == '3' && v.modo != 'M') {
                return;
            }
            let k = j + 1;
            let solo = self.lema(j, SOLO_LO) && (self.x.acaba(k) || self.es(k, "por en con sin desde hasta cuando mientras y e ni porque durante siempre"));
            let estado = self.nombre(k).is_none() && !self.es_verbo(k) && self.adjetivos(k).iter().any(|a| a.3 == 'P');
            let guarda = self.lema(j, "guardar colocar borrar devolver enviar repartir esconder almacenar tirar") && (self.es(k, "bajo sin") || self.es(k, "de") && self.es(k + 1, "un") && self.es(k + 2, "plumazo") || estado && self.lema(j, "devolver dejar guardar enviar")) && self.plural_antes(i).is_some();
            if solo || guarda {
                let b = if self.plural_antes(i) == Some('F') { ["las", "los"] } else { ["los", "las"] };
                self.pon(false, i, j, LE_LES, M, &b);
            }
            return;
        }
        if let Some(r) = self.t(i).strip_suffix("les").filter(|r| r.ends_with('r')) && self.p.lee_palabra(r).iter().any(|(l, e)| e.starts_with("VMN") && en(l, "repartir guardar vigilar colocar apilar borrar almacenar inspeccionar transportar reciclar")) && self.es(j, "entre en bajo sin") && let Some(g) = self.plural_antes(i) {
            let (a, b) = (format!("{r}los"), format!("{r}las"));
            self.pon(false, i, j, LE_LES, M, &if g == 'F' { [b.as_str(), a.as_str()] } else { [a.as_str(), b.as_str()] });
        }
    }

    /// «A la industria la conviene», «a las revistas la importa», «a la plantilla la piden horas extras».
    fn a_quien_la(&self, i: usize) {
        if !self.es(i, "la las lo los") || i < 3 || self.verbos(i + 1).is_empty() {
            return;
        }
        let Some(s) = (i.saturating_sub(7)..i - 1).filter(|a| self.es(*a, "a") && (*a == 0 || self.x.f[*a - 1].tipo == Tipo::Signo || self.es(*a - 1, "y aunque pero que porque cuando si pues e tampoco también"))).find_map(|a| self.grupo(a + 1).filter(|s| (s.fin == i || s.fin + 1 == i && self.es(s.fin, "no ya siempre nunca")) && !s.choca && !en(&s.nucleo, TIEMPO))) else { return };
        let (v, k) = (i + 1, i + 2);
        let pasa = self.lema(v, LE_PASA) && self.verbos(v).iter().any(|v| v.persona == '3') && !(self.lema(v, "importar") && self.es(k, "de desde a"));
        let det = self.determinante(k).is_some();
        let cosa = self.nombre(k + usize::from(det)).filter(|n| !(det && en(&n.0, TIEMPO)) && (det || n.2 == 'P'));
        let hace = !self.es(i, "lo los") && self.lema(v, SE_LE) && self.verbos(v).iter().any(|v| v.persona == '3') && (cosa.is_some() || self.es(k, "que"));
        if pasa || hace {
            // «A la niña la negaron los médicos»: puede ser quien lo hace.
            let duda = hace && !pasa && det && cosa.is_some_and(|n| self.verbos(v).iter().any(|v| v.numero == n.2) && en(&n.0, PERSONA));
            self.pon(!duda, i, v, LE_LA, "La persona a la que le pasa o se le hace algo va con «le» o «les».", &[if s.numero == 'P' { "les" } else { "le" }]);
        }
    }

    /// Si en `k` hay un «le cuesta escribir»: quien va delante no es el sujeto.
    pub(super) fn le_cuesta(&self, k: usize) -> bool {
        k > 0 && self.es(k - 1, "le les") && self.lema(k, "costar gustar encantar apetecer interesar importar convenir doler") && self.es_infinitivo(k + 1)
    }

    /// «Los alumnos les cuesta redactar».
    fn les_cuesta(&self, i: usize) {
        if !self.empieza(i) || self.determinante(i).is_none() {
            return;
        }
        let Some(s) = self.grupo(i).filter(|s| !s.choca && !en(&s.nucleo, TIEMPO)) else { return };
        let v = s.fin + 1 + usize::from(self.es(s.fin, "no"));
        if self.le_cuesta(v) && self.es(v - 1, if s.numero == 'P' { "les" } else { "le" }) {
            let b = if self.es(i, "el") { "al".to_string() } else { format!("a {}", self.t(i)) };
            self.pon(false, i, i + 1, LE_LES, "A quien le cuesta o le gusta algo lleva «a» delante.", &[&b]);
        }
    }

    /// «Comprender de que», «provoca de que», «convencidos que».
    fn sobra_o_falta_de(&self, i: usize) {
        let j = i + 1;
        if self.es(j, "de") && self.es(j + 1, "que") && !self.es_verbo(j + 2) && !(i > 0 && self.es(i - 1, "se me te nos os")) && !(0..i).any(|k| self.es(k, "qué algo nada mucho poco")) {
            let inf = self.t(i).ends_with('r') && self.es_infinitivo(i) && self.nombre(i).is_none() && self.lema(i, "comprender entender creer pensar decir considerar demostrar mostrar garantizar provocar impedir reconocer afirmar suponer implicar");
            let conj = self.es_verbo(i) && self.nombre(i).is_none() && self.lema(i, "provocar implicar significar impedir demostrar garantizar");
            if inf || conj {
                return self.pon(true, j, j + 2, DEQUE, format!("«{}» no lleva «de» delante de «que».", self.t(i)), &["que"]);
            }
        }
        if self.es(i, "convencido convencida convencidos convencidas") && self.es(j, "que") && self.x.palabra(j + 1) && !(i > 0 && self.es(i - 1, "el la los las un una más menos tan")) {
            self.pon(true, j, j + 1, DEQUE, "Aquí falta «de»: «de que».", &["de que"]);
        }
    }

    /// «Una novela histórico», «las clases prácticos», «una bici usado», «el pelo largo y rizada».
    fn nombre_y_adjetivo(&self, i: usize) {
        const HECHOS: &str = "usado perfumado helado rizado dorado salado estampado bordado congelado";
        let j = i + 1;
        let Some((dg, dn)) = self.determinante(i) else { return };
        let Some((l, g, n)) = self.nombre(j).filter(|_| self.x.c(j).is_some_and(|c| c.solo(&["N"])) && self.verbos(j).is_empty() || !self.es(i, "la las los") && !self.es_verbo(j) && self.adjetivos(j).is_empty()) else { return };
        if !matches!(g, 'M' | 'F') || n != dn || dg != 'C' && dg != g || en(self.t(j), AMBOS) || en(self.t(j), A_TONICA) || en(&l, CUANTIA) || en(&l, TIEMPO) && dn == 'S' || en(&l, "mano manito caso pelín expresión palabra término tipo color") || l == "clase" && n == 'S' {
            return;
        }
        let muy = |k: usize| k + usize::from(self.es(k, "muy bastante demasiado poco tan"));
        let mut k = muy(j + 1);
        // «El pelo largo y rizada»: el primero sí concuerda.
        let y = self.adjetivos(k).iter().any(|a| (a.2 == g || a.2 == 'C') && a.3 == n) && !self.es_verbo(k) && self.es(k + 1, "y e") && self.determinante(k + 2).is_none();
        if y {
            k = muy(k + 2);
        }
        if !self.x.llana(k) || self.ya.contains(&self.x.f[k].ini) || !self.x.f[k].sep || en(self.t(k), AMBOS) || !(self.x.acaba(k + 1) || self.es(k + 1, "que en con para por al muy y") || !y && self.es_verbo(k + 1)) {
            return;
        }
        let ad = self.adjetivos(k);
        let Some((al, c, ag, an)) = ad.first().cloned() else { return };
        let hecho = en(self.t(k).trim_end_matches(['s', 'a', 'o']), &HECHOS.replace("o ", " ").replace("gelado", "gelad"));
        if self.lee(k).iter().any(|(_, e)| e.starts_with(['R', 'S', 'I', 'P', 'D'])) || ad.iter().any(|a| (a.2, a.3) != (ag, an)) || ag == 'C' || an == 'N' || an != n || ag == g || en(&al, ESTADO) || en(&al, ANIMO) || en(&al, NO_ATRIBUTO) || en(&al, "perfecto malo bueno cómodo raro justo solo") || !hecho && (c == "VM" || al.ends_with("ado") || !self.verbos(k).is_empty() && !self.es(k, "extraños extrañas")) {
            return;
        }
        // «La mujer médico»: un nombre detrás de otro.
        if self.nombre(k).is_some() && (en(&l, PERSONA) || !self.x.c(k).is_some_and(|c| c.nombre.contains('A')) || y && self.determinante(k + 1).is_some()) || self.x.e(k).is_none_or(|e| e.origen != crate::lexico::Origen::Diccionario || e.frec < 4) {
            return;
        }
        // Nada antes, desde el verbo, con lo que pueda ir: «un jersey de la abuela gastado».
        let desde = (0..i).rev().find(|q| self.x.f[*q].tipo == Tipo::Signo || self.conjugado(*q)).map_or(0, |q| q + 1);
        if self.con_quien(desde, i, ag, an) || i > 0 && self.es(i - 1, "de del") || (0..desde).any(|q| self.es(q, "algo nada lo")) {
            return;
        }
        if let Some(b) = self.declina(k, &al, c, g, n).filter(|b| b != self.t(k)) {
            self.pon(false, k, k + 1, ADJETIVO, format!("No concuerda con «{}».", self.t(j)), &[&b]);
        }
    }

    /// «Nos queda dos kilómetros», «mi primo Luis y su mujer se ha mudado», «Carmen se ha quedado viudo», «mis gafas no los encuentro».
    fn del_verbo(&self, i: usize) {
        const DOS: &str = "dos tres cuatro cinco seis siete ocho nueve diez quince veinte treinta muchos muchas pocos pocas varios varias algunos algunas";
        let j = i + 1;
        let plural = |v: usize| self.verbos(v).into_iter().find(|v| v.persona == '3' && v.numero == 'S' && v.modo == 'I').and_then(|v| self.conjuga(&v, 'I', v.tiempo, '3', 'P'));
        if self.es(i, "me te nos os le les") && self.lema(j, "quedar faltar sobrar") && self.es(j + 1, DOS) && self.nombre(j + 2).is_some_and(|n| n.2 == 'P') && let Some(b) = plural(j) {
            self.pon(true, j, j + 1, SUJETO, format!("Va con «{}»: también en plural.", self.t(j + 2)), &[&b]);
        }
        if i == 0 && self.es(i, "se") && self.es(j, "busca necesita vende alquila compra") && self.x.c(j + 1).is_some_and(|c| c.solo(&["N"])) && self.nombre(j + 1).is_some_and(|n| n.2 == 'P') && let Some(b) = plural(j) {
            self.pon(false, j, j + 1, SUJETO, format!("Va con «{}»: también en plural.", self.t(j + 1)), &[&b]);
        }
        if !self.empieza(i) {
            return;
        }
        // «Tanto tú como yo sabe».
        if self.es(i, "tanto") && self.es(j, "tú él ella ellos ellas usted ustedes") && self.es(j + 1, "como") && self.es(j + 2, "yo") && let Some(v) = self.verbos(j + 3).into_iter().find(|v| v.persona == '3' && v.modo == 'I') && let Some(b) = self.conjuga(&v, 'I', v.tiempo, '1', 'P') {
            return self.pon(true, j + 3, j + 4, SUJETO, "«Tú y yo» somos «nosotros».", &[&b]);
        }
        let se = |k: usize| k + usize::from(self.es(k, "se"));
        let persona = |k: usize| self.determinante(k).is_some_and(|d| d.1 == 'S') && self.nombre(k + 1).is_some_and(|n| en(&n.0, PERSONA) || en(&n.0, "primo cuñado suegro tío abuelo marido esposo"));
        let y = j + 1 + usize::from(self.x.f.get(j + 1).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt)));
        if y > j + 1 && persona(i) && self.es(y, "y") && persona(y + 1) {
            let v = se(y + 3);
            if (self.es_verbo(v) || self.es(v, "ha había")) && let Some(b) = plural(v) {
                return self.pon(false, v, v + 1, SUJETO, "Son dos personas: el verbo va en plural.", &[&b]);
            }
        }
        let Some(s) = self.uno(i) else { return };
        let ella = s.genero == Some('F') && s.numero == 'S' && s.persona == '3' && s.claro;
        let f = s.fin;
        if ella && self.es(f, "se") && self.es(f + 1, "ha había habrá") && self.es(f + 2, "quedado puesto vuelto sentido") && self.x.acaba(f + 4) | self.es(f + 4, "con de por desde muy y") && let Some(ad) = self.adjetivo_claro(f + 3, false).filter(|a| a.2 == 'M' && a.3 == 'S') {
            return self.suelta(f + 3, &ad, 'F', 'S', self.t(f - 1));
        }
        if ella && self.es(f, "vive vivía está estaba") && self.es(f + 1, "solo") && (self.x.acaba(f + 2) || self.es(f + 2, "desde")) {
            return self.pon(false, f + 1, f + 2, ADJETIVO, format!("No concuerda con «{}».", self.t(f - 1)), &["sola"]);
        }
        // «Mis gafas no los encuentro»: el verbo es de «yo», y lo de delante es lo que no encuentra.
        let p = f + usize::from(self.es(f, "no ya nunca siempre"));
        let bien = match (s.genero, s.numero) { (Some('F'), 'P') => "las", (Some('M'), 'P') => "los", (Some('F'), _) => "la", _ => return };
        if s.persona == '3' && !s.choca && !s.nucleo.is_empty() && !en(&s.nucleo, TIEMPO) && self.determinante(i).is_some() && self.es(p, "los las la") && self.t(p) != bien && !self.verbos(p + 1).is_empty() && self.verbos(p + 1).iter().all(|v| v.persona == '1' && v.numero == 'S') && !(i..p).any(|q| self.nombre(q).is_some_and(|n| n.0 != s.nucleo)) && self.x.acaba(p + 2) {
            self.pon(false, p, p + 1, ARTICULO, format!("No concuerda con «{}».", self.t(f - 1)), &[bien]);
        }
    }

    fn giros(&self, i: usize) {
        let j = i + 1;
        // «Entré a dentro de la tienda».
        if self.es(i, "a") && self.es(j, "dentro") && i > 0 && self.lema(i - 1, "entrar ir pasar meter mirar") {
            return self.pon(true, i, j + 1, PATRON_GRAMATICA, "«Dentro» no lleva «a» delante.", &["dentro"]);
        }
        // «Es más mayor que yo».
        if self.es(i, "más") && self.es(j, "mayor mayores") && self.es(j + 1, "que") {
            return self.pon(true, i, j + 1, PATRON_GRAMATICA, "«Mayor» ya quiere decir «más».", &[self.t(j)]);
        }
        // «Me dijo el misma cosa», «fue la último en irse».
        if self.es(i, "el") && self.es(j, "misma") {
            return self.pon(true, i, j, ARTICULO, "No concuerda con «misma».", &["la"]);
        }
        if self.es(i, "la") && self.es(j, "último primero") && self.es(j + 1, "en") && self.es_infinitivo(j + 2) {
            return self.pon(true, j, j + 1, ADJETIVO, "No concuerda con «la».", &[if self.es(j, "último") { "última" } else { "primera" }]);
        }
        // «Ustedes os equivocáis».
        if self.es(i, "ustedes") && self.es(j, "os") && let Some(v) = self.verbos(j + 1).into_iter().find(|v| v.persona == '2' && v.numero == 'P' && v.modo != 'M') && let Some(b) = self.conjuga(&v, v.modo, v.tiempo, '3', 'P') {
            return self.pon(true, j, j + 2, SUJETO, "Con «ustedes» se dice «se»; con «vosotros», «os».", &[&format!("se {b}")]);
        }
        // «La empresa que trabajo está en Getafe».
        if self.es(j, "que") && i > 0 && let Some((g, n)) = self.determinante(i - 1).filter(|d| d.0 != 'C') && self.nombre(i).is_some_and(|x| en(&x.0, "casa piso empresa oficina ciudad pueblo barrio calle país edificio fábrica tienda hospital colegio escuela")) && self.lema(j + 1, "vivir trabajar estudiar") && self.verbos(j + 1).iter().any(|v| matches!(v.persona, '1' | '2') && v.modo == 'I') && (self.es(j + 2, "es está tiene era estaba") || self.x.acaba(j + 2)) {
            let b = match (g, n) { ('F', 'S') => "en la que", ('M', 'S') => "en el que", ('F', _) => "en las que", _ => "en los que" };
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, format!("Se vive, se trabaja o se estudia «en» ese sitio: «{b}»."), &[b]);
        }
        // «Se cayó en la escalera abajo».
        if self.es(i, "en") && self.es(j, "la las el") && self.es(j + 1, "escalera escaleras cuesta ladera monte calle") && self.es(j + 2, "abajo arriba") {
            return self.pon(true, i, j, PATRON_GRAMATICA, "Delante de «abajo» o «arriba» se dice «por».", &["por"]);
        }
        // «Se rio en mí», «estudia de ser médico».
        if self.lema(i, "reír") && self.es(j, "en a") && self.es(j + 1, "mí ti él ella ellos ellas nosotros") && self.pronominal(i) {
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, "Uno se ríe «de» alguien.", &["de"]);
        }
        if self.lema(i, "estudiar") && self.es_verbo(i) && self.es(j, "de") && self.es(j + 1, "ser") {
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, "Se estudia «para» ser algo.", &["para"]);
        }
        // «Tiene alergia de los gatos», «tengo miedo con las alturas», «es aficionado de la pesca».
        if self.es(i, "alergia miedo") && i > 0 && self.lema(i - 1, "tener dar") && self.es(j, if self.es(i, "miedo") { "con" } else { "de" }) && self.determinante(j + 1).is_some_and(|d| d.1 == 'P') {
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, format!("Aquí se dice «{} a».", self.t(i)), &["a"]);
        }
        if self.es(i, "aficionado aficionada aficionados aficionadas") && i > 0 && self.lema(i - 1, "ser") && self.es(j, "de") && self.es(j + 1, "la las los") && self.nombre(j + 2).is_some() && !empieza_mayuscula(&self.x.f[j + 2].txt) {
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, "Se es aficionado «a» algo.", &["a"]);
        }
        // «Quedamos a vernos el martes».
        if self.lema(i, "quedar") && self.es_verbo(i) && self.es(j, "a") && self.es(j + 1, "vernos verse veros") {
            return self.pon(false, j, j + 1, PATRON_GRAMATICA, "Se queda «para» verse o «en» verse.", &["para", "en"]);
        }
        // «Cambié el vestido con otro».
        if self.es(i, "con") && self.es(j, "otro otra otros otras") && self.x.acaba(j + 1) && i > 2 && self.lema(i - 3, "cambiar") && self.determinante(i - 2).is_some() {
            return self.pon(false, i, j, PATRON_GRAMATICA, "Una cosa se cambia «por» otra.", &["por"]);
        }
        // «Le mandé una postal a mis tíos».
        if self.es(i, "le") && self.es_verbo(j) && self.determinante(j + 1).is_some() && self.lee(j + 2).iter().any(|(_, e)| e.starts_with("NC")) && !self.es(j + 2, "miedo") && self.es(j + 3, "a") && self.es(j + 4, "mis tus sus nuestros nuestras los las") && self.nombre(j + 5).is_some_and(|n| n.2 == 'P' && (en(&n.0, PERSONA) || en(&n.0, "tío primo abuelo padre hijo hermano amigo vecino alumno compañero cliente cuñado suegro sobrino nieto"))) {
            return self.pon(false, i, j, LE_LES, format!("Va con «{}»: también en plural.", self.t(j + 5)), &["les"]);
        }
        // «Siento mucho que no te encuentras bien».
        if self.es(i, "que") && i > 1 && self.es(i - 1, "mucho") && self.es(i - 2, "siento lamento sentimos lamentamos") {
            let v = j + usize::from(self.es(j, "no"));
            let v = v + usize::from(self.es(v, "te se os me nos le les lo la"));
            if self.es_verbo(v) && let Some(q) = self.verbos(v).into_iter().find(|q| q.modo == 'I' && q.tiempo == 'P') && !self.verbos(v).iter().any(|q| q.modo == 'S') && let Some(b) = self.conjuga(&q, 'S', 'P', q.persona, q.numero) {
                return self.pon(true, v, v + 1, MODO, "Detrás de «siento que», con pena, va el subjuntivo.", &[&b]);
            }
        }
        // «Aparcó detrás el hospital».
        if self.es(i, "detrás delante encima debajo enfrente") && self.es(j, "el la los las") && self.nombre(j + 1).is_some() && self.x.acaba(j + 2) && i > 0 && self.es_verbo(i - 1) && self.lema(i - 1, "aparcar estar poner dejar quedar vivir esconder sentar") {
            let b = if self.es(j, "el") { format!("{} del", self.t(i)) } else { format!("{} de {}", self.t(i), self.t(j)) };
            return self.pon(false, i, j + 1, PATRON_GRAMATICA, "Aquí falta «de».", &[&b]);
        }
        // «Hablar por el teléfono».
        if self.es(i, "por") && self.es(j, "el") && self.es(j + 1, "teléfono") && (self.x.acaba(j + 2) || self.es(j + 2, "con")) && i > 0 && self.lema(i - 1, "hablar llamar") {
            return self.pon(false, i, j + 1, PATRON_GRAMATICA, "Se habla «por teléfono».", &["por"]);
        }
        // «Salimos a las ocho por la tarde».
        if self.es(i, "por") && i > 2 && self.es(i - 2, "las") && self.es(i - 3, "a") && self.es(i - 1, "dos tres cuatro cinco seis siete ocho nueve diez once doce") && self.es(j, "la") && self.es(j + 1, "tarde mañana noche") {
            return self.pon(false, i, j, PATRON_GRAMATICA, "Con la hora se dice «de la mañana», «de la tarde».", &["de"]);
        }
        // «Aprende a leer y de escribir».
        if self.es(i, "de") && i > 2 && self.es(i - 1, "y") && self.es_infinitivo(j) && self.es_infinitivo(i - 2) && self.es(i - 3, "a") && self.nombre(i - 2).is_none() && !(0..i - 3).any(|k| self.es(k, "de") && self.es_infinitivo(k + 1)) {
            return self.pon(false, i, j, PATRON_GRAMATICA, "Va con la misma preposición que lo anterior.", &["a"]);
        }
        // «La mujer quien vino ayer».
        if self.es(j, "quien") && i > 0 && self.determinante(i - 1).is_some() && self.nombre(i).is_some_and(|n| en(&n.0, PERSONA)) && !self.verbos(j + 1).is_empty() && !(0..i).any(|k| self.lema(k, "ser")) {
            return self.pon(false, j, j + 1, ARTICULO, "Detrás de su nombre y sin coma va «que».", &["que"]);
        }
        // «Vino todos mis amigos».
        if self.es(j, "todos todas") && self.es(j + 1, "mis tus sus los las nuestros nuestras") && self.nombre(j + 2).is_some_and(|n| n.2 == 'P' && !en(&n.0, TIEMPO)) && (self.es_verbo(i) || i == 0) && !(i > 0 && self.es(i - 1, "lo la los las que")) && let Some(v) = self.verbos(i).into_iter().find(|v| v.persona == '3' && v.numero == 'S' && v.modo == 'I' && en(&v.lema, "venir llegar salir entrar asistir acudir faltar")) && let Some(b) = self.conjuga(&v, 'I', v.tiempo, '3', 'P') {
            self.pon(true, i, j, SUJETO, format!("Va con «{}»: también en plural.", self.t(j + 2)), &[&b]);
        }
    }
}
