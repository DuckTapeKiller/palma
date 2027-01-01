//! Los sinónimos ingleses en la forma que pide la frase. La palabra va entre corchetes.
use palma_ingles::Ingles;

fn motor(d: &str) -> Ingles {
    let datos = |x: &str| std::fs::read(format!("{}/../../datos/{x}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut g = Ingles::nuevo(d);
    g.completa(&datos("languagetool-en.dat")).unwrap();
    g.tesauro(String::from_utf8(datos("sinonimos-en.txt")).unwrap());
    g
}

/// El trozo que cambia, y todo lo que se propone para él.
fn mira(g: &Ingles, f: &str) -> (String, Vec<String>) {
    let k = f.chars().position(|c| c == '[').unwrap();
    let l: Vec<char> = f.chars().filter(|c| !"[]".contains(*c)).collect();
    let (w, gs) = g.sinonimos_en(&l.iter().collect::<String>(), &l, k).unwrap();
    (w.texto, gs.into_iter().flatten().map(|x| x.texto).collect())
}

#[test]
fn los_sinonimos_ingleses() {
    let g = motor("GB");
    for (f, si, no) in [
        ("She [walked] slowly along the beach.", "strolled crept", "stroll walked creeped"),
        ("He has [spoken] to the manager.", "talked said", "talk spoke"),
        ("He [walks] to school every day.", "strolls", "stroll strolled"),
        ("We were [walking] home.", "strolling", "stroll"),
        ("He [put] his coat on the chair.", "placed laid", "place lay"),
        ("You should [put] it there.", "place", "placed"),
        ("They [found] the key under the mat.", "discovered", "establish"),
        ("I want to [found] a company.", "establish", "discovered"),
        ("The [houses] were old.", "homes buildings", "home"),
        ("The [house's] roof was leaking.", "home", "accommodate"),
        ("She was [happier] than her sister.", "brighter", "bright"),
        ("She works [hard].", "severely", "difficult"),
        ("It is [hard] to explain.", "difficult", "severely"),
        ("He caught a [cold] last week.", "chill", "icy"),
        ("It was a [light] meal.", "pale", "ignite"),
        ("[Suddenly] the lights went out.", "Abruptly", "abruptly"),
        ("He [realised] his mistake.", "recognised", "recognized realized"),
        ("The crowd was [enormous].", "huge immense", "giant-sized"),
        ("The dog [bit] the postman.", "nipped", "chip moment"),
        ("He is a [brave] and honest man.", "courageous", "warrior"),
        ("This [shows] that he is wrong.", "demonstrates", "exhibitions demonstrations"),
        ("The boy [ran] across the field.", "sped sprinted", "speeded run"),
        ("The [book] on the table is mine.", "catalogue volume", "catalog reserve"),
        ("She was [angry] about it.", "furious", "furiouser"),
        ("She has a [lovely] smile.", "beautiful", "theater"),
        ("The garden is [smaller] now.", "tinier", "less"),
    ] {
        let (_, v) = mira(&g, f);
        for x in si.split(' ') {
            assert!(v.iter().any(|y| y == x), "{f}: falta {x} en {v:?}");
        }
        for x in no.split(' ') {
            assert!(!v.iter().any(|y| y == x), "{f}: sobra {x} en {v:?}");
        }
    }
    // El artículo cambia con la palabra.
    let (_, v) = mira(&g, "They live in a [house] near the sea.");
    assert!(v.contains(&"an abode".into()) && v.contains(&"building".into()), "{v:?}");
    let (_, v) = mira(&g, "It was an [important] decision.");
    assert!(v.contains(&"a significant".into()) && v.contains(&"outstanding".into()), "{v:?}");
    // El verbo con su partícula.
    let (w, v) = mira(&g, "He [gave] up the idea.");
    assert!(w == "gave up" && v.contains(&"abandoned".into()), "{w} {v:?}");
    let (w, _) = mira(&g, "He [went] on the bus.");
    assert_eq!(w, "went");
    // Ni artículos ni auxiliares, ni lo que no está en la lista.
    for f in ["[The] house is old.", "He [is] late.", "They went to [Zanzibar]."] {
        assert!(mira(&g, f).1.is_empty(), "{f}");
    }
    let us = motor("US");
    let (_, v) = mira(&us, "He [realized] his mistake.");
    assert!(v.contains(&"recognized".into()) && !v.contains(&"recognised".into()), "{v:?}");
    // Ningún insulto ni grosería en toda la lista.
    let t = std::fs::read_to_string(format!("{}/../../datos/sinonimos-en.txt", env!("CARGO_MANIFEST_DIR"))).unwrap();
    for x in t.lines().flat_map(|l| l.split('\t').skip(2)).flat_map(|g| g.split('|')) {
        assert!(!["nigger", "faggot", "fag", "slut", "whore", "shit", "fuck", "cunt", "kike", "spic", "coon", "retard"].contains(&x), "{x}");
    }
}
