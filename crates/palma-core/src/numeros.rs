//! Los números del treinta al noventa y nueve en una sola palabra: valen, pero se prefieren en tres.

/// «Treintaiún» → «treinta y un».
pub fn junto(b: &str) -> Option<String> {
    let (d, u) = ["treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"].iter().find_map(|d| b.strip_prefix(d).and_then(|r| r.strip_prefix('i')).map(|u| (d, u)))?;
    let u = match u {
        "ún" => "un",
        "dós" => "dos",
        "trés" => "tres",
        "séis" => "seis",
        "uno" | "una" | "cuatro" | "cinco" | "siete" | "ocho" | "nueve" => u,
        _ => return None,
    };
    Some(format!("{d} y {u}"))
}
