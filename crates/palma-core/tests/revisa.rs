//! El revisor con los datos de verdad (`datos/palma.dat` y `datos/languagetool.dat`). Sin ellos, las pruebas se saltan.
use palma_core::patrones::Patrones;
use palma_core::revisa::{Ajustes, Palma};

fn palma() -> Option<Palma> {
    let d = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/palma.dat")).ok()?;
    let mut l = Palma::nuevo(palma_core::datos::lee(&d).unwrap());
    if let Some(p) = patrones() {
        l.completa(p);
    }
    Some(l)
}

fn patrones() -> Option<Patrones> {
    let d = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/languagetool.dat")).ok()?;
    Some(Patrones::lee(&d).unwrap())
}

/// Lo escrito y la primera corrección de cada aviso.
fn pares(l: &Palma, t: &str) -> Vec<String> {
    l.revisa(t, false).into_iter().map(|a| format!("{}>{}", a.escrito, a.propuestas.first().cloned().unwrap_or_default())).collect()
}

/// La tilde de unas pocas palabras y el «vos» dependen del país.
#[test]
fn variedades() {
    use palma_core::variedad::Variedad;
    let Some(mut l) = palma() else { return };
    for (v, t, bien) in [
        ("ES", "He visto un video del chofer.", "video>vídeo chofer>chófer"),
        ("ES", "Videos de futbol y un ícono.", "Videos>Vídeos futbol>fútbol ícono>icono"),
        ("ES", "He visto un vídeo del chófer.", ""),
        ("ES", "Si tenés tiempo, ven a casa.", "tenés>tienes"),
        ("ES", "Si tenes tiempo, ven a casa.", "tenes>tienes"),
        ("ES", "Si pensas venir, avisa.", "pensas>piensas"),
        ("ES", "Mirá lo que ha traído.", "Mirá>Mira"),
        ("ES", "Decidme si queréis venir.", ""),
        ("ES", "Tomás llegó tarde. ¡Tomás! Pará es un estado de Brasil.", ""),
        ("MX", "—Tomás, ven aquí.", ""),
        ("ES", "¿Qué esperás? Probá otra vez.", "esperás>esperas Probá>Prueba"),
        ("ES", "Mantené la calma. Tené cuidado.", "Mantené>Mantén Tené>Ten"),
        ("ES", "Continuá leyendo. Confiás en mí.", "Continuá>Continúa Confiás>Confías"),
        ("MX", "Contás bien, jugás mejor y podés ganar.", "Contás>Cuentas jugás>juegas podés>puedes"),
        // Si el texto habla de «vos», es así a propósito.
        ("ES", "Vos tenés que venir. Si querés, te espero.", ""),
        ("ES", "Me pasó un vidio de su hijo.", "vidio>vídeo"),
        // Lo que se está nombrando y los títulos no se tocan.
        ("ES", "La palabra «video» y el Museo Video.", ""),
        ("MX", "Si tenés tiempo, trae el vídeo.", "tenés>tienes vídeo>video"),
        ("MX", "Un video de futbol, un coctel y un ícono.", ""),
        ("RP", "Si tenés tiempo, vení a casa con el video.", ""),
        ("RP", "Si tenes tiempo, trae el vídeo.", "tenes>tenés vídeo>video"),
        ("AM", "Si tenés tiempo, trae el video del chofer.", ""),
        ("AM", "Las computadoras y los ordenadores.", ""),
        ("ES", "Las computadoras y los ordenadores.", ""),
    ] {
        l.ajusta(Ajustes { variedad: Variedad::de(v), ..Ajustes::default() });
        assert_eq!(pares(&l, t).join(" "), bien, "{v}: {t}");
    }
    // El mismo texto, con y sin «vos», no comparte lo que se recuerda.
    l.ajusta(Ajustes::default());
    assert_eq!(pares(&l, "Si tenés tiempo, ven.\n\nVos sabrás."), Vec::<String>::new());
    assert_eq!(pares(&l, "Si tenés tiempo, ven.\n\nTú sabrás."), ["tenés>tienes"]);
}

#[test]
fn corrige() {
    let Some(l) = palma() else { return };
    for (t, bien) in [
        ("Mañana ire a la estacion.", "ire>iré estacion>estación"),
        ("No se cuando vendra mi hermano.", "se>sé cuando>cuándo vendra>vendrá"),
        ("Haber si nos vemos pronto.", "Haber si>A ver si"),
        ("El problema es que la gente no esta de acuerdo.", "esta>está"),
        ("Los niños a comido muy bien en casa.", ""),
        ("Fuimos ha comprar pan.", "ha>a"),
        ("La problema es que no tengo dinero.", "La problema>El problema"),
        ("Vivo en españa desde hace años.", "españa>España"),
        ("Me gusta mucho mucho el café, pero el el té no.", "el el>el"),
        ("Por que no viniste ayer?", "Por>¿Por que>qué"),
        ("Dime cuanto cuesta el billete.", "cuanto>cuánto"),
        ("Me pregunto como se hace.", "como>cómo"),
        ("Vamos a haber que pasa.", "Vamos a haber que>Vamos a ver qué"),
        ("Haver si vienes, que lo han echo bien.", "Haver si>A ver si han echo>han hecho"),
        ("Juan se lo llevo ayer a su casa.", "llevo>llevó"),
        ("Ella se lo compro la semana pasada.", "compro>compró"),
        ("Pedro se la llevo al cine.", "llevo>llevó"),
        ("Me dijo que «tanbien quiero» y se fue.", "tanbien>también"),
        ("Me escribió «nesecito ayuda» y se fue.", "nesecito>necesito"),
        ("Leyó «la desicion» en voz alta.", "desicion>decisión"),
        ("Ayer Haaland tanbien marcó.", "tanbien>también"),
        ("Siempre hecho de menos a mi abuela.", "hecho de menos>echo de menos"),
        ("Y de echo no vino.", "de echo>de hecho"),
        ("No entiendo como lo hace.", "como>cómo"),
        ("Dime como lo hiciste.", "como>cómo"),
        ("Dime cuanto te debo.", "cuanto>cuánto"),
        ("Confío en mi mismo y en nadie más.", "mi mismo>mí mismo"),
        ("Se a echo de noche.", "a echo>ha hecho"),
        ("A parte de mi hermano, nadie le ayudó.", "A parte de>Aparte de"),
        ("A parte de mi madre no vino nadie.", "A parte de>Aparte de"),
        ("Ola de nuevo.", "Ola>Hola"),
        ("Una \u{FFFB}cansion bonita.", "cansion>canción"),
        ("Te hecho de menos.", "hecho de menos>echo de menos"),
        ("De echo, no vino nadie.", "De echo>De hecho"),
        ("Lo hago por mi mismo.", "mi mismo>mí mismo"),
        ("A parte de eso, no hay nada más que decir.", "A parte de>Aparte de"),
        ("Vendieron nuestras revista en mis casa.", "nuestras revista>nuestras revistas mis casa>mis casas"),
        ("Hubieron muchas personas en la fiesta.", "Hubieron>Hubo"),
        ("¿Donde vives?", "Donde>Dónde"),
        ("Esa película la e visto dos veces.", "e>he"),
        ("Me dijo que habia que tener paciencia.", "habia>había"),
        ("Ayer canto muy bien en el teatro.", ""),
    ] {
        let p = pares(&l, t).join(" ");
        if bien.is_empty() { continue }
        assert_eq!(p, bien, "«{t}»");
    }
}

/// Cada regla de LanguageTool, con las frases con que la prueban allí.
#[test]
fn reglas_de_languagetool() {
    use palma_core::texto::{fichas, frases};
    let Some(p) = patrones() else { return };
    let ej = include_str!("../../../datos/languagetool/ejemplos.tsv");
    let mut vistas = std::collections::HashSet::new();
    for l in ej.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = l.split('\t').collect();
        let [regla, tipo, frase] = c[..] else { panic!("{l}") };
        let f = fichas(&frase.chars().collect::<Vec<_>>());
        let salta = frases(&f).into_iter().any(|r| p.todos(&f[r.clone()], &vec![false; r.len()]).iter().any(|x| x.1 == regla));
        if tipo == "bien" {
            assert!(!salta, "{regla} salta en «{frase}»");
        } else if salta {
            vistas.insert(regla);
        }
    }
    // Todas saltan en alguna de sus frases malas.
    assert_eq!(vistas.len(), p.cuantas());
}

