//! El motor de Palma para WebAssembly. Entra y sale texto; los avisos van en JSON.
use palma_core::avisos::REGLAS;
use palma_core::revisa::Ajustes;
use std::fmt::Write;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Palma(palma_core::revisa::Palma, Vec<palma_core::revisa::Ingles>);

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

fn json<'a>(avisos: impl Iterator<Item = (&'a palma_core::avisos::Aviso, bool)>) -> String {
    let mut o = String::from("[");
    for (i, (a, dudoso)) in avisos.enumerate() {
        if i > 0 {
            o.push(',');
        }
        let _ = write!(o, "{{\"ini\":{},\"fin\":{},\"regla\":\"{}\",\"clase\":\"{}\",\"mensaje\":", a.ini, a.fin, a.regla, palma_core::avisos::regla(a.regla).clase.nombre());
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
        o.push_str(if dudoso { "],\"dudoso\":true}" } else { "]}" });
    }
    o.push(']');
    o
}

#[wasm_bindgen]
impl Palma {
    /// `datos`: el contenido de `palma.dat`.
    #[wasm_bindgen(constructor)]
    pub fn nuevo(datos: &[u8]) -> Result<Palma, JsError> {
        let d = palma_core::datos::lee(datos).map_err(|e| JsError::new(&e))?;
        Ok(Palma(palma_core::revisa::Palma::nuevo(d), vec![]))
    }

    /// `datos`: el contenido de `languagetool.dat`. Si no se puede leer, Palma sigue sin él y lo dice.
    pub fn completa(&mut self, datos: &[u8]) -> Result<(), JsError> {
        self.0.completa(palma_core::patrones::Patrones::lee(datos).map_err(|e| JsError::new(&e))?);
        Ok(())
    }

    /// `grupos`: el contenido de `sinonimos.txt`. Solo hace falta para `sinonimos`.
    pub fn tesauro(&mut self, grupos: &str) {
        self.0.con_sinonimos(palma_core::sinonimos::Sinonimos::lee(grupos));
    }

    /// Los sinónimos de la palabra que hay en `sitio`, en la forma que pide la frase: `{ini, fin, escrito, grupos: [[{ini, fin, texto}]]}`, o nada si ahí no hay una palabra.
    pub fn sinonimos(&self, texto: &str, markdown: bool, sitio: u32) -> Option<String> {
        let (w, gs) = self.0.sinonimos(texto, markdown, sitio)?;
        let mut o = format!("{{\"ini\":{},\"fin\":{},\"escrito\":", w.ini, w.fin);
        cadena(&mut o, &w.texto);
        o.push_str(",\"grupos\":[");
        for (i, (_, g)) in gs.iter().enumerate() {
            o.push_str(if i > 0 { ",[" } else { "[" });
            for (j, x) in g.iter().enumerate() {
                let _ = write!(o, "{}{{\"ini\":{},\"fin\":{},\"texto\":", if j > 0 { "," } else { "" }, x.ini, x.fin);
                cadena(&mut o, &x.texto);
                o.push('}');
            }
            o.push(']');
        }
        o.push_str("]}");
        Some(o)
    }

    /// `apagadas` y `propias`: una por línea.
    /// `solo_ingles`: la persona no quiere corregir español.
    /// `variedad`: `ES`, `MX`, `RP` (Argentina, Paraguay y Uruguay) o `AM` (el resto de América).
    /// `inglesas`: las comillas que se prefieren son “estas” y no «estas».
    pub fn ajusta(&mut self, apagadas: &str, propias: &str, solo_ingles: bool, variedad: &str, inglesas: bool) {
        let l = |t: &str| t.lines().map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>();
        self.0.ajusta(Ajustes { apagadas: l(apagadas).into_iter().collect(), propias: l(propias).into_iter().map(|x| x.to_lowercase()).collect(), solo_ingles, variedad: palma_core::variedad::Variedad::de(variedad), inglesas });
    }

    /// `[{ini, fin, regla, clase, mensaje, escrito, propuestas}]`, con las posiciones en unidades UTF-16.
    /// Los trozos en inglés quedan apartados hasta la próxima revisión: `ingleses`, `ingles_texto`, `ingles_sitios` e `ingles_buenas`.
    pub fn revisa(&mut self, texto: &str, markdown: bool) -> String {
        let (avisos, ingles) = self.0.revisa_todo(texto, markdown);
        self.1 = ingles;
        json(avisos.iter().map(|a| (a, false)))
    }

    /// Como `revisa`, y además lo que se calla por no estar segura, con `dudoso: true`.
    pub fn revisa_a_fondo(&mut self, texto: &str, markdown: bool) -> String {
        let (avisos, ingles) = self.0.revisa_a_fondo(texto, markdown);
        self.1 = ingles;
        json(avisos.iter().map(|a| (&a.0, a.1)))
    }

    /// Tras `revisa_a_fondo`, lo que hay que enseñarle al modelo pequeño: una frase por línea.
    pub fn frases_hondas(&self) -> String {
        self.0.frases_hondas().join("\n")
    }

    /// Lo que sale de la respuesta del modelo a la frase `i`, en el mismo JSON.
    pub fn avisos_hondos(&self, i: usize, respuesta: &[f32]) -> String {
        let avisos = self.0.avisos_hondos(i, respuesta);
        json(avisos.iter().map(|a| (&a.0, true)))
    }

    pub fn ingleses(&self) -> usize {
        self.1.len()
    }
    pub fn ingles_texto(&self, i: usize) -> String {
        self.1.get(i).map(|x| x.texto.clone()).unwrap_or_default()
    }
    pub fn ingles_sitios(&self, i: usize) -> Vec<u32> {
        self.1.get(i).map(|x| x.sitios.clone()).unwrap_or_default()
    }
    /// Las palabras que se dan por buenas en ese trozo, una por línea.
    pub fn ingles_buenas(&self, i: usize) -> String {
        self.1.get(i).map(|x| x.buenas.join("\n")).unwrap_or_default()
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
