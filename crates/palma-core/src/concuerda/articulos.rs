//! «Les perros», «le casa», «lo coches»: «le», «les» y «lo» escritos donde va el artículo.
//! «Le» y «les» nunca son artículos, y «lo» no va delante de un nombre (Nueva gramática, 14.1 y 14.9). El código y los ejemplos son propios.
use super::*;

const PREPOSICION: &str = "a ante bajo con contra de desde durante en entre hacia hasta mediante para por sin sobre tras según";
/// Van delante del nombre: «les otras personas», «le primera casa».
const DELANTE: &str = "otro otra otros otras nuevo nueva nuevos nuevas viejo vieja viejos viejas buen buena buenos buenas mal mala malos malas gran grandes mejor mejores peor peores primer primera primeros primeras último última últimos últimas segundo segunda tercer tercera mismo misma mismos mismas propio propia propios propias pequeño pequeña pequeños pequeñas próximo próxima próximos próximas antiguo antigua antiguos antiguas pobre pobres dos tres cuatro cinco seis siete ocho nueve diez";
/// Lo que se escribe por un verbo: «lo vez», «le tubo que pagar», «lo boy a hacer».
const POR_VERBO: &str = "vez tubo tubos ciento baya bayas valla vallas ases as voz haz echo hecho hechos iva ves tasa taza asia hacia haya pus suerte";
/// «Comme le cristal», «les fleurs et le vin»: eso es francés.
const FRANCES: &str = "comme par des et du des dans sur une est comme ses qui au aux je il ils nous vous avec pour votre notre tous ces cette ce sont fleurs";

/// Detrás de estas no cabe un pronombre: «en le casa», «de le cuenta». Con «hasta le gana» o «según lo hayas» sí.
const FIRMES: &str = "a con de en por sin";

