//! El tiempo del verbo y cuándo pasa: «ayer voy», «la próxima semana estuve», «creía que estás». Y los pronombres que no casan con lo que repiten.
use super::usos::{LUGAR, PERSONA};
use super::*;

impl Lector<'_> {
    pub(super) fn epoca(&self, i: usize) {
        if self.x.f[i].tipo != Tipo::Palabra {
            return;
        }
        self.cuando_pasa(i);
        self.dicho_antes(i);
        self.pegado_que_no_casa(i);
        self.relativo_suelto(i);
        self.personas(i);
        self.lo_de_antes(i);
        self.le_gusta(i);
        self.hay_que(i);
    }

    /// Cambia el tiempo del verbo de `k`; si dos formas del presente valen, la de la persona que diga más.
    fn cambia_tiempo(&self, k: usize, v: &Verbo, tiempo: char, porque: &str) {
        if let Some(b) = self.conjuga(v, 'I', tiempo, v.persona, v.numero).filter(|b| b != self.t(k)) {
            self.pon(false, k, k + 1, MODO, porque, &[&b]);
        }
    }

    /// El verbo de `k` si solo puede ir en uno de esos tiempos de indicativo.
    fn solo_tiempo(&self, k: usize, tiempos: &str) -> Option<Verbo> {
        let mut v: Vec<Verbo> = self.verbos(k).into_iter().filter(|v| v.modo != 'M').collect();
        // «Salgo» es de «salir», no de «salgar»; «eres», de «ser».
        if v.iter().any(|x| x.lema != v[0].lema) {
            let frec = |l: &str| self.x.lx.busca(l).map_or(0, |e| e.frec);
            let m = v.iter().max_by_key(|x| frec(&x.lema)).map(|x| x.lema.clone())?;
            v.retain(|x| x.lema == m);
        }
        v.iter().all(|v| v.modo == 'I' && tiempos.contains(v.tiempo)).then(|| v.first().cloned()).flatten()
    }

    /// Si entre `a` y `b` hay un verbo en alguno de esos tiempos.
    fn hay_tiempo(&self, a: usize, b: usize, tiempos: &str) -> bool {
        (a..b.min(self.x.f.len())).any(|k| (self.es_verbo(k) || k > 0 && self.es(k - 1, "me te se no le")) && self.solo_tiempo(k, tiempos).is_some())
    }

    fn cuando_pasa(&self, i: usize) {
        if !self.x.abre(i) {
            return;
        }
        let n = self.x.f.len();
        let unidad = "semana mes año verano invierno otoño primavera lunes martes miércoles jueves viernes sábado domingo noche curso";
        // Dónde acaba lo que dice cuándo, y si ya pasó, está por venir o duraba.
        let (mut j, epoca) = if self.es(i, "ayer anoche anteayer antier") {
            (i + 1, 'S')
        } else if self.es(i, "el la") && self.es(i + 1, unidad) && self.es(i + 2, "pasado pasada") {
            (i + 3, 'S')
        } else if self.es(i, "el este") && self.es(i + 1, "fin") && self.es(i + 2, "de") && self.es(i + 3, "semana") && self.es(i + 4, "pasado") {
            (i + 5, 'S')
        } else if self.es(i, "antes") && self.lema(i + 1, "vivir trabajar fumar jugar salir") && self.verbos(i + 1).iter().any(|v| v.persona == '1') {
            (i + 1, 'I')
        } else if self.es(i, "la el") && self.es(i + 1, "próxima próximo") && self.es(i + 2, unidad) {
            (i + 3, 'F')
        } else if self.es(i, "la el") && self.es(i + 1, unidad) && (self.es(i + 2, "que") && self.es(i + 3, "viene")) {
            (i + 4, 'F')
        } else if self.es(i, "hace") && (i + 2..i + 4).any(|k| self.nombre(k).is_some_and(|n| en(&n.0, "minuto segundo hora rato día semana mes año"))) && !self.es(i + 1, "ya") {
            let k = (i + 2..i + 4).find(|k| self.nombre(*k).is_some_and(|n| en(&n.0, "minuto segundo hora rato día semana mes año"))).unwrap_or(i + 2);
            (k + 1, if self.nombre(k).is_some_and(|n| en(&n.0, "minuto segundo rato")) { 'S' } else { 's' })
        } else if self.es(i, "en") && self.x.f.get(i + 1).is_some_and(|f| f.tipo == Tipo::Cifra && f.txt.len() == 4 && (f.txt.starts_with("19") || f.txt.starts_with("20"))) {
            (i + 2, 's')
        } else if self.es(i, "de") && self.es(i + 1, "pequeño pequeña pequeños pequeñas niño niña niños niñas joven jóvenes") {
            (i + 2, 'I')
        } else {
            return;
        };
        let momento = self.es(j, "por al a") && (self.es(j + 1, "mediodía") || self.es(j + 1, "la") && self.es(j + 2, "mañana tarde noche"));
        if momento {
            j += if self.es(j, "al") { 2 } else { 3 };
        }
        if self.t(j) == "," {
            j += 1;
        }
        while self.es(j, CLITICOS) || self.es(j, "yo nosotros siempre") {
            j += 1;
        }
        // «Ayer como demasiado»: aquí «como» es de comer.
        let come = self.es(j, "como") && self.es(j + 1, "demasiado mucho poco") && epoca == 'S';
        // «De pequeño juego en esa plaza», «el mes pasado trabajo todos los sábados».
        let yo = self.x.llana(j) && self.t(j).ends_with('o') && self.determinante(j - 1).is_none() && self.verbos(j).iter().any(|v| v.persona == '1') && self.es(j + 1, "en todos todas todo mucho demasiado con al el la los las un una") && (self.adjetivos(j).is_empty() || self.es(j, "vivo"));
        if !self.es_verbo(j) && !(j > i && self.es(j - 1, "me te se nos os le les no") && !self.verbos(j).is_empty()) && !come && !yo || self.es(j, "hace es son hay era dice según mira parece creo") {
            return;
        }
        let fin = (j + 1..n).find(|k| self.es(*k, ". ; :")).unwrap_or(n);
        if epoca == 'F' {
            // «La próxima semana estuve de viaje».
            if let Some(v) = self.solo_tiempo(j, "S") {
                self.cambia_tiempo(j, &v, 'F', "Aún no ha pasado: el verbo va en futuro.");
            }
            return;
        }
        // «Anoche cenamos pizza y vemos una serie».
        if epoca == 'S' && self.solo_tiempo(j, "P").is_none() && let Some(y) = (j + 1..fin).find(|k| self.es(*k, "y")) && !(j + 1..y).any(|k| self.es_verbo(k)) {
            let k = (y + 1..y + 4).find(|k| !self.es(*k, CLITICOS)).unwrap_or(y + 1);
            if self.es_verbo(k) && let Some(w) = self.solo_tiempo(k, "P").filter(|w| w.persona == '1' && self.verbos(j).iter().any(|v| v.persona == '1' && v.numero == w.numero && matches!(v.tiempo, 'S'))) && !en(&w.lema, "haber creer saber pensar") && !self.es(k, "creo estoy") {
                self.cambia_tiempo(k, &w, 'S', "Ya pasó: el verbo va en pasado.");
            }
            return;
        }
        let Some(v) = self.solo_tiempo(j, "P").or_else(|| come.then(|| self.verbos(j).into_iter().find(|v| v.lema == "comer")).flatten()) else { return };
        if en(&v.lema, "haber hacer decir creer saber suponer imaginar pensar ser") || epoca == 's' && v.persona == '3' && !self.es(j + 1, "mi mis") || self.es(j - 1, "me te se le nos") && v.persona == '1' && self.t(j).ends_with('o') {
            return;
        }
        let otra_pasada = self.hay_tiempo(j + 1, fin, "SI");
        // «Ayer voy y me dice»: contar lo pasado en presente está bien.
        let otra_presente = (j + 1..fin).any(|k| (self.es_verbo(k) || self.es(k - 1, "me te se no le")) && self.solo_tiempo(k, "P").is_some());
        if otra_presente || epoca == 's' && !otra_pasada || v.persona == '3' && !otra_pasada && epoca != 'I' {
            return;
        }
        match epoca {
            'I' => self.cambia_tiempo(j, &v, 'I', "Cuenta cómo era antes: el verbo va en pasado."),
            's' if (j + 1..fin).any(|k| self.es_verbo(k) && self.solo_tiempo(k, "I").is_some()) => self.cambia_tiempo(j, &v, 'I', "Ya pasó: el verbo va en pasado."),
            _ => self.cambia_tiempo(j, &v, 'S', "Ya pasó: el verbo va en pasado."),
        }
    }

    /// «Creía que estás enfermo», «me prometió que vendrá, pero no vino».
    fn dicho_antes(&self, i: usize) {
        let j = i + 1;
        let n = self.x.f.len();
        // «Cuando llegó mañana, se lo diré».
        if self.es(i, "cuando") && self.x.abre(i) && let Some(k) = self.verbo_de(j) && let Some(v) = self.solo_tiempo(k, "S") && (self.es(k + 1, "mañana") || self.es(k + 1, "la") && self.es(k + 2, "próxima")) && self.hay_tiempo(k + 2, n, "F") && let Some(b) = self.conjuga(&v, 'S', 'P', v.persona, v.numero) {
            return self.pon(true, k, k + 1, MODO, "Aún no ha pasado: detrás de «cuando», subjuntivo.", &[&b]);
        }
        self.a_la_vez(i);
        // «Mientras estaré aquí, nadie te molestará».
        if self.es(i, "mientras") && self.x.abre(i) && !self.es(j, "que tanto") && let Some(k) = self.verbo_de(j) && let Some(v) = self.solo_tiempo(k, "F") && !(j..k).any(|q| self.es(q, "yo tú él ella ellos ellas")) && self.hay_tiempo(k + 1, n, "F") && let Some(b) = self.conjuga(&v, 'S', 'P', v.persona, v.numero) {
            return self.pon(false, k, k + 1, MODO, "Detrás de «mientras» no va el futuro.", &[&b]);
        }
        // «Si no estaríamos en casa, llámame».
        if self.es(i, "si") && self.x.abre(i) && let Some(k) = self.verbo_de(j + usize::from(self.es(j, "no"))) && let Some(v) = self.solo_tiempo(k, "C") && let Some(c) = (k + 1..n).find(|q| self.t(*q) == ",") && self.lee(c + 1).iter().any(|(_, e)| e.starts_with("VMM") && e.contains(":PP")) && let Some(b) = self.conjuga(&v, 'I', 'P', v.persona, v.numero) {
            return self.pon(true, k, k + 1, MODO, format!("Detrás de «si» no va «{}».", self.t(k)), &[&b]);
        }
        if self.pregunta() || !self.es_verbo(i) {
            return;
        }
        let Some(v) = self.solo_tiempo(i, "SI") else { return };
        let nexo = self.es(j, "que") || self.es(j, "si") && en(&v.lema, "preguntar");
        if !nexo || i > 0 && self.es(i - 1, "se") {
            return;
        }
        let Some(k) = self.verbo_de(j + 1).filter(|k| !(j + 1..*k).any(|q| self.es(q, "lo que cuando si"))) else { return };
        // «Creía que estás enfermo», «no sabía que eres de Burgos».
        let creia = (v.tiempo == 'I' || v.lema == "pensar" && v.persona == '1') && (en(&v.lema, "creer pensar suponer imaginar") || v.lema == "saber" && i > 0 && self.es(i - 1, "no"));
        let p = self.solo_tiempo(k, "PF");
        if creia && let Some(p) = &p && (p.persona != '3' || v.lema != "saber" && p.tiempo == 'P' && en(&p.lema, "estar tener ir venir querer haber poder")) && !(i > 0 && self.es(i - 1, "ya siempre")) {
            return self.cambia_tiempo(k, p, if p.tiempo == 'F' { 'C' } else { 'I' }, "Lo que se creía antes va también en pasado.");
        }
        // Lo que se dijo no se cumplió, o se cuenta entero en pasado.
        let fin = (k + 1..n).find(|q| self.es(*q, ". ; :")).unwrap_or(n);
        let luego = (k + 1..fin).find(|q| self.es(*q, "pero y") && (self.t(q - 1) == "," || self.es(j, "si"))).is_some_and(|q| self.hay_tiempo(q + 1, fin, "S"));
        if luego && en(&v.lema, "prometer jurar asegurar avisar decir preguntar contestar responder") && v.tiempo == 'S' && let Some(p) = &p && (p.tiempo == 'F' || v.lema == "preguntar" || en(&p.lema, "venir ir llegar llamar")) {
            self.cambia_tiempo(k, p, if p.tiempo == 'F' { 'C' } else { 'I' }, "Lo que se dijo entonces va también en pasado.");
        }
    }

    /// «Cuando era niño, juego en la calle», «mientras cocinaba, suena el teléfono», «llovía cuando salgo del cine».
    fn a_la_vez(&self, i: usize) {
        if !self.es(i, "cuando mientras") || self.pregunta() {
            return;
        }
        let fuera = "hacer haber creer saber pensar recordar decir parecer suponer seguir significar poder deber querer ver conocer ser";
        let Some(k) = self.verbo_de(i + 1) else { return };
        if self.x.abre(i) {
            let Some(s) = self.solo_tiempo(k, "SI") else { return };
            let Some(c) = (k + 1..k + 8).find(|q| self.x.f.get(*q).is_none_or(|f| f.tipo == Tipo::Signo)).filter(|c| self.t(*c) == ",") else { return };
            let Some(m) = self.verbo_de(c + 1).or_else(|| (self.verbos(c + 1).iter().any(|v| v.persona == '1') && self.es(c + 2, "mucho en con a")).then_some(c + 1)) else { return };
            let p = self.verbos(m).into_iter().find(|v| v.modo == 'I' && v.tiempo == 'P' && (self.es_verbo(m) || v.persona == '1')).filter(|v| !en(&v.lema, fuera));
            let Some(p) = p.filter(|_| self.verbos(m).iter().filter(|v| v.modo == 'I').all(|v| v.tiempo == 'P')) else { return };
            // «Cuando murió su padre, la casa pasa a sus hijos»: en la historia vale el presente.
            if p.persona == '3' && !(c..m).any(|q| self.es(q, "mi mis me nos")) && !(k > i + 1 && self.es(k - 1, "me nos")) && !self.verbos(k).iter().any(|v| v.persona == '1' && !self.nombre(k + 1).is_some_and(|n| en(&n.0, PERSONA))) {
                return;
            }
            let t = if en(&p.lema, "estar tener vivir") || s.tiempo == 'I' && self.es(i, "cuando") { 'I' } else { 'S' };
            self.cambia_tiempo(m, &p, t, "Todo pasó a la vez: el verbo va en pasado.");
        } else if self.es(i, "cuando") && !self.es(i - 1, "de desde hasta para siempre incluso ,") && self.es_verbo(k) && let Some(p) = self.solo_tiempo(k, "P").filter(|p| p.persona == '1' && !en(&p.lema, fuera)) {
            let c = (0..i).rev().find(|q| self.x.f[*q].tipo == Tipo::Signo).map_or(0, |q| q + 1);
            let est = (c..i).any(|q| self.es(q, "estaba estábamos estaban llovía") && self.solo_tiempo(q, "I").is_some());
            if est && !(c..i).any(|q| self.solo_tiempo(q, "P").is_some() && self.es_verbo(q)) {
                self.cambia_tiempo(k, &p, 'S', "Todo pasó a la vez: el verbo va en pasado.");
            }
        }
    }

    /// «Compré una camisa y lo devolví», «busqué las llaves, pero no los encontré».
    fn lo_de_antes(&self, i: usize) {
        if !self.es(i, "y pero") || i < 3 {
            return;
        }
        let q = i - 1 - usize::from(self.t(i - 1) == ",");
        let k = i + 1 + usize::from(self.es(i + 1, "no ya luego después"));
        let Some((cg, cn)) = [("lo", 'M', 'S'), ("la", 'F', 'S'), ("los", 'M', 'P'), ("las", 'F', 'P')].iter().find(|c| c.0 == self.t(k)).map(|c| (c.1, c.2)) else { return };
        let Some((l, g, n)) = self.nombre_firme(q).filter(|x| x.1 != 'C' && x.2 != 'N') else { return };
        let Some((dg, dn)) = q.checked_sub(1).and_then(|d| self.determinante(d)) else { return };
        if self.es(k + 2, "a") || q < 2 || (g, n) == (cg, cn) || dn != n || dg != 'C' && dg != g || en(&l, PERSONA) || en(&l, TIEMPO) || en(&l, COLECTIVO) || !self.es_verbo(k + 1) || !self.lema(k + 1, "devolver romper perder comprar tirar guardar abrir cerrar vender leer comer encontrar dejar poner meter recoger quitar limpiar lavar arreglar cambiar quemar cortar") {
            return;
        }
        let (a, b) = (self.solo_tiempo(q - 2, "SIPF"), self.solo_tiempo(k + 1, "SIPF"));
        let (Some(a), Some(b)) = (a, b) else { return };
        if !self.es_verbo(q - 2) || (a.persona, a.numero) != (b.persona, b.numero) || !(self.x.abre(q - 2) || q > 2 && self.es(q - 3, "me se te yo no")) {
            return;
        }
        let b = match (g, n) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "lo", _ => "los" };
        self.pon(false, k, k + 1, LE_LA, format!("El pronombre concuerda con «{}».", self.t(q)), &[b]);
    }

    /// «Coge las cajas y ponlos en el suelo».
    fn pegado_que_no_casa(&self, i: usize) {
        if !self.es(i, "y") || i < 2 {
            return;
        }
        let j = i + 1;
        let Some((l, e)) = self.lee(j).iter().find(|(l, e)| e.starts_with("VM") && e.contains(":PP3") && en(l, "poner meter guardar secar lavar cortar doblar pelar limpiar colocar cocer freír tirar envolver tender planchar recoger coser mezclar servir apagar encender")).cloned() else { return };
        let _ = l;
        let Some(c) = e.split(":PP3").nth(1).map(str::as_bytes).filter(|c| c.len() > 2 && c[2] == b'A') else { return };
        let (cg, cn) = (c[0] as char, c[1] as char);
        // El último nombre de la orden: «las cajas», «leche».
        let q = i - 1;
        let Some((_, g, n)) = self.nombre_firme(q).or_else(|| self.nombre(q)) else { return };
        let det = self.determinante(q - 1);
        let v = if det.is_some() { q.checked_sub(2) } else { Some(q - 1) };
        let orden = v.is_some_and(|v| self.lee(v).iter().any(|(_, e)| e.starts_with("VMM")) && (self.x.abre(v) || v > 0 && self.es(v - 1, "y por favor"))) && e.starts_with("VMM");
        if !orden || g == 'C' || det.is_some_and(|d| d.0 != 'C' && d.0 != g || d.1 != n) || self.nombre(q).is_some_and(|n| en(&n.0, PERSONA) || en(&n.0, CUANTIA)) || (g, n) == (cg, cn) {
            return;
        }
        let w = self.t(j);
        let Some(r) = ["los", "las", "lo", "la"].iter().find_map(|t| w.strip_suffix(t)) else { return };
        let b = match (g, n) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "lo", _ => "los" };
        self.pon(false, j, j + 1, LE_LA, format!("El pronombre concuerda con «{}».", self.t(q)), &[&format!("{r}{b}")]);
    }

    /// «La casa que vivo», «el hombre que te hablé», «un escritor que sus libros».
    fn relativo_suelto(&self, i: usize) {
        if !self.es(i, "que") || i < 2 {
            return;
        }
        let j = i + 1;
        let Some((dg, dn)) = self.determinante(i - 2) else { return };
        let Some((l, g, n)) = self.nombre(i - 1) else { return };
        if dn != n || g != 'C' && dg != 'C' && dg != g {
            return;
        }
        let g = if g == 'C' { dg } else { g };
        let el = match (g, n) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "el", _ => "los" };
        let abre = self.x.abre(i - 2);
        let yo = |k: usize| self.verbos(k).iter().any(|v| matches!(v.persona, '1' | '2') && v.modo == 'I');
        // «Es un escritor que sus libros se venden mucho».
        if self.es(j, "su sus") && !en(&l, "día vez") && (abre || i > 2 && self.lema(i - 3, "ser conocer tener haber")) && self.es(i - 2, "un una el la") && let Some((_, h, m)) = self.nombre(j + 1) && self.es_verbo(self.salta(j + 2)) {
            let b = match (h, m) { ('F', 'P') => "cuyas", ('F', _) => "cuya", (_, 'P') => "cuyos", _ => "cuyo" };
            return self.pon(false, i, j + 1, ARTICULO, "«Que su» suele ser «cuyo».", &[b]);
        }
        if !abre {
            return;
        }
        let pon = |p: &str, m: String| {
            let p = if p == "de" && el == "el" { "del".to_string() } else if p == "a" && el == "el" { "al".to_string() } else { format!("{p} {el}") };
            self.pon(false, i, j, ARTICULO, m, &[&format!("{p} que")]);
        };
        // «El hombre que te hablé ayer».
        if self.es(j, "te le os les") && self.lema(j + 1, "hablar") && yo(j + 1) && !en(&l, TIEMPO) && !self.es(j + 2, "de en por con cuando") {
            return pon("de", "Se habla «de» alguien o «de» algo.".into());
        }
        // «La casa que vivo es vieja».
        if (en(&l, LUGAR) || en(&l, "empresa tienda fábrica piso barrio edificio apartamento calle país habitación")) && self.es_verbo(j) && self.lema(j, "vivir nacer trabajar") && (self.x.acaba(j + 1) || self.es(j + 1, "es está era estaba tiene ahora queda se cierra")) {
            return pon("en", "Se vive «en» un sitio.".into());
        }
        // «La silla que me senté», «el chico que trabajo es inglés», «la chica que te conté».
        if self.es(j, "me te nos") && self.lema(j + 1, "sentar acostar apoyar") && yo(j + 1) && n == 'S' && !en(&l, TIEMPO) {
            return pon("en", "Uno se sienta «en» algo.".into());
        }
        if en(&l, PERSONA) && self.es(j, "trabajo trabajaba vivo vivía estudio estudiaba salgo salía juego") && (self.x.acaba(j + 1) || self.es(j + 1, "es se era tiene está ahora")) {
            return pon("con", "Se trabaja, se vive o se sale «con» alguien.".into());
        }
        if en(&l, PERSONA) && self.es(j, "te os le") && self.es(j + 1, "conté dije") && (self.x.acaba(j + 2) || self.es_verbo(j + 2) || self.es(j + 2, "ayer ya")) {
            return pon("de", "Se cuenta algo «de» alguien.".into());
        }
        // «El amigo que fui al cine».
        if en(&l, PERSONA) && self.es(j, "fui fuimos salí salimos quedé quedamos voy") && self.es(j + 1, "al a de ayer") && !self.es(j + 2, "ver buscar visitar") {
            pon("con", "Se va «con» alguien.".into());
        }
    }

    /// «Entre mí y tú», «detrás de nos», «ustedes os equivocáis».
    fn personas(&self, i: usize) {
        let j = i + 1;
        if self.es(i, "entre") && self.es(j + 1, "y") && (self.es(j, "mí mi ti") && self.es(j + 2, "tú tu ti yo usted") && self.x.acaba(j + 3) | self.es(j + 3, "no lo la nos hay había") | self.es_verbo(j + 3)) && !self.es(j + 2, "usted") {
            return self.pon(true, j, j + 3, LE_LES, "Detrás de «entre» van «tú» y «yo».", &["tú y yo"]);
        }
        if self.es(i, "de a con por para sin sobre contra hacia") && self.es(j, "nos") && self.x.acaba(j + 1) && self.x.f[j].txt == "nos" {
            return self.pon(true, j, j + 1, LE_LES, "Detrás de una preposición va «nosotros».", &["nosotros"]);
        }
        // «Ella y mí somos amigas», «a yo no», «según mí».
        if (self.x.abre(i) && self.es(i, "ella él tú usted ellos ellas") || i > 0 && self.x.abre(i - 1) && self.determinante(i - 1).is_some() && self.nombre(i).is_some_and(|n| en(&n.0, PERSONA))) && self.es(j, "y") && self.es(j + 1, "mí mi") && (self.es_verbo(j + 2) || self.es(j + 2, "nos no somos")) && self.nombre(j + 2).is_none() {
            return self.pon(true, j + 1, j + 2, LE_LES, "Quien hace algo es «yo».", &["yo"]);
        }
        if self.es(i, "a sobre contra sin hacia") && self.es(j, "yo") && (self.x.acaba(j + 1) || self.es(i, "a") && (self.es(j + 1, "me") || self.es(j + 1, "no") && self.x.acaba(j + 2))) {
            return self.pon(true, j, j + 1, LE_LES, "Detrás de una preposición va «mí».", &["mí"]);
        }
        if self.es(i, "según") && self.es(j, "mí") {
            return self.pon(true, j, j + 1, LE_LES, "Detrás de «según» va «yo».", &["yo"]);
        }
        // «Os se ha olvidado el paraguas».
        if self.es(i, "os nos") && self.es(j, "se") && (self.es_verbo(j + 1) || self.es(j + 1, "ha han")) && self.x.abre(i) | self.es(i.wrapping_sub(1), "no ya que") {
            return self.pon(true, i, j + 1, LE_LES, "«Se» va siempre delante.", &[&format!("se {}", self.t(i))]);
        }
        // «Dilo que la espero».
        if self.es(i, "dilo dila dilos dilas") && self.es(j, "que") && self.es_verbo(self.salta(j + 1)) {
            return self.pon(true, i, j, LE_LA, "A quien se le dice algo va con «le» o «les».", &[if self.es(i, "dilo dila") { "dile" } else { "diles" }]);
        }
        if self.es(i, "voy soy fui") && self.es(j, "mí") && self.x.acaba(j + 1) {
            return self.pon(true, j, j + 1, LE_LES, "Quien hace algo es «yo».", &["yo"]);
        }
        if self.es(i, "ustedes") && self.es(j, "os") && let Some(v) = self.verbos(j + 1).into_iter().find(|v| v.persona == '2' && v.numero == 'P' && v.modo != 'M') && let Some(b) = self.conjuga(&v, v.modo, v.tiempo, '3', 'P') {
            self.pon(false, j, j + 2, SUJETO, "«Ustedes» va con «se» y el verbo en tercera persona.", &[&format!("se {b}")]);
        }
    }

    /// «El perro hay que sacarla», «las ventanas hay que cerrarlos».
    fn hay_que(&self, i: usize) {
        if !self.x.abre(i) && !(i > 0 && self.es(i - 1, "pero y")) {
            return;
        }
        let Some(s) = self.grupo(i).filter(|s| !s.choca && !s.compl && !en(&s.nucleo, TIEMPO) && !en(&s.nucleo, CUANTIA) && !en(&s.nucleo, PERSONA) && !en(&s.nucleo, "verdad cosa gente resto caso")) else { return };
        let Some(g) = s.genero.filter(|g| *g != 'C') else { return };
        let k = s.fin + usize::from(self.es(s.fin, "no ya"));
        let j = if self.es(k, "hay tengo tienes tenemos había") && self.es(k + 1, "que") { k + 2 } else if self.es(k, "debes debo debemos puedes puedo podemos quiero") { k + 1 } else if self.es(k, "voy vas vamos") && self.es(k + 1, "a") { k + 2 } else { return };
        let Some(c) = self.lee(j).iter().find_map(|(_, e)| e.starts_with("VMN").then(|| e.split(":PP3").nth(1)).flatten().map(str::to_string)) else { return };
        let c = c.as_bytes();
        if c.len() < 3 || c[2] != b'A' || (c[0] as char, c[1] as char) == (g, s.numero) || !matches!(c[0], b'M' | b'F') {
            return;
        }
        let w = self.t(j);
        let Some(r) = ["los", "las", "lo", "la"].iter().find_map(|t| w.strip_suffix(t)) else { return };
        let b = match (g, s.numero) { ('F', 'S') => "la", ('F', _) => "las", (_, 'S') => "lo", _ => "los" };
        self.pon(true, j, j + 1, LE_LA, "El pronombre concuerda con lo que repite.", &[&format!("{r}{b}")]);
    }

    /// «Me da miedo las arañas», «se le cayó las llaves», «Juan le gusta correr».
    fn le_gusta(&self, i: usize) {
        let j = i + 1;
        let plural = |k: usize| self.determinante(k).is_some_and(|d| d.1 == 'P') && self.nombre(k + 1).is_some_and(|n| n.2 != 'S' && !en(&n.0, TIEMPO)) || self.es(k, "más muchos muchas varios varias unos unas dos tres") && self.nombre(k + 1).is_some_and(|n| n.2 == 'P' && !en(&n.0, TIEMPO));
        let acaba = |k: usize| self.x.acaba(k) || self.es(k, "de del y que en con cuando al a por para");
        let en_plural = |k: usize| self.verbos(k).into_iter().find(|v| v.persona == '3' && v.numero == 'S' && v.modo == 'I').and_then(|v| self.conjuga(&v, 'I', v.tiempo, '3', 'P'));
        if self.es(i, "me te le nos os les") {
            let se = i > 0 && self.es(i - 1, "se");
            // «Me da miedo las arañas», «me da igual sus opiniones».
            if !se && self.es(j, "da daba dio") && !self.es(j + 1, "mucha mucho") && self.es(j + 1, "miedo igual asco pena vergüenza envidia rabia risa pereza lástima alergia") && plural(j + 2) && acaba(j + 4) && let Some(b) = en_plural(j) {
                return self.pon(true, j, j + 1, SUJETO, "Lo que lo da es plural: el verbo también.", &[&b]);
            }
            // «Nos da mucha pena esos perros», «me vuelve loco los churros», «me llama la atención sus ojos», «le cuesta las matemáticas».
            let largo = if self.es(j, "da daba dio") && self.es(j + 1, "mucha mucho tanta tanto un") && self.nombre(j + 2).is_some() { 3 }
                else if self.es(j, "vuelve volvía pone ponía") && self.es(j + 1, "loco loca locos locas nervioso nerviosa nerviosos nerviosas triste enfermo enferma") { 2 }
                else if self.es(j, "llama llamaba llamó") && self.es(j + 1, "la") && self.es(j + 2, "atención") { 3 }
                else if self.es(j, "cuesta costaba") && self.es(j + 1, "las los estas estos") { 1 }
                else if self.es(j, "parece parecía pareció") && self.es(j + 1, GRADO) && self.adjetivos(j + 2).iter().any(|a| a.3 == 'P') { 3 } else { 0 };
            if !se && largo > 0 && self.determinante(j + largo).is_some_and(|d| d.1 == 'P') && plural(j + largo) && acaba(j + largo + 2) && let Some(b) = en_plural(j) {
                return self.pon(true, j, j + 1, SUJETO, format!("Va con «{}»: también en plural.", self.t(j + largo + 1)), &[&b]);
            }
            // «Se le cayó las llaves», «se me rompió los pantalones».
            if se && self.es_verbo(j) && self.lema(j, "caer romper olvidar perder quemar estropear escapar acabar ocurrir") && plural(j + 1) && acaba(j + 3) && let Some(b) = en_plural(j) {
                return self.pon(true, j, j + 1, SUJETO, "Lo que se cae, se rompe o se olvida es plural: el verbo también.", &[&b]);
            }
            // «Me pasa cosas muy raras», «no me gusta nada tus amigos», «nos hace falta más sillas».
            if !se && self.es(j, "pasa pasaba pasó ocurre sucede") && self.es(j + 1, "cosas") && let Some(b) = en_plural(j) {
                return self.pon(true, j, j + 1, SUJETO, "Va con «cosas»: también en plural.", &[&b]);
            }
            if !se && self.es(j, "gusta gustaba gustó interesa importa") && self.es(j + 1, "nada mucho tanto") && self.es(j + 2, "tus mis sus los las esos esas estos estas") && plural(j + 2) && acaba(j + 4) && let Some(b) = en_plural(j) {
                return self.pon(true, j, j + 1, SUJETO, "Lo que gusta es plural: el verbo también.", &[&b]);
            }
            if !se && self.es(j, "hace hacía hizo hará") && self.es(j + 1, "falta") && self.es(j + 2, "más otros otras") && plural(j + 2) | self.nombre(j + 3).is_some_and(|n| n.2 == 'P') && let Some(b) = en_plural(j) {
                return self.pon(true, j, j + 1, SUJETO, "Lo que hace falta es plural: el verbo también.", &[&b]);
            }
        }
        // «Juan le gusta correr», «yo me gusta leer».
        if i == 0 && self.lema(i + 2, "gustar doler encantar apetecer") && self.es_verbo(i + 2) && self.verbos(i + 2).iter().any(|v| v.persona == '3') {
            if self.es(i, "yo") && self.es(j, "me") || self.es(i, "tú") && self.es(j, "te") {
                let b = if self.es(i, "yo") { "A mí" } else { "A ti" };
                return self.pon(true, i, j, LE_LES, "A quien le gusta algo lleva «a» delante.", &[b]);
            }
            if self.persona_propia(i) && self.es(j, "le") {
                return self.pon(false, i, j, LE_LES, "A quien le gusta algo lleva «a» delante.", &[&format!("A {}", self.x.f[i].txt)]);
            }
        }
        if i == 0 && self.es(i, "mi tu mis tus") && self.nombre(j).is_some_and(|n| en(&n.0, PERSONA)) && self.es(j + 1, "le les") && self.lema(j + 2, "gustar doler encantar apetecer") && self.es_verbo(j + 2) {
            return self.pon(false, i, j, LE_LES, "A quien le gusta algo lleva «a» delante.", &[&format!("A {}", self.t(i))]);
        }
        // «Lo dieron un premio a mi hermano», «la dije la verdad».
        if self.es(i, "lo la los las") && !(i > 0 && self.es(i - 1, "me te se nos os")) && self.es_verbo(j) && self.lema(j, "dar decir regalar contar pedir hacer mandar enviar") && self.determinante(j + 1).is_some() && self.nombre(j + 2).is_some_and(|n| en(&n.0, "premio regalo beso abrazo flor susto noticia sorpresa paliza oportunidad permiso dinero favor verdad mentira secreto trabajo mensaje carta pregunta consejo gracia")) && (self.x.acaba(j + 3) || self.es(j + 3, "a")) {
            self.pon(false, i, j, LE_LA, "A quien se le da o se le dice algo va con «le» o «les».", &[if self.es(i, "lo la") { "le" } else { "les" }]);
        }
        // «A María lo gusta bailar».
        if self.es(i, "lo los") && self.es_verbo(j) && self.lema(j, "gustar encantar doler apetecer") && self.verbos(j).iter().any(|v| v.persona == '3') && !self.lema(j, "encantar") {
            return self.pon(true, i, j, LE_LA, "La persona a la que le gusta algo va con «le» o «les».", &[if self.es(i, "lo") { "le" } else { "les" }]);
        }
        // «A mi madre la han robado el bolso».
        if self.es(i, "la las") && self.lema(j, "haber") && self.participio(j + 1) && self.lema(j + 1, "robar quitar dar regalar decir pedir enviar mandar") && self.determinante(j + 2).is_some() && self.nombre(j + 3).is_some_and(|n| !en(&n.0, PERSONA) && !en(&n.0, TIEMPO)) && (self.x.acaba(j + 4) || self.es(j + 4, "de en y")) && (0..i).any(|k| self.es(k, "a")) {
            return self.pon(true, i, j, LE_LA, "La persona a la que se le hace algo va con «le» o «les».", &[if self.es(i, "la") { "le" } else { "les" }]);
        }
        // «Dile a Juan que lo traiga las llaves»: «las llaves» no es quien trae.
        if self.es(i, "lo la") && i > 0 && self.es(i - 1, "que") && self.es_verbo(j) && self.lema(j, "traer dar llevar comprar enviar mandar regalar devolver prestar") && self.verbos(j).iter().all(|v| v.numero == 'S') && self.determinante(j + 1).is_some_and(|d| d.1 == 'P') && self.nombre(j + 2).is_some_and(|n| n.2 == 'P' && !en(&n.0, TIEMPO) && !en(&n.0, PERSONA)) {
            return self.pon(false, i, j, LE_LA, "A quien se le trae o se le da algo va con «le».", &["le"]);
        }
        // «Le mandé una postal a mis tíos».
        if self.es(i, "le") && !(i > 0 && self.es(i - 1, "se")) && self.es_verbo(j) && self.lema(j, "mandar enviar dar comprar regalar llevar escribir hacer pedir contar decir enseñar prestar traer") {
            let k = j + 1 + usize::from(self.determinante(j + 1).is_some());
            if self.nombre(k).is_some() && self.es(k + 1, "a") && self.es(k + 2, "mis tus sus los las nuestros nuestras unos unas") && self.nombre(k + 3).is_some_and(|n| n.2 == 'P' && en(&n.0, PERSONA)) {
                return self.pon(true, i, j, LE_LES, "Son varias personas: «les».", &["les"]);
            }
        }
        if self.es(i, "gente persona personas") && self.es(j, "quien") && self.es_verbo(self.salta(j + 1)) && !(0..i).any(|k| self.lema(k, "ser")) {
            self.pon(true, j, j + 1, ARTICULO, "Detrás de su nombre y sin coma va «que».", &["que"]);
        }
        if self.es(i, "vosotros vosotras") && self.es(j, "nos me") && self.es_verbo(j + 1) && self.verbos(j + 1).iter().all(|v| v.persona == '2' && v.numero == 'P') && self.lema(j + 1, "ir levantar sentar quedar llamar sentir acostar") {
            self.pon(true, j, j + 1, LE_LES, "Con «vosotros» va «os».", &["os"]);
        }
    }
}