#[test]
fn con_languagetool() {
    let (Some(l), Some(_)) = (palma(), patrones()) else { return };
    for (t, bien) in [
        ("Esto depende en si te gusta o no.", "en>de"),
        ("No quiero que se vulva a producir.", "vulva>vuelva"),
        ("Es la tercera ves que lo digo.", "ves>vez"),
        ("Se te ha rompido la camisa.", "rompido>roto"),
        ("Ella cabió en el coche.", "cabió>cupo"),
        ("Es un dato metereológico importante.", "metereológico>meteorológico"),
        ("Creo que no se si irá.", "se>sé"),
    ] {
        assert_eq!(pares(&l, t).join(" "), bien, "«{t}»");
    }
    // El ejemplo que enseñan los ajustes hace saltar su propia regla.
    for r in palma_core::avisos::REGLAS.iter().filter(|r| r.id.starts_with("patron-")) {
        let (mal, bien) = r.ejemplo.split_once(" → ").unwrap();
        // Los ejemplos son trozos de frase: la mayúscula no cuenta.
        let a: Vec<_> = l.revisa(mal, false).into_iter().filter(|a| a.regla != "mayuscula").collect();
        assert_eq!(a.iter().map(|a| a.regla).collect::<Vec<_>>(), [r.id], "«{mal}»");
        let c: Vec<char> = mal.chars().collect();
        assert_eq!([c[..a[0].ini as usize].iter().collect::<String>(), a[0].propuestas[0].clone(), c[a[0].fin as usize..].iter().collect()].concat(), bien);
    }
    // Lo que las reglas componen a ciegas no se propone, y lo que conoce su diccionario no se discute.
    for t in ["El bienestar de sus hablantes nos importa.", "El dictamen gemológico confirmó que la piedra era buena.", "La asistemática lista de los libros.", "El síndrome del ano rojo afecta a los salmones."] {
        assert_eq!(pares(&l, t), Vec::<String>::new(), "«{t}»");
    }
    // «Rehízo» lleva tilde aunque ese diccionario admita la forma sin ella.
    assert_eq!(pares(&l, "El arquitecto rehizo la casa entera.").first().map(String::as_str), Some("rehizo>rehízo"));
    // Las palabras de quien escribe se respetan también aquí.
    let mut l = l;
    l.ajusta(Ajustes { propias: ["vulva".to_string()].into(), ..Ajustes::default() });
    assert_eq!(pares(&l, "No quiero que se vulva a producir."), Vec::<String>::new());
    l.ajusta(Ajustes { apagadas: ["patron-confusion".to_string()].into(), ..Ajustes::default() });
    assert_eq!(pares(&l, "No quiero que se vulva a producir."), Vec::<String>::new());
}

/// Un archivo dañado da un error o calla, pero no se cuelga ni revienta.
#[test]
fn archivo_danado() {
    let Ok(d) = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/languagetool.dat")) else { return };
    let f = palma_core::texto::fichas(&"Esto depende en si te gusta la ciudad.".chars().collect::<Vec<_>>());
    let mira = |d: &[u8]| Patrones::lee(d).map(|p| p.frase(&f, &vec![false; f.len()], |_| true).len());
    assert_eq!(mira(&d), Ok(1));
    for n in [0, 5, 6, 20, 300, d.len() / 20, d.len() / 2, d.len() - 1] {
        let _ = mira(&d[..n]);
    }
    let mut x = d.clone();
    for k in 0..400usize {
        let i = d.len() - 1 - (k * 7919) % (d.len() / 2);
        x[i] = x[i].wrapping_add(37);
    }
    let _ = mira(&x);
    // Y ahora solo las reglas, que son una parte pequeña del archivo.
    let s = palma_core::datos::separa(&d).unwrap();
    let con = |r: &[u8]| palma_core::datos::junta(&s.iter().map(|x| (x.0.as_str(), if x.0 == "reglas" { r } else { x.1 })).collect::<Vec<_>>());
    let t = std::str::from_utf8(s.iter().find(|x| x.0 == "reglas").unwrap().1).unwrap();
    let mut malas = 0;
    for k in 0..40usize {
        let l = k * 73 % 2000;
        for g in 0..5 {
            let r: Vec<String> = t.lines().enumerate().filter(|(i, _)| g > 0 || *i != l).map(|(i, x)| match g {
                1 if i == l => x.replacen('\t', "\té", 1),
                2 if i == l => x.chars().take(3).collect(),
                3 if i == l => x.replace('\t', "\t9"),
                4 if i == l => x.replace(':', "é"),
                _ => x.into(),
            }).collect();
            malas += usize::from(mira(&con(r.join("\n").as_bytes())).is_err());
        }
    }
    assert!(malas > 20, "{malas}");
    assert!(mira(&con(b"L\tX\nR\tnada\tt\t0\nM\t=hola")).is_err());
}

/// Lo que encontró la revisión del 31 de diciembre de 2026.
#[test]
fn reglas_que_se_estorban() {
    let (Some(mut l), Some(_)) = (palma(), patrones()) else { return };
    // La «a» de «3a» no cambia cómo se leen las demás.
    let t = "No sé a que estás esperando.";
    let antes = pares(&l, t);
    assert_eq!(antes, ["que>qué"]);
    let mut m = palma().unwrap();
    pares(&m, "Mira la 3a edición de hoy.");
    assert_eq!(pares(&m, t), antes);
    // Lo que anula una regla puede empezar muy atrás.
    m.ajusta(Ajustes { apagadas: ["tilde-contexto".to_string()].into(), ..Ajustes::default() });
    assert_eq!(pares(&m, "El parásito del que hablamos ayer en la clase es la tenia."), Vec::<String>::new());
    // Una regla apagada no tapa a las demás.
    l.ajusta(Ajustes { apagadas: ["patron-ortografia".to_string()].into(), ..Ajustes::default() });
    assert_eq!(l.revisa("Creo que atraves vamos a ir hoy.", false).iter().map(|a| a.regla).collect::<Vec<_>>(), ["palabra"]);
    l.ajusta(Ajustes { apagadas: ["patron-confusion".to_string()].into(), ..Ajustes::default() });
    assert_eq!(pares(&l, "hola que tal, amigos?"), ["hola>Hola,", "que>¿qué"]);
}

#[test]
fn calla() {
    let Some(l) = palma() else { return };
    for t in [
        "El caballero de la triste figura salió al campo antes del alba, armado de todas sus armas.",
        "Vení, che, contame qué te pasó: vos sabés que podés confiar en mí.",
        "¿Que qué quiero? Que me dejen en paz.",
        "No sé si se lo dijo a él o a ella, pero sí sé que se rió de mí.",
        "The quick brown fox jumps over the lazy dog, and nobody seems to care about it.",
        "Escríbeme a ana@ejemplo.es o mira https://ejemplo.es/camion?accion=1 cuando puedas.",
        "Se sentía tan bien, tan próximo a la perfección, que no quiso moverse.",
        "Jajaja, holaaa, qué buenísimo está ese cafecito.",
        "Me caso con Rebeca el sábado, y me retiro a construir un laberinto.",
        "La situación que los causa es antigua, y así la cuento.",
        "Él vino ayer, pero no va a haber si no trae hielo.",
        "Himmler y Hitler leyeron el informe.",
        "¡Como siempre, llegas tarde! Practico yoga los martes.",
        "Me siento super a gusto, y se compró un sobretodo gris.",
        "Ejemplos de estas cantando hay muchos.",
        "Fernanda no le hizo caso, pero bajó la voz.",
        "El parásito A.&nbsp;simplex mide 40&nbsp;mm, y la mariposa arlequín es Zerynthia rumina.",
        "Se llama síndrome de la referencia cambiante (drifting baseline syndrome) o «Fausse conversion».",
        "&iquest;Vienes mañana? &iexcl;Qué bien!",
        "En él Apolo grababa en su frente un verso, y no se la practica a nadie.",
        "La libertad se debe entender como la capacidad de elegir, y tenía una curiosidad como la de un niño.",
        "Sé como la brisa. Dime cuanto te apetezca. Lo sé como lo sabes tú.",
        "Hablamos del hecho de menos importancia, y compró un chaleco hecho de menos piezas.",
        "La función de echo repite el texto.",
        "Vio la «Fausse conversion» y murió diciendo «Per Catalunya!».",
        "Lo sé como lo sabes tú. Trabaja en mi mismo o en otro edificio.",
        "A parte de los vecinos les molesta el ruido.",
        "Ola de calor en España. Vive en mi mismo y pequeño pueblo.",
        "Buscaban las tierras altas donde no había qué comer.",
        "Vive en mi mismo edificio, y ella tiene mi misma edad.",
        "La medida afecta a parte de la población.",
        "Tiene que haber cuando menos dos personas en la sala.",
        "El problema de\nde las casas de este barrio son muchos.",
        "El disco Riot!, de Paramore, y la película que Warner Bros. había hecho.",
        "La iglesia de Santa Andrea della Valle y la universidad, su alma mater.",
        "Se pinchó con un huso de una rueca. La forma «te» se usa con verbos.",
        "",
        "   \n\n  ",
    ] {
        assert_eq!(pares(&l, t), Vec::<String>::new(), "«{t}»");
    }
}

