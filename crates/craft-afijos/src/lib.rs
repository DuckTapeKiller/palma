//! Lector de diccionarios Hunspell (`.aff` y `.dic`) y formas de voseo.
//!
//! Código de craft-libs, `crates/proof`, revisión c09cc994 (ArtCraft Team y colaboradores,
//! MIT o Apache-2.0; ver LICENSE-MIT, LICENSE-APACHE y NOTICE). Cambios de Palma: solo se conservan
//! el lector y el voseo, sin el resto de los idiomas ni las sugerencias, que en Palma trabajan
//! sobre el diccionario ya compilado.
#![allow(dead_code)]

pub mod affix;
pub mod voseo;

pub(crate) mod affix_suggest {
    /// Longitud máxima, en letras, de lo que admiten las tablas del diccionario.
    pub(crate) const MAX_LETTERS: usize = 40;
}

pub(crate) mod patterns {
    use std::collections::HashMap;
    use std::hash::{BuildHasherDefault, Hasher};

    /// Small, fast multiplicative hasher for packed integer keys and short strings (FxHash-style).
    #[derive(Default, Clone, Copy)]
    pub struct FxHasher(u64);
    
    impl Hasher for FxHasher {
        fn finish(&self) -> u64 {
            self.0
        }
        fn write(&mut self, bytes: &[u8]) {
            let (chunks, rest) = bytes.as_chunks::<8>();
            for c in chunks {
                self.write_u64(u64::from_le_bytes(*c));
            }
            for &b in rest {
                self.write_u64(b as u64);
            }
        }
        fn write_u8(&mut self, i: u8) {
            self.write_u64(i as u64);
        }
        fn write_usize(&mut self, i: usize) {
            self.write_u64(i as u64);
        }
        fn write_u64(&mut self, i: u64) {
            self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
        }
        fn write_u128(&mut self, i: u128) {
            self.write_u64(i as u64);
            self.write_u64((i >> 64) as u64);
        }
    }
    
    /// A hash map keyed with the fast non-cryptographic [`FxHasher`].
    pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;
    
}

pub(crate) mod hunspell {
    /// Where the `word/flags` entry of a `.dic` line ends, as Hunspell reads it: at a tab or at the
    /// first morphological field (a space or tab, two characters and `:`, as in ` po:noun`), whichever
    /// comes first, so an entry may hold spaces (`ad hoc`); with neither, at the end of the line
    /// (`kot/B 12` has the flags `B 12`, as in Hunspell).
    pub(crate) fn dic_entry_end(line: &[u8]) -> usize {
        let blank = |b: &u8| matches!(b, b' ' | b'\t');
        let morph = line.windows(4).position(|w| matches!(w, [a, b, c, b':'] if blank(a) && !blank(b) && !blank(c)));
        let tab = line.iter().position(|&b| b == b'\t');
        let end = match (morph, tab) {
            (Some(m), Some(t)) => m.min(t),
            (m, t) => match m.or(t) {
                Some(e) => e,
                None => line.len(),
            },
        };
        // Blanks before the morphological field or the line end aren't part of the entry.
        line.get(..end).map_or(end, |e| e.iter().rposition(|b| !blank(b)).map_or(0, |k| k + 1))
    }
}
