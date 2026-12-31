//! Los dos modelos, con frases que no se parecen a las de siempre.
use palma_modelo::{Modelo, POR_PALABRA};

fn datos(l: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../datos/palma-modelo-{l}-1.bin", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn contesta_a_cualquier_frase() {
    for l in ["es", "en"] {
        let m = Modelo::lee(datos(l)).unwrap();
        let larga = format!("https://www.example.com/{}", "a1-b2/c3_".repeat(40));
        let muchas = "la casa , y ".repeat(200);
        for t in ["", " ", "a", "Hola .", "👩‍👩‍👧 🇪🇸 n\u{303}", &larga, &format!("Te paso el enlace {larga} para que lo veas ."), &"-a".repeat(300), &"ñ".repeat(500), muchas.trim_end()] {
            let r = m.mira(t);
            assert_eq!(r.len(), t.split(' ').count() * POR_PALABRA, "{l}: {t}");
            assert!(r.iter().all(|x| x.is_finite()), "{l}: {t}");
        }
    }
}

#[test]
fn un_archivo_roto_no_se_abre() {
    let d = datos("es");
    for n in [0, 3, 4, 20, 39, 40, 1000, d.len() / 2, d.len() - 1] {
        assert!(Modelo::lee(d[..n].to_vec()).is_err(), "{n}");
    }
    // Las medidas de la cabecera, a cero o enormes.
    for k in 1..10 {
        for v in [0u32, u32::MAX] {
            let mut e = d.clone();
            e[k * 4..k * 4 + 4].copy_from_slice(&v.to_le_bytes());
            if let Ok(m) = Modelo::lee(e) {
                m.mira("Hola a todos .");
            }
        }
    }
}
