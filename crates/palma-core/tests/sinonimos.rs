//! Los sinónimos, puestos en la frase: la palabra va entre corchetes; detrás, algo que tiene que salir y, con «!», algo que no.
use palma_core::{patrones::Patrones, revisa::Palma, sinonimos::Sinonimos};

fn palma() -> Option<Palma> {
    let lee = |f: &str| std::fs::read(format!("{}/../../datos/{f}", env!("CARGO_MANIFEST_DIR"))).ok();
    let mut l = Palma::nuevo(palma_core::datos::lee(&lee("palma.dat")?).ok()?);
    l.completa(Patrones::lee(&lee("languagetool.dat")?).ok()?);
    l.con_sinonimos(Sinonimos::lee(&String::from_utf8(lee("sinonimos.txt")?).ok()?));
    Some(l)
}

/// Las frases que quedan al elegir cada sinónimo.
fn frases(l: &Palma, t: &str) -> Vec<String> {
    let sitio = t[..t.find('[').unwrap()].encode_utf16().count() as u32;
    let t = t.replace(['[', ']'], "");
    let u: Vec<u16> = t.encode_utf16().collect();
    let (_, gs) = l.sinonimos(&t, true, sitio).unwrap();
    gs.iter().flat_map(|g| &g.1).map(|o| {
        let mut u = u.clone();
        u.splice(o.ini as usize..o.fin as usize, o.texto.encode_utf16());
        String::from_utf16(&u).unwrap()
    }).collect()
}

#[test]
fn en_la_forma_de_la_frase() {
    let Some(l) = palma() else { return };
    for (t, si, no) in [
        ("Son muy [rápidas] y discretas.", "Son muy veloces y discretas.", ""),
        ("Era una [casa] blanca.", "Era un domicilio blanco.", "Era una domicilio blanca."),
        ("Volvió a la [casa] de su madre.", "Volvió al hogar de su madre.", ""),
        ("La vieja [casa] estaba vacía.", "El viejo hogar estaba vacía.", "La vieja une estaba vacía."),
        ("El [alma] humana.", "La sensibilidad humana.", "El sensibilidad humana."),
        ("Habían [hablado] del asunto.", "Habían charlado del asunto.", ""),
        ("Se [aferró] a la barandilla.", "Se agarró a la barandilla.", ""),
        ("El artículo [traza] los orígenes.", "El artículo esboza los orígenes.", "La artículo apariencia los orígenes."),
        ("Las dos [casas] blancas.", "Los dos hogares blancos.", "Las dos unes blancas."),
        ("Hay que [aferrarse] a algo.", "Hay que agarrarse a algo.", ""),
        ("No quiso [decirlo] en público.", "No quiso contarlo en público.", ""),
        ("Le pidió que lo [dijese] otra vez.", "Le pidió que lo contase otra vez.", "Le pidió que lo contara otra vez."),
        ("La carta fue [escrita] en latín.", "La carta fue redactada en latín.", ""),
        ("Libros u [obras] de arte.", "Libros o trabajos de arte.", ""),
        ("Leyó una historia [triste].", "Leyó una historia melancólica.", ""),
        ("[Mostró] su talento.", "Enseñó su talento.", ""),
        ("😀 **[Importante]**: no olvides las llaves.", "😀 **Relevante**: no olvides las llaves.", ""),
    ] {
        let v = frases(&l, t);
        assert!(v.iter().any(|x| x == si), "«{t}» no da «{si}»: {v:?}");
        assert!(no.is_empty() || !v.iter().any(|x| x == no), "«{t}» da «{no}»");
    }
}

#[test]
fn sin_sinonimos() {
    let Some(l) = palma() else { return };
    // En una frase inglesa, «come» no viene de «comer»; y lo que no es una palabra no tiene sinónimos.
    assert!(frases(&l, "I [come] from the other side of the city.").is_empty());
    assert!(frases(&l, "El [zxqwv] no existe.").is_empty());
    assert!(l.sinonimos("Mira `casa` aquí.", true, 7).is_none());
    assert!(l.sinonimos("", true, 0).is_none());
}

/// Ninguna palabra del tesauro puede tumbar el motor, sola o en una frase.
#[test]
fn todo_el_tesauro() {
    let Some(l) = palma() else { return };
    let t = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/sinonimos.txt")).unwrap();
    for w in t.lines().step_by(4).filter_map(|x| x.trim_start_matches('|').split('|').next()).filter(|w| !w.contains(' ')) {
        for f in [format!("[{w}]"), format!("La vieja [{w}] blanca y las [{w}]s.").replacen("s.", ".", 1)] {
            let f = f.replacen('[', "\u{1}", 1).replace(['[', ']'], "").replace('\u{1}', "[") + "]";
            frases(&l, &f);
        }
    }
}