#[test]
fn posiciones_utf16() {
    let Some(l) = palma() else { return };
    let t = "😀 Mañana ire al cine. 👨‍👩‍👧 Tambien tú.";
    let u: Vec<u16> = t.encode_utf16().collect();
    let a = l.revisa(t, false);
    assert_eq!(a.len(), 2);
    for x in a {
        assert_eq!(String::from_utf16(&u[x.ini as usize..x.fin as usize]).unwrap(), x.escrito);
    }
}

#[test]
fn markdown_no_toca_el_codigo() {
    let Some(l) = palma() else { return };
    let t = "# Titulo\n\nUsa `funcion camion` y [el arbol](http://a.es/camion).\n\n```\nestacion\n```\n";
    let e: Vec<String> = l.revisa(t, true).into_iter().map(|a| a.escrito).collect();
    assert_eq!(e, ["Titulo", "arbol"]);
    let t = "---\ntitulo: cancion\n---\n[[Cancion]] y [[Archivo|la cancion]] ![[camion.png]]\n\n> [!note] Un arbol\n> Bien.\n\n==estacion== $camion$ ^bloque-arbol\n\n%% camion %%\n";
    let e: Vec<String> = l.revisa(t, true).into_iter().map(|a| a.escrito).collect();
    assert_eq!(e, ["cancion", "arbol", "estacion"]);
}

#[test]
fn ajustes() {
    let Some(mut l) = palma() else { return };
    let t = "Vivo en españa desde el verano.";
    assert_eq!(pares(&l, t).len(), 1);
    l.ajusta(Ajustes { apagadas: ["nombre".to_string()].into(), ..Ajustes::default() });
    assert!(pares(&l, t).is_empty());
    l.ajusta(Ajustes { propias: ["estacion".to_string()].into(), ..Ajustes::default() });
    assert!(pares(&l, "La estacion.").is_empty());
}

/// Nada de lo que se teclee puede hacer caer el motor.
#[test]
fn aguanta() {
    let Some(l) = palma() else { return };
    let raro = ["¿", "¡", "\u{301}", "a", "ñ", " ", "\n", "😀", "se", "de", "que", ".", ",", "«", "\u{a0}", "`", "*", "[", "](", "|", "#", "-", "\u{fffc}", "1", "º", "el", "El", "ha", "\u{200d}", "\t", "\r\n", "si", "\"", "https://", "@"];
    let mut s = 88172645463325252u64;
    for _ in 0..4000 {
        let mut t = String::new();
        for _ in 0..(s % 24) {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            t.push_str(raro[(s % raro.len() as u64) as usize]);
        }
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let n = t.encode_utf16().count();
        for md in [false, true] {
            for a in l.revisa(&t, md) {
                assert!(a.ini < a.fin && a.fin as usize <= n, "{t:?}");
            }
        }
    }
}

#[test]
#[ignore]
fn mira() {
    let l = palma().unwrap();
    let t = std::fs::read_to_string(std::env::var("TEXTO").unwrap()).unwrap();
    for a in l.revisa(&t, true) {
        println!("{} {} {} {:?}", a.ini, a.regla, a.escrito, a.propuestas);
    }
}

/// Un texto sin puntos, una fila de signos y muchas palabras desconocidas no cuestan más que otros del mismo tamaño.
#[test]
fn no_se_atasca() {
    let Some(l) = palma() else { return };
    let palabras: String = (0..400).map(|i| format!("la casa z{}rato y ", ["am", "ol", "ep", "ir"][i % 4].repeat(1 + i % 3))).collect();
    for t in ["─".repeat(60_000), "a.".repeat(30_000), "la casa de mi hermano esta muy lejos y el no quiere venir ".repeat(2_000), palabras] {
        let t0 = std::time::Instant::now();
        l.revisa(&t, false);
        assert!(t0.elapsed().as_secs() < 6, "{:?} con {}", t0.elapsed(), &t[..30]);
    }
}

/// Los trozos que se apartan como inglés.
fn ingles(l: &Palma, t: &str) -> Vec<String> {
    l.revisa_todo(t, true).1.into_iter().map(|x| x.texto).collect()
}

#[test]
fn cada_frase_en_su_lengua() {
    let Some(l) = palma() else { return };
    for t in ["I recieved your message yesterday.", "She dont like the new house", "Thank you very much for your help!", "The meeting was cancelled because nobody could find the key."] {
        assert_eq!(ingles(&l, t), [t]);
        assert!(l.revisa(t, true).is_empty(), "{t}");
    }
    for t in ["Ayer hable con tu hermano.", "No me gusta el marketing online", "Me mandas el link del parking?", "El software open source mola", "Haz login con tu password", "Necesito un feedback del meeting", "Hice un screenshot del email", "Los Rolling Stones tocaron «Satisfaction» en Madrid.", "Je ne sais pas ce que tu veux dire.", "Il ragazzo mangia una mela rossa.", "O menino não quer comer a maçã.", "Der Hund schläft unter dem Tisch.", "123 456", "—", ""] {
        assert!(ingles(&l, t).is_empty(), "{t}: {:?}", ingles(&l, t));
    }
}

#[test]
fn las_dos_lenguas_en_un_parrafo() {
    let Some(l) = palma() else { return };
    let t = "Ayer hable con tu hermano 😀. I recieved your message yesterday. She dont know. El sabado vuelvo a casa.";
    let (a, i) = l.revisa_todo(t, true);
    assert_eq!(a.iter().map(|x| x.escrito.as_str()).collect::<Vec<_>>(), ["hable", "sabado"]);
    assert_eq!(i.len(), 1, "las dos frases inglesas van juntas: {i:?}");
    assert_eq!(i[0].texto, "I recieved your message yesterday. She dont know.");
    let u: Vec<u16> = t.encode_utf16().collect();
    let s = i[0].texto.chars().position(|c| c == 'c').unwrap();
    assert_eq!(u[i[0].sitios[s] as usize], u16::from(b'c'));
}

#[test]
fn un_parrafo_en_cada_lengua() {
    let Some(l) = palma() else { return };
    let es = "Mi arte se centra en la divulgacion. Las operadoras no dan la informacion a nadie.";
    let en = "He walked to the station with his brother. The manager gave them some advice on how to write the letter.";
    for t in [format!("{es}\n\n{en}"), format!("{en}\n\n{es}"), format!("{es}\n{en}")] {
        let a: Vec<_> = l.revisa(&t, false).into_iter().map(|a| a.escrito).collect();
        assert_eq!(a, ["divulgacion", "informacion"], "{t}");
        assert_eq!(l.revisa_a_fondo(&t, false).1.len(), 1);
        assert_eq!(l.frases_hondas().len(), 2, "{t}");
    }
}

#[test]
fn una_frase_espanola_en_una_nota_inglesa() {
    let Some(l) = palma() else { return };
    let en = "The meeting was cancelled because nobody could find the key. We will try again on Monday with the whole team.";
    let (a, i) = l.revisa_todo(&format!("{en}\n\nAyer hable con tu hermano.\n\n{en}"), true);
    assert_eq!(a.iter().map(|x| x.escrito.as_str()).collect::<Vec<_>>(), ["hable"]);
    assert_eq!(i.len(), 2);
}

#[test]
fn palabras_imposibles() {
    let Some(l) = palma() else { return };
    for t in ["Hoy mariccaonç en la calle.", "mariccaonç", "He escrito sdkfjh sin querer."] {
        let a = l.revisa(t, false);
        assert!(a.len() == 1 && a[0].propuestas.is_empty(), "{t}: {a:?}");
    }
    for (t, bien) in [("Eso depndde de ti.", "depende"), ("Estoy absolutmnte seguro.", "absolutamente")] {
        let a = l.revisa(t, false);
        assert!(a.len() == 1 && a[0].propuestas[0] == bien, "{t}: {a:?}");
    }
    for t in ["Se peinaba a la garçon.", "Es el zeitgeist de esta época.", "Uso un webhook en el servidor.", "Pffff, qué calor hace."] {
        assert!(l.revisa(t, false).is_empty(), "{t}: {:?}", l.revisa(t, false));
    }
}

#[test]
fn dos_lenguas_seguidas_en_minuscula() {
    let Some(l) = palma() else { return };
    for (t, en, mal) in [
        ("Hola, ¿qué tal estás hoy? the meeting is tomorrow at noon.", "the meeting is tomorrow at noon.", None),
        ("Ayer hable con tu hermano. the meeting is tomorrow at noon and we will see.", "the meeting is tomorrow at noon and we will see.", Some("hable")),
        ("the meeting is tomorrow at noon and we will see. ayer hable con tu hermano.", "the meeting is tomorrow at noon and we will see.", Some("hable")),
    ] {
        let (a, i) = l.revisa_todo(t, false);
        assert_eq!(i.iter().map(|x| x.texto.trim()).collect::<Vec<_>>(), [en], "{t}");
        match mal {
            Some(m) => assert!(a.iter().any(|a| a.escrito == m), "{t}: {a:?}"),
            None => assert!(a.is_empty(), "{t}: {a:?}"),
        }
    }
}

