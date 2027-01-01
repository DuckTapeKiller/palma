//! El adjetivo que va lejos de su nombre: «las fotos que hice en la playa salieron borrosos». Se señala cuando nada de la oración concuerda con él.
use super::usos::PERSONA;
use super::*;

/// Verbos tras los que el adjetivo habla del sujeto.
const PREDICA: &str = "ser estar parecer quedar llegar volver regresar salir poner hacer acabar terminar permanecer seguir continuar esperar dormir morir caer bajar subir vivir andar entrar venir ir resultar marchar despertar levantar sentir aparecer nacer crecer mostrar escuchar mirar caminar correr sonreír";
/// Cómo está una cosa: detrás de un objeto, dice cómo está el objeto y no quien lo ve.
const DE_COSA: &str = "roto vacío abierto cerrado sucio limpio quemado pintado mojado seco caliente encendido apagado usado arrugado oxidado congelado deshecho estropeado podrido manchado doblado torcido rasgado";
/// Cómo es una cosa: «una falda de flores largo».
const FORMA: &str = "largo corto ancho estrecho negro blanco rojo amarillo precioso bonito barato caro ajustado usado gastado nuevo antiguo pequeño redondo cuadrado";
/// Cómo está una persona.
const ANIMO: &str = "enfadado cansado preocupado contento seguro harto convencido decidido orgulloso ilusionado enfermo nervioso tranquilo triste agotado emocionado atento serio callado asustado sorprendido aburrido distraído concentrado";
/// También son adverbios, o hacen frases hechas: no dicen nada del sujeto.
const ADVERBIAL: &str = "solo rápido lento claro seguro alto bajo fuerte duro hondo raro junto incluso salvo excepto debido dado visto medio todo mucho poco tanto primero demasiado cierto mismo derecho directo largo recto fino limpio bastante mejor peor distinto igual incluido excluido mínimo máximo supuesto normal último primero tercero segundo otro cuanto justo fijo exacto cerca menos más mal bien gratis perfecto lógico posible importante necesario cabo puesto previsto hecho dicho general cuento";

