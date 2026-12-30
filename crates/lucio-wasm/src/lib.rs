//! El motor de Lucio para WebAssembly. Entra y sale texto; los avisos van en JSON.
use lucio_core::avisos::REGLAS;
use lucio_core::revisa::Ajustes;
use std::fmt::Write;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Lucio(lucio_core::revisa::Lucio);

fn cadena(o: &mut String, t: &str) {
    o.push('"');
    for c in t.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if c < ' ' || matches!(c, '\u{2028}' | '\u{2029}') => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
}

#[wasm_bindgen]
impl Lucio {
    /// `datos`: el contenido de `lucio.dat`.
    #[wasm_bindgen(constructor)]
    pub fn nuevo(datos: &[u8]) -> Result<Lucio, JsError> {
        let d = lucio_core::datos::lee(datos).map_err(|e| JsError::new(&e))?;
        Ok(Lucio(lucio_core::revisa::Lucio::nuevo(d)))
    }

    /// `apagadas` y `propias`: una por línea.
    pub fn ajusta(&mut self, apagadas: &str, propias: &str) {
        let l = |t: &str| t.lines().map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>();
        self.0.ajusta(Ajustes { apagadas: l(apagadas).into_iter().collect(), propias: l(propias).into_iter().map(|x| x.to_lowercase()).collect() });
    }

    /// `[{ini, fin, regla, clase, mensaje, escrito, propuestas}]`, con las posiciones en unidades UTF-16.
    pub fn revisa(&self, texto: &str, markdown: bool) -> String {
        let mut o = String::from("[");
        for (i, a) in self.0.revisa(texto, markdown).iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "{{\"ini\":{},\"fin\":{},\"regla\":\"{}\",\"clase\":\"{}\",\"mensaje\":", a.ini, a.fin, a.regla, lucio_core::avisos::regla(a.regla).clase.nombre());
            cadena(&mut o, &a.mensaje);
            o.push_str(",\"escrito\":");
            cadena(&mut o, &a.escrito);
            o.push_str(",\"propuestas\":[");
            for (j, p) in a.propuestas.iter().enumerate() {
                if j > 0 {
                    o.push(',');
                }
                cadena(&mut o, p);
            }
            o.push_str("]}");
        }
        o.push(']');
        o
    }
}

/// `[{id, clase, titulo, ejemplo, encendida}]`, para la página de ajustes.
#[wasm_bindgen]
pub fn reglas() -> String {
    let mut o = String::from("[");
    for (i, r) in REGLAS.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        let _ = write!(o, "{{\"id\":\"{}\",\"clase\":\"{}\",\"encendida\":{},\"titulo\":", r.id, r.clase.nombre(), r.encendida);
        cadena(&mut o, r.titulo);
        o.push_str(",\"ejemplo\":");
        cadena(&mut o, r.ejemplo);
        o.push('}');
    }
    o.push(']');
    o
}