#[test]
fn en_un_texto_ingles_no_hay_avisos_de_espanol() {
    let Some(l) = palma() else { return };
    let en = "We had a wonderful time last week and the food was great.";
    for t in ["Paris!", "No!", "Alas!", "Maria Gonzalez", "Consul.", "Total: 25", "Animal hospital"] {
        for t in [format!("{en}\n\n{t}\n\nSee you soon, and thank you for everything."), format!("{en} {t} {en}")] {
            assert!(l.revisa(&t, true).is_empty(), "{t}: {:?}", l.revisa(&t, true));
        }
    }
    // Ni dos avisos sobre las mismas letras.
    for t in ["You have been sailing . . . and we were waiting for you.", "Then we saw the house ,and we went in.", "What do you think about it ?"] {
        assert!(l.revisa(t, true).is_empty(), "{t}: {:?}", l.revisa(t, true));
    }
}

#[test]
fn palabras_muy_mal_escritas() {
    let Some(l) = palma() else { return };
    for (t, bien) in [("El proble4ma es que hubo muchas personas en la fiesta.", "problema"), ("Depen6de de si vienes o no.", "Depende"), ("Me gusta mucho esa cancio4n.", "canción"), ("El probelam es ese.", "problema"), ("Hoy hay una temparatura muy alta.", "temperatura"), ("Han subido dos vide0s hoy.", "vídeos"), ("Tengo muchos prob1emas.", "problemas")] {
        let a = l.revisa(t, false);
        assert!(a.iter().any(|a| a.propuestas.first().is_some_and(|p| p == bien)), "{t}: {a:?}");
    }
    for t in ["El mp3 y el papel A4 hablan del CO2 y de la covid19.", "Usa el comando /cancio4n ahora.", "La versión «the proble4ma» no.", "El polisulfuro de fenileno es un conductor.", "La proteína histónica se une a la otra.", "Escuchaba música ambient en su casa."] {
        assert!(l.revisa(t, false).is_empty(), "{t}: {:?}", l.revisa(t, false));
    }
}

#[test]
fn el_ingles_no_ve_lo_intocable() {
    let mut l = palma();
    let Some(l) = l.as_mut() else { return };
    let (_, i) = l.revisa_todo("Please read the page at www.exmaple.com with José before the meeting in Bogotá.", true);
    assert!(!i[0].texto.contains("exmaple"), "{i:?}");
    assert!(i[0].buenas.contains(&"José".to_string()) && i[0].buenas.contains(&"Bogotá".to_string()), "{i:?}");
    l.ajusta(Ajustes { propias: ["zorblat".to_string()].into(), ..Ajustes::default() });
    assert_eq!(l.revisa_todo("They bought a new zorblat for the kitchen.", true).1[0].buenas.iter().filter(|x| *x == "zorblat").count(), 1);
    assert!(l.revisa_todo("They bought a new zorblat-check for the kitchen.", true).1[0].buenas.contains(&"zorblat".to_string()));
    // Quien solo corrige inglés no espera a que la frase esté clara.
    l.ajusta(Ajustes { solo_ingles: true, ..Ajustes::default() });
    assert_eq!(ingles(l, "helo world").len(), 1);
    assert!(ingles(l, "Ayer hablé con tu hermano en la estación.").is_empty());
}

/// Los mensajes escritos deprisa: lo que se corrige y lo que se deja en paz.
#[test]
fn mensajes() {
    let Some(l) = palma() else { return };
    let arregla = |t: &str| {
        let mut u: Vec<u16> = t.encode_utf16().collect();
        for a in l.revisa(t, false).iter().rev().filter(|a| !a.propuestas.is_empty()) {
            u.splice(a.ini as usize..a.fin as usize, a.propuestas[0].encode_utf16());
        }
        String::from_utf16(&u).unwrap()
    };
    let mut fallos = vec![];
    for (mal, bien) in [
        ("oye que haces= ?", "Oye, ¿qué haces?"),
        ("que haces ?", "¿Qué haces?"),
        ("que haces .", "¿Qué haces?"),
        ("oye tu que haces", "Oye, ¿tú qué haces?"),
        ("😀 que haces= ?", "😀 ¿qué haces?"),
        ("oye tu sabes donde queda el museo", "Oye, ¿tú sabes donde queda el museo?"),
        ("cual es tu nombre", "¿Cuál es tu nombre?"),
        ("Cual es tu nombre.", "¿Cuál es tu nombre?"),
        ("de donde eres", "¿De dónde eres?"),
        ("por que no me contestas", "¿Por qué no me contestas?"),
        ("porque no me contestas?", "¿Por qué no me contestas?"),
        ("hola juan puedes mandarme el archivo", "Hola, Juan, puedes mandarme el archivo"),
        ("gracias amigo eso me ayudó mucho", "Gracias, amigo eso me ayudó mucho"),
        ("no lo se", "No lo sé"),
        ("hola buenas tengo una duda", "Hola buenas, tengo una duda"),
        ("estoy en casa. luego te llamo", "Estoy en casa. Luego te llamo"),
        ("No lo se, quizás mañana.", "No lo sé, quizás mañana."),
        ("que pena me da", "Qué pena me da"),
        ("me gusta los perros", "Me gustan los perros"),
        ("El problema es de que no hay dinero.", "El problema es que no hay dinero."),
        ("yo creo que no", "Yo creo que no"),
    ] {
        if arregla(mal) != bien {
            fallos.push(format!("{mal} → {}", arregla(mal)));
        }
    }
    for t in [
        "Hola a todos", "Hola de nuevo, Ana.", "Que tengas buen día", "Como te dije ayer, no puedo.", "Cuando vienes me alegro mucho", "Cómo funciona el motor",
        "comprar pan y leche", "la casa azul que tiene jardín", "Oye la música que suena.", "Gracias por todo.", "Me gusta los domingos dormir.", "donde k es la constante de Boltzmann.",
        "Quien es rico no siempre es feliz.", "Unos se van y otros no se quedan.", "x = ?", "Buenas noches a todos.", "La verdad es que no quiero ir.", "Que tienes razón es evidente.", "Que sabes mucho ya lo sabemos.", "Que haces bien en irte es obvio.", "Que vas a venir ya me lo dijo Ana.", "Como estas cosas pasan.", "Como estas no hay dos.", "Cual es mejor no lo sé.", "Quien eres en público importa.", "Cuanto tiempo hace falta depende de ti.", "Alguien sabe algo que no cuenta.", "que tal vez no vaya", "Hola Kitty es una marca japonesa.", "Que tal actriz viva aquí no importa.",
    ] {
        if arregla(t) != t {
            fallos.push(format!("{t} → {}", arregla(t)));
        }
    }
    assert_eq!(fallos, Vec::<String>::new());
}

/// Hace todas las correcciones de comillas y puntos de un texto.
fn con_comillas(l: &Palma, t: &str) -> String {
    let mut u: Vec<u16> = t.encode_utf16().collect();
    let mut a: Vec<_> = l.revisa(t, false).into_iter().filter(|a| matches!(a.regla, "comillas" | "punto-dentro")).collect();
    a.sort_by_key(|x| std::cmp::Reverse(x.ini));
    for x in a {
        u.splice(x.ini as usize..x.fin as usize, x.propuestas[0].encode_utf16());
    }
    String::from_utf16(&u).unwrap()
}

#[test]
fn comillas() {
    let Some(mut l) = palma() else { return };
    let casos = [
        ("Me dijo \"no te vayas\" y se fue.", "Me dijo «no te vayas» y se fue."),
        ("Me dijo “no te vayas” y se fue.", "Me dijo «no te vayas» y se fue."),
        ("Me dijo: \"No te vayas.\"", "Me dijo: «No te vayas»."),
        ("Me dijo: «No te vayas.» Y se fue.", "Me dijo: «No te vayas». Y se fue."),
        ("Me dijo: «No te vayas.».", "Me dijo: «No te vayas»."),
        ("(Supongo que estaba pensando en otras cosas.)", "(Supongo que estaba pensando en otras cosas)."),
        ("\"Antonio me dijo: \"Vaya coche se ha comprado Julián\"\"", "«Antonio me dijo: “Vaya coche se ha comprado Julián”»"),
        ("“Antonio me dijo: «Vaya coche se ha comprado Julián»”", "«Antonio me dijo: “Vaya coche se ha comprado Julián”»"),
        ("Siempre dice \"see you later\" cuando se va de casa.", "Siempre dice «see you later» cuando se va de casa."),
        ("Leí «El túnel\" en dos tardes.", "Leí «El túnel» en dos tardes."),
        ("El \"Che\" Guevara nació en Rosario.", "El «Che» Guevara nació en Rosario."),
    ];
    let mal: Vec<_> = casos.iter().map(|(t, b)| (*b, con_comillas(&l, t))).filter(|(b, s)| b != s).collect();
    assert!(mal.is_empty(), "{mal:#?}");
    let bien = [
        "Una pantalla de 15\" y otra de 17\" en la misma mesa.",
        "He said \"I will be there\" and left the house.",
        "Me dijo \"no te vayas y se fue.",
        "Pon <a href=\"casa\"> en la página.",
        "La clave es {\"nombre\": \"casa\"} en ese archivo.",
        "Vino mucha gente (músicos, actores, etc.) a la fiesta.",
        "Vive en Estados Unidos («EE. UU.») desde hace años.",
        "Me preguntó: «¿Vienes?».",
        "Se quedó pensando («No sé...») un buen rato.",
        "«Antonio me dijo: “Vaya ‘cacharro’ se ha comprado Julián”».",
        "La cita (véase la pág. 3) es muy conocida.",
    ];
    let mal: Vec<_> = bien.iter().filter(|t| con_comillas(&l, t) != **t).map(|t| con_comillas(&l, t)).collect();
    assert!(mal.is_empty(), "{mal:#?}");
    l.ajusta(Ajustes { inglesas: true, ..Ajustes::default() });
    assert_eq!(con_comillas(&l, "Me dijo \"no te vayas\" y se fue."), "Me dijo \"no te vayas\" y se fue.");
    assert_eq!(con_comillas(&l, "Me dijo «no te vayas» y se fue."), "Me dijo “no te vayas” y se fue.");
    l.ajusta(Ajustes { apagadas: ["comillas".to_string()].into(), ..Ajustes::default() });
    assert_eq!(con_comillas(&l, "Me dijo: \"No te vayas.\""), "Me dijo: \"No te vayas\".");
}

