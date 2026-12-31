//! El modelo inglés de verdad, con lo que en inglés británico está bien dicho y con faltas corrientes.
use palma_ingles::Ingles;
use palma_ingles::hondo::SEGURO;
use palma_modelo::Modelo;

fn dice(g: &mut Ingles, m: &Modelo, t: &str) -> Vec<String> {
    let l: Vec<char> = t.chars().collect();
    g.hondo_empieza();
    g.hondo_prepara(t, &[], "");
    let f = g.frases_hondas();
    f.lines().enumerate().flat_map(|(i, f)| g.hondos(i, &m.mira(f), SEGURO)).map(|(a, _)| format!("{}>{}", l[a.ini..a.fin].iter().collect::<String>(), a.propuestas[0])).collect()
}

#[test]
fn el_modelo_ingles() {
    let datos = |x: &str| std::fs::read(format!("{}/../../datos/{x}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut g = Ingles::nuevo("GB");
    g.completa(&datos("languagetool-en.dat")).unwrap();
    g.ajusta("", "GB");
    let m = Modelo::lee(datos("palma-modelo-en-1.bin")).unwrap();
    for t in [
        "The team play every Sunday in the park.",
        "The team are playing well this season.",
        "The data are clear and nobody doubts them.",
        "The data were collected over three years.",
        "The government have decided to wait until spring.",
        "The committee, which met on Monday, have agreed to the plan.",
        "My family are coming to stay at the weekend.",
        "Her house is different to mine in almost every way.",
        "I have just seen him in the high street.",
        "She learnt to swim when she was seven.",
        "He was in hospital for a week after the accident.",
        "England are playing at home on Saturday.",
        "You needn't worry about the bill.",
        "The police have not said who was driving the lorry.",
    ] {
        assert!(dice(&mut g, &m, t).is_empty(), "{t}: {:?}", dice(&mut g, &m, t));
    }
    for (t, sale) in [
        ("Her brother is much taller that my sister.", "that>than"),
        ("We bought house near the sea last year.", "house>a house"),
        ("My brother live in a small house near the sea.", "live>lives"),
    ] {
        assert_eq!(dice(&mut g, &m, t), [sale], "{t}");
    }
}
