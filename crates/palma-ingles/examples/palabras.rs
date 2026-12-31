//! Escribe las palabras del diccionario inglés, una por línea.
use harper_core::spell::{Dictionary, FstDictionary};
fn main() {
    for w in FstDictionary::curated().words_iter() {
        println!("{}", w.iter().collect::<String>());
    }
}
