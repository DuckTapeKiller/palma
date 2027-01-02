//! Lo que el «Libro de estilo de la lengua española» da por error y se puede ver sin entender la frase: rayas, fechas, cifras,
//! mayúsculas de más, laísmo y comas obligadas.
use crate::avisos::*;
use crate::letras::{como, empieza_mayuscula, es_sigla};
use crate::reglas::{Frase, Hallazgo};
use crate::texto::{Ficha, Tipo};
use std::ops::Range;

fn en(x: &str, l: &str) -> bool {
    l.split(' ').any(|y| y == x)
}

const IDIOMAS: &str = "español castellano inglés francés alemán italiano portugués catalán gallego euskera valenciano latín griego ruso chino japonés coreano árabe quechua náhuatl guaraní holandés sueco polaco";
const CARGOS: &str = "rey reina papa príncipe princesa presidente presidenta ministro ministra obispo arzobispo cardenal coronel capitán duque duquesa conde condesa marqués marquesa emperador emperatriz alcalde alcaldesa gobernador gobernadora senador senadora";
const MESES: &str = "enero febrero marzo abril mayo junio julio agosto septiembre setiembre octubre noviembre diciembre";

/// Mira una frase, palabra a palabra.
pub fn frase(x: &Frase, o: &mut Vec<Hallazgo>) {
    let grandes = (0..x.f.len()).filter(|i| x.palabra(*i) && empieza_mayuscula(&x.f[*i].txt)).count();
    let palabras = (0..x.f.len()).filter(|i| x.palabra(*i)).count();
    // Un título a la inglesa o un rótulo: ahí las mayúsculas no son un descuido suelto.
    let titulo = grandes * 2 > palabras;
    for i in 0..x.f.len() {
        if !x.palabra(i) || x.muda[i] {
            continue;
        }
        if !titulo && i > 0 && x.f[i].sep {
            minusculas(x, i, o);
        }
        pronombre(x, i, o);
        concuerda(x, i, o);
        coma(x, i, o);
        let w = x.t(i);
        // «Las ONG's».
        if let Some(b) = x.f[i].txt.strip_suffix("'s").or_else(|| x.f[i].txt.strip_suffix("’s")).filter(|b| es_sigla(b) && b.chars().count() > 1) && i > 0 && en(x.t(i - 1), "los las unos unas varios varias muchos muchas sus tus mis estos estas dos tres cuatro") {
            pon(x, o, i..i + 1, CIFRAS, "El plural de las siglas no lleva apóstrofo ni ese al escribirlo.", b.into());
        }
        if en(w, "sólo éste ésta éstos éstas ése ésa ésos ésas aquél aquélla aquéllos aquéllas") {
            pon(x, o, i..i + 1, SOLO, "Se escribe sin tilde; solo se admite para evitar una confusión.", como(&x.f[i].txt, &crate::letras::sin_tilde(w)));
        }
    }
}

fn pon(x: &Frase, o: &mut Vec<Hallazgo>, r: Range<usize>, regla: &'static str, mensaje: &str, bien: String) {
    if !r.clone().any(|i| x.f[i].palabra() && x.muda[i]) {
        o.push(Hallazgo { ini: x.f[r.start].ini, fin: x.f[r.end - 1].fin, regla, mensaje: mensaje.into(), propuestas: vec![bien] });
    }
}

