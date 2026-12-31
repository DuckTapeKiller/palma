//! Operaciones con letras españolas.

/// Quita las tildes, no la diéresis ni la virgulilla.
pub fn sin_tilde(w: &str) -> String {
    w.chars().map(sin_tilde_c).collect()
}

pub fn sin_tilde_c(c: char) -> char {
    match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' => 'u',
        'Á' => 'A',
        'É' => 'E',
        'Í' => 'I',
        'Ó' => 'O',
        'Ú' => 'U',
        c => c,
    }
}

pub fn tilde_c(c: char) -> Option<char> {
    Some(match c {
        'a' => 'á',
        'e' => 'é',
        'i' => 'í',
        'o' => 'ó',
        'u' => 'ú',
        'A' => 'Á',
        'E' => 'É',
        'I' => 'Í',
        'O' => 'Ó',
        'U' => 'Ú',
        _ => return None,
    })
}

pub fn lleva_tilde(w: &str) -> bool {
    w.chars().any(|c| sin_tilde_c(c) != c)
}

/// Todas las formas de poner una tilde en `k`, que no lleva ninguna.
pub fn con_tilde(k: &str) -> impl Iterator<Item = String> + '_ {
    k.char_indices().filter_map(move |(i, c)| tilde_c(c).map(|t| format!("{}{t}{}", &k[..i], &k[i + c.len_utf8()..])))
}

/// Todo en mayúsculas, con dos letras o más.
pub fn es_sigla(w: &str) -> bool {
    w.chars().filter(|c| c.is_alphabetic()).count() > 1 && w.chars().all(|c| !c.is_lowercase())
}

pub fn empieza_mayuscula(w: &str) -> bool {
    w.chars().next().is_some_and(char::is_uppercase)
}

/// Pone en `nueva` las mayúsculas de `modelo`: `Tambien` y `también` dan `También`.
pub fn como(modelo: &str, nueva: &str) -> String {
    if es_sigla(modelo) {
        nueva.to_uppercase()
    } else if empieza_mayuscula(modelo) {
        mayuscula(nueva)
    } else {
        nueva.to_string()
    }
}

pub fn mayuscula(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect())
}