/// Lo que el «Libro de estilo» da por error, y lo que se le parece y está bien.
#[test]
fn norma() {
    let Some(mut l) = palma() else { return };
    let arregla = |l: &Palma, t: &str| {
        let mut u: Vec<u16> = t.encode_utf16().collect();
        for a in l.revisa(t, false).iter().rev().filter(|a| !a.propuestas.is_empty()) {
            u.splice(a.ini as usize..a.fin as usize, a.propuestas[0].encode_utf16());
        }
        String::from_utf16(&u).unwrap()
    };
    let casos = [
        ("La gente vinieron pronto a la fiesta.", "La gente vino pronto a la fiesta."),
        ("Se vende casas en la playa.", "Se venden casas en la playa."),
        ("Se buscan a los culpables del robo.", "Se busca a los culpables del robo."),
        ("Ustedes sabéis que esto es así.", "Ustedes saben que esto es así."),
        ("La dije que viniera a casa.", "Le dije que viniera a casa."),
        ("No sé qué la pasa a mi hermana.", "No sé qué le pasa a mi hermana."),
        ("La permitieron ir sola a la fiesta.", "Le permitieron ir sola a la fiesta."),
        ("No me acordé que era tu cumpleaños.", "No me acordé de que era tu cumpleaños."),
        ("Te lo iba a decir pero no estaba seguro.", "Te lo iba a decir, pero no estaba seguro."),
        ("No es rojo sino verde.", "No es rojo, sino verde."),
        ("Compré libros, cuadernos, etc.. en la tienda.", "Compré libros, cuadernos, etc. en la tienda."),
        ("Estimados vecinos,", "Estimados vecinos:"),
        ("La subasta — la mayor del año — cerró en junio.", "La subasta —la mayor del año— cerró en junio."),
        ("Vivió allí entre 1998–2012 con su familia.", "Vivió allí entre 1998-2012 con su familia."),
        ("Ayer el Rey Felipe saludó a todos los invitados.", "Ayer el rey Felipe saludó a todos los invitados."),
        ("Lo escribió en Inglés y luego lo tradujo.", "Lo escribió en inglés y luego lo tradujo."),
        ("Cuesta 6’5 € en la tienda.", "Cuesta 6,5 € en la tienda."),
        ("Llegamos a las 15'34 h a la estación.", "Llegamos a las 15:34 h a la estación."),
        ("La música de los 80's era mejor.", "La música de los 80 era mejor."),
        ("Las ONG's trabajan en la zona.", "Las ONG trabajan en la zona."),
        ("Nació el Octubre 30, 2020 en Madrid.", "Nació el 30 de octubre de 2020 en Madrid."),
        ("Pesa 3 kgs. y mide dos metros.", "Pesa 3 kg y mide dos metros."),
    ];
    let mal: Vec<_> = casos.iter().map(|(t, b)| (*b, arregla(&l, t))).filter(|(b, s)| b != s).collect();
    assert!(mal.is_empty(), "{mal:#?}");
    let bien = [
        "Es un trabajo lento pero seguro.",
        "La gente vino pronto. Estaban deseando ver el concierto.",
        "Se vende casa con jardín.",
        "Se dirigen a los vecinos del barrio.",
        "La pregunta que hizo era difícil.",
        "La dije sin pensar.",
        "Se acordó que la reunión sería el martes.",
        "Se me olvidó que mañana es fiesta.",
        "No hace sino llorar.",
        "No se dio cuenta sino cuando llegó.",
        "Tuvo sutiles pero irrevocables casualidades que lo llevaron allí.",
        "Lo dice el archivo (también conocido como .)",
        "Vive en la isla del Príncipe Eduardo.",
        "Trabaja en CNN en Español desde hace años.",
        "La temperatura es de 40°25'10 en ese punto.",
        "Fue al McDonald's de la esquina.",
        "El 50% de la gente vota.",
        "Sólo vino éste.",
        "Se detuvieron a las tres de la mañana.",
        "Se detuvieron a los pocos metros.",
        "Se invitaron a dos copas cada uno.",
        "Mi hijo es muy sociable. Se hace amigos enseguida.",
        "Se busca problemas sin necesidad.",
        "Se compra zapatos todos los meses.",
        "El tren Madrid – Barcelona y el Valencia – Sevilla salen a la vez.",
        "Resultado: Real Madrid – Barcelona – Atlético.",
        "Abre de lunes – viernes y de 9 – 14 horas.",
        "Ayer estuvimos en el Reina Sofía con los niños.",
        "Mi prima estudia en la Rey Juan Carlos.",
        "Quedamos en el Príncipe Pío a las ocho.",
        "Anoche volvimos a ver la Princesa Prometida.",
        "El extremo le pasó el balón al Chino.",
        "Al final le dieron el premio al Alemán.",
        "Siempre pone un pero cuando le pides algo.",
        "Me gusta estos meses salir a correr temprano.",
        "Nos gusta los veranos pasear por la playa.",
        "¿Qué te acuerdas que dijo tu madre?",
        "Esa frase la dijo que yo sepa Cervantes.",
        "Escribe print(\"hola\") en la consola.",
        "La nota lleva <% tp.date.now(\"YYYY\") %> al principio.",
    ];
    let mal: Vec<_> = bien.iter().filter(|t| arregla(&l, t) != **t).map(|t| arregla(&l, t)).collect();
    assert!(mal.is_empty(), "{mal:#?}");
    // Lo que discute una costumbre extendida viene apagado.
    l.ajusta(Ajustes { apagadas: Default::default(), ..Ajustes::default() });
    assert_eq!(arregla(&l, "El 50% de la gente vota a las 15h."), "El 50 % de la gente vota a las 15 h.");
    assert_eq!(arregla(&l, "Sólo vino éste."), "Solo vino este.");
}

/// Varias faltas en la misma palabra: se marca y la buena sale entre las primeras.
#[test]
fn palabras_con_muchas_faltas() {
    let Some(l) = palma() else { return };
    for (t, bien) in [
        ("Era una noche extraña, oscura y extraoridinarmiante fría.", "extraordinariamente"),
        ("Es una persona extrahordinariamete amable.", "extraordinariamente"),
        ("El avance tecnoljico de los últimos años ha cambiado la medicina.", "tecnológico"),
        ("La enbestigazion de la policía duró varios meses.", "investigación"),
        ("Estaba completamnete ekivocado.", "equivocado"),
        ("Yo nesecito que vengas mañana a la oficina.", "necesito"),
        ("Quiero que me agas un favor cuando vuelvas a casa.", "hagas"),
        ("El govierno anunció nuevas medidas para la ciudad.", "gobierno"),
        ("Es un travajo muy duro.", "trabajo"),
        ("Nos vemos a la buelta del viage.", "viaje"),
        ("Es inolbidavle lo que hicisteis por mí.", "inolvidable"),
        ("La responzavilidad es de todos.", "responsabilidad"),
        ("Tengo muxo tranajo peniente.", "pendiente"),
        ("Se fue inmediatametne despues de cenar.", "inmediatamente"),
        ("Hay que reestablecer la conexión.", "restablecer"),
    ] {
        let a = l.revisa(t, false);
        assert!(a.iter().any(|a| a.propuestas.iter().take(4).any(|p| p == bien)), "{t}: {a:?}");
    }
    // Lo que no conoce nadie y no se parece a nada puede ser una voz inventada: solo sale al revisar a fondo.
    assert!(l.revisa("Ayer compré un flurbo verde.", false).is_empty());
    let a = l.revisa_a_fondo("Ayer compré un flurbo verde.", false).0;
    assert!(a.len() == 1 && a[0].1, "{a:?}");
}