/// «Hablo Inglés», «el Rey Felipe».
fn minusculas(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let t = &x.f[i].txt;
    if !empieza_mayuscula(t) || es_sigla(t) {
        return;
    }
    let w = x.t(i);
    let baja = |j: usize| x.palabra(j) && !empieza_mayuscula(&x.f[j].txt);
    let ultima = !x.palabra(i + 1) || baja(i + 1);
    if en(w, IDIOMAS) && ultima {
        let a = x.t(i - 1);
        // «CNN en Español» es un nombre; «lo escribió en Inglés», no.
        // «El balón al Chino» es un mote: hace falta que cerca se hable, se escriba o se traduzca.
        let trata = (i.saturating_sub(6)..i).any(|j| ["escri", "habl", "dij", "dic", "dec", "lee", "leí", "redact", "public", "cant", "tradu", "clase", "curso", "libro", "versi", "texto", "artícul", "pelícu", "canci", "convers"].iter().any(|r| x.t(j).starts_with(r)));
        let en_eso = en(a, "en al") && i > 1 && baja(i - 1) && baja(i - 2) && trata;
        let habla = baja(i - 1) && en(a, "hablo hablas habla hablamos hablan hablar hablaba hablando idioma lengua aprendo aprender aprendiendo estudio estudiar estudiando enseño enseñar domino dominar");
        if en_eso || habla {
            pon(x, o, i..i + 1, MINUSCULA, "Los nombres de los idiomas se escriben con minúscula.", w.into());
        }
    }
    // «El Reina Sofía», «la Rey Juan Carlos» y «en el Príncipe Pío» son un museo, una universidad y una estación.
    let ella = w.ends_with('a') && w != "papa";
    let concierta = i > 0 && (x.t(i - 1) == "la") == ella;
    if en(w, CARGOS) && baja(i - 1) && en(x.t(i - 1), "el la al del") && concierta && (i < 2 || !x.palabra(i - 2) || baja(i - 2) || i == 2 && x.t(1) == "el") && x.palabra(i + 1) && !baja(i + 1) && !en(x.t(i + 1), "león sol mago duque gris rojo negro blanco brujo pío prometida") && !(i > 1 && en(x.t(i - 2), "en isla islas calle plaza avenida hotel teatro museo puente palacio")) && !es_sigla(&x.f[i + 1].txt) {
        pon(x, o, i..i + 1, MINUSCULA, "Los cargos y los títulos se escriben con minúscula, también delante del nombre.", w.into());
    }
}

/// «La dije que viniera», «¿qué la pasa?».
fn pronombre(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let w = x.t(i);
    if !en(w, "la las los") {
        return;
    }
    let v = x.t(i + 1);
    let dice = en(v, "dije dijiste dijo dijimos dijeron digo dices dice decimos dicen decía decían diré dirá pregunté preguntaste preguntó preguntaron pregunto pregunta pedí pediste pidió pidieron pido pide conté contó contaron") && en(x.t(i + 2), "que si");
    let pasa = i > 0 && x.t(i - 1) == "qué" && en(v, "pasa pasó pasaba pasará ocurre ocurrió sucede sucedió");
    let deja = en(v, "permitió permitieron permití permite permiten prohibió prohibieron prohibí prohíbe prohíben") && x.c(i + 2).is_some_and(|c| c.nombre == "VINF");
    // «Las preguntó si…» no puede ser otra cosa, pero «la pregunta que hizo» es un nombre.
    let nombre = en(v, "pregunta pido cuenta") || w == "la" && v == "pide" && i > 0 && x.t(i - 1) == "se";
    // «Esa frase la dijo, que yo sepa, Cervantes»: «la» es la frase.
    let eso = (0..i).any(|j| x.c(j).is_some_and(|c| c.nombre.contains("NF"))) || x.t(i + 3) == "yo";
    if (dice && !nombre && !eso) || pasa || deja {
        let bien = como(&x.f[i].txt, if w == "la" { "le" } else { "les" });
        pon(x, o, i..i + 1, LE_LA, "La persona a la que se le dice o le pasa algo va con «le» o «les».", bien);
    }
}

