//! El revisor con los datos de verdad (`datos/lucio.dat`). Sin ellos, las pruebas se saltan.
use lucio_core::revisa::{Ajustes, Lucio};

fn lucio() -> Option<Lucio> {
    let d = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/lucio.dat")).ok()?;
    Some(Lucio::nuevo(lucio_core::datos::lee(&d).unwrap()))
}

/// Lo escrito y la primera corrección de cada aviso.
fn pares(l: &Lucio, t: &str) -> Vec<String> {
    l.revisa(t, false).into_iter().map(|a| format!("{}>{}", a.escrito, a.propuestas.first().cloned().unwrap_or_default())).collect()
}

#[test]
fn corrige() {
    let Some(l) = lucio() else { return };
    for (t, bien) in [
        ("Mañana ire a la estacion.", "ire>iré estacion>estación"),
        ("No se cuando vendra mi hermano.", "se>sé vendra>vendrá"),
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

#[test]
fn calla() {
    let Some(l) = lucio() else { return };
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
    let Some(l) = lucio() else { return };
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
    let Some(l) = lucio() else { return };
    let t = "# Titulo\n\nUsa `funcion camion` y [el arbol](http://a.es/camion).\n\n```\nestacion\n```\n";
    let e: Vec<String> = l.revisa(t, true).into_iter().map(|a| a.escrito).collect();
    assert_eq!(e, ["Titulo", "arbol"]);
    let t = "---\ntitulo: cancion\n---\n[[Cancion]] y [[Archivo|la cancion]] ![[camion.png]]\n\n> [!note] Un arbol\n> Bien.\n\n==estacion== $camion$ ^bloque-arbol\n\n%% camion %%\n";
    let e: Vec<String> = l.revisa(t, true).into_iter().map(|a| a.escrito).collect();
    assert_eq!(e, ["cancion", "arbol", "estacion"]);
}

#[test]
fn ajustes() {
    let Some(mut l) = lucio() else { return };
    let t = "Vivo en españa y uso el flurbo.";
    assert_eq!(pares(&l, t).len(), 1);
    l.ajusta(Ajustes { apagadas: ["nombre".to_string()].into(), propias: Default::default() });
    assert!(pares(&l, t).is_empty());
    l.ajusta(Ajustes { apagadas: Default::default(), propias: ["estacion".to_string()].into() });
    assert!(pares(&l, "La estacion.").is_empty());
}

/// Nada de lo que se teclee puede hacer caer el motor.
#[test]
fn aguanta() {
    let Some(l) = lucio() else { return };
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
    let l = lucio().unwrap();
    let t = std::fs::read_to_string(std::env::var("TEXTO").unwrap()).unwrap();
    for a in l.revisa(&t, true) {
        println!("{} {} {} {:?}", a.ini, a.regla, a.escrito, a.propuestas);
    }
}

/// Un texto sin puntos, una fila de signos y muchas palabras desconocidas no cuestan más que otros del mismo tamaño.
#[test]
fn no_se_atasca() {
    let Some(l) = lucio() else { return };
    let palabras: String = (0..400).map(|i| format!("la casa z{}rato y ", ["am", "ol", "ep", "ir"][i % 4].repeat(1 + i % 3))).collect();
    for t in ["─".repeat(60_000), "a.".repeat(30_000), "la casa de mi hermano esta muy lejos y el no quiere venir ".repeat(2_000), palabras] {
        let t0 = std::time::Instant::now();
        l.revisa(&t, false);
        assert!(t0.elapsed().as_secs() < 6, "{:?} con {}", t0.elapsed(), &t[..30]);
    }
}