/// Palabras raras que sí existen, voces nuevas bien formadas y conversación: callado.
#[test]
fn lo_raro_no_es_falta() {
    let Some(l) = palma() else { return };
    for t in [
        "Es un caso claro de adultismo.",
        "Los primeros protocristianos vivían aquí.",
        "La objetificación del cuerpo es su tema.",
        "Le diagnosticaron una leucoencefalopatía.",
        "Está en crossfit con su bestie.",
        "Vaya temazo, me flipa.",
        "Me mola mucho tu outfit de hoy.",
        "Mandadme un whatsapp cuando lleguéis, porfa.",
        "Se fue de brunch en taxi.",
        "La notte es una película de Antonioni.",
        "Sufre fotofobia desde niño.",
        "El neozelandés ganó la carrera.",
    ] {
        assert!(l.revisa(t, false).is_empty(), "{t}: {:?}", l.revisa(t, false));
    }
}

#[test]
fn mayusculas_que_sobran() {
    let Some(l) = palma() else { return };
    for (t, bien) in [
        ("Hoy hay Comida casera en el bar.", "comida"),
        ("Hablo Inglés desde pequeña y un poco de francés.", "inglés"),
        ("Nos vemos el Sábado por la tarde.", "sábado"),
        ("Los Colombianos somos muy alegres cuando hay fiesta.", "colombianos"),
        ("Mi cumpleaños es en Marzo y nunca hago nada.", "marzo"),
    ] {
        let a = l.revisa(t, false);
        assert!(a.iter().any(|a| a.propuestas.first().is_some_and(|p| p == bien)), "{t}: {a:?}");
    }
    for t in ["El extremo le pasó el balón al Chino.", "Leí Cien años de soledad en un fin de semana.", "Trabaja en el Ministerio de Hacienda desde hace años.", "Vive en la calle Mayor con sus padres.", "Lo dijo el Papa en la plaza de San Pedro.", "El Barroco llegó tarde a la ciudad."] {
        assert!(!l.revisa(t, false).iter().any(|a| a.regla == "mayuscula-sobra"), "{t}: {:?}", l.revisa(t, false));
    }
    // Con artículo puede ser queriendo: solo se dice al revisar a fondo.
    let t = "Buscaban la última letra del Nombre en los libros.";
    assert!(l.revisa(t, false).is_empty());
    assert!(l.revisa_a_fondo(t, false).0.iter().any(|a| a.1 && a.0.propuestas == ["nombre"]));
}

#[test]
fn nombres_en_minuscula() {
    let Some(l) = palma() else { return };
    for (t, bien) in [("El verano pasado estuve en buenos aires con mi hermana.", "Buenos Aires"), ("Escucho a shakira en el coche.", "Shakira"), ("Vive en nueva york desde hace un año.", "Nueva York")] {
        let a = l.revisa(t, false);
        assert!(a.iter().any(|a| a.propuestas.first().is_some_and(|p| p == bien)), "{t}: {a:?}");
    }
    for t in ["El granada de fruta está madura.", "Se tomó una nueva copa de vino."] {
        assert!(!l.revisa(t, false).iter().any(|a| a.regla == "nombre"), "{t}: {:?}", l.revisa(t, false));
    }
}

/// Lo dudoso solo sale al revisar a fondo, marcado, y sin quitar ni repetir lo seguro.
#[test]
fn a_fondo() {
    let Some(l) = palma() else { return };
    let (mut mas, t) = (0, ["Ayer apoyó mi decisión y luego se marchó sin decir nada.", "Me dijo que falto al trabajo por la gripe.", "Llevo el autoplay puesto y no sé si quitarlo.", "Eso es para mi y para nadie mas.", "Era una noche extraoridinarmiante fría.", "Tu hermana y yo fuimos al cine a ver una película."]);
    for t in t {
        let antes = l.revisa(t, false);
        let (a, _) = l.revisa_a_fondo(t, false);
        let seguros: Vec<_> = a.iter().filter(|a| !a.1).map(|a| a.0.clone()).collect();
        assert_eq!(seguros, antes, "{t}");
        assert!(a.windows(2).all(|v| v[0].0.fin <= v[1].0.ini), "{t}: {a:?}");
        assert_eq!(l.revisa(t, false), antes, "la pasada a fondo no deja rastro: {t}");
        mas += a.iter().filter(|a| a.1).count();
    }
    assert!(mas > 0);
}

/// Lo que contesta el modelo se convierte en avisos: aquí se le ponen las respuestas a mano.
#[test]
fn respuestas_del_modelo() {
    use palma_core::cambios::{CAMBIOS, Cambio, FALTAN, FIJAS};
    use palma_core::hondo::POR_PALABRA;
    let Some(l) = palma() else { return };
    let c = |c: Cambio| c as usize as f32;
    let fija = |w: &str| (CAMBIOS.len() + FIJAS.iter().position(|f| *f == w).unwrap()) as f32;
    let falta = |w: &str| FALTAN.iter().position(|f| *f == w).unwrap() as f32;
    // Frase, palabra que señala, su cambio, lo que falta delante, y lo que ha de salir.
    for (t, w, cambio, faltan, sale) in [
        // Esto ya lo ve una regla: el modelo calla.
        ("Las operadoras telefónicos no dan la información.", "telefónicos", c(Cambio::Femenino), 0.0, ""),
        ("Hoy comemos verdura fresco del huerto.", "fresco", c(Cambio::Femenino), 0.0, "fresco>fresca"),
        ("Mi arte se centra el la divulgación.", "el", fija("en"), 0.0, "el>en"),
        ("Espero que puedas venir la fiesta de mañana.", "la", 0.0, falta("a"), "la>a la"),
        // Palma ya dice «vamos a».
        ("Mañana vamos tener protestas por el resultado.", "tener", 0.0, falta("a"), ""),
        ("Esa es la mi casa de siempre.", "la", c(Cambio::Quita), 0.0, "la mi>mi"),
        ("Ustedes les parece bien lo que ha pasado.", "Ustedes", 0.0, falta("a"), "Ustedes>A ustedes"),
        ("María les gusta el pan de aquí.", "María", 0.0, falta("a"), "María>A María"),
        // Si con la de detrás no va seguida, se señala con la de delante.
        ("Vive en una  casa muy grande.", "una", c(Cambio::Quita), 0.0, "en una>en"),
        ("Ayer vimos Juego de tronos en casa.", "Juego", c(Cambio::Baja), 0.0, ""),
        ("Pon el vaso sobre la mesa.", "la", 0.0, falta("+"), ""),
        ("El niño come una manzana roja.", "come", 0.0, 0.0, ""),
        // De lo que ya dice Palma, el modelo no dice nada.
        ("Se fue extraoridinarmiante contento a casa.", "extraoridinarmiante", c(Cambio::Quita), 0.0, ""),
    ] {
        let (_, _) = l.revisa_a_fondo(t, false);
        let fs = l.frases_hondas();
        assert_eq!(fs.len(), 1, "{t}: {fs:?}");
        let n = fs[0].split(' ').count();
        let k = t.trim_end_matches('.').split(' ').position(|x| x == w).unwrap();
        let mut r = vec![0f32; n * POR_PALABRA];
        for x in r.chunks_mut(POR_PALABRA) {
            x[1] = 0.99;
            x[5] = 0.99;
        }
        r[k * POR_PALABRA] = cambio;
        r[k * POR_PALABRA + 4] = faltan;
        let a: Vec<String> = l.avisos_hondos(0, &r).iter().map(|a| format!("{}>{}", a.0.escrito, a.0.propuestas[0])).collect();
        assert_eq!(a.join(" "), sale, "{t}");
        assert!(l.avisos_hondos(0, &r[1..]).is_empty() && l.avisos_hondos(9, &r).is_empty());
    }
}

/// Lo que encontró la segunda revisión independiente.
#[test]
fn lo_que_se_escapaba() {
    let Some(l) = palma() else { return };
    let ingles = "She walked slowly to the station and waited for the train with her brother.";
    for (t, sale) in [
        // Un párrafo corto en español, con inglés detrás, se revisa igual que solo.
        ("Mañana voi alli.".to_string(), "alli>allí"),
        (format!("Mañana voi alli.\n\n{ingles}\n\n{ingles}"), "alli>allí"),
        // La mayúscula con que empieza la frase no esconde una palabra con varias faltas.
        ("Extraoridinarmiante, la noche fue tranquila.".to_string(), "Extraoridinarmiante>Extraordinariamente"),
        ("Nesecito que me ayudes mañana.".to_string(), "Nesecito>Necesito"),
    ] {
        let a = l.revisa_todo(&t, false).0;
        assert!(a.iter().any(|a| format!("{}>{}", a.escrito, a.propuestas.first().map_or("", |p| p)) == sale), "{t}: {a:?}");
    }
    // Un apellido no.
    for t in ["Etxeberria llegó tarde a la reunión.", "Schweinsteiger marcó dos goles.", "Quintanilla dijo que no."] {
        assert!(l.revisa_todo(t, false).0.is_empty(), "{t}");
    }
}