/// «La gente vinieron», «ustedes sabéis», «se vende casas», «se buscan a los culpables», «me acordé que».
fn concuerda(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let w = x.t(i);
    let abre = i == 0 || x.f[i - 1].tipo == Tipo::Signo;
    if w == "gente" && i > 0 && x.t(i - 1) == "la" && (i == 1 || x.f[i - 2].tipo == Tipo::Signo) {
        const P: &[(&str, &str)] = &[("vinieron", "vino"), ("salieron", "salió"), ("llegaron", "llegó"), ("empezaron", "empezó"), ("fueron", "fue"), ("estaban", "estaba"), ("gritaban", "gritaba"), ("querían", "quería"), ("pidieron", "pidió"), ("dijeron", "dijo"), ("hicieron", "hizo"), ("tenían", "tenía"), ("creían", "creía"), ("corrían", "corría"), ("decían", "decía"), ("iban", "iba"), ("eran", "era"), ("aplaudieron", "aplaudió"), ("votaron", "votó"), ("murieron", "murió"), ("quisieron", "quiso"), ("pudieron", "pudo"), ("estuvieron", "estuvo")];
        let j = i + 1 + usize::from(en(x.t(i + 1), "no se ya"));
        if let Some((_, b)) = P.iter().find(|p| p.0 == x.t(j)) {
            pon(x, o, j..j + 1, SUJETO, "«La gente» es singular: el verbo también.", (*b).into());
        }
    }
    if w == "ustedes" && abre {
        const P: &[(&str, &str)] = &[("sabéis", "saben"), ("tenéis", "tienen"), ("sois", "son"), ("estáis", "están"), ("podéis", "pueden"), ("queréis", "quieren"), ("vais", "van"), ("habéis", "han"), ("hacéis", "hacen"), ("decís", "dicen"), ("venís", "vienen"), ("creéis", "creen"), ("debéis", "deben"), ("veis", "ven")];
        let j = i + 1 + usize::from(en(x.t(i + 1), "no ya lo la los las"));
        if let Some((_, b)) = P.iter().find(|p| p.0 == x.t(j)) {
            pon(x, o, j..j + 1, SUJETO, "Con «ustedes», el verbo va como con «ellos».", (*b).into());
        }
    }
    if w == "se" && abre {
        // Solo verbos que casi nadie usa para sí: «se compra zapatos», «se hace fotos» y «se busca problemas» están bien.
        const V: &[(&str, &str)] = &[("vende", "venden"), ("alquila", "alquilan"), ("necesita", "necesitan"), ("ofrece", "ofrecen"), ("repara", "reparan"), ("arregla", "arreglan"), ("acepta", "aceptan"), ("imparte", "imparten"), ("requiere", "requieren")];
        let cosas = x.f.get(i + 2).is_some_and(Ficha::palabra) && !x.muda[i + 2] && x.c(i + 2).is_some_and(|c| c.nombre == "NMP" || c.nombre == "NFP") && x.t(i + 2).ends_with('s') && !empieza_mayuscula(&x.f[i + 2].txt);
        if let Some((_, b)) = V.iter().find(|p| p.0 == x.t(i + 1)).filter(|_| cosas) {
            pon(x, o, i + 1..i + 2, SUJETO, "Lo que se vende, se alquila o se ofrece es el sujeto: el verbo concuerda con ello.", (*b).into());
        }
        const A: &[(&str, &str)] = &[("buscan", "busca"), ("buscaban", "buscaba"), ("contratan", "contrata"), ("contrataron", "contrató"), ("detuvieron", "detuvo"), ("invitaron", "invitó"), ("entrevistaron", "entrevistó"), ("premiaron", "premió"), ("condenaron", "condenó"), ("asesinaron", "asesinó")];
        // Tiene que ser gente: «se detuvieron a las tres» y «se invitaron a dos copas» están bien.
        let gente = en(x.t(i + 4), "culpables responsables sospechosos sospechosas ladrones autores asesinos terroristas implicados detenidos desaparecidos trabajadores trabajadoras empleados empleadas candidatos candidatas vecinos vecinas testigos manifestantes jugadores jugadoras ganadores ganadoras alumnos alumnas profesores profesoras familiares voluntarios voluntarias médicos enfermeras periodistas estudiantes niños niñas padres amigos amigas dueños supervivientes");
        if x.t(i + 2) == "a" && en(x.t(i + 3), "los las") && gente && let Some((_, b)) = A.iter().find(|p| p.0 == x.t(i + 1)) {
            pon(x, o, i + 1..i + 2, SUJETO, "Delante de «a» y una persona, este verbo va en singular.", (*b).into());
        }
    }
    // «No me acordé que era tarde»: con el pronombre y el verbo en la misma persona falta «de».
    const D: &[(&str, &str)] = &[("me", "acuerdo acordé acordaba acordaré olvidé olvido olvidaba arrepiento arrepentí"), ("te", "acuerdas acordaste acordabas olvides olvidaste arrepientes"), ("nos", "acordamos acordábamos olvidamos arrepentimos"), ("se", "arrepiente arrepintió arrepienten arrepintieron")];
    if x.t(i + 2) == "que" && (i == 0 || !en(x.t(i - 1), "se lo la los las que qué quién quiénes cuál cuáles cómo cuándo dónde cuánto")) && D.iter().any(|(p, v)| *p == w && en(x.t(i + 1), v)) && x.f[i + 2].palabra() {
        // «Me acuerdo que» ya lo mira otra regla.
        pon(x, o, i + 2..i + 3, DEQUE, "Aquí falta «de»: «de que».", "de que".into());
    }
}

