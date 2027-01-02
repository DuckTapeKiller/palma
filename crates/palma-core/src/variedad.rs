//! Lo que cambia de un país a otro: la tilde de unas pocas palabras y el «vos». Sale del Diccionario académico (que marca «Esp.» y
//! «Am.») y del Panhispánico de dudas. Las palabras propias de cada sitio (computadora, ordenador) valen en todos.
use crate::lexico::{Lexico, Origen};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Variedad {
    #[default]
    Espana,
    Mexico,
    /// Argentina, Paraguay y Uruguay, donde el «vos» es la norma.
    Plata,
    /// El resto de América, donde el «vos» se usa en unos sitios sí y en otros no.
    America,
}

/// Con tilde en España y sin ella en América; en España la otra forma no se usa.
const DE_ESPANA: &[(&str, &str)] = &[("video", "vídeo"), ("videos", "vídeos"), ("chofer", "chófer"), ("choferes", "chóferes")];
/// En América se usan las dos.
const SOLO_EN_ESPANA: &[(&str, &str)] = &[("coctel", "cóctel"), ("cocteles", "cócteles"), ("futbol", "fútbol"), ("beisbol", "béisbol"), ("ícono", "icono"), ("íconos", "iconos")];

impl Variedad {
    /// `ES`, `MX`, `RP` o `AM`; cualquier otra cosa, España.
    pub fn de(c: &str) -> Self {
        match c {
            "MX" => Variedad::Mexico,
            "RP" => Variedad::Plata,
            "AM" => Variedad::America,
            _ => Variedad::Espana,
        }
    }
    /// Donde solo se dice «tú».
    pub fn tutea(self) -> bool {
        matches!(self, Variedad::Espana | Variedad::Mexico)
    }
    pub fn donde(self) -> &'static str {
        match self {
            Variedad::Espana => "España",
            Variedad::Mexico => "México",
            _ => "América",
        }
    }
    /// Una forma americana que aquí está bien, aunque otras fuentes la discutan.
    pub fn admite(self, w: &str) -> bool {
        self != Variedad::Espana && DE_ESPANA.iter().chain(SOLO_EN_ESPANA).any(|x| x.0 == w)
    }
    /// Cómo se escribe aquí una palabra que en otros países va con otra tilde.
    pub fn propia(self, w: &str) -> Option<&'static str> {
        if self == Variedad::Espana {
            DE_ESPANA.iter().chain(SOLO_EN_ESPANA).find(|x| x.0 == w).map(|x| x.1)
        } else {
            DE_ESPANA.iter().find(|x| x.1 == w).map(|x| x.0)
        }
    }
}

/// El infinitivo de una forma de «vos» corriente: `tenés` y `tené` → `tener`. Las que valen también para «vosotros» (`decís`), no.
pub fn de_vos(lx: &Lexico, w: &str) -> Option<String> {
    if lx.busca(w)?.origen != Origen::Regional {
        return None;
    }
    let raiz = w.strip_suffix('s').unwrap_or(w);
    let (r, t) = [('á', "ar"), ('é', "er"), ('í', "ir")].iter().find_map(|(v, t)| raiz.strip_suffix(*v).map(|r| (r, t)))?;
    let inf = format!("{r}{t}");
    let corriente = lx.busca(&inf).is_some_and(|e| e.origen == Origen::Diccionario && e.frec >= if w.ends_with('s') { 7 } else { 9 }) && lx.clase(&inf).is_some_and(|c| c.tiene("VINF"));
    corriente.then_some(inf)
}

/// Los imperativos cortos y sus compuestos: `tené` → `ten`, `mantené` → `mantén`.
const CORTOS: &[(&str, &str, &str)] = &[("tener", "ten", "tén"), ("poner", "pon", "pón"), ("venir", "ven", "vén"), ("hacer", "haz", "haz"), ("salir", "sal", "sal")];

/// Lo que se dice con «tú» en lugar de esa forma de «vos», y con «vosotros» si se usa: `tenés` → `tienes`, `tenéis`. Nada si no se sabe.
pub fn sin_vos(lx: &Lexico, w: &str, v: Variedad) -> Vec<String> {
    let Some(inf) = de_vos(lx, w) else { return vec![] };
    let presente = w.ends_with('s');
    if !presente {
        // «Conducí toda la noche»: casi siempre es un pasado mal hecho.
        if let Some(r) = inf.strip_suffix("ducir") {
            return vec![format!("{r}duje"), format!("{r}duce")];
        }
        if inf == "decir" {
            return vec!["di".into()];
        }
        if let Some((pre, x)) = CORTOS.iter().find_map(|x| inf.strip_suffix(x.0).map(|pre| (pre, x))) {
            return vec![if pre.is_empty() { x.1.into() } else { format!("{pre}{}", x.2) }];
        }
    }
    let (raiz, ar) = (&inf[..inf.len() - 2], inf.ends_with("ar"));
    // La vocal de la raíz que puede cambiar es la última: «probar» y «prueban», «confiar» y «confían».
    let mut raices = vec![raiz.to_string()];
    if let Some(i) = raiz.rfind(['a', 'e', 'i', 'o', 'u']) {
        let (a, b) = (&raiz[..i], &raiz[i + 1..]);
        match &raiz[i..=i] {
            "e" => {
                raices.push(format!("{a}ie{b}"));
                if inf.ends_with("ir") {
                    raices.push(format!("{a}i{b}"));
                }
            }
            "o" => raices.push(format!("{a}ue{b}")),
            "i" => raices.push(format!("{a}í{b}")),
            "u" => raices.extend([format!("{a}ue{b}"), format!("{a}ú{b}")]),
            _ => {}
        }
    }
    // La tercera persona del plural casi nunca se confunde con un nombre, como les pasa a «cuentas» y «matas».
    let e = if ar { 'a' } else { 'e' };
    let plural = |r: &String| lx.busca(&format!("{r}{e}n")).filter(|x| x.origen == Origen::Diccionario).map(|x| x.frec);
    let Some((_, r)) = raices.iter().filter_map(|r| plural(r).map(|f| (f, r))).max_by_key(|x| x.0) else { return vec![] };
    let mut o = vec![format!("{r}{e}{}", if presente { "s" } else { "" })];
    if v == Variedad::Espana && presente {
        let vosotros = format!("{}is", &w[..w.len() - 1]);
        if lx.busca(&vosotros).is_some_and(|e| e.origen == Origen::Diccionario) {
            o.push(vosotros);
        }
    }
    o
}
