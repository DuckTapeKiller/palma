//! Palabras buenas que no estaban en los diccionarios de origen y se parecen tanto a otras que se tomaban por erratas. Escogidas a mano: solo
//! las que se usan, y ninguna que sea más a menudo la falta de otra («ube», «tención»).
use std::collections::HashSet;
use std::sync::OnceLock;

/// Las que no cambian, o cuyo plural no es el corriente.
const FIJAS: &str = "centrochut centrochuts achís bisnes atchís ajajay archiperres bajini cantinflas chao chau dadá farinetas gordinflas haras holoceno kohl machamartillo mildéu nanay paleoceno fanerozoico perdis pilingui sottovoce talán tolón velay virulé zis uci ucis bambuc copec copecs quemeimportismo sicastenia soriasis teneres trasportín trasportines";
/// Nombres y adjetivos de una sola terminación: se les añade el plural.
const NOMBRES: &str = "aguadilla asnada batifondo berretín bolaño búster calamorra calletre calvete cantinflada carepalo carrindanga casón catorrazo cazurría chiclé chismería chismerío cojonera copichuela coyotería cretinada critiqueo culamen cutredad cutrería desmaña despendolamiento despiole despipe discomóvil escampamento estocafís estor feúra fiesterío fosfatina gagá geognosia gerbo guardiacivil guitarresco hambrazón harmonía huateque intranscendencia intrasferible jagua jaguarundi yaguarundi jonjolí malinche manflorita melonada nalgamento orballo pagante papichulo parguela pastís patadura pierrot primogenitor prosecretaría pulsímetro quasar quiche radiobemba raglán rascuache rembolsable robinsón rosariazo sicofármaco sicolingüista sicosociología sinvergonzonada siquismo sobeteo solferino tamanduá taquimeca temblequeteo terapeada tintín trascriptor trasculturación trasformable trasmisibilidad trasmisible trítono tronchante turuta vaciladera vespertilio visomotriz ñandutí zonda";
/// Los que acaban en «o» y tienen femenino.
const DOS: &str = "anteclásico antisicótico bembo blandujo canelado cantinflero cantinflérico cebollento chamullero chepudo chuchurrío culibajo endócrino escopetado flacuncho gringuero harmónico heterozigótico homozigótico jipato maceteado mamarrachero papelonero presuncioso pretensioso repajolero seudopartitivo tracalero traspacífico todero";
/// Los que acaban en «or» o en «ón» y tienen femenino.
const EN_CONSONANTE: &str = "besucador besuqueador vacilador chicarrón picajón santulón zanquilón sicomotor";
/// Verbos regulares en «-ar».
const VERBOS: &str = "achicopalar ahuevonar alharaquear amononar apapuchar apendejear apitutar aporteñar apuñalear botanear bozalear cachetonear carajear carambolear carrerear cervecear chacrear chaperonear charrasquear choferear cholear cogotear copietear craquelar desaparcar desbichinar desencamar desempantanar desencharcar desengrapar desescamar descocotar deschabar discotequear efectivar emberretinar embolinar embuzonar empedar emparrandar empiltrar encochinar encojonar encoñar encuclillar enculillar encurdelar enfierrar engrampar engusanar enjitomatar enmantequillar enmerdar enmierdar enmugrentar ennoviar enrular ensalitrar entabicar escoñetar espaturrar facetar fiestear flipear gripar guaquear guarachar horquetear huequear huevonear jajajear jardinear jetonear lambisconear manguerear mechonear mijitear mitinear muequear mujerear opacificar orballar pachanguear padrotear papalotear patiperrear pegostear peñasquear pescocear pijinear pistolear pitutear pituquear plaguear polvear propagandear pulpear puñetear quilombear rascabuchear relajear rencauchar repanchingar requintear resondrar ruletear sobetear socollonear sombrerear tajear tamalear tequilear terapear terremotear tijerear tiquear tirantear topetear tracalear trasterrar vitrinear zambutir zoncear";

fn plural(w: &str) -> String {
    match w.chars().last() {
        Some('a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'ó') => format!("{w}s"),
        Some('í' | 'ú') => format!("{w}es"),
        Some('s') => w.to_string(),
        Some('z') => format!("{}ces", &w[..w.len() - 1]),
        _ => {
            // «Berretín», «berretines»: la tilde de la última sobra al crecer la palabra.
            let k = ["ín", "ón", "án", "én", "ún", "ís"].iter().find(|x| w.ends_with(**x));
            k.map_or_else(|| format!("{w}es"), |x| format!("{}{}es", w.strip_suffix(x).unwrap(), crate::letras::sin_tilde(x)))
        }
    }
}

fn todas() -> &'static HashSet<String> {
    static T: OnceLock<HashSet<String>> = OnceLock::new();
    T.get_or_init(|| {
        let mut o: HashSet<String> = FIJAS.split(' ').map(String::from).collect();
        for w in NOMBRES.split(' ') {
            o.insert(w.into());
            o.insert(plural(w));
        }
        for r in DOS.split(' ').filter_map(|w| w.strip_suffix('o')) {
            o.extend(["o", "a", "os", "as"].iter().map(|f| format!("{r}{f}")));
        }
        for w in EN_CONSONANTE.split(' ') {
            let r = w.strip_suffix("ón").map_or_else(|| w.to_string(), |r| format!("{r}on"));
            o.extend([w.to_string(), format!("{r}a"), format!("{r}es"), format!("{r}as")]);
        }
        for w in VERBOS.split(' ') {
            conjuga(w, &mut o);
        }
        o
    })
}

/// Las formas de un verbo regular, también con «se» y los pronombres de tercera persona detrás del infinitivo y del gerundio.
fn conjuga(w: &str, o: &mut HashSet<String>) {
    let (fin, raiz) = if let Some(r) = w.strip_suffix("ar") { ("ar", r) } else { ("ir", w.strip_suffix("ir").unwrap_or(w)) };
    if fin == "ir" {
        o.extend(["ir", "irse", "o", "e", "en", "imos", "ido", "ida", "idos", "idas", "ió", "ieron", "ía", "ían", "iendo", "a", "an"].iter().map(|f| format!("{raiz}{f}")));
        return;
    }
    // Delante de «e» cambia la letra: «craquelé», «manguee», «empaque».
    let ante_e = match raiz.chars().last() {
        Some('c') => format!("{}qu", &raiz[..raiz.len() - 1]),
        Some('g') => format!("{raiz}u"),
        Some('z') => format!("{}c", &raiz[..raiz.len() - 1]),
        _ => raiz.to_string(),
    };
    const A: &str = "o as ás a amos áis an aba abas ábamos abais aban aste ó asteis aron aré arás ará aremos aréis arán aría arías aríamos aríais arían ara aras áramos arais aran ase ases ásemos aseis asen ar arse arme arte arnos aros arla arlo arlas arlos arle arles ando ándose ándome ándote ándonos ándolo ándola ándolos ándolas ándole ado ada ados adas ad";
    o.extend(A.split(' ').map(|f| format!("{raiz}{f}")));
    o.extend("é e es emos éis en".split(' ').map(|f| format!("{ante_e}{f}")));
}

/// Si es una de estas palabras, en minúsculas.
pub(crate) fn sabida(b: &str) -> bool {
    todas().contains(b)
}