#[test]
fn el_modelo_no_toca_las_marcas() {
    use palma_core::cambios::Cambio;
    use palma_core::hondo::POR_PALABRA;
    let Some(l) = palma() else { return };
    for (t, sale) in [("Vive en una casa muy grande.", 1), ("Vive en una **casa** muy grande.", 0), ("Vive en [una](http://x.es) casa muy grande.", 0)] {
        l.revisa_a_fondo(t, true);
        let f = l.frases_hondas();
        let w: Vec<&str> = f[0].split(' ').collect();
        let mut r = vec![0f32; w.len() * POR_PALABRA];
        let k = w.iter().position(|x| *x == "una").unwrap() * POR_PALABRA;
        r[k] = Cambio::Quita as usize as f32;
        r[k + 1] = 0.99;
        let a = l.avisos_hondos(0, &r);
        let u: Vec<u16> = t.encode_utf16().collect();
        for x in &a {
            assert_eq!(String::from_utf16(&u[x.0.ini as usize..x.0.fin as usize]).unwrap(), x.0.escrito, "{t}");
        }
        assert!(sale == 0 || a.len() == 1, "{t}: {a:?}");
    }
}

/// Lo escrito y la primera corrección de cada aviso, también los dudosos, con «?» detrás.
fn pares_a_fondo(l: &Palma, t: &str, markdown: bool) -> String {
    l.revisa_a_fondo(t, markdown).0.into_iter().map(|(a, d)| format!("{}>{}{}", a.escrito, a.propuestas.first().cloned().unwrap_or_default(), if d { "?" } else { "" })).collect::<Vec<_>>().join(" ")
}

/// Las formas recomendadas: faltas, voces con forma española, expresiones y lugares.
#[test]
fn formas() {
    let Some(mut l) = palma() else { return };
    for (t, bien) in [
        ("El slogan de la campaña no gustó.", "slogan>eslogan"),
        ("Perdón por la disgresión.", "disgresión>digresión"),
        ("Le inflingieron una derrota dura.", "inflingieron>infligieron"),
        ("Todos inflingieron la ley.", "inflingieron>infringieron"),
        ("Espera un transplante de riñón.", "transplante>trasplante"),
        ("Compró un spray para las plantas.", "spray>espray?"),
        ("Las ONGs pidieron ayuda.", "ONGs>ONG?"),
        ("Está a espera de un juicio.", "a espera de>a la espera de"),
        ("Añadieron un addendum al contrato.", "un addendum>una adenda"),
        ("Viajó a New York en otoño.", "New York>Nueva York"),
        ("Trabaja en Zurich desde mayo.", "Zurich>Zúrich"),
        ("Visitamos Dresden y Berlín.", "Dresden>Dresde"),
        // Donde no hay que tocar nada.
        ("Los dos llaman «slogan» a la frase.", ""),
        ("Fue un clamor, vox populi.", ""),
        ("Pusieron parqué en el salón.", ""),
        ("Lee el New York Times todas las mañanas.", ""),
        ("El Torino empató en casa.", ""),
        ("Vivió en la calle Bordeaux.", ""),
        ("Compró la bici en el Decathlon del centro.", ""),
        ("Usa un password muy corto.", ""),
        ("Tiene el carnet nuevo y el carné viejo.", ""),
        ("Ese motor puede gripar y desescamar el pescado da trabajo.", ""),
        ("Un tipo chepudo y tronchante.", ""),
    ] {
        assert_eq!(pares_a_fondo(&l, t, false), bien, "{t}");
    }
    // En cursiva, una voz extranjera vale; una falta, no.
    assert_eq!(pares_a_fondo(&l, "El *slogan* de la campaña no gustó.", true), "");
    assert_eq!(pares_a_fondo(&l, "Perdón por la *disgresión* de antes.", true), "disgresión>digresión");
    // Los extranjerismos vienen apagados y se pueden encender.
    l.ajusta(Ajustes { apagadas: Default::default(), ..Ajustes::default() });
    assert_eq!(pares_a_fondo(&l, "Cambió el password de la cuenta.", false), "el password>la contraseña");
    // Lo que ha añadido la persona no se toca.
    l.ajusta(Ajustes { propias: ["slogan".to_string()].into(), ..Ajustes::default() });
    assert_eq!(pares_a_fondo(&l, "El slogan de la campaña no gustó.", false), "");
}

/// Verbos que se confunden, preposiciones de más y concordancias con lo que viene detrás.
#[test]
fn verbos_del_manual() {
    let Some(l) = palma() else { return };
    for (t, bien) in [
        ("El Congreso irrumpió en aplausos.", "irrumpió>prorrumpió"),
        ("El equipo infringió un duro castigo al rival.", "infringió>infligió"),
        ("El Gobierno quiere enjuagar el déficit.", "enjuagar>enjugar"),
        ("El árbitro señalizó penalti.", "señalizó>señaló"),
        ("La empresa obtuvo pérdidas el año pasado.", "obtuvo>sufrió"),
        ("La policía se incautó dos kilos de droga.", "incautó>incautó de"),
        ("No cabían esperar milagros.", "cabían>cabía"),
        ("No son capaz de entenderlo.", "capaz>capaces"),
        ("La ministra considera normal los elogios.", "normal>normales"),
        ("Son productos de carácter políticos.", "políticos>político"),
        ("Vinieron un millón personas.", "millón>millón de"),
        ("El informe pone en relieve los fallos.", "en relieve>de relieve"),
        ("La policía irrumpió en el local.", ""),
        ("Infringió las normas de tráfico.", ""),
        ("Señalizaron la carretera con conos.", ""),
        ("Se incautó de la droga.", ""),
        ("Los libros no caben en la estantería.", ""),
        ("Considera normal que los niños jueguen.", ""),
        ("Son personas de carácter fuerte.", ""),
        ("Un millón doscientas mil personas lo vieron.", ""),
        ("Puso en relieve las letras de la portada.", ""),
        ("Lo eligieron como ejemplo.", ""),
    ] {
        assert_eq!(pares_a_fondo(&l, t, false), bien, "{t}");
    }
}

/// La tabla larga de preposiciones y los usos que no caben en una tabla.
#[test]
fn preposiciones_de_la_tabla_larga() {
    let Some(l) = palma() else { return };
    for (t, bien) in [
        ("El plan adolece a un defecto grave.", "a>de?"),
        ("Se adentraron al bosque sin linterna.", "al>en el?"),
        ("El río desemboca al mar.", "al>en el?"),
        ("No vacilaron a saltar.", "a>en?"),
        ("Mi abuelo es oriundo en Galicia.", "en>de?"),
        ("El director es reacio de hablar con la prensa.", "de>a?"),
        ("Su actitud es coherente a sus ideas.", "a>con?"),
        ("Fracasó el intento en rescatarlos.", "en>de?"),
        ("Busco un alimento rico de proteínas.", "de>en?"),
        ("Somos conscientes que queda poco tiempo.", "que>de que"),
        ("Cené a las nueve en la noche.", "en>de"),
        ("Trajo bombones para mi madre y mí.", "mí>para mí"),
        ("Entre mí y mi primo pintamos la casa.", "mí y mi primo>mi primo y yo"),
        ("Éramos cerca cincuenta invitados.", "cerca>cerca de"),
        ("Dejé el coche al lado la iglesia.", "lado>lado de?"),
        ("No vimos nadie en la calle.", "vimos>vimos a"),
        // Lo que se parece y está bien.
        ("Se embarcaron a las seis de la tarde.", ""),
        ("Ahí desemboca al cabo de muchos años la historia.", ""),
        ("Es el hombre más rico de España.", ""),
        ("Es más consciente que nunca de sus límites.", ""),
        ("Es una marca que no conoce nadie.", ""),
        ("Está cerca el verano.", ""),
        ("Su familia se embarcó a América en otoño.", ""),
        ("Es un ser consciente que lo comprende todo.", ""),
        ("Llevo encima una carta.", ""),
        ("Puso todo su afán en ayudarnos.", ""),
        ("Visitamos Toledo en primavera.", ""),
        ("No logro empatizar con ese personaje.", ""),
        ("No quiero que encima la gente se ría.", ""),
        ("No comió más que la mitad.", ""),
    ] {
        assert_eq!(pares_a_fondo(&l, t, false), bien, "{t}");
    }
}

/// Un plural con tilde en la cuarta letra detrás de un singular cortaba la palabra por medio de la «á» y paraba el motor.
#[test]
fn las_tildes_no_paran_el_motor() {
    let Some(l) = palma() else { return };
    for t in ["Recitaban uno a otro parágrafos.", "Un parágrafos muy largo.", "El murciélagos del granero.", "Otro teléfonos en la mesa."] {
        l.revisa_a_fondo(t, false);
    }
}