impl Lector<'_> {
    pub(super) fn lejos(&self, i: usize) {
        if self.x.f[i].tipo != Tipo::Palabra || self.es(i, "pero como con sino aun ya mira dice vale esto eso") {
            return;
        }
        if self.x.abre(i) || self.empieza(i) || i > 0 && self.es(i - 1, "aunque cuando pero porque") {
            self.sujeto_lejano(i);
        }
        self.de_lo_visto(i);
        self.de_dos_nombres(i);
        self.a_quien_se_habla(i);
        self.de_objeto(i);
        self.al_empezar(i);
    }

    /// Un adjetivo de género y número claros que aquí no puede ser otra cosa.
    pub(super) fn adjetivo_claro(&self, a: usize, laxo: bool) -> Option<(String, String, char, char)> {
        if !self.x.llana(a) || self.x.f[a].txt != self.t(a) || self.ya.contains(&self.x.f[a].ini) || en(self.t(a), AMBOS) {
            return None;
        }
        let ad = self.adjetivos(a);
        let (l, c, g, n) = ad.first()?.clone();
        let otra = !en(&l, "viudo frío huérfano soltero casado atento sencillo fresco malo bueno divertido aburrido caluroso encender encendido rojo blanco negro pálido famoso rico") && self.nombre(a).is_some() && !self.x.c(a).is_some_and(|c| c.solo(&["A"])) || self.lee(a).iter().any(|(_, e)| e.starts_with('R') || e.starts_with('S') || e.starts_with('I')) || self.es_verbo(a) || !self.verbos(a).is_empty() && self.determinante(a + 1).is_some();
        if otra && !laxo || g == 'C' || n == 'N' || ad.iter().any(|x| (x.2, x.3) != (g, n)) || !laxo && g == 'M' && n == 'S' && (en(self.t(a), ADVERBIAL) || en(&l, ADVERBIAL)) {
            return None;
        }
        Some((l, c.to_string(), g, n))
    }

    /// Si entre `a` y `b` hay algo con lo que pueda ir un adjetivo de ese género y número.
    pub(super) fn con_quien(&self, a: usize, b: usize, g: char, n: char) -> bool {
        (a..b.min(self.x.f.len())).any(|k| {
            if self.es(k, "él lo ellos los") && g == 'M' && self.nombre(k + 1).is_none() || self.es(k, "ella ellas la las") && g == 'F' && self.nombre(k + 1).is_none() && self.determinante(k).is_some() {
                return true;
            }
            if self.es(k, "yo tú me te nos os usted ustedes alguien nadie quien quienes uno todos algo nada eso esto ello cual nosotros vosotros algunos muchos otros varios") {
                return g == 'M' || !self.es(k, "uno algo nada eso esto ello algunos muchos otros varios nosotros vosotros todos");
            }
            let f = &self.x.f[k];
            let sin_genero = f.palabra() && k > 0 && empieza_mayuscula(&f.txt) && !self.p.lee_palabra(&f.txt).iter().any(|(_, e)| e.starts_with("NPF") && e.ends_with("SP0"));
            sin_genero || n == 'P' && g == 'M' && self.es(k, "y e") && self.x.palabra(k + 1) || self.nombre(k).is_some_and(|x| (x.1 == g || x.1 == 'C' && self.determinante(k.wrapping_sub(1)).is_none_or(|d| d.0 == g || d.0 == 'C')) && (x.2 == n || x.2 == 'N'))
        })
    }

    pub(super) fn suelta(&self, a: usize, ad: &(String, String, char, char), g: char, n: char, con: &str) {
        if let Some(b) = self.declina(a, &ad.0, &ad.1, g, n).filter(|b| b != self.t(a)) {
            self.pon(false, a, a + 1, ADJETIVO, format!("No concuerda con «{con}»."), &[&b]);
        }
    }

    /// «La fiesta de anoche fue muy divertido», «Laura se puso rojo de vergüenza».
    fn sujeto_lejano(&self, i: usize) {
        let pobre = usize::from(self.es(i, "la") && self.es(i + 1, "pobre")) * 2;
        let (g, n, fin, con) = if pobre > 0 && self.es_verbo(i + 2) && !self.persona_propia(i + 2) {
            ('F', 'S', i + 2, "la pobre".to_string())
        } else if self.persona_propia(i + pobre) {
            if i > 0 && self.es(i - 1, "de del a al en con por para sin sobre ante entre según y") {
                return;
            }
            let p = i + pobre;
            let g: Vec<char> = self.p.lee_palabra(&self.x.f[p].txt).iter().filter(|(_, e)| e.starts_with("NP")).filter_map(|(_, e)| e.chars().nth(2)).collect();
            if g.is_empty() || g.iter().any(|x| *x != g[0]) || !matches!(g[0], 'M' | 'F') || self.es(p + 1, "y e o ,") || self.x.f.get(p + 1).is_none_or(|f| empieza_mayuscula(&f.txt)) {
                return;
            }
            (g[0], 'S', p + 1, self.x.f[p].txt.clone())
        } else {
            if self.determinante(i).is_none() {
                return;
            }
            let Some(s) = self.grupo(i).filter(|s| !s.choca && s.persona == '3') else { return };
            let Some(g) = s.genero.filter(|g| *g != 'C') else { return };
            if en(&s.nucleo, TIEMPO) || en(&s.nucleo, CUANTIA) && !(s.nucleo == "clase" && s.numero == 'P') || en(&s.nucleo, COLECTIVO) && s.numero == 'S' || en(&s.nucleo, "verdad cosa tipo par serie especie resto") || en(&s.nucleo, "clase") && s.numero == 'S' || (1..8).any(|d| d <= i && self.es(i - d, "mismo misma mismos mismas")) && self.es(i - 1, "que") || self.es(s.fin, "o u") || self.es(s.fin, ",") && !self.es(s.fin + 1, "que las los aunque") && self.adjetivos(s.fin + 1).is_empty() && !self.es(s.fin + 1, "ya siempre muy tan") {
                return;
            }
            // «La puerta del garaje y la ventana están abiertos».
            if self.es(s.fin, "y e ni") {
                let Some(b) = self.grupo(s.fin + 1).filter(|b| !b.choca && b.persona == '3' && g == 'F' && b.genero == Some('F') && !en(&b.nucleo, TIEMPO)) else { return };
                let v = self.salta(b.fin);
                let a = v + 1 + (1..3).take_while(|d| self.es(v + d, GRADO)).count();
                if self.es_verbo(v) && self.lema(v, PREDICA) && self.verbos(v).iter().any(|x| x.numero == 'P' && x.persona == '3') && let Some(ad) = self.adjetivo_claro(a, false).filter(|a| a.2 == 'M' && a.3 == 'P') && !self.con_quien(i, v, 'M', 'P') | self.es(s.fin, "y e ni") && !(i..v).any(|k| self.nombre(k).is_some_and(|x| x.1 != 'F') && !(k > 1 && (self.es(k - 1, "del de") || self.es(k - 2, "de")))) {
                    self.suelta(a, &ad, 'F', 'P', &format!("{} y {}", s.nucleo, b.nucleo));
                }
                return;
            }
            let con = (i + 1..s.fin).find(|k| self.nombre(*k).is_some_and(|x| x.0 == s.nucleo)).map_or_else(|| s.nucleo.clone(), |k| self.t(k).to_string());
            (g, s.numero, s.fin, con)
        };
        // «La posibilidad de que el objeto esté ahí es alta»: el verbo puede ser de otro.
        let tras_que = i > 0 && self.es(i - 1, "que");
        // El verbo que habla del sujeto, con su complemento o una relativa por medio.
        let mut k = fin;
        let mut relativa = false;
        let mut coma = 0;
        // «Mi madre, que vive sola, está muy contento».
        if self.t(k) == "," {
            // «Mi habitación, aunque pequeño, es muy luminosa»; «mi madre, cansado de esperar, se fue».
            let a = k + 1 + (1..3).take_while(|d| self.es(k + d, "aunque ya siempre muy tan algo")).count();
            if let Some(ad) = self.adjetivo_claro(a, self.es(k + 1, "aunque")).filter(|x| (x.2, x.3) != (g, n) && x.3 == n && !self.con_quien(i, a, x.2, x.3)) && (self.t(a + 1) == "," || self.es(a + 1, "de por con en") && (a + 2..a + 7).any(|q| self.t(q) == ",")) {
                return self.suelta(a, &ad, g, n, &con);
            }
        }
        if self.t(k) == "," && let Some(c) = (k + 2..k + 10).find(|q| self.t(*q) == ",") {
            k = c + 1;
            coma = k;
        }
        let v = loop {
            if k > fin + 9 || self.x.f.get(k).is_none_or(|f| f.tipo == Tipo::Signo) || self.es(k, "y e o u ni pero porque cuando si como donde quien cual qué cuánto cómo cuyo cuya cuyos cuyas tanto") {
                return;
            }
            if self.es(k, "que") {
                if relativa || k > fin + 4 || tras_que {
                    return;
                }
                relativa = true;
            } else if self.es_verbo(k) && !self.determinante(k - 1).is_some_and(|_| !self.es(k - 1, "la las los")) && !self.es(k - 1, "a de en con por para sin") {
                if !relativa {
                    if tras_que && self.salta(fin) != k {
                        return;
                    }
                    break k;
                }
                // El de la relativa: sigue hasta el suyo.
                let Some(q) = (k + 1..k + 7).take_while(|q| self.x.palabra(*q) && !self.es(*q, "que y")).find(|q| self.es_verbo(*q) && !self.es(q - 1, "a de en con por para sin lo la los las")) else { return };
                break q;
            }
            k += 1;
        };
        // «Ha quedado», «se han quedado».
        let pp = usize::from(self.es(v, "ha han había habían") && self.participio(v + 1));
        let p = v + pp;
        let verbos = self.verbos(v);
        // «La luz lleva toda la noche encendido».
        let lleva = self.lema(p, "llevar") && (self.determinante(p + 1).is_some() || self.es(p + 1, "toda todo")) && (p + 2..p + 4).any(|q| self.nombre(q).is_some_and(|x| en(&x.0, TIEMPO)));
        if !self.lema(p, PREDICA) && !lleva || !verbos.iter().any(|x| x.persona == '3' && x.numero == n) || self.lema(p, "poner hacer sentir levantar despertar mostrar marchar") && !self.pronominal(v) || self.lema(p, "ser") && self.es(p + 1, "que") || self.es(p, "son") && n == 'S' {
            return;
        }
        // El adjetivo: pegado al verbo, o detrás de un complemento que no puede llevarlo.
        let mut a = p + 1;
        if lleva {
            a = (p + 2..p + 4).find(|q| self.nombre(*q).is_some_and(|x| en(&x.0, TIEMPO))).unwrap_or(p + 2) + 1;
            if self.adjetivo_claro(a, true).is_none_or(|x| x.1 != "VM") {
                return;
            }
        }
        let tope = p + 8;
        let ad = loop {
            if a > tope || self.x.f.get(a).is_none_or(|f| f.tipo == Tipo::Signo) || self.es(a, "que pero porque cuando si como donde para sin tan") && !(self.es(a, "tan") && !self.lema(p, "ser")) {
                return;
            }
            // «Salió un vídeo borroso», «quedó la mesa puesta»: ya hay otro nombre sin preposición.
            if self.determinante(a).is_some() && !self.es(a - 1, "a de en con por desde hasta hacia sobre del al") || self.es_infinitivo(a) || self.es_gerundio(a) || self.es_verbo(a) && (a > p + 1 || self.adjetivos(a).is_empty()) {
                return;
            }
            if let Some(ad) = self.adjetivo_claro(a, false) {
                // Detrás de una preposición, un artículo o una cifra, el adjetivo es de lo que sigue: «fue de corta duración».
                let b = a - (1..3).take_while(|d| self.es(a - d, GRADO) || self.es(a - d, "nada poco un algo")).count();
                let suelto = b == p + 1 && !self.es(b - 1, "y") || lleva || self.es(b - 1, "y tarde pronto aquí allí ahí ayer hoy anoche ya siempre todavía aún también casa") || self.nombre(b - 1).is_some() && self.determinante(b - 1).is_none() && !self.es(b - 1, "día hora");
                if !suelto || self.es(a, "otro otra otros otras varios varias mismo misma mismos mismas propio propia propios propias") {
                    return;
                }
                break ad;
            }
            if !self.adjetivos(a).is_empty() && self.nombre(a).is_none() && !self.es(a, GRADO) {
                return;
            }
            a += 1;
        };
        // «La verdura del mercado es más fresco»: con «ser», detrás del verbo, quien manda es la verdura y no el mercado.
        let copula = self.lema(p, "ser estar parecer hacer quedar resultar salir") && a <= p + 4 && !(p + 1..a).any(|k| self.nombre(k).is_some() && !self.es(k, "nada") && !self.es(k, GRADO)) && !(i + 1..v).any(|k| self.x.palabra(k) && empieza_mayuscula(&self.x.f[k].txt)) && !self.es(i, "cuya cuyo cuyas cuyos") && (i..v).any(|k| self.es(k, "de del desde en con sin para a al por sobre")) && !(i..v).any(|k| self.es(k, "que y o"));
        let s_dentro = |l: &Self, x: usize, y: usize| l.grupo(x).is_some_and(|s| s.fin == y && s.plural_dentro && s.numero == 'S');
        // Lo que sigue puede ser su nombre: «quedaron rotos dos vasos».
        if (ad.2, ad.3) == (g, n) || ad.2 == g && ad.3 == 'P' || !copula && (!lleva && self.con_quien(if coma > 0 { coma } else { i }, v, ad.2, ad.3) || self.con_quien(p + 1, a, ad.2, ad.3) || self.con_quien(v, v + 1, ad.2, ad.3) && !self.es(v, "ha han había habían es son era eran fue fueron")) || copula && s_dentro(self, i, fin) || (a + 1..a + 4).take_while(|k| self.x.palabra(*k)).any(|k| !self.es(k - 1, "de en por con a del al") && !(self.es(k - 2, "de en por con a")) && self.nombre(k).is_some_and(|x| (x.1 == ad.2 || x.1 == 'C') && x.2 == ad.3)) || self.adjetivos(a + 1).iter().any(|x| (x.2 == ad.2 || x.2 == 'C') && x.3 == ad.3) && self.x.c(a + 1).is_none_or(|c| !c.tiene("P")) && !self.es(a + 1, "que más menos") {
            return;
        }
        if self.lema(p, "escuchar mirar caminar correr sonreír") && !en(&ad.0, ANIMO) && !en(&self.raiz_masculina(a), ANIMO) {
            return;
        }
        if self.lema(p, "ser estar parecer resultar") && ad.2 == 'M' && ad.3 == 'S' && self.es(a + 1, "que") && !self.es(a - 1, "más menos") {
            return;
        }
        self.suelta(a, &ad, g, n, &con);
        // «Fue sencillo pero bonito».
        let c = a + 2 + usize::from(self.es(a + 2, GRADO));
        if self.es(a + 1, "y e pero") && let Some(otro) = self.adjetivo_claro(c, false).filter(|x| (x.2, x.3) == (ad.2, ad.3)) && (self.x.acaba(c + 1) || self.es(c + 1, "que para de en con")) {
            self.suelta(c, &otro, g, n, &con);
        }
    }

    /// «Encontré la casa vacío», «nos devolvieron las entradas rotos».
    fn de_lo_visto(&self, i: usize) {
        if i < 3 {
            return;
        }
        let Some(ad) = self.adjetivo_claro(i, true).filter(|a| en(&a.0, DE_COSA) || en(&self.raiz_masculina(i), DE_COSA)) else { return };
        let (Some((_, g, n)), Some((dg, dn))) = (self.nombre(i - 1).filter(|x| x.1 != 'C' && x.2 != 'N'), self.determinante(i - 2)) else { return };
        if self.determinante(i + 1).is_some() || self.es(i - 1, "vez") || dn != n || dg != 'C' && dg != g || (g, n) == (ad.2, ad.3) || !(self.lema(i - 3, "encontrar ver dejar hallar devolver traer tener comprar entregar recibir mandar enviar quedar llevar") && self.es_verbo(i - 3) || self.es(i - 3, "en con")) || self.nombre(i - 1).is_some_and(|x| en(&x.0, PERSONA)) {
            return;
        }
        let a = (0..i).rev().find(|k| self.x.f[*k].tipo == Tipo::Signo).map_or(0, |k| k + 1);
        if self.nombre(i + 1).is_some() && !self.es_verbo(i + 1) || self.con_quien(a, i - 2, ad.2, ad.3) && self.es(i - 3, "en con") || self.con_quien(a, i - 4.min(i), ad.2, ad.3) && !self.es(i - 4, "me te nos os") && !(self.lema(i - 3, "comprar devolver entregar recibir mandar enviar traer") && self.adjetivos(i).iter().any(|x| en(&x.0, "usar romper vaciar abrir manchar estropear doblar") || en(&x.0, "usado roto vacío manchado estropeado"))) {
            return;
        }
        self.suelta(i, &ad, g, n, self.t(i - 1));
    }

    fn raiz_masculina(&self, i: usize) -> String {
        let w = self.t(i);
        let r = w.strip_suffix('s').unwrap_or(w);
        r.strip_suffix('a').map_or_else(|| r.to_string(), |r| format!("{r}o"))
    }

    /// «Una falda de flores largo», «una chaqueta de cuero negro y ajustado».
    fn de_dos_nombres(&self, i: usize) {
        if !self.es(i, "de") || i < 2 {
            return;
        }
        let (Some((_, g, n)), Some((dg, dn))) = (self.nombre(i - 1).filter(|x| x.1 != 'C' && x.2 != 'N'), self.determinante(i - 2)) else { return };
        if en(self.t(i - 1), "par") || dn != n || dg != 'C' && dg != g || !self.es(i - 2, "un una unos unas este esta") {
            return;
        }
        let Some((_, h, m)) = self.nombre(i + 1).filter(|_| self.determinante(i + 1).is_none()) else { return };
        let Some(ad) = self.adjetivo_claro(i + 2, true).filter(|a| en(&a.0, FORMA) || en(&self.raiz_masculina(i + 2), FORMA)) else { return };
        let va = |g: char, n: char| (g == ad.2 || g == 'C') && (n == ad.3 || n == 'N');
        if va(h, m) || va(g, n) || self.nombre(i + 3).is_some() && !self.es_verbo(i + 3) || self.es(i + 3, "y") && self.nombre(i + 4).is_some() {
            return;
        }
        self.suelta(i + 2, &ad, g, n, self.t(i - 1));
    }

    /// «Te veo muy seguro, María».
    fn a_quien_se_habla(&self, i: usize) {
        if self.t(i) == "," || i < 2 || self.x.f.get(i + 1).is_none_or(|f| f.txt != ",") || !self.persona_propia(i + 2) || !self.x.acaba(i + 3) || self.t(i + 3) == "," {
            return;
        }
        let Some(ad) = self.adjetivo_claro(i, false).filter(|a| a.2 == 'M' && a.3 == 'S').or_else(|| {
            // «Seguro» y «solo» también son adverbios; detrás de «muy», no.
            self.adjetivos(i).into_iter().find(|a| a.2 == 'M' && a.3 == 'S' && self.es(i - 1, "muy tan")).map(|a| (a.0, a.1.to_string(), a.2, a.3))
        }) else { return };
        let mujer = self.p.lee_palabra(&self.x.f[i + 2].txt).iter().filter(|(_, e)| e.starts_with("NP")).all(|(_, e)| e.starts_with("NPF"));
        let a = (0..i).rev().find(|k| self.x.f[*k].tipo == Tipo::Signo).map_or(0, |k| k + 1);
        let tu = (a..i).any(|k| self.es_verbo(k) && self.verbos(k).iter().any(|v| v.persona == '2' && v.numero == 'S' && en(&v.lema, "ser estar parecer quedar ir venir poner"))) || self.es(a, "te") && self.lema(a + 1, "ver notar encontrar");
        if mujer && tu && !(a..i).any(|k| self.nombre(k).is_some() || self.determinante(k).is_some()) {
            self.suelta(i, &ad, 'F', 'S', &self.x.f[i + 2].txt);
        }
    }

    /// «Tiene unas ideas sobre política muy extraños», «tengo las manos helados», «veo a Lucía muy preocupado».
    fn de_objeto(&self, i: usize) {
        let quien = self.es(i, "a") && i > 0 && self.lema(i - 1, "ver encontrar notar dejar") && self.es_verbo(i - 1) && self.verbos(i - 1).iter().all(|v| v.persona != '3' || v.numero == 'P');
        let (q, g, n) = if quien && self.persona_propia(i + 1) {
            let g: Vec<char> = self.p.lee_palabra(&self.x.f[i + 1].txt).iter().filter(|(_, e)| e.starts_with("NP")).filter_map(|(_, e)| e.chars().nth(2)).collect();
            if g.is_empty() || g.iter().any(|x| *x != 'F') {
                return;
            }
            (i + 1, 'F', 'S')
        } else {
            let d = i + usize::from(quien);
            let Some((dg, dn)) = self.determinante(d) else { return };
            let Some((l, g, n)) = self.nombre(d + 1).filter(|x| x.1 != 'C' && x.2 != 'N') else { return };
            if dn != n || dg != 'C' && dg != g || en(&l, TIEMPO) || en(&l, CUANTIA) || en(&l, "par") {
                return;
            }
            (d + 1, g, n)
        };
        let uno = self.es(i, "un una unos unas");
        let tiene = quien || i > 0 && self.es_verbo(i - 1) && self.lema(i - 1, "tener llevar traer querer gustar preferir considerar");
        if !uno && !tiene {
            return;
        }
        // Un complemento por medio: «de algodón», «en la boda», «sobre política».
        let mut a = q + 1;
        if uno && self.es(a, "de en sobre para con") {
            let k = a + 1 + usize::from(self.determinante(a + 1).is_some() || self.es(a + 1, "dos tres cuatro cinco seis"));
            if self.nombre(k).is_none() {
                return;
            }
            a = k + 1;
        } else if uno && self.es(a, "cerca lejos") && self.es(a + 1, "de") && self.es(a + 2, "aquí allí casa") {
            a += 3;
        }
        let b = a;
        while self.es(a, "muy bastante demasiado tan casi bien") && a < b + 2 {
            a += 1;
        }
        if self.es(a, "un") && self.es(a + 1, "poco") {
            a += 2;
        }
        // «Unas patatas fritas muy salados».
        if a == b && self.adjetivos(a).iter().any(|x| x.2 == g && x.3 == n) && self.es(a + 1, "muy bastante demasiado") {
            a += 2;
        }
        let helado = tiene && i > 0 && self.lema(i - 1, "tener") && self.adjetivos(a).iter().any(|x| x.1 == "VM");
        let Some(ad) = self.adjetivo_claro(a, a > b || helado).filter(|_| !self.es(a, "temprano tarde pronto")) else { return };
        let animo = en(&ad.0, usos::ESTADO) || en(&self.raiz_masculina(a), ANIMO);
        // Sin «muy», solo lo que dice cómo está una cosa; lo que se siente puede ser de quien habla.
        if (ad.2, ad.3) == (g, n) || animo && !quien && !(i > 0 && self.es(i - 1, "hay había es era son conozco tengo tenemos tiene")) || a == b && !(ad.1 == "VM" && tiene) || self.x.f.get(a + 1).is_some_and(|f| f.palabra()) && !self.es(a + 1, "y e de en con por para que cuando pero a ayer hoy") || self.es_verbo(a) {
            return;
        }
        let c = (0..i).rev().find(|k| self.x.f[*k].tipo == Tipo::Signo).map_or(0, |k| k + 1);
        if self.con_quien(q + 1, a, ad.2, ad.3) || (c..i).any(|k| self.nombre(k).is_some_and(|x| (x.1 == ad.2 || x.1 == 'C') && (x.2 == ad.3 || x.2 == 'N'))) || (c..i).any(|k| self.es(k, "él lo ellos")) {
            return;
        }
        self.suelta(a, &ad, g, n, &self.x.f[q].txt);
    }

    /// «Cansado de esperar, mi hermana se fue».
    fn al_empezar(&self, i: usize) {
        if i > 0 && !self.x.f[i - 1].es("¿") || !self.adjetivos(i).iter().any(|a| a.1 == "VM") {
            return;
        }
        let Some(ad) = self.adjetivos(i).into_iter().find(|a| a.1 == "VM") else { return };
        let Some(c) = (1..9).find(|k| self.t(*k) == ",") else { return };
        if (1..c).any(|k| self.es_verbo(k)) || self.es(i, "dado visto debido excepto salvo incluido supuesto puesto hecho dicho") || !self.es(1, "de en por con a al del y ,") {
            return;
        }
        let Some(s) = self.grupo(c + 1).filter(|s| !s.choca && en(&s.nucleo, PERSONA)) else { return };
        let Some(g) = s.genero.filter(|g| *g != 'C') else { return };
        if !self.es_verbo(self.salta(s.fin)) || g == ad.2 || ad.3 != s.numero {
            return;
        }
        let w = self.t(i);
        if let Some(b) = self.declina(i, &ad.0, "VM", g, s.numero).filter(|b| b != w) {
            let b = b.chars().next().map(|c| c.to_uppercase().collect::<String>() + &b[c.len_utf8()..]).unwrap_or(b);
            self.pon(false, i, i + 1, ADJETIVO, format!("Habla de «{}».", s.nucleo), &[&b]);
        }
    }
}