/// «Te lo iba a decir pero no estaba seguro»: entre dos oraciones, «pero» lleva coma delante.
fn coma(x: &Frase, i: usize, o: &mut Vec<Hallazgo>) {
    let w = x.t(i);
    if !en(&x.f[i].txt, "pero sino") || i < 2 || !x.palabra(i - 1) || !x.f[i].sep || en(x.t(i - 1), "y o ni que no e si un algún ningún el ese este aquel cada otro solo único los unos sus su tu mi") || w == "pero" && (en(x.t(i + 1), "que quien quienes cuyo cuya cuyos cuyas donde") || en(x.t(i + 2), "cuyo cuya cuyos cuyas")) {
        return;
    }
    let corte = |j: &usize| x.f[*j].tipo == Tipo::Signo;
    let verbo = |j: usize| x.palabra(j) && !x.muda[j] && (x.c(j).is_some_and(|c| c.verbo == 2) || en(x.t(j), "es era fue está estaba hay"));
    let desde = (0..i).rev().find(corte).map_or(0, |j| j + 1);
    let hasta = (i + 1..x.f.len()).find(corte).unwrap_or(x.f.len());
    let vale = if w == "pero" {
        (desde..i).any(verbo) && matches!(x.t(i + 1), "," | "¿" | "¡") || (desde..i).any(verbo) && (i + 1..hasta.min(i + 6)).take_while(|j| x.t(*j) != "que").any(verbo)
    } else {
        // «No es rojo, sino verde». Con otros verbos puede querer decir «más que», y va sin coma: «no se enteró sino a las ocho».
        let no = (desde..i).find(|j| x.t(*j) == "no");
        no.is_some_and(|n| i - n > 2 && en(x.t(n + 1), "es son era eran fue fueron será serán está están") && x.palabra(i + 1) && !en(x.t(i + 1), "cuando hasta en a después tras por"))
    };
    if vale && x.f[i].ini == x.f[i - 1].fin + 1 {
        o.push(Hallazgo { ini: x.f[i - 1].fin, fin: x.f[i].fin, regla: COMA, mensaje: format!("Delante de «{w}» va coma."), propuestas: vec![format!(", {}", x.f[i].txt)] });
    }
}

