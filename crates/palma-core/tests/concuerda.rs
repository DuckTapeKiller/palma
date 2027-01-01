//! Las concordancias y los modos del verbo (`concuerda.rs`), con frases enteras: «mal | bien» en `concuerda.txt`.
//! Al aplicar la primera propuesta de cada aviso tiene que quedar la frase buena, y en la buena no puede haber avisos.
use palma_core::patrones::Patrones;
use palma_core::revisa::Palma;

const ANTES: &str = "Ayer estuvimos en la casa de mi madre y comimos muy bien.\n\n";

fn palma() -> Option<Palma> {
    let mut l = Palma::nuevo(palma_core::datos::lee(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/palma.dat")).ok()?).ok()?);
    l.completa(Patrones::lee(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/languagetool.dat")).ok()?).ok()?);
    Some(l)
}

fn arregla(l: &Palma, t: &str) -> String {
    let t = format!("{ANTES}{t}");
    let mut u: Vec<u16> = t.encode_utf16().collect();
    for (a, _) in l.revisa_a_fondo(&t, false).0.iter().rev().filter(|a| !a.0.propuestas.is_empty()) {
        u.splice(a.ini as usize..a.fin as usize, a.propuestas[0].encode_utf16());
    }
    String::from_utf16(&u).unwrap()[ANTES.len()..].into()
}

#[test]
fn frases_enteras() {
    let Some(l) = palma() else { return };
    let mut mal = vec![];
    for f in include_str!("concuerda.txt").lines().filter(|f| !f.starts_with('#')) {
        let (malo, bueno) = f.split_once(" | ").unwrap_or((f, f));
        for t in [malo, bueno] {
            let r = arregla(&l, t);
            if r != bueno {
                mal.push(format!("{t}\n  sale: {r}\n  toca: {bueno}"));
            }
        }
    }
    assert!(mal.is_empty(), "{} fallan:\n{}", mal.len(), mal.join("\n"));
}

/// Corrigiendo de uno en uno, como se hace en la nota: al arreglar el primer verbo no se puede perder de vista el segundo.
#[test]
fn de_uno_en_uno() {
    let Some(l) = palma() else { return };
    let mut mal = vec![];
    for (malo, bueno) in include_str!("concuerda.txt").lines().filter(|f| !f.starts_with('#')).filter_map(|f| f.split_once(" | ")) {
        let mut t = malo.to_string();
        for _ in 0..8 {
            let u: Vec<u16> = format!("{ANTES}{t}").encode_utf16().collect();
            let v = l.revisa_a_fondo(&String::from_utf16(&u).unwrap(), false).0;
            let Some((a, _)) = v.iter().find(|a| !a.0.propuestas.is_empty()) else { break };
            let mut u = u;
            u.splice(a.ini as usize..a.fin as usize, a.propuestas[0].encode_utf16());
            t = String::from_utf16(&u).unwrap()[ANTES.len()..].into();
        }
        // Con lo primero ya bien, lo que queda también puede ser correcto: lo que no deja dormir es el ruido.
        let vale = ["Los chicos están contentos porque ha ganado el partido.", "Los vecinos de arriba hacen mucho ruido y no me deja dormir."];
        if t != bueno && !vale.contains(&t.as_str()) {
            mal.push(format!("{malo}\n  sale: {t}\n  toca: {bueno}"));
        }
    }
    assert!(mal.is_empty(), "{} fallan:\n{}", mal.len(), mal.join("\n"));
}

/// Lo que tiene otra lectura solo se dice a fondo, y marcado como dudoso.
#[test]
fn lo_dudoso_se_calla_al_escribir() {
    let Some(l) = palma() else { return };
    for t in ["Ayer voy al cine con mi hermana.", "Vi Juan en la plaza.", "Vimos unas películas muy divertidos."] {
        let t = format!("{ANTES}{t}");
        let v = l.revisa(&t, false);
        assert!(v.is_empty(), "«{t}»: {v:?}");
        let v = l.revisa_a_fondo(&t, false).0;
        assert!(v.len() == 1 && v[0].1, "«{t}»: {v:?}");
    }
}

/// Sin el diccionario de LanguageTool no hay con qué conjugar: estas reglas callan y nada se rompe.
#[test]
fn sin_diccionario() {
    let Ok(b) = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../datos/palma.dat")) else { return };
    let l = Palma::nuevo(palma_core::datos::lee(&b).unwrap());
    assert!(l.revisa(&format!("{ANTES}Las tiendas cierra a las ocho."), false).is_empty());
}