/// «Le», «les» y «lo» donde va el artículo, y cuando son pronombres o van bien.
#[test]
fn le_les_lo_por_el_articulo() {
    let (Some(mut l), Some(p)) = (palma(), patrones()) else { return };
    l.completa(p);
    for (t, bien) in [
        ("Les perros lloran por la noche.", "Les>Los"),
        ("Le perro ladra mucho.", "Le>El"),
        ("Lo perros ladran mucho.", "Lo>Los?"),
        ("Lo coches pasan muy rápido.", "Lo>Los"),
        ("Les niñas juegan en el parque.", "Les>Las"),
        ("Le casa es muy grande.", "Le>La?"),
        ("Dimos la comida a les vecinos.", "les>los"),
        ("Se lo dije a le profesor.", "a le>al"),
        ("El dueño de le perro llegó tarde.", "de le>del"),
        ("Trabajo en le cocina de mi tía.", "le>la"),
        ("Le primera vez que vine llovía.", "Le>La"),
        ("Vimos les otras personas en la calle.", "les>las"),
        ("Les demás no vinieron.", "Les>Los"),
        // Lo que se parece y está bien.
        ("Les cuento una historia.", ""),
        ("Le casa el traje con los zapatos.", ""),
        ("Le mando un abrazo.", ""),
        ("Les falta tiempo y les sobran ganas.", ""),
        ("Les compra flores cada lunes.", ""),
        ("Hasta le gana al ajedrez.", ""),
        ("No sabes lo amigos que son.", ""),
        ("Depende de lo buenos y listos que sean.", ""),
        ("A lo bestia no se hace nada.", ""),
        ("En lo alto del monte hay nieve.", ""),
        ("Por lo general vienen tarde.", ""),
        ("Ayer leímos Le Monde en el tren.", ""),
        ("Fuimos a ver a Les Luthiers.", ""),
    ] {
        assert_eq!(pares_a_fondo(&l, t, false), bien, "{t}");
    }
}

/// Lo que se escapaba en el repaso de antes de la primera versión, y lo que se le parece y está bien.
#[test]
fn repaso() {
    let (Some(mut l), Some(p)) = (palma(), patrones()) else { return };
    l.completa(p);
    for (t, bien) in [
        ("En los ultimos decadas ha cambiado todo.", "los ultimos>las últimas decadas>décadas"),
        ("Los empleados no solo deven adaptarse.", "deven>deben"),
        ("Las redes sociales an democratisado la palabra.", "an>han democratisado>democratizado"),
        ("La radio y la prensa a cambiado mucho.", "a>han"),
        ("Tampoco está claro de que depende la transparencia.", "que>qué?"),
        ("Nadie sabe de qué fiarse ni a quien pedir cuentas.", "quien>quién"),
        ("Ellos callan cuando nadie les vigila.", "les>los?"),
        ("Llegan los ordenadores nuevos y los directores les guardan bajo llave en vez de repartirles entre las aulas.", "les>los? repartirles>repartirlos?"),
        ("Los profesores corrigen los trabajos y les devuelven plagados de tachones.", "les>los?"),
        ("A la industria la conviene vender más.", "la>le"),
        ("A las revistas la importa más el prestigio.", "la>les"),
        ("A la plantilla la piden horas extras.", "la>le"),
        ("A las personas afectadas la niegan el derecho a réplica.", "la>les"),
        ("Los alumnos les cuesta redactar informes largos.", "Los>A los?"),
        ("Es necesario comprender de que la brecha no se limita a eso.", "de que>que"),
        ("Eso provoca de que los jóvenes partan en desventaja.", "de que>que"),
        ("Lo exigen para ayer, convencidos que la presión mejora el rendimiento.", "que>de que"),
        ("Me gusta una novela histórico muy buena.", "histórico>histórica"),
        ("Entré a dentro de la tienda.", "a dentro>dentro"),
        ("Mi hermano es más mayor que yo.", "más mayor>mayor"),
        ("Aparcó detrás el hospital.", "detrás el>detrás del?"),
        ("Vino todos mis amigos.", "Vino>Vinieron"),
        ("La mujer quien vino ayer es abogada.", "quien>que?"),
        ("Salimos a las ocho por la tarde.", "por>de?"),
        ("Lo perro se escapó.", "Lo>El?"),
        ("Cierran todos lo jueves.", "lo>los"),
        ("Compramos pan, leche, etc y volvimos.", "etc>etc."),
        ("Ayer vino el Sr Pérez a la oficina.", "Sr>Sr."),
        ("Está en la pág 34 del libro.", "pág>pág."),
        ("No sé si Ud lo sabe.", "Ud>Ud."),
        ("Llegamos tarde a casa. Nadie nos esperaba en la puerta", "puerta>puerta.?"),
        ("Prefiero las manzanas ácidos.", "ácidos>ácidas?"),
        ("Tengo el pelo largo y rizada.", "rizada>rizado?"),
        ("Mis gafas no los encuentro.", "los>las?"),
        ("Le mandé una postal a mis tíos.", "Le>Les?"),
        ("Hoy ustedes os equivocáis mucho.", "os equivocáis>se equivocan"),
        ("A la ministra la critican por no haber previsto los cables.", ""),
        ("A los niños les cuesta dormir.", ""),
        ("Los niños les cuestan mucho dinero a sus padres.", ""),
        ("A la niña la llevan al colegio.", ""),
        ("Les sigue doliendo la cabeza.", ""),
        ("No sabes lo amigos que son.", ""),
        ("Comimos en casa, etc. Luego salimos.", ""),
        ("Detrás la gente corría.", ""),
        ("A la tela la importan de China.", ""),
        ("Cruzó la calle despacio y serio.", ""),
        ("Lo humano se pierde.", ""),
        ("Mi tía vive solo desde que enviudó.", "solo>sola?"),
        ("Mi primo Luis y su mujer se ha mudado.", "ha>han?"),
        ("La empresa que trabajo está en Getafe.", "que>en la que?"),
        ("Siento mucho que no te encuentras bien.", "encuentras>encuentres"),
        ("Mis primas los visitan cada verano.", ""),
        ("El uso horario del gimnasio ha cambiado.", ""),
        ("En aras de la paz, callaron.", ""),
        ("Acabó de llegar hace un minuto.", ""),
        ("Tiene la casa limpia y ordenada.", ""),
        ("Me queda poco dinero.", ""),
        ("La casa que compré es vieja.", ""),
    ] {
        assert_eq!(pares_a_fondo(&l, t, false), bien, "{t}");
    }
}

/// El punto final solo se pide, a fondo, en un párrafo de Markdown; nunca en un título, una lista o un verso.
#[test]
fn punto_final() {
    let Some(l) = palma() else { return };
    for (t, bien) in [
        ("Anoche no vino nadie más a la fiesta", "fiesta>fiesta.?"),
        ("Anoche no vino nadie más a la fiesta.", ""),
        ("# Anoche no vino nadie más a la fiesta", ""),
        ("- Anoche no vino nadie más a la fiesta", ""),
        ("Anoche no vino nadie más a la fiesta:", ""),
        ("Anoche no vino nadie  \na la fiesta del pueblo", ""),
        ("Una nota corta", ""),
    ] {
        assert_eq!(pares_a_fondo(&l, t, true), bien, "{t}");
    }
}

/// Preguntas indirectas en una lista, con el verbo lejos o en la frase de antes: sus tildes están bien.
#[test]
fn preguntas_en_lista() {
    let (Some(mut l), Some(p)) = (palma(), patrones()) else { return };
    l.completa(p);
    for (t, bien) in [
        ("Su origen africano concreto, su edad exacta, quién lo castró ni cuándo, si fue decisión de un amo, de un tratante o de la iglesia. Tampoco cómo sonaba su música.", ""),
        ("No sabemos su edad exacta, quién lo castró ni cuándo.", ""),
        ("Tampoco dónde vivía ni por qué se marchó.", ""),
        ("Cuándo vayas a Madrid, avísame.", "Cuándo>Cuando"),
    ] {
        assert_eq!(pares_a_fondo(&l, t, false), bien, "{t}");
    }
}

/// La corrección de «Pero, ¿» abarca la palabra, pero nunca los signos de formato que la cierran.
#[test]
fn coma_ante_la_pregunta_con_formato() {
    let Some(l) = palma() else { return };
    for (t, escrito, bien) in [("Pero, ¿quién abre la puerta?", "Pero, ¿", "Pero ¿"), ("**Pero**, ¿quién abre la puerta?", ", ¿", " ¿"), ("**Pero, ¿quién abre la puerta?**", "Pero, ¿", "Pero ¿")] {
        let a = l.revisa(t, true);
        assert!(a.len() == 1 && a[0].escrito == escrito && a[0].propuestas == [bien], "{t}: {a:?}");
    }
}