/// Mira el párrafo entero, con sus signos.
pub fn signos(l: &[char], f: &[Ficha], muda: &[bool], fr: &[Range<usize>], o: &mut Vec<Hallazgo>) {
    let t = |i: usize| f.get(i).map_or("", |x| x.txt.as_str());
    let b = |i: usize| t(i).to_lowercase();
    let espanola = |r: &Range<usize>| {
        let w: Vec<usize> = r.clone().filter(|i| f[*i].palabra()).collect();
        w.iter().filter(|i| !muda[**i]).count() * 2 > w.len()
    };
    // «La subasta — la mayor del año — cerró».
    for r in fr.iter().filter(|r| espanola(r)) {
        let rayas: Vec<usize> = r.clone().filter(|i| matches!(t(*i), "—" | "–")).collect();
        let suelta = |i: usize| i > 0 && f[i].sep && f[i].ini == f[i - 1].fin + 1 && f.get(i + 1).is_some_and(|x| x.sep && x.ini == f[i].fin + 1);
        // Un inciso está dentro de una frase, que sigue detrás. «Madrid – Sevilla» y «10:00 – Apertura – Salón A» no lo son.
        let baja = |i: usize| f.get(i).is_some_and(|x| x.palabra() && !empieza_mayuscula(&x.txt));
        let sigue = |q: usize| q + 1 < r.end && (baja(q + 1) || f[q + 1].tipo == Tipo::Signo);
        let inciso = |p: usize, q: usize| sigue(q) && f[p - 1].palabra() && (t(p) == "—" || baja(p - 1) && baja(p + 1));
        if let [p, q] = rayas[..] && p > r.start && suelta(p) && suelta(q) && f[p + 1..q].iter().any(Ficha::palabra) && inciso(p, q) {
            const M: &str = "Las rayas van pegadas a lo que encierran: «—así—».";
            o.push(Hallazgo { ini: f[p].ini, fin: f[p].fin + 1, regla: RAYA, mensaje: M.into(), propuestas: vec!["—".into()] });
            o.push(Hallazgo { ini: f[q].ini - 1, fin: f[q].fin, regla: RAYA, mensaje: M.into(), propuestas: vec!["—".into()] });
        }
    }
    // «Pero, ¿qué significa eso?»: la conjunción no se separa de lo que introduce, tampoco si es una pregunta.
    for i in 1..f.len().saturating_sub(1) {
        if t(i) != "," || f[i].sep || !f[i - 1].palabra() || muda[i - 1] || !matches!(t(i + 1), "¿" | "¡") {
            continue;
        }
        let w = b(i - 1);
        let conj = if en(&w, "pero aunque porque conque") { w } else if w == "que" && i > 1 && en(&b(i - 2), "así asi") { "así que".into() } else { continue };
        let pregunta = t(i + 1) == "¿";
        let Some(z) = (i + 2..f.len()).find(|j| matches!(t(*j), "?" | "!")) else { continue };
        // «Yo iría, pero, ¿sabes?» y «porque, ¿no?»: muletillas que sí van entre comas.
        if z == i + 3 && en(&b(i + 2), "verdad no eh sabes ves vale ok entiendes comprendes viste oyes") {
            continue;
        }
        // «Pero, ¡por Dios!, no le digas nada»: si la frase sigue detrás, lo que va entre signos es un inciso.
        let tras = (z + 1..f.len()).find(|j| !matches!(t(*j), "?" | "!")).unwrap_or(f.len());
        let otra = |j: usize| matches!(t(j), "¿" | "¡");
        let inciso = match t(tras) {
            "," | ";" => !(pregunta && otra(tras + 1)),
            "¿" | "¡" => !pregunta,
            _ => f.get(tras).is_some_and(|x| x.palabra() && !empieza_mayuscula(&x.txt)),
        };
        if !inciso {
            // La palabra entra en la propuesta para que se lea «Pero ¿».
            o.push(Hallazgo { ini: f[i - 1].ini, fin: f[i + 1].fin, regla: COMA, mensaje: format!("Entre «{conj}» y la {} que sigue no va coma.", if pregunta { "pregunta" } else { "exclamación" }), propuestas: vec![format!("{} {}", t(i - 1), t(i + 1))] });
        }
    }
    let cifra = |i: usize| f.get(i).is_some_and(|x| x.tipo == Tipo::Cifra);
    let pegada = |i: usize| f.get(i).is_some_and(|x| !x.sep);
    let hay = f.iter().zip(muda).any(|(x, m)| x.palabra() && !m);
    if !hay {
        return;
    }
    for i in 0..f.len() {
        // «1998–2012».
        if t(i) == "–" && i > 0 && cifra(i - 1) && cifra(i + 1) && pegada(i) && pegada(i + 1) {
            o.push(Hallazgo { ini: f[i].ini, fin: f[i].fin, regla: RAYA, mensaje: "Entre dos cifras se escribe un guion.".into(), propuestas: vec!["-".into()] });
        }
        // «etc..».
        if b(i) == "etc" && matches!(t(i + 1), "..." | "…" | "....") && pegada(i + 1) {
            o.push(Hallazgo { ini: f[i + 1].ini, fin: f[i + 1].fin, regla: SIGNO_DOBLE, mensaje: "«Etc.» ya dice que la lista sigue: lleva solo su punto.".into(), propuestas: vec![".".into()] });
        }
        if b(i) == "etc" && t(i + 1) == "." && t(i + 2) == "." && pegada(i + 1) && pegada(i + 2) && t(i + 3) != "." {
            o.push(Hallazgo { ini: f[i + 1].ini, fin: f[i + 2].fin, regla: SIGNO_DOBLE, mensaje: "El punto de «etc.» ya cierra la frase.".into(), propuestas: vec![".".into()] });
        }
        if !cifra(i) {
            // «Octubre 30, 2020».
            if f[i].palabra() && en(&b(i), MESES) && cifra(i + 1) && t(i + 1).len() < 3 && t(i + 2) == "," && cifra(i + 3) && t(i + 3).len() == 4 {
                o.push(Hallazgo { ini: f[i].ini, fin: f[i + 3].fin, regla: CIFRAS, mensaje: "En español, la fecha va en este orden: día, mes y año.".into(), propuestas: vec![format!("{} de {} de {}", t(i + 1), b(i), t(i + 3))] });
            }
            continue;
        }
        // «Los 80's».
        if matches!(t(i + 1), "'" | "’") && t(i + 2) == "s" && pegada(i + 1) && pegada(i + 2) && i > 0 && en(&b(i - 1), "los años") {
            o.push(Hallazgo { ini: f[i].ini, fin: f[i + 2].fin, regla: CIFRAS, mensaje: "Las décadas se escriben sin apóstrofo ni ese.".into(), propuestas: vec![t(i).into()] });
        }
        // «6'5 €», «las 15'34 h».
        if matches!(t(i + 1), "'" | "’") && cifra(i + 2) && pegada(i + 1) && pegada(i + 2) && t(i + 2).len() < 3 {
            let hora = i > 0 && en(&b(i - 1), "las la") && t(i + 2).len() == 2 || en(&b(i + 3), "h horas");
            let mide = en(&b(i + 3), "€ $ % euros dólares pesos millones metros m km kg cm litros grados puntos");
            if hora || mide {
                let bien = format!("{}{}{}", t(i), if hora { ":" } else { "," }, t(i + 2));
                o.push(Hallazgo { ini: f[i].ini, fin: f[i + 2].fin, regla: CIFRAS, mensaje: if hora { "Entre las horas y los minutos van dos puntos.".into() } else { "Los decimales van tras una coma o un punto, no tras un apóstrofo.".into() }, propuestas: vec![bien] });
            }
        }
        // «3 kgs».
        const U: &[(&str, &str)] = &[("kgs", "kg"), ("kms", "km"), ("grs", "g"), ("gms", "g"), ("mts", "m"), ("cms", "cm"), ("hrs", "h"), ("lts", "l"), ("mins", "min"), ("segs", "s"), ("gr", "g"), ("grs", "g"), ("mt", "m"), ("mtr", "m"), ("mtrs", "m"), ("lt", "l"), ("lit", "l"), ("sg", "s"), ("seg", "s"), ("hs", "h"), ("hr", "h"), ("Kg", "kg"), ("Kgs", "kg"), ("KG", "kg"), ("Km", "km"), ("Kms", "km"), ("KM", "km"), ("Cm", "cm"), ("Mts", "m")];
        if let Some((_, s)) = U.iter().find(|u| u.0 == t(i + 1)) {
            let punto = t(i + 2) == "." && pegada(i + 2) && f.get(i + 3).is_some_and(|x| !empieza_mayuscula(&x.txt));
            let ini = f[i + 1].ini;
            o.push(Hallazgo { ini, fin: f[i + 1 + usize::from(punto)].fin, regla: CIFRAS, mensaje: if u_mayuscula(t(i + 1)) { "Ese símbolo va con minúscula.".into() } else { "Los símbolos no llevan plural ni punto.".into() }, propuestas: vec![format!("{}{s}", if f[i + 1].sep { "" } else { " " })] });
        }
        // «50%», «15h»: pegado a la cifra.
        if let Some(x) = f.get(i + 1).filter(|x| !x.sep && en(&x.txt, "% € h km kg m cm mm g l min") && x.fin - x.ini < 4) && l.get(x.fin).is_none_or(|c| !c.is_alphanumeric()) {
            o.push(Hallazgo { ini: x.ini, fin: x.fin, regla: UNIDADES, mensaje: "Entre la cifra y el símbolo va un espacio.".into(), propuestas: vec![format!(" {}", x.txt)] });
        }
    }
    for i in 0..f.len() {
        let pegadas = |n: usize| (1..n).all(|k| f.get(i + k).is_some() && pegada(i + k));
        let mut di = |ini: usize, fin: usize, regla, m: &str, b: String| o.push(Hallazgo { ini, fin, regla, mensaje: m.into(), propuestas: vec![b] });
        const JUNTAS: &str = "Cada palabra abreviada lleva su punto y va separada de la siguiente.";
        // «EEUU», «a.C.», «p.ej.», «s.XX».
        if en(t(i), "EEUU EUA. EE.UU") || t(i) == "EE" && t(i + 1) == "UU" && f[i + 1].sep {
            let n = i + usize::from(t(i) == "EE");
            let punto = t(n + 1) == "." && pegada(n + 1) && f.get(n + 2).is_some_and(|x| !empieza_mayuscula(&x.txt));
            di(f[i].ini, f[n + usize::from(punto)].fin, CIFRAS, "La abreviatura de Estados Unidos es «EE. UU.», con puntos y un espacio.", "EE. UU.".into());
        } else if t(i) == "EE" && t(i + 1) == "." && t(i + 2) == "UU" && pegadas(3) {
            di(f[i].ini, f[i + 2].fin, CIFRAS, JUNTAS, "EE. UU".into());
        } else if en(t(i), "a d") && en(t(i + 2), "C c") && t(i + 1) == "." && pegadas(3) && i > 0 && (f[i - 1].tipo == Tipo::Cifra || es_romano(t(i - 1))) {
            di(f[i].ini, f[i + 2].fin, CIFRAS, JUNTAS, format!("{}. C{}", t(i), if t(i + 3) == "." && pegada(i + 3) { "" } else { "." }));
        } else if en(t(i), "p P") && t(i + 1) == "." && matches!(t(i + 2), "ej" | "Ej") && pegadas(3) {
            di(f[i].ini, f[i + 2].fin, CIFRAS, JUNTAS, format!("{}. ej", t(i)));
        }
        // «La generación del ’98», «los años ’80».
        if matches!(t(i), "'" | "’" | "‘") && cifra(i + 1) && pegada(i + 1) && t(i + 1).chars().count() == 2 && i > 0 && f[i].sep && en(&b(i - 1), "del el los años de en año generación") && !matches!(t(i + 2), "'" | "’") {
            di(f[i].ini, f[i].fin + 2, CIFRAS, "El año abreviado va sin apóstrofo.", t(i + 1).into());
        }
        // «L@s niñ@s»: la arroba no es una letra.
        if t(i + 1) == "@" && pegada(i + 1) && (b(i) != "l" || t(i + 2) == "s") && f[i].palabra() && en(&b(i), "tod l niñ chic amig compañer alumn vecin hij abuel querid bienvenid nosotr socí trabajador ciudadan much otr un") {
            let s = t(i + 2) == "s" && pegada(i + 2);
            if f.get(i + 2).is_none_or(|x| x.sep || s || !x.palabra()) {
                let w = match (b(i).as_str(), s) { ("l", true) => "os".into(), (_, s) => format!("o{}", if s { "s" } else { "" }) };
                di(f[i + 1].ini, f[i + 1 + usize::from(s)].fin, PALABRA, "La arroba no es una letra: el masculino plural incluye a todos, o se dicen los dos.", w);
            }
        }
        // «Dijo na’», «vale pa’ todo».
        if matches!(t(i + 1), "'" | "’") && pegada(i + 1) && matches!(t(i), "na" | "pa" | "to" | "ná" | "pá") && f.get(i + 2).is_none_or(|x| x.sep || !x.palabra()) && !matches!(i.checked_sub(1).map_or("", t), "'" | "‘") {
            di(f[i].ini, f[i + 1].fin, PALABRA, "Estos acortamientos del habla se escriben sin apóstrofo; en un texto cuidado va la palabra entera.", match t(i) { "na" | "ná" => "nada", "to" => "todo", _ => "para" }.into());
        }
    }
    // «Estimados vecinos,» en su propia línea.
    let n = f.len();
    if (2..9).contains(&n) && t(n - 1) == "," && en(&b(0), "estimado estimada estimados estimadas querido querida queridos queridas apreciado apreciada apreciados apreciadas distinguido distinguida distinguidos distinguidas") {
        o.push(Hallazgo { ini: f[n - 1].ini, fin: f[n - 1].fin, regla: COMA_SALUDO, mensaje: "El saludo de una carta acaba en dos puntos.".into(), propuestas: vec![":".into()] });
    }
}

fn es_romano(w: &str) -> bool {
    !w.is_empty() && w.chars().all(|c| "IVXLCDM".contains(c))
}

fn u_mayuscula(u: &str) -> bool {
    empieza_mayuscula(u)
}