impl Lector<'_> {
    /// «Le costo mucho», «lo veras», «le salia»: un verbo sin su tilde.
    fn verbo_sin_tilde(&self, j: usize) -> bool {
        let w = self.t(j);
        let (r, s) = w.strip_suffix('s').map_or((w, ""), |r| (r, "s"));
        let con = |fin: &str, tilde: &str| r.strip_suffix(fin).is_some_and(|r| self.p.lee_palabra(&format!("{r}{tilde}{s}")).iter().any(|(_, e)| e.starts_with("VMI") || e.starts_with("VSI") || e.starts_with("VAI")));
        con("ia", "ía") || con("a", "á") || con("o", "ó") || con("e", "é")
    }

    /// El nombre de `j`, si no puede ser otra cosa, o también verbo si `verbo`: género y número.
    fn nombre_de(&self, j: usize, verbo: bool) -> Option<(char, char)> {
        // «En le investigacion»: la tilde la pide otra regla.
        let w = self.t(j);
        if self.x.llana(j) && w.len() > 6 && (w.ends_with("cion") || w.ends_with("sion")) {
            return Some(('F', 'S'));
        }
        let (_, g, n) = self.nombre(j)?;
        let verbal = self.lee(j).iter().any(|(_, e)| e.starts_with('V')) || self.x.c(j).is_some_and(|c| c.verbal || c.verbo > 0) || self.verbo_sin_tilde(j);
        let otra = self.lee(j).iter().any(|(_, e)| e.starts_with(['R', 'P', 'D', 'S', 'C', 'I']));
        (!otra && (verbo || !verbal)).then_some((g, n))
    }

    /// Si la palabra existe, aunque le falte la tilde.
    fn sabida(&self, w: &str) -> bool {
        let hay = |w: &str| self.x.lx.busca(w).is_some_and(|e| e.origen != crate::lexico::Origen::Vista) || self.p.conoce(w);
        hay(w) || crate::letras::con_tilde(w).any(|q| hay(&q))
    }

    pub(super) fn le_articulo(&self, i: usize) {
        if !self.es(i, "le les lo") || i > 0 && self.es(i - 1, "me te se nos os") {
            return;
        }
        let j = i + 1;
        if !self.x.palabra(j) {
            return;
        }
        let lo = self.es(i, "lo");
        if !lo && (0..self.x.f.len()).any(|q| self.es(q, FRANCES)) {
            return;
        }
        if self.es(i, "les") && self.es(j, "demás cuales") {
            return self.pon(true, i, j, ARTICULO, "«Les» no es un artículo.", &["los", "las"]);
        }
        let tras = i > 0 && self.es(i - 1, PREPOSICION);
        // «Decir le cosas», «dando les comida»: es el pronombre, mal separado.
        if i > 0 && !tras && (self.es_infinitivo(i - 1) || self.es_gerundio(i - 1)) || self.es(j, POR_VERBO) && !tras {
            return;
        }
        // «Lo perro se escapó»: esos adjetivos son antes nombres.
        if lo && self.x.abre(i) && self.es(j, "perro burro cerdo niño hermano vecino amigo") && (self.es_verbo(j + 1) || self.es(j + 1, "se me te nos") && self.es_verbo(j + 2)) {
            return self.pon(false, i, j, ARTICULO, format!("«Lo» no va delante de un nombre como «{}».", self.t(j)), &["el"]);
        }
        // «A lo bestia», «a lo sumo»; «lo clave», «lo humano», «lo amigos que son».
        // «Lo perros», en cambio, no es nada: en plural hace falta un «que» detrás.
        let adj = lo && !self.adjetivos(j).is_empty();
        if lo && i > 0 && self.es(i - 1, "a") || adj && (!self.t(j).ends_with('s') || (j + 1..j + 7).any(|q| self.es(q, "que"))) {
            return;
        }
        let k = if !lo && self.es(j, DELANTE) { j + 1 } else { j };
        // «Le casa es muy grande»: dos verbos seguidos no puede haber.
        let sigue = !lo && k == j && (i == 0 || self.x.f[i - 1].tipo == Tipo::Signo) && self.es_verbo(k + 1) && !self.es_infinitivo(k + 1);
        // «Engraissera le sol fumant», «baciamo le mani»: si lo de alrededor tampoco es español, es una cita.
        let cerca: Vec<usize> = (i.saturating_sub(5)..(k + 6).min(self.x.f.len())).filter(|q| self.x.palabra(*q)).collect();
        let raras = cerca.iter().copied().filter(|q| !empieza_mayuscula(&self.x.f[*q].txt) && self.x.muda[*q] | !self.sabida(self.t(*q))).count();
        if !lo && raras > 1 && raras * 3 > cerca.len() {
            return;
        }
        let limpio = self.nombre_de(k, k > j || i > 0 && self.es(i - 1, FIRMES) && self.x.llana(i));
        let Some((g, n)) = limpio.or_else(|| if sigue { self.nombre_de(k, true) } else { None }) else { return };
        // «Lo paletos que sois», «depende de lo crack que seas».
        if lo && self.es(k + 1, "que") && (k + 2..k + 5).any(|q| self.lee(q).iter().any(|(l, e)| e.starts_with('V') && en(l, "ser estar parecer andar poner volver"))) {
            return;
        }
        let n = if n == 'N' { if self.es(i, "les") || i > 0 && self.es(i - 1, "todos todas") { 'P' } else { 'S' } } else { n };
        let manda = i > 0 && !tras && self.verbos(i - 1).iter().any(|v| v.modo == 'M');
        let firme = limpio.is_some() && !manda && !adj && !(lo && (n == 'S' || self.es(k + 1, "que")));
        let bien: &[&str] = match (g, n) {
            ('F', 'S') if k == j && en(self.t(j), A_TONICA) => &["el"],
            ('F', 'S') => &["la"],
            ('F', _) => &["las"],
            ('C', 'S') => &["el", "la"],
            ('C', _) => &["los", "las"],
            (_, 'S') => &["el"],
            _ => &["los"],
        };
        let msg = if lo { format!("«Lo» no va delante de un nombre como «{}».", self.t(k)) } else { format!("«{}» no es un artículo: delante de «{}» va «{}».", self.t(i), self.t(k), bien[0]) };
        // «A le perro», «de le perro»: con «el» se contrae.
        if bien[0] == "el" && i > 0 && self.es(i - 1, "a de") {
            return self.pon(firme, i - 1, j, ARTICULO, msg, &[if self.es(i - 1, "a") { "al" } else { "del" }]);
        }
        self.pon(firme, i, j, ARTICULO, msg, bien);
    }
}
