//! Lo que pide el «Libro de estilo de la lengua española» de la Academia y no miraba ninguna otra regla.
//! La norma es la del libro; las listas, los mensajes y los ejemplos son propios. Cómo se escribe una línea: `patron.rs`.
use super::patron::{Linea, tabla};
use super::*;

const FALTA_DE: &str = "Aquí falta «de»: «de que».";
const SOBRA_DE: &str = "Aquí sobra «de»: basta «que».";

/// «De que» y «que».
const QUE: &[Linea] = &[
    ("me aseguro|aseguré|aseguraré [que]", "de que", FALTA_DE),
    ("te aseguras|aseguraste|asegures|asegurarás [que]", "de que", FALTA_DE),
    ("nos <asegurar>+1+p [que]", "de que", FALTA_DE),
    ("? ~le|les|lo|no se <asegurar>+3+pret [que]", "de que", FALTA_DE),
    ("me he asegurado [que]", "de que", FALTA_DE),
    ("te has asegurado [que]", "de que", FALTA_DE),
    ("nos hemos asegurado [que]", "de que", FALTA_DE),
    ("asegúrate|asegúrese|asegúrense|aseguraos|asegurarme|asegurarte|asegurarse|asegurarnos|asegurándose|asegurándome [que]", "de que", FALTA_DE),
    ("<dar> fe [que]", "de que", FALTA_DE),
    ("<dar> ?mi|tu|su|nuestra palabra [que]", "de que", FALTA_DE),
    ("me extraño|extrañé [que]", "de que", FALTA_DE),
    ("te extrañas|extrañaste|extrañes [que]", "de que", FALTA_DE),
    ("se extraña|extrañan|extrañó|extrañaron|extrañe|extrañen [que]", "de que", FALTA_DE),
    ("nos extrañamos [que]", "de que", FALTA_DE),
    ("me avergüenzo|avergoncé|alegro|alegré|arrepiento|arrepentí|quejo|quejé [que]", "de que", FALTA_DE),
    ("? me avergonzaba|alegraba|arrepentía|quejaba [que]", "de que", FALTA_DE),
    ("me|te|le|nos|os|les extraña|extrañó|extrañaba|extrañaría|avergüenza|avergonzó|avergonzaba|admira|admiró|admiraba|sorprende|sorprendió|sorprendía|alegra|alegró|alegraba|preocupa|preocupó|preocupaba|molesta|molestó|molestaba|encanta|encantó|encantaba|apena|gusta|gustó|gustaba|gustaría|importa|importaba|duele|dolió|fastidia|fastidió|enfada|enfadó|entristece|conviene|parece|pareció|parecía|consta [de que]", "que", SOBRA_DE),
    ("me|te|le|nos|os|les <responder|contestar|decir|pedir|rogar|ordenar|prometer|jurar|explicar|contar|comentar|confesar|exigir|recomendar|aconsejar|sugerir|repetir|escribir|gritar|indicar|mandar> [de que]", "que", SOBRA_DE),
    ("me|te|nos|os <asegurar>+3 [de que]", "que", SOBRA_DE),
    ("le|les <asegurar> [de que]", "que", SOBRA_DE),
    ("me|te|le|nos|os|les he|has|ha|hemos|habéis|han|había|habían respondido|contestado|dicho|pedido|rogado|ordenado|prometido|jurado|explicado|contado|comentado|confesado|exigido|recomendado|aconsejado|sugerido|participado !^lo [de que]", "que", SOBRA_DE),
    ("? <desear|necesitar|esperar|querer|temer|opinar|imaginar|suponer|considerar|lograr|conseguir|permitir|prohibir|impedir|evitar|decidir|aceptar|demostrar|negar|notar|observar|sospechar|comprender|entender|prever|admitir|reconocer|declarar|afirmar|anunciar> [de que]", "que", SOBRA_DE),
    ("sabía|sabían|sabíamos|supe|supo|supimos|supieron [de que] el|la|los|las|no|ya|iba|iban|había|habían|era|eran|estaba|estaban|me|te|se|lo", "que", SOBRA_DE),
    ("es|era|fue|sería|será necesario|importante|posible|imposible|evidente|lógico|normal|probable|mejor|cierto|verdad|obvio|fundamental|raro|extraño|increíble [de que]", "que", SOBRA_DE),
    ("<tener> en cuenta [de que]", "que", SOBRA_DE),
    ("en función [que]", "de que", FALTA_DE),
    ("a causa [que]", "de que", FALTA_DE),
    ("en virtud [que]", "de que", FALTA_DE),
    ("~que|los|las quedamos|quedaron|quedé|quedaste [que]", "en que", "Se queda «en» algo: «en que»."),
    ("hemos|habíamos|han|habían|he quedado [que]", "en que", "Se queda «en» algo: «en que»."),
    ("<obstar> [que]", "para que", "Algo no obsta «para» otra cosa."),
    ("<tratar>+ind [que] ?no ?todos|todas|nadie|DET ?NOM ?ADJ FORMA+subj", "de que", "Se trata «de» que pase algo."),
    ("tratar|tratando|tratado [que] ?no ?se|lo|la|los|las|le|les|me|te|nos FORMA+subj", "de que", "Se trata «de» que pase algo."),
    ("<tratar>+ind [que] no|se|lo|la|los|las|le|les|me|te|nos ?se|lo|la|los|las|le|les|me|te|nos FORMA+subj", "de que", "Se trata «de» que pase algo."),
    ("<apostar> [que]", "a que", "Se apuesta «a» que pasa algo."),
    ("<apostar> un|una|diez|cien|veinte|cincuenta|mil NOM [que]", "a que", "Se apuesta «a» que pasa algo."),
    ("[capaz de que]", "capaz que/quizá", "«Capaz», con el sentido de «quizá», va seguido de «que»."),
    ("mejor|preferible|peor que FORMA+subj ?yo|tú|él|ella|nosotros|ellos|ellas|usted|ustedes [que] ?no ?me|te|se|lo|la|nos|le|les FORMA+subj", "a que/que no que", "Para no juntar dos «que», la comparación se hace con «a que»."),
];

/// Lo que pide cada verbo, y los que no piden nada.
const REGIMEN: &[Linea] = &[
    ("<aspirar> [INF]", "a $1", "Se aspira «a» algo."),
    ("<acceder> [INF]", "a $1", "Se accede «a» hacer algo."),
    ("<alcanzar> [INF]", "a $1", "Se alcanza «a» hacer algo."),
    ("~al <volver> [INF]", "a $1", "«Volver a» lleva «a» delante del infinitivo."),
    ("ponte|póngase|poneos|pónganse|ponerme|ponerte|ponerse|ponernos [INF]", "a $1", "Uno se pone «a» hacer algo."),
    ("me|te|se|nos|os <poner> [INF]", "a $1", "Uno se pone «a» hacer algo."),
    ("<discrepar> [conmigo]", "de mí", "Se discrepa «de» alguien."),
    ("<discrepar> [contigo]", "de ti", "Se discrepa «de» alguien."),
    ("<discrepar> [con] !frecuencia|excesiva|razón|firmeza|fuerza|respeto|vehemencia|educación|ADJ", "de", "Se discrepa «de» alguien o de algo."),
    ("[<conllevar> a] !más|veces", "$1", "«Conllevar» no lleva «a»."),
    ("[<conllevar> al]", "$1 el", "«Conllevar» no lleva «a»."),
    ("~me|te|se|nos|os [<rehusar> a INF]", "$1 $3", "Se rehúsa algo, sin «a»."),
    ("[me|te|se|nos|os <rehusar> a INF]", "{2=negar} a $4/$2 $4", "Se rehúsa algo, sin «se» ni «a»."),
    ("me|te|le|nos|os|les <hacer> [de INF]", "$2", "Aquí sobra «de»."),
    ("<abdicar> [al]", "del", "Se abdica «de» un trono o «en» alguien."),
    ("<abdicar> [a la corona]", "de la corona", "Se abdica «de» un trono o «en» alguien."),
    ("[<abogar> para]", "$1 por", "Se aboga «por» algo."),
    ("? se [me|te|le|nos|os|les <antojar> de]", "$1 $2", "Algo se le antoja a uno, sin «de»."),
    ("[se <antojar>+3+s de] un|una|que", "se le $2", "Algo se le antoja a uno, sin «de»."),
    ("[me antojé de] un|una|unos|unas", "se me antojó", "Algo se le antoja a uno, sin «de»."),
    ("jugar|juego|juegas|juega|jugamos|juegan|jugaba|jugaban|jugábamos|jugó|jugaron|jugando|jugado [a fútbol|baloncesto|tenis|ajedrez|golf|voleibol|rugby|béisbol|balonmano|pádel|parchís|dominó|póquer|escondite]", "al $2", "Se juega «al» fútbol, «al» ajedrez."),
    ("[alma mater] de|del proyecto|equipo|grupo|negocio|iniciativa|empresa", "alma/impulsora", "El «alma mater» es la universidad."),
    ("[se <advenir> a]", "se {2=avenir} a", "Ponerse de acuerdo es «avenirse»."),
    ("? [<aplicar> a] un|una|la|el|esa|ese|esta|este beca|ayuda|puesto|trabajo|empleo|visado|vacante|plaza|máster", "{1=solicitar}", "«Aplicar», por «solicitar», es un calco del inglés."),
    ("? [<aplicar> a] ?la|las|una|varias|dos|tres|otras|muchas universidad|universidades", "{1=solicitar} plaza en", "«Aplicar», por «solicitar», es un calco del inglés."),
    ("fue|fueron|sido [exento|exenta]", "eximido/eximida", "«Exento» dice cómo está alguien; lo que le pasa es que lo eximen."),
    ("fue|fueron|sido [exentos|exentas]", "eximidos/eximidas", "«Exento» dice cómo está alguien; lo que le pasa es que lo eximen."),
    ("? ~me|te|se|nos|os|le|les|lo|la|los|las NOM ?no [<iniciar>+3+pret] mal|bien|ayer|hoy|tarde|a|el|con", "se $1/{1=empezar}", "Algo «se inicia» o «empieza»."),
    ("me|te|le|nos|os|les [<introducir>] a ?mi|mis|tu|tus|su|sus|otros|otras|los|las|sus PERS", "{1=presentar}", "A una persona se la «presenta»."),
    ("<preferir> ?PAL ?PAL ?PAL [a con|en|de|por]", "que $2", "Delante de otra preposición se compara con «que»."),
    ("es|era|fue|será|sería ?mucho mejor|peor [a] el|la|los|las|un|una|este|esta|ese|esa|lo !plancha|brasa|una|dos|tres|cuatro|cinco|seis|siete|ocho|nueve|diez|once|doce|larga|hora|vista", "que", "Se compara con «que»."),
    ("es|son|era|resulta diferente|distinto INF NOM [a|de] NOM FIN", "que", "Se compara con «que»."),
    ("<estar> [pendiente|pendientes mío|mía]", "$1 de mí", "Se está pendiente «de» alguien."),
    ("<estar> [pendiente|pendientes tuyo|tuya]", "$1 de ti", "Se está pendiente «de» alguien."),
    ("<estar> [pendiente|pendientes suyo|suya]", "$1 de él/$1 de ella", "Se está pendiente «de» alguien."),
    ("<estar> [pendiente|pendientes nuestro|nuestra]", "$1 de nosotros", "Se está pendiente «de» alguien."),
    ("[adentro|dentro mío|mía]", "dentro de mí", ""),
    ("[adentro|dentro tuyo|tuya]", "dentro de ti", ""),
    ("[adentro|dentro suyo|suya]", "dentro de él/dentro de ella", ""),
    ("[adentro|dentro nuestro|nuestra] !NOM", "dentro de nosotros", ""),
    ("[atrás mío|mía]", "detrás de mí", ""),
    ("[atrás tuyo|tuya]", "detrás de ti", ""),
    ("[atrás suyo|suya]", "detrás de él/detrás de ella", ""),
    ("[atrás nuestro|nuestra] !NOM", "detrás de nosotros", ""),
    ("en pos [mío]", "de mí", ""),
    ("en pos [tuyo]", "de ti", ""),
    ("? [debo|debes|debemos|debéis de hacer|ir|decir|salir|comprar|pagar|estudiar|trabajar|poner|usar|dar|pedir|llamar|comer|entregar|aplicar|marcar|aprender|escribir|leer|venir|volver|cuidar|respetar|cumplir]", "$1 $3", "La obligación se dice sin «de»; con «de» es una suposición."),
    ("? [debería|deberías|deberíamos|deberíais|deberían de INF]", "$1 $3", "La obligación se dice sin «de»; con «de» es una suposición."),
];

/// Delante de los lugares.
const LUGARES: &[Linea] = &[
    ("~aquí|ahí|allí|acá|allá|hoy|dentro|cerca|lejos ~de <ir|venir|volver|llegar|subir|bajar|entrar|salir|llevar|traer|pasar|regresar|viajar|acercar|mudar> [a aquí|ahí|allí|acá|allá]", "$2", "Ese adverbio ya dice adónde: no lleva «a»."),
    ("~abajo|arriba|adentro|afuera|adelante|atrás [a arriba|abajo|adentro|afuera|adelante|atrás]", "$2", "Ese adverbio ya dice hacia dónde: no lleva «a»."),
    ("de arriba [a abajo]", "abajo", "Se dice «de arriba abajo»."),
    ("de abajo [a arriba]", "arriba", "Se dice «de abajo arriba»."),
    ("~de|hacia [adonde] <estar|vivir|trabajar|residir|dormir|nacer>", "donde", "«Adonde» dice hacia qué lugar; para el lugar en que se está, «donde»."),
    ("PRIMERA [adónde|dónde] <estar|vivir|trabajar|residir|dormir> !GER", "dónde", "«Adónde» pregunta hacia qué lugar; para el lugar en que se está, «dónde»."),
    ("? [de|hacia adonde]", "$1 donde", "Con esa preposición va «donde»."),
    ("[al|el|del margen derecha|izquierda]", "a la margen $3/al margen $3", "La margen es la orilla de un río; el margen, el blanco de una página."),
    ("? [el margen derecho] de|del ?un|una|este|ese río|arroyo|canal|Ebro|Tajo|Duero|Guadalquivir", "la margen derecha", "Para la orilla de un río, el libro de estilo de la Academia prefiere «la margen»."),
    ("? [el margen izquierdo] de|del ?un|una|este|ese río|arroyo|canal", "la margen izquierda", "Para la orilla de un río, el libro de estilo de la Academia prefiere «la margen»."),
    ("? [al margen derecho] de|del ?un|una|este|ese río|arroyo|canal", "a la margen derecha", "Para la orilla de un río, el libro de estilo de la Academia prefiere «la margen»."),
    ("? [al margen izquierdo] de|del ?un|una|este|ese río|arroyo|canal", "a la margen izquierda", "Para la orilla de un río, el libro de estilo de la Academia prefiere «la margen»."),
    ("[la margen] de error|maniobra|beneficio|beneficios|ganancia|ganancias|tiempo|confianza|seguridad|mejora|la|una", "el margen", "Salvo si es la orilla de un río, se dice «el margen»."),
    ("[la margen] derecha|izquierda de|del la|una|este|esta|esa|cada página|hoja|folio|libro|cuaderno|documento|texto", "el margen", "El de la página es «el margen»."),
];

/// Pronombres.
const PRONOMBRES: &[Linea] = &[
    ("<dar>+1+s más de [sí]", "mí", "En primera persona es «de mí»."),
    ("<dar>+2+s+ind más de [sí]", "ti", "En segunda persona es «de ti»."),
    ("<dar>+1+p más de [sí]", "nosotros", "Con «nosotros» es «de nosotros»."),
    ("volví|vuelvo ya|otra|por|lentamente|poco en [sí]", "mí", "En primera persona es «en mí»."),
    ("volví|vuelvo en [sí]", "mí", "En primera persona es «en mí»."),
    ("he|había vuelto en [sí]", "mí", "En primera persona es «en mí»."),
    ("<volver>+2+s en [sí]", "ti", "En segunda persona es «en ti»."),
    ("has|habías vuelto en [sí]", "ti", "En segunda persona es «en ti»."),
    ("? hay|había|habrá|hubo|habría que [INFNOS] ?por|en|de|con|más|antes|ya", "{1se}", "«Hay que» no dice quién: el pronombre es «se»."),
    ("? conviene|convendría|convenía [INFNOS]", "{1se}", "El infinitivo no dice quién: el pronombre es «se»."),
    ("[la|las] <mentir> ?mucho|siempre a", "le", "Se le miente a alguien: «le»."),
    ("~a [la] <gritar> a", "le", "Se le grita a alguien: «le»."),
    ("no [lo|la] dispares|dispare|disparen|disparéis", "le", "Se le dispara a alguien: «le»."),
    ("no [los|las] dispares|dispare|disparen|disparéis", "les", "Se les dispara a otros: «les»."),
    ("? [lo|la] <robar|quitar> el|la|los|las|un|una|su|sus|todo COSA", "le", "Lo que se roba es la cosa; a la persona va «le»."),
    ("? [los|las] <robar|quitar> el|la|los|las|un|una|su|sus|todo COSA", "les", "Lo que se roba es la cosa; a la persona va «les»."),
    ("[lo|la] <prender> fuego", "le", "A lo que arde se «le» prende fuego."),
    ("[los|las] <prender> fuego", "les", "A lo que arde se «les» prende fuego."),
    ("[échalo|échala] un vistazo|ojo|ojeada|cable", "échale", "Lo que se echa es el vistazo: «échale»."),
    ("[échalos|échalas] un vistazo|ojo|ojeada", "échales", "Lo que se echa es el vistazo: «échales»."),
    ("[échelo|échela] un vistazo|ojo|ojeada", "échele", "Lo que se echa es el vistazo: «échele»."),
    ("[lo|la] <echar> un|una vistazo|ojo|ojeada|mirada", "le", "Lo que se echa es el vistazo: «le»."),
    ("[la|lo] <dar|pegar> un|una|dos|varios|muchos beso|besos|abrazo|golpe|bofetada|puñetazo|patada|susto|empujón|regalo|consejo", "le", "Lo que se da es el beso o el golpe; a la persona va «le»."),
    ("[ponle] ahí|aquí|allí FIN", "ponlo", "Lo que se pone va con «lo»: «ponlo»."),
    ("qué [la|lo] pasa|pasó|pasaba|pasará ?a|hoy|ayer FIN", "le", "A alguien «le» pasa algo."),
    ("qué [las|los] pasa|pasó|pasaba|pasará ?a|hoy|ayer FIN", "les", "A otros «les» pasa algo."),
    ("[lo|la|los|las|le|les hay|había|habrá|hubo|habría que INF]", "$2 que $4$1", "Con «hay que», el pronombre va detrás del infinitivo."),
    ("[lo|la|los|las conviene|convendría|convenía|importa|urge INF]", "$2 $3$1", "El pronombre va detrás del infinitivo."),
    ("[le|les <deber|poder|querer|ir|soler|pensar> INFLO]", "$2 {3selo}", "Los dos pronombres van juntos."),
    ("[le|les <ir|acabar|volver|tener> a|de|que INFLO]", "$2 $3 {4selo}", "Los dos pronombres van juntos."),
    ("~me|te|se|nos|os|lo|la|le|les|los|las|no [<ver|querer|amar|llamar|conocer|dar|decir|regalar|invitar|ayudar|esperar|buscar|preguntar|odiar|elegir|mirar>+ind] a mí !me|mismo|misma|no", "me $1", "Con «a mí» hace falta también «me»."),
    ("~me|te|se|nos|os|lo|la|le|les|los|las|no [<ver|querer|amar|llamar|conocer|dar|decir|regalar|invitar|ayudar|esperar|buscar|preguntar|odiar|elegir|mirar>+ind] a ti !te|mismo|misma|no", "te $1", "Con «a ti» hace falta también «te»."),
    ("no [<ver|querer|amar|llamar|conocer|dar|decir|regalar|invitar|ayudar|esperar|buscar|preguntar|odiar|elegir|mirar>+ind] a mí !me|mismo|misma|no", "me $1", "Con «a mí» hace falta también «me»."),
    ("no [<ver|querer|amar|llamar|conocer|dar|decir|regalar|invitar|ayudar|esperar|buscar|preguntar|odiar|elegir|mirar>+ind] a ti !te|mismo|misma|no", "te $1", "Con «a ti» hace falta también «te»."),
    ("? ~me|te|se|nos|os|lo|la|le|les|los|las|no [<dar|regalar|entregar|decir|contar|enviar|mandar|comprar|ofrecer>+ind] ?el|la|los|las|un|una|unos|unas ?NOM a él|ella|usted", "le $1", "Con «a él» o «a ella» hace falta también «le»."),
    ("? ~me|te|se|nos|os|lo|la|le|les|los|las|no [<dar|regalar|entregar|decir|contar|enviar|mandar|comprar|ofrecer>+ind] ?el|la|los|las|un|una|unos|unas ?NOM a ellos|ellas|ustedes", "les $1", "Con «a ellos» hace falta también «les»."),
    ("? [<escribir|hacer|decir|ver|saber|querer|comprar|leer|pensar> ello] FIN", "lo $1/$1 eso", "«Ello» no va como complemento directo."),
    ("[me VERBO+1+p]", "nos $2", "Con «nosotros» el pronombre es «nos»."),
    ("~yo|tú [me damos|vemos|gustamos|vamos|quedamos|sentimos] !a", "nos $2", "Con «nosotros» el pronombre es «nos»."),
    ("[te VERBO+vosotros]", "os $2", "Con «vosotros» el pronombre es «os»."),
    ("[con sí] ?mismo|misma|mismos|mismas", "consigo", "Se dice «consigo»."),
    ("[automedicarse|autoengañarse|autolesionarse|automedica|autoengaña|automedicó a sí mismo|misma]", "$1", "«Auto-» ya quiere decir «a sí mismo»."),
    ("? [el|un libro|coche|perro|gato|amigo|hermano|primo|dinero|cuarto|ordenador|móvil|jefe|abrigo de mí]", "$1 $2 mío", "Lo que es de uno es «mío»."),
    ("? [el|un libro|coche|perro|gato|amigo|hermano|primo|dinero|cuarto|ordenador|móvil|jefe|abrigo de ti]", "$1 $2 tuyo", "Lo que es del otro es «tuyo»."),
    ("? [la|una casa|amiga|hermana|prima|ropa|habitación|moto|bici|mochila|idea|jefa|camisa|familia de mí]", "$1 $2 mía", "Lo que es de uno es «mío»."),
    ("? [la|una casa|amiga|hermana|prima|ropa|habitación|moto|bici|mochila|idea|jefa|camisa|familia de ti]", "$1 $2 tuya", "Lo que es del otro es «tuyo»."),
    ("mi|mis [NOM mío|mía|míos|mías]", "$1", "El posesivo solo se dice una vez."),
    ("tu|tus [NOM tuyo|tuya|tuyos|tuyas]", "$1", "El posesivo solo se dice una vez."),
    ("su|sus [NOM suyo|suya|suyos|suyas]", "$1", "El posesivo solo se dice una vez."),
    ("me|te|le|nos|os|les ?ha|había duele|duelen|dolía|dolían|dolió|dolido|pica|pican|sangra|sangraba [mi|mis|tu|tus|su|sus CUERPO]", "{2:el} $2", "Con las partes del cuerpo va el artículo: ya se sabe de quién son."),
    ("? me|te|se|nos|os <lavar|cepillar|romper|cortar|secar|rascar|tocar|morder|frotar|pintar|limpiar|quemar|torcer> [mi|mis|tu|tus|su|sus CUERPO]", "{2:el} $2", "Con las partes del cuerpo va el artículo: ya se sabe de quién son."),
    ("? <levantar|alzar|girar|mover|bajar|inclinar> [su mano|cabeza|brazo|pierna|dedo|pie]", "{2:el} $2", "Con las partes del cuerpo va el artículo: ya se sabe de quién son."),
];

/// «Que», «el que», «el cual».
const RELATIVOS: &[Linea] = &[
    ("NOM [el|la|los|las cual|cuales] !más", "que", "Sin coma ni preposición delante va «que»."),
    ("NOMP ?ADJ , NUM|uno|una|algunos|algunas|muchos|muchas|varios|varias|ninguno|ninguna|cualquiera|casi|todos ?todos|todas de los|las [que] VERBO", "cuales", "Con «dos de», «algunos de», va «los cuales»."),
    ("PRIMERA [lo qué] FIN", "el qué/qué", "Se dice «¿el qué?» o «¿qué?»."),
    ("? gente|persona|mujer|chica|niña|señora|amiga [que] no ?le|les gusta|gustan|gustaba|encanta|interesa|apetece INF|el|los|las|la", "a la que", "A alguien le gusta algo: «a la que»."),
    ("gente|persona|mujer|chica|niña|señora|amiga [que] le|les gusta|gustan|gustaba|encanta|encantan|interesa|apetece INF|el|los|las|la", "a la que", "A alguien le gusta algo: «a la que»."),
    ("hombre|chico|niño|señor|amigo [que] ?no le gusta|gustan|gustaba|encanta|encantan|interesa|apetece INF|el|los|las|la", "al que", "A alguien le gusta algo: «al que»."),
    ("personas|mujeres|chicas|niñas|señoras|amigas [que] ?no les gusta|gustan|gustaba|encanta|encantan|interesa|apetece INF|el|los|las|la", "a las que", "A alguien le gusta algo: «a las que»."),
    ("hombres|chicos|niños|señores|amigos|jóvenes [que] ?no les gusta|gustan|gustaba|encanta|encantan|interesa|apetece INF|el|los|las|la", "a los que", "A alguien le gusta algo: «a los que»."),
    ("? un|una|el|la NOM que <recordar|creer|pensar|decir> [haberlo|haberla|haberlos|haberlas] PART", "haber", "El pronombre repite lo que ya dice «que»."),
    ("? un|una|el|la hombre|persona|candidato|mujer|chico|chica|amigo|amiga|niño|niña [a que] VERBO+ind", "a quien/al que", "Con personas va «a quien» o «al que»."),
    ("? un|una|unos|unas ?NOM|ADJ NOM [que a|en|con|de|por su|sus !vida|día|momento|caso|mayoría|totalidad|conjunto|lugar|defecto|opinión|casa|época|tiempo|favor|contra|origen|inicio|inicios|vez NOM]", "$2 {4:cuyo} $4", "«Que a su» suele ser «a cuyo»."),
    ("? un|una|unos|unas|<ver|tener|conocer|haber> NOM [que su|sus NOM] <ser|estar|tener|haber>", "{3:cuyo} $3", "«Que su» suele ser «cuyo»."),
    ("? !^<ser> DET niño|niña|hombre|mujer|chico|chica|señor|señora|amigo|amiga|profesor|profesora [el|la que] VERBO !^<ser>", "que", "El nombre ya está dicho: basta «que»."),
];

/// Verbos: la forma que va y los que se confunden.
const VERBOS: &[Linea] = &[
    ("no me|le|nos|les|lo|la|te [mentes]", "mientes", "«Mentar» cambia la e: «mientes»."),
    ("¡ ?que [viva] los|las|mis|tus|nuestros|nuestras|todos NOMP", "vivan", "Los que viven son ellos: «vivan»."),
    ("PRIMERA [viva] los|nuestros novios|reyes|campeones|abuelos|padres|maestros|trabajadores|niños|jóvenes", "vivan", "Los que viven son ellos: «vivan»."),
    ("fue|ser|sido|siendo|será [dimitido]", "destituido/cesado", "Uno dimite; a otro lo destituyen."),
    ("fue|ser|sido|siendo|será [dimitida]", "destituida/cesada", "Uno dimite; a otro lo destituyen."),
    ("fueron|sido|serán [dimitidos]", "destituidos/cesados", "Uno dimite; a otro lo destituyen."),
    ("fueron|sido|serán [dimitidas]", "destituidas/cesadas", "Uno dimite; a otro lo destituyen."),
    ("[<dimitir>] a|al ?NUM|la|los|las|su|sus|un|una|varios|varias ?NUM CARGO", "{1=destituir}", "Uno dimite; a otro lo destituyen."),
    ("no ?se|me|lo|la [caigas|caiga|caigan|caigáis] el|la|los|las|ese|esa|mi|tu COSA", "tires/dejes caer", "«Caer» no es «tirar» ni «dejar caer»."),
    ("he|has|ha|hemos|han|habéis [caído] el|la|los|las|un|una|mi|tu vaso|plato|libro|móvil|jarrón|botella|copa|café|agua|teléfono|taza|lápiz|bolígrafo", "tirado/dejado caer", "«Caer» no es «tirar» ni «dejar caer»."),
    ("~me|te|se|nos|os [<quedar>+1+s+pret] el|la|los|las|mi|mis|un|una|tu COSA en", "{1=dejar}", "Lo que uno olvida en un sitio lo «deja» allí."),
    ("PRIMERA ?y [ves] a|al|por ?la|el|tu|su|mi casa|tienda|médico|cole|colegio|baño|cocina|supermercado|mercadona|mercado|banco|hospital|calle|oficina|pan|agua|INF !^¿", "ve", "El imperativo de «ir» es «ve»."),
    ("[obtiene] tú", "obtén", "El imperativo es «obtén»."),
    ("PRIMERA [pone|ponga] tú", "pon", "El imperativo es «pon»."),
    ("PRIMERA [tiene] tú", "ten", "El imperativo es «ten»."),
    ("PRIMERA [viene] tú", "ven", "El imperativo es «ven»."),
    ("PRIMERA [supone] tú", "supón", "El imperativo es «supón»."),
    ("PRIMERA [previene] tú", "prevén", "El imperativo es «prevén»."),
    ("PRIMERA [hace|has] tú", "haz", "El imperativo es «haz»."),
    ("PRIMERA [dice] tú", "di", "El imperativo es «di»."),
    ("PRIMERA [sale] tú", "sal", "El imperativo es «sal»."),
    ("PRIMERA [oyes] tú|niño|chico", "oye", "El imperativo es «oye»."),
    ("~si no ?me|te|le|nos|os|les|lo|la|los|las [VERBO+imp+2+p]", "{1#subj}", "Lo que se pide que no se haga va en subjuntivo."),
    ("no [pon|haz|ten]", "pongas/hagas/tengas", "Lo que se pide que no se haga va en subjuntivo."),
    ("? PRIMERA no [ven] a|aquí|acá|conmigo|tarde", "vengas", "Lo que se pide que no se haga va en subjuntivo."),
    ("<tener|haber> que [FORMA+imp+2+p]", "{1#inf}", "Detrás de «tener que» va el infinitivo."),
    ("<deber|poder|querer|soler> [VERBO+imp+2+p]", "{1#inf}", "Detrás de ese verbo va el infinitivo."),
    ("<ir> a [FORMA+imp+2+p]", "{1#inf}", "Detrás de «ir a» va el infinitivo."),
    ("? PRIMERA por último|fin ?, [decir|anunciar|recordar|señalar|añadir|anunciarles|recordarles|decirles] que|a", "quiero $1", "La frase necesita un verbo conjugado."),
    ("? PRIMERA por último|fin ?, [agradecer|felicitar|agradecerles] !>es|tiene|cuesta|sería|fue", "quiero $1", "La frase necesita un verbo conjugado."),
    ("? PRIMERA antes de nada ?, [decir|anunciar|recordar|señalar|añadir|anunciarles|recordarles|decirles] que|a", "quiero $1", "La frase necesita un verbo conjugado."),
    ("? PRIMERA antes de nada ?, [agradecer|felicitar|agradecerles] !>es|tiene|cuesta|sería|fue", "quiero $1", "La frase necesita un verbo conjugado."),
    ("? PRIMERA en primer lugar ?, [decir|anunciar|recordar|señalar|añadir|anunciarles|recordarles|decirles] que|a", "quiero $1", "La frase necesita un verbo conjugado."),
    ("? PRIMERA en primer lugar ?, [agradecer|felicitar|agradecerles] !>es|tiene|cuesta|sería|fue", "quiero $1", "La frase necesita un verbo conjugado."),
    ("? PRIMERA para empezar|terminar|acabar ?, [decir|anunciar|recordar|señalar|añadir|anunciarles|recordarles|decirles] que|a", "quiero $1", "La frase necesita un verbo conjugado."),
    ("? PRIMERA para empezar|terminar|acabar ?, [agradecer|felicitar|agradecerles] !>es|tiene|cuesta|sería|fue", "quiero $1", "La frase necesita un verbo conjugado."),
    ("[<estar> siguiendo] GER", "{1=seguir}", "«Seguir» ya dice que continúa."),
    ("soy|fui|era|seré ?yo uno|una de los|las que ?no ?más|menos|mejor|peor ?me|te|lo|la|le|se [VERBO+1+s]", "{1#3p}", "El verbo va con «los que»."),
    ("? ~soy|fui|era|eres|fuiste|seré uno|una de los|las que ?no ?más|menos|mejor|peor !hay|había|habrá|hubo [VERBO+3+s] !DET !MAY", "{1#3p}", "El verbo va con «los que»."),
    ("? se [<intentar|necesitar|procurar|pretender|lograr|conseguir|decidir>+3+p] INF|construir|crear|tender ?los|las|unos|unas|varios|varias|más|nuevos|nuevas COSA", "{1#s}", "El sujeto es lo que se intenta hacer: singular."),
    ("se [<contratar|seleccionar|premiar|condecorar|interrogar|homenajear|entrevistar|elegir|convocar|buscar>+3+p+ind] a !las|la|lo|sí|ellos|ellas|nosotros|vosotros", "{1#s}", "Delante de «a» y una persona, el verbo va en singular."),
    ("se [<contratar|seleccionar|premiar|condecorar|interrogar|homenajear|entrevistar|elegir|convocar|buscar>+3+p+ind] a las|la PERS", "{1#s}", "Delante de «a» y una persona, el verbo va en singular."),
    ("[la|lo <abusar>]", "{2#} de ella/{2#} de él", "Se abusa «de» alguien."),
    ("[las|los <abusar>]", "{2#} de ellas/{2#} de ellos", "Se abusa «de» alguien."),
    ("[fue abusada|abusado]", "sufrió abusos", "«Abusar» no tiene pasiva."),
    ("[fueron abusadas|abusados]", "sufrieron abusos", "«Abusar» no tiene pasiva."),
    ("[sido abusada|abusado|abusadas|abusados]", "sufrido abusos", "«Abusar» no tiene pasiva."),
    ("CERO [acuerdo que] me|te|le|nos|era|estaba|íbamos|había|cuando|un", "me acuerdo de que/recuerdo que", "Uno «se acuerda de» algo."),
    ("CERO [acorde con|a]", "de acuerdo con", "«Acorde» es un adjetivo; para empezar la frase, «de acuerdo con»."),
    ("[<adolecer>] de medios|recursos|personal|dinero|experiencia|infraestructuras|infraestructura|mujeres|información|agua|espacio|tiempo|fondos|presupuesto|trabajadores|médicos", "{1=carecer}", "«Adolecer» es tener un defecto; no tener algo es «carecer»."),
    ("con [amígdalas] FIN", "amigdalitis/anginas", "Las amígdalas las tiene todo el mundo; la enfermedad es la amigdalitis."),
    ("CERO [anterior a] eso|esto|ello|aquello|la|su|ese", "antes de", "«Anterior» es un adjetivo; para decir cuándo, «antes de»."),
    ("^golpe|puñalada|puñetazo|patada|bofetada|cuchillada [<atestar>]", "{1=asestar}", "Un golpe «se asesta»."),
    ("[<atestar>] ?NUM|un|una|varios|varias|el|la golpe|golpes|puñalada|puñaladas|puñetazo|patada|bofetada|cuchillada|cuchilladas|cornada", "{1=asestar}", "Un golpe «se asesta»."),
    ("PRIMERA tú y ?mi|tu|el|la|su NOM|MAY [VERBO+3+s]", "{1#2p}/{1#p}", "Concuerda con los dos: «vosotros» o, en América, «ustedes»."),
    ("PRIMERA ?mi|tu|el|la|su NOM|MAY y tú [VERBO+3+s]", "{1#2p}/{1#p}", "Concuerda con los dos: «vosotros» o, en América, «ustedes»."),
    ("no [<coger>] en|por el|la|los|las|ese|esa|este|esta|mi|tu|un|una armario|maleta|coche|cajón|bolsillo|caja|puerta|mochila|bolsa|salón|habitación|hueco|estante|garaje|ascensor|bolso", "{1=caber}", "Lo que no entra en un sitio no «cabe»."),
    ("paciente|enfermo|enferma|niño|niña|mujer|hombre|varón|pacientes|enfermos [<cursar> con]", "{1=presentar}", "Cursa la enfermedad, no la persona."),
    ("? PERS [se <discutir>]", "$2", "Dos personas «discuten», sin «se»."),
    ("~no [nos discutimos|discutíamos|discutiremos]", "$2", "Dos personas «discuten», sin «se»."),
    ("? delincuente|ladrón|sospechoso|hombre|mujer|joven|policía|víctima|atracador|animal ?no fue|es [disparado|disparada]", "tiroteado/tiroteada", "Se dispara a alguien; la persona no «es disparada»."),
    ("? [explotaron|explotamos|exploté|explotan] la|una|el|un bomba|granada|artefacto|petardo|globo", "{1=explosionar}/hicieron explotar", "La bomba explota sola; alguien la «explosiona» o la hace explotar."),
    ("calor|sequía|sol|verano ?que|no [asuela|asuelan]", "{1=asolar}", "Secar los campos es «asolar», que no cambia la o: «asola»."),
    ("[<expiar>] ?por ?la|el|una|un ?ventana|cerradura|balcón|puerta|ranura a", "{1=espiar}", "Mirar a escondidas es «espiar»; «expiar» es pagar una culpa."),
    ("!^no|sin|ni ~a|de|con|por|para|que|casi ~PART [nadie|nunca|jamás|tampoco no] ?me|te|se|lo|la|le|nos|les ?ha|han|he|había FORMA", "$1", "La palabra negativa, delante del verbo, ya niega: sobra «no»."),
    ("PRIMERA [nada no] ?me|te|se|lo|la|le|nos|les ?ha|han|he|había FORMA", "$1", "La palabra negativa, delante del verbo, ya niega: sobra «no»."),
    ("[me recuerdo] qué|cómo|dónde|cuándo|quién|si|cuánto|nada|bien|mucho|cuando", "recuerdo/me acuerdo de", "Uno «recuerda» algo o «se acuerda de» algo."),
    ("[te recuerdas] qué|cómo|dónde|cuándo|quién|si|cuánto|cuando|que", "recuerdas/te acuerdas de", "Uno «recuerda» algo o «se acuerda de» algo."),
    ("[nos recordamos] qué|cómo|dónde|cuándo|quién|si|cuánto|cuando|que", "recordamos/nos acordamos de", "Uno «recuerda» algo o «se acuerda de» algo."),
    ("se [cola|colan] en|por|entre|siempre|sin", "cuela", "«Colar» cambia la o: «cuela»."),
    ("he|has|ha|hemos|habéis|han|había|habían [corrupto]", "corrompido", "El participio es «corrompido»."),
    ("[salle] a|al", "sal", "«Sal» más «le» no se puede escribir: hay que decirlo de otra forma."),
    ("? [<rebelar>] ?el|la|los|las|un|una|su|sus secreto|secretos|foto|fotos|misterio|identidad|verdad|datos|detalles|información", "{1=revelar}", "Descubrir un secreto es «revelar»; «rebelarse» es sublevarse."),
    ("me|te|se|nos|os [<revelar>] contra|ante", "{1=rebelar}", "Sublevarse es «rebelarse»."),
    ("plazo|contrato|permiso|visado|carné|pasaporte ?ya|no [<espirar>]", "{1=expirar}", "Lo que se acaba «expira»."),
];

/// Palabras que se confunden.
const PAREJAS: &[Linea] = &[
    ("[abertura|aberturas] de|del ?la|el|los|las|una|un|su|sus ?nueva|nuevo|primera|primer tienda|curso|negocio|sesión|comercio|local|cuenta|cuentas|investigación|exposición|museo|plazo|congreso|restaurante|hotel|fábrica|temporada|centro|sucursal|oficina|expediente|juicio|hospital|bar", "apertura", "Abrir un local o un acto es su «apertura»; la «abertura» es un hueco."),
    ("? [apertura|aperturas] de la|una|esta lente|falda|herida|roca|pared", "abertura", "Un hueco es una «abertura»."),
    ("[adición|adiciones] a|al ?la|las|los|el|sus|su drogas|droga|alcohol|juego|tabaco|móvil|sexo|azúcar|trabajo|heroína|cocaína|redes|videojuegos|televisión|nicotina|internet|pantallas", "adicción", "La dependencia es «adicción», con dos ces; la «adición» es una suma."),
    ("? falta|faltaba|tengo|tienes|tiene|tienen|tenía ?mucha|poca|gran|buena|la|de [actitud] para INF|el|la|los|las", "aptitud", "La capacidad es «aptitud»; la «actitud» es la disposición de ánimo."),
    ("? <demostrar|mostrar|carecer> ?mucha|poca|gran|buena|de [actitud] para INF|el|la|los|las", "aptitud", "La capacidad es «aptitud»; la «actitud» es la disposición de ánimo."),
    ("[aptitud] positiva|negativa|chulesca|arrogante|desafiante|hostil|pasiva|agresiva|ante|hacia", "actitud", "La disposición de ánimo es «actitud»; la «aptitud» es la capacidad."),
    ("? [prejuicios] económicos|materiales|patrimoniales", "perjuicios", "El daño es «perjuicio»."),
    ("[prejuicio] económico|a|material|patrimonial", "perjuicio", "El daño es «perjuicio»."),
    ("<causar|ocasionar|provocar|sufrir> ?un|graves|grave|muchos|gran ?graves|grave|serio [prejuicio]", "perjuicio", "El daño es «perjuicio»."),
    ("<causar|ocasionar|provocar|sufrir> ?unos|graves|muchos|grandes ?graves|serios [prejuicios]", "perjuicios", "El daño es «perjuicio»."),
    ("sin [prejuicio] de|del", "perjuicio", "Se dice «sin perjuicio de»."),
    ("[perjuicios] racistas|raciales|machistas|sociales|sexistas|religiosos|contra", "prejuicios", "Una opinión formada de antemano es un «prejuicio»."),
    ("? [apóstrofe]", "apóstrofo", "El signo es el «apóstrofo»; el «apóstrofe» es una figura retórica o un insulto."),
    ("? [apóstrofes]", "apóstrofos", "El signo es el «apóstrofo»; el «apóstrofe» es una figura retórica o un insulto."),
    ("escritor|escritora|autor|autora|actor|actriz|director|directora|conductor|conductora|jugador|jugadora|poeta|torero|árbitro [nobel]", "novel", "El principiante es «novel»; el «nobel» es el del premio."),
    ("premio|premios [novel]", "nobel/Nobel", "El premio es el «Nobel»."),
    ("? [lapso] al|de memoria|mental|hablar|escribir|freudiano", "lapsus", "La equivocación es un «lapsus»; el «lapso» es un tiempo."),
    ("? [lapso] al INF", "lapsus", "La equivocación es un «lapsus»; el «lapso» es un tiempo."),
    ("~me|te|nos|os|si|cuando|lo|yo [abordo] de|del", "a bordo", "Estar en un barco o en un avión es estar «a bordo»."),
    ("<subir|ir|viajar|estar|trabajar> ?todos|ya [abordo]", "a bordo", "Estar en un barco o en un avión es estar «a bordo»."),
    ("~noche|mañana|día|tarde|paso INI [a noche] !cerrada", "anoche", "Ayer por la noche es «anoche»."),
    ("~de|noche|mañana|día|tarde|cada ?PAL [a noche] en|con|sin|mi|no|me|llovió|hubo|estuve|vi|FIN", "anoche", "Ayer por la noche es «anoche»."),
    ("un|una|qué|muy|unos|unas|eres|ese|esa|menudo|menuda [sin vergüenza]", "sinvergüenza", "La persona es un «sinvergüenza», en una palabra."),
    ("<saber|tener|conocer|haber> ?PAL ?PAL [de sobras]", "de sobra", ""),
    ("? [de sobras] FIN", "de sobra", ""),
    ("material|materiales|residuos|productos [de deshecho]", "de desecho", "Lo que se tira es un «desecho»; «deshecho» es de «deshacer»."),
    ("~está|están|he|ha|has|quedó|fue|bien|mal [deshechos] tóxicos|radiactivos|industriales|orgánicos|nucleares|químicos|humanos|hospitalarios", "desechos", "Lo que se tira es un «desecho»; «deshecho» es de «deshacer»."),
    ("<estar|quedar|sentir|encontrar> ?muy|completamente|totalmente|todo|toda [desecho]", "deshecho", "De «deshacer»: «deshecho», con hache."),
    ("<estar|quedar|sentir|encontrar> ?muy|completamente|totalmente|todo|toda [desecha]", "deshecha", "De «deshacer»: «deshecha», con hache."),
    ("he|has|ha|hemos|han|habéis|había [desecho]", "deshecho", "De «deshacer»: «deshecho», con hache. De «desechar», «desechado»."),
    ("enfermedad|dolencia|lesión|herida|infección|crisis|depresión|anemia|neumonía|alergia|insuficiencia|discapacidad|problema|daño|trastorno|cuadro [severa|severo]", "grave", "«Severo» es riguroso; una enfermedad es «grave»."),
    ("enfermedades|dolencias|lesiones|heridas|infecciones|crisis|alergias|problemas|daños|trastornos|secuelas [severas|severos]", "graves", "«Severo» es riguroso; una enfermedad es «grave»."),
    ("lugar|persona|camino|zona|playa|entrada|jefe|jefa|profesor|profesora|sitio|trato [asequible]", "accesible", "A lo que se puede llegar es «accesible»; lo que se puede pagar es «asequible»."),
    ("lugares|personas|caminos|zonas|playas|sitios|jefes|profesores [asequibles]", "accesibles", "A lo que se puede llegar es «accesible»; lo que se puede pagar es «asequible»."),
    ("precio|precios|coste|tarifa [accesible]", "asequible", "Lo que se puede pagar es «asequible»."),
    ("precios|tarifas|costes [accesibles]", "asequibles", "Lo que se puede pagar es «asequible»."),
    ("precio|coste <ser|parecer|resultar> ?muy|más|bastante|poco [accesible]", "asequible", "Lo que se puede pagar es «asequible»."),
    ("precios|tarifas|costes <ser|parecer|resultar> ?muy|más|bastante|poco [accesibles]", "asequibles", "Lo que se puede pagar es «asequible»."),
    ("? higiene|intoxicación|industria|seguridad|cadena|dieta [alimenticia]", "alimentaria", "Lo de los alimentos es «alimentario»; «alimenticio» es lo que alimenta."),
    ("? sector|colorante|trastorno|hábito [alimenticio]", "alimentario", "Lo de los alimentos es «alimentario»; «alimenticio» es lo que alimenta."),
    ("? sectores|colorantes|trastornos|hábitos [alimenticios]", "alimentarios", "Lo de los alimentos es «alimentario»; «alimenticio» es lo que alimenta."),
    ("[alegado] robo|delito|asesinato|autor|asesino|agresor|fraude|ladrón|violador", "presunto", "Lo que aún no se ha probado es «presunto»."),
    ("[alegada] autora|asesina|agresora|estafa|agresión|violación", "presunta", "Lo que aún no se ha probado es «presunto»."),
    ("[bajo] el|los artículo|artículos", "según/conforme a", "Un artículo se cumple o se aplica: «según», «conforme a»."),
    ("? [bajo] la|el ley|reglamento|decreto|norma|normativa de|del|NUM|vigente|actual", "según/conforme a", "Una ley se cumple o se aplica: «según», «conforme a»."),
    ("? [eficiencia] de ?este|esta|la|el|los|las|ese fármaco|fármacos|medicamento|medicamentos|vacuna|vacunas|tratamiento|tratamientos|remedio|antibiótico", "eficacia", "Un remedio que da resultado tiene «eficacia»; la «eficiencia» es lograrlo con pocos medios."),
    ("? falta de [efectividad] en el|su|mi trabajo", "eficiencia", "Quien trabaja bien tiene «eficiencia»."),
    ("gobierno|ejército|estado|primer|ministro|soldados|soldado|ciudad|embajador|embajada|policía|parlamento|población|aviación|ataque|ataques|tropas|presidente ?ministro [israelita|israelitas]", "israelí/israelíes", "Del Estado de Israel se dice «israelí»."),
    ("? estadounidenses|palestinos|egipcios|sirios|libaneses|árabes y|e ?los [israelitas]", "israelíes", "Del Estado de Israel se dice «israelí»; «israelita» es del pueblo antiguo."),
    ("? [los monarcas] españoles|británicos|suecos|noruegos|daneses|belgas|holandeses", "los reyes", "El rey y su consorte son «los reyes»."),
    ("? <decir|acabar|terminar|resolver|morir|llegar|aprender|volver|comprender|decidir> [eventualmente]", "finalmente/con el tiempo", "«Eventualmente» quiere decir «de forma casual»; lo que al final pasa, pasa «finalmente»."),
    ("? PRIMERA [eventualmente] ?,", "finalmente/con el tiempo", "«Eventualmente» quiere decir «de forma casual»; lo que al final pasa, pasa «finalmente»."),
    ("? [a nivel de] gobierno|empresa|calle|grupo|familia|amigos|pareja|profesores|alumnos|trabajadores|equipo", "en/entre", "«A nivel de» pide una altura o un rango; aquí basta «en» o «entre»."),
    ("? productos|producto|alimentos|agricultura|tienda|mercado|carne|verduras|verdura|fruta|leche|huevos [bio]", "bío", "Como acortamiento de «biológico» lleva tilde."),
    ("~en|la [diez|veinte|treinta|cuarenta|cincuenta|sesenta|setenta|ochenta|noventa por cien]", "$1 por ciento", "Solo «cien por cien» acaba así; con los demás, «por ciento»."),
    ("NUM [por cien] !>plancha", "por ciento", "Solo «cien por cien» acaba así; con los demás, «por ciento»."),
];

/// Expresiones, cantidades y concordancias.
const GIROS: &[Linea] = &[
    ("[en base a] !de", "con base en/según", "Se dice «con base en»."),
    ("[en base al]", "con base en el/según el", "Se dice «con base en»."),
    ("[con base a]", "con base en", "Se dice «con base en»."),
    ("[con base al]", "con base en el", "Se dice «con base en»."),
    ("[en relación a] !>-", "en relación con/con relación a", "Se dice «en relación con» o «con relación a»."),
    ("[en relación al]", "en relación con el/con relación al", "Se dice «en relación con» o «con relación a»."),
    ("~lo|muy|más|manera|forma|modo|opción|solución|alternativa|única !^más [posible de INF]", "que se puede $3", "Lo que es posible es hacerlo: «que se puede»."),
    ("~lo|maneras|formas|modos|opciones|soluciones|alternativas !^más [posibles de INF]", "que se pueden $3", "Lo que es posible es hacerlo: «que se puede»."),
    ("lo [más antes]", "antes", ""),
    ("? [más antes] !que|de", "antes", "«Antes» no lleva «más»."),
    ("? [más después] !de|que", "después", "«Después» no lleva «más»."),
    ("cuanto|cuantos|cuanta|cuantas [más mejor]", "más, mejor", "Entre las dos partes va una coma: «cuanto más, mejor»."),
    ("~cuanto|cuantos|cuanta|cuantas|lo|al [muy|más|menos|tan peor|mejor] !que|de", "$2", "Ya es comparativo: no lleva otra palabra delante."),
    ("~al|los|las|nada|poco|mucho|algo|o|y|el|la|lo|cuanto|cuantos|cuanta|cuantas|cuánto [más|menos mejor|peor|mejores|peores]", "$2", "Ya es comparativo: no lleva otra palabra delante."),
    ("[más mayor] que", "mayor", "«Mayor» ya es comparativo: no lleva «más»."),
    ("[más menor] que", "menor", "«Menor» ya es comparativo: no lleva «más»."),
    ("? [más mayores|menores]", "$2", "Ya es comparativo: no lleva «más»."),
    ("[tan mayor] como", "tan grande", "«Mayor» ya es comparativo: «tan grande como»."),
    ("[tan menor] como", "tan pequeño", "«Menor» ya es comparativo: «tan pequeño como»."),
    ("[muy|más|menos|tan pésimo|pésima|pésimos|pésimas|óptimo|óptima|óptimos|óptimas|ínfimo|ínfima|ínfimos|ínfimas]", "$2", "Ya es un superlativo: no lleva «muy» ni «más»."),
    ("~de|con|en|por|a|y NOM [mucha|muchas|muchos mayor|menor|mayores|menores] !NOM", "mucho $2", "Delante de «mayor» y «menor», «mucho» no cambia."),
    ("~de|el|los|cada|del|un [un mil] !PERS|millón|por|%|leches|amores|maravillas|hojas|rayas", "mil", "Se dice «mil», sin «un»."),
    ("la mayoría|mitad|minoría|totalidad [de NOMP]", "{2:del} $2", "Con «la mayoría» y «la mitad», el nombre lleva artículo."),
    ("? la mayor parte [de NOMP]", "{2:del} $2", "Con «la mayor parte», el nombre lleva artículo."),
    ("? el resto [de NOMP]", "{2:del} $2", "Con «el resto», el nombre lleva artículo."),
    ("? un tercio|cuarto|quinto [de NOMP]", "{2:del} $2", "Con una fracción, el nombre lleva artículo."),
    ("la mayoría|mitad|minoría|totalidad [de gente|población]", "{2:del} $2", "Con «la mayoría» y «la mitad», el nombre lleva artículo."),
    ("[una alicates]", "unos alicates/un alicate", "«Alicates» es masculino."),
    ("[unas alicates]", "unos alicates", "«Alicates» es masculino."),
    ("[las alicates]", "los alicates", "«Alicates» es masculino."),
    ("[la alicates]", "los alicates/el alicate", "«Alicates» es masculino."),
    ("[un|el alicates]", "unos alicates/un alicate", "«Alicates» es plural: «unos alicates», o «un alicate»."),
    ("los|unos|esos|estos [talibán]", "talibanes", "El plural es «talibanes»."),
    ("los|las|unos|esos|estos [tutsi|masái|aimara|hutu|quechua|guaraní|maorí|mapuche|zulú|tuareg|inuit|yanomami]", "{1s}", "En español, los nombres de los pueblos hacen el plural como los demás."),
    ("los [pro] y|o", "pros", "El plural es «pros»."),
    ("[dos|tres|cuatro|cinco|diez|veinte %]", "$1 por ciento", "Con el número en letras no va el signo."),
    ("[más anterior] a", "anterior", "«Anterior» ya es comparativo: no lleva «más»."),
    ("[más posterior] a", "posterior", "«Posterior» ya es comparativo: no lleva «más»."),
    ("[más inferior] a", "inferior", "«Inferior» ya es comparativo: no lleva «más»."),
    ("[más superior] a", "superior", "«Superior» ya es comparativo: no lleva «más»."),
    ("~el|ese|este|mi|tu|su [abuele] !PERS", "abole", "El verbo «abolir» no cambia la o."),
    ("~un|el [cuánto] agua|hambre|alma", "cuánta", "«Agua» y «hambre» son femeninas: solo llevan «el» y «un»."),
    ("ediciones [príncipe]", "príncipes", "Concuerda: «ediciones príncipes»."),
    ("un [traspiés]", "traspié", "Uno solo es un «traspié»."),
    ("~la|el [el] ampa|apa", "la", "Es «la AMPA», por «asociación»."),
    ("~el|la [el alta mar]", "la alta mar", "«Alta», delante, es un adjetivo: «la alta mar»."),
    ("[la alta] médica|hospitalaria|voluntaria", "el alta", "El documento es «el alta»."),
    ("<dar|pedir|firmar|recibir> [la alta] !NOM", "el alta", "El documento es «el alta»."),
    ("[la asistenta social]", "la asistente social", "La que atiende problemas sociales es «la asistente»."),
    ("[las asistentas sociales]", "las asistentes sociales", "La que atiende problemas sociales es «la asistente»."),
    ("[el] alma mater", "la", "Es «la alma mater»: ahí «alma» es un adjetivo."),
    ("[la] vía crucis", "el", "Es «el vía crucis»."),
    ("~a|e [contrario sensu]", "a contrario sensu", ""),
    ("<estar|quedar|dejar|mantener|seguir|tener|permanecer> ?PAL ?PAL en [suspense]", "suspenso", "Lo que queda sin resolver está «en suspenso»."),
    ("<dejar> ?mucho|bastante|algo|que [qué] desear", "que", "Es «mucho que desear», sin tilde."),
    ("<echar> ?mucho [a faltar]", "en falta/de menos", "Se dice «echar en falta»."),
    ("~en [una poca] SOLONOM", "un poco de", "Se dice «un poco de»."),
    ("? <estar|poner|quedar|seguir|comer|viajar|esperar> ?PAL ?PAL [de pies] !y", "de pie", "Se prefiere «de pie»."),
    ("<haber|ser|estar> ?no|ya|siempre|nunca [escribido]", "escrito", "Es un verbo irregular: «escrito»."),
    ("hay|había|vi|vimos|vio|vieron|apareció [una] fantasma", "un", "«Fantasma» es masculino."),
    ("CERO uno|una|ninguno|ninguna|cualquiera|nadie|alguno|alguna de los|las|mis|tus|sus|nuestros|nuestras|estos|estas|esos|esas NOMP ?del|de|en ?la|los|las|mi|tu|su ?NOM ?no ?me|te|se|le|lo|la|nos|os|les|los|las !<ser|parecer> [VERBO+3+p+ind]", "{1#s}", "El sujeto es uno solo: el verbo, en singular."),
    ("CERO ninguno|ninguna|cualquiera|nadie|alguno|alguna de ellos|ellas|nosotros|nosotras|vosotros|vosotras|ustedes ?no ?me|te|se|le|lo|la|nos|os|les|los|las !<ser|parecer> [VERBO+3+p+ind]", "{1#s}", "El sujeto es uno solo: el verbo, en singular."),
    ("~a|de|con|para|por|entre|sin|como|sobre|hacia|ante|contra|según|y|e|ni|o ~VERBO ~PART vosotros|vosotras ?no|nunca|siempre|ya|también [VERBO+3+p+ind]", "{1#2p}", "Con «vosotros», el verbo va en la segunda persona del plural."),
    ("CERO vosotros|vosotras ?no|nunca|siempre|ya|también [VERBO+3+s+ind]", "{1#2p}", "Con «vosotros», el verbo va en la segunda persona del plural."),
    ("? hay|había|tengo|tenemos|tiene|tienen|quedan|queda !miras|huevos|cojones|ganas|narices NOMP [a poner|comprar|pintar|limpiar|colocar|lavar|planchar|vender|traer|arreglar|hacer]", "que $2/por $2", "Fuera de la jerga administrativa se dice «que» o «por»."),
    ("hablar|hablo|habla|habló|hablaba|hablaron|entrevista|información|libro|charla|opinión|dudas|duda|preguntas|pregunta|debate|noticias|noticia [acerca] el|la|los|las|su|sus|mi|mis|tu|tus|un|una|este|esta", "acerca de", "Se dice «acerca de»."),
    ("CERO [de que] ?no ?me|te|se|lo|la|nos|le FORMA+subj >, !>duda", "cuando/en cuanto", "Para decir cuándo, «cuando» o «en cuanto»."),
    ("CERO [de|a la que] vengas|vayas|vuelvas|salgas|venga|vaya|vuelva|venía|volvía|iba|llegues|pases|termines|puedas", "cuando", "Para decir cuándo, «cuando» o «en cuanto»."),
    ("[un de] los|las PERS|cosas|días|veces", "uno de", "Delante de «de» va «uno»."),
    ("[con sobremanera]", "sobremanera", ""),
];

/// Grupos de líneas y la regla que las cuenta.
const GRUPOS: &[(&str, &[Linea])] = &[
    (DEQUE, QUE), (PATRON_GRAMATICA, REGIMEN), (PATRON_GRAMATICA, LUGARES), (PATRON_GRAMATICA, PRONOMBRES), (PATRON_GRAMATICA, RELATIVOS),
    (PATRON_GRAMATICA, VERBOS), (PARECIDA, PAREJAS), (PATRON_GRAMATICA, GIROS),
];

/// Masculinos y femeninos que se dicen al revés. El libro da por bueno «la calor» solo en algunas zonas.
const MASCULINOS: &str = "aroma aceite análisis apéndice arroz cisma paté vinagre avestruz regaliz calor apocalipsis agave viacrucis énfasis éxtasis";
const FEMENINOS: &str = "aguanieve aguamarina alarma harina sazón libido enzima moto";
/// Lo que va delante del nombre, en masculino y en femenino.
const PARES: &[(&str, &str)] = &[
    ("el", "la"), ("un", "una"), ("este", "esta"), ("ese", "esa"), ("aquel", "aquella"), ("mucho", "mucha"), ("poco", "poca"), ("otro", "otra"), ("tanto", "tanta"), ("cuánto", "cuánta"),
    ("demasiado", "demasiada"), ("todo", "toda"), ("algún", "alguna"), ("ningún", "ninguna"), ("nuestro", "nuestra"), ("vuestro", "vuestra"), ("mismo", "misma"), ("buen", "buena"), ("mal", "mala"),
    ("nuevo", "nueva"), ("cierto", "cierta"), ("cuyo", "cuya"), ("propio", "propia"), ("primer", "primera"), ("único", "única"), ("viejo", "vieja"), ("rico", "rica"),
    ("los", "las"), ("unos", "unas"), ("estos", "estas"), ("esos", "esas"), ("aquellos", "aquellas"), ("muchos", "muchas"), ("pocos", "pocas"), ("otros", "otras"), ("algunos", "algunas"), ("nuestros", "nuestras"), ("todos", "todas"),
];
const PREFIJOS: &str = "super súper hiper híper macro mini ex anti pre vice semi sub pseudo seudo multi ultra mega inter";
/// Dicen lo que otro dice: entre comas, son un inciso.
const DICE: &str = "decir creer pensar asegurar afirmar contar explicar señalar añadir comentar opinar suponer saber reconocer admitir insistir repetir responder contestar imaginar negar";

impl Lector<'_> {
    pub(super) fn estilo(&self, i: usize) {
        self.cada_uno(i);
        self.genero(i);
        self.tonica(i);
        self.mucho_mas(i);
        self.prefijo(i);
        self.imperativo(i);
        self.gerundio(i);
        self.sin_no(i);
        self.comas(i);
        self.idioma(i);
        if let Some(b) = crate::numeros::junto(self.t(i)) {
            self.pon(false, i, i + 1, PALABRA, "Vale, pero se prefiere en tres palabras.", &[&b]);
        }
        self.patrones(tabla(GRUPOS), i);
    }

    /// «La aroma», «buen sazón», «el aguanieve», «mucha calor».
    fn genero(&self, i: usize) {
        let w = self.t(i);
        let uno = w.strip_suffix('s').filter(|_| !en(w, "análisis apocalipsis viacrucis énfasis éxtasis")).unwrap_or(w);
        let (m, f) = (en(uno, MASCULINOS) || w == "avestruces" || w == "regalices", en(uno, FEMENINOS) || w == "libidos" || w == "sazones");
        if i == 0 || !(m || f) || self.x.f[i].txt != w || uno == "moto" && (self.es(i + 1, "gp club taxi cross one g e x z") || self.x.f.get(i + 1).is_some_and(|f| f.txt.contains(|c: char| c.is_ascii_digit()))) {
            return;
        }
        let (mut a, mut bien, mut mal) = (i, vec![], false);
        while a > 0 && self.x.f[a].sep {
            let d = self.t(a - 1);
            let otro = PARES.iter().find_map(|(x, y)| if m && d == *y { Some(*x) } else if f && d == *x { Some(*y) } else { None });
            let sobra = f && (d == "del" || d == "al");
            if let Some(o) = otro {
                bien.insert(0, o.to_string());
                mal = true;
            } else if sobra {
                bien.insert(0, if d == "del" { "de la".into() } else { "a la".into() });
                mal = true;
            } else if PARES.iter().any(|p| d == p.0 || d == p.1) || en(d, "gran mi tu su mis tus sus") {
                bien.insert(0, d.to_string());
            } else {
                break;
            }
            a -= 1;
            // Delante del artículo solo cabe «todo»: «vender un poco la moto», «una cosa es eso y otra el análisis».
            if self.es(a, "el la los las un una unos unas este esta ese esa aquel aquella estos estas esos esas del al") && a > 0 && !self.es(a - 1, "todo toda todos todas") {
                break;
            }
        }
        // «Todo la aroma» se queda en «todo el aroma»: hasta la primera que está mal.
        while !bien.is_empty() && bien[0] == self.t(a) {
            bien.remove(0);
            a += 1;
        }
        let sueltos = !mal && a < i + 1;
        // «La vinagre es ácida», «una apéndice muy larga»: lo de detrás también concuerda.
        let bueno = if m { 'M' } else { 'F' };
        let mut k = i + 1;
        if (self.lema(k, "ser estar") || self.lema(k, "quedar parecer")) && self.es_verbo(k) {
            k += 1;
        }
        while self.es(k, "muy tan más menos bastante demasiado casi algo ya") {
            k += 1;
        }
        let plural = w.ends_with('s') && uno != w;
        if self.x.llana(k) && !self.es_verbo(k) && (self.verbos(k).is_empty() || mal && self.x.acaba(k + 1)) && (mal || uno != "moto" && k == i + 1 && (a < i || !self.es(i - 1, "de del en con por a al y o"))) && let Some(a) = self.adjetivos(k).into_iter().find(|a| a.2 != 'C' && a.2 != bueno && (a.3 == 'P') == plural) && self.adjetivos(k).iter().all(|x| x.2 != bueno && x.2 != 'C') && (k > i + 1 || !self.es_verbo(k)) && let Some(b) = self.declina(k, &a.0, a.1, bueno, a.3) {
            self.pon(true, k, k + 1, ADJETIVO, format!("Concuerda con «{w}», que es {}.", if m { "masculino" } else { "femenino" }), &[&b]);
        }
        if sueltos {
            return;
        }
        // «De la arroz» → «del arroz».
        if bien[0] == "el" && a > 0 && self.es(a - 1, "de a") {
            a -= 1;
            bien[0] = if self.t(a) == "de" { "del".into() } else { "al".into() };
        }
        let m = match uno {
            "calor" => "Lo general es «el calor»; «la calor» vale en Andalucía y en algunas zonas de América.".to_string(),
            "enzima" | "apocalipsis" | "agave" => format!("El libro de estilo de la Academia prefiere «{} {w}».", if m { "el" } else { "la" }),
            _ => format!("«{}» es {}.", empieza(w), if m { "masculino" } else { "femenino" }),
        };
        self.pon(true, a, i, ARTICULO, m, &[&bien.join(" ")]);
    }

    /// «Los dos hermano», «ninguno persona», «un gran sorpresa», «los agua».
    fn cada_uno(&self, i: usize) {
        const GRAN: &[(&str, &str)] = &[("un", "una"), ("el", "la"), ("ningún", "ninguna"), ("algún", "alguna"), ("este", "esta"), ("ese", "esa"), ("aquel", "aquella"), ("otro", "otra"), ("nuestro", "nuestra")];
        let nombre = |k: usize| {
            let f = self.x.f.get(k).filter(|f| f.palabra() && f.sep && !empieza_mayuscula(&f.txt))?;
            let (c, e) = (self.x.c(k)?, self.x.e(k)?);
            let (g, n) = (e.genero?, e.numero?);
            (c.solo(&["N"]) && f.txt.chars().count() > 2 && e.frec > 2).then_some((g, n))
        };
        let antes = if i > 0 { self.t(i - 1) } else { "" };
        // «A las tres mañana será tarde».
        if self.es(i, "los las mis tus sus estos estas esos esas aquellos aquellas nuestros nuestras") && self.es(i + 1, "dos tres cuatro cinco seis siete ocho nueve diez") && !en(antes, "a de sobre hacia desde hasta") && nombre(i + 2).is_some_and(|n| n.1 == 's') && !self.es(i + 2, "dirección sentido rumbo camino tipo modelo estilo marca versión medio media") && !self.t(i + 2).ends_with('s') && !self.es_verbo(i + 2)
            && let Some(b) = crate::reglas::plural(self.x.lx, self.t(i + 2))
        {
            return self.pon(true, i + 2, i + 3, ARTICULO, format!("Son {}: va en plural.", self.t(i + 1)), &[&b]);
        }
        // «Ninguno persona», «alguno día».
        if self.es(i, "ninguno alguno") && !(i > 0 && self.x.palabra(i - 1) && self.nombre(i - 1).is_some()) && !self.es(i + 1, "tipo modelo estilo") && !self.es_verbo(i + 1) && let Some((g, 's')) = nombre(i + 1) {
            let b = match (self.t(i) == "ninguno", g) { (true, 'f') => "ninguna", (true, _) => "ningún", (_, 'f') => "alguna", _ => "algún" };
            return self.pon(true, i, i + 1, ARTICULO, format!("Delante de «{}» es «{b}».", self.t(i + 1)), &[b]);
        }
        let w = self.t(i + 2);
        if self.es(i + 1, "gran") && !en(w, A_TONICA) && !en(w, crate::reglas::AMBOS) && !self.es(i + 2, "reserva cámara trompeta defensa cabeza ayuda guardia policía batería guitarra figura bestia estrella promesa persona víctima") && let Some((g, 's')) = nombre(i + 2)
            && let Some(b) = GRAN.iter().find_map(|(m, f)| if g == 'f' && self.t(i) == *m { Some(*f) } else if g == 'm' && self.t(i) == *f { Some(*m) } else { None })
        {
            return self.pon(true, i, i + 1, ARTICULO, format!("«{w}» es {}.", if g == 'f' { "femenino" } else { "masculino" }), &[b]);
        }
        // «Los agua»: el plural de «el agua» es «las aguas».
        if self.es(i, "los unos") && en(self.t(i + 1), A_TONICA) && self.x.f[i + 1].sep && !self.es_verbo(i + 1) && self.nombre(i + 1).is_some() {
            let (f, m) = if self.t(i) == "los" { ("las", "el") } else { ("unas", "un") };
            self.pon(true, i, i + 2, ARTICULO, "En singular lleva «el»; en plural, «las».", &[&format!("{f} {}s", self.t(i + 1)), &format!("{m} {}", self.t(i + 1))]);
        }
    }

    /// «El frío agua», «un propio alma»: «el» solo va pegado al nombre.
    fn tonica(&self, i: usize) {
        let w = self.t(i);
        if i < 2 || !en(w, A_TONICA) || !self.es(i - 2, "el un del al este ese aquel") || !self.es(i - 1, "mismo frío propio nuevo viejo limpio sucio antiguo poco mucho buen mal gran primer único último pequeño enorme") || self.x.f[i].txt != w {
            return;
        }
        let d = match self.t(i - 2) { "el" => "la", "un" => "una", "del" => "de la", "al" => "a la", "este" => "esta", "ese" => "esa", _ => "aquella" };
        let a = match self.t(i - 1) { "buen" => "buena".into(), "mal" => "mala".into(), "gran" => "gran".into(), "primer" => "primera".into(), "enorme" => "enorme".into(), x => format!("{}a", x.trim_end_matches('o')) };
        self.pon(true, i - 2, i, ARTICULO, format!("«{}» es femenino; solo lleva «el» o «un» si van justo delante.", empieza(w)), &[&format!("{d} {a}")]);
    }

    /// «Mucho más años», «mucho más agua»; «el mismo agua» la miran otras.
    fn mucho_mas(&self, i: usize) {
        if !self.es(i, "mucho") || !self.es(i + 1, "más menos") || !self.adjetivos(i + 2).is_empty() || i > 0 && (self.es(i - 1, "ni") || self.lema(i - 1, "ser parecer sentir")) {
            return;
        }
        let Some((l, g, n)) = self.nombre(i + 2).filter(|_| self.x.c(i + 2).is_some_and(|c| c.solo(&["N"]))) else { return };
        let b = match (g, n) { ('F', 'P') => "muchas", ('F', 'S') => "mucha", ('M' | 'C', 'P') => "muchos", _ => return };
        // «Mucho más mujer»: ahí es una cualidad.
        if n == 'P' || !en(&l, super::usos::PERSONA) && !self.es(i + 2, "allá") {
            self.pon(true, i, i + 1, ADJETIVO, format!("Concuerda con «{}».", self.t(i + 2)), &[b]);
        }
    }

    /// «Super bien», «ex ministro», «anti inflamatorio».
    fn prefijo(&self, i: usize) {
        let j = i + 1;
        if !self.es(i, PREFIJOS) || !self.x.llana(i) && i > 0 || !self.x.llana(j) || !self.x.f[j].sep || !self.x.b[j].chars().all(char::is_alphabetic) || self.x.b[j].chars().count() < 3 {
            return;
        }
        let w = self.t(i);
        // «Ex primer ministro», «ex alto cargo»: con dos palabras detrás va separado.
        if self.es(j, "primer primera alto alta jefe número sub que de del con sin por para pero muy más los las") || self.es(j, "machina aequo") || self.es(j, "capitán teniente general guardia pena código estrella") && self.x.llana(j + 1) {
            return;
        }
        let nombre = self.x.c(j).is_some_and(|c| c.solo(&["N"])) || self.nombre(j).is_some() && !self.es_verbo(j);
        let adjetivo = !self.adjetivos(j).is_empty() && !self.es_verbo(j) || self.es(j, "bien mal rápido tarde temprano lejos cerca guay chulo");
        let det = i > 0 && (self.determinante(i - 1).is_some() || self.es(i - 1, "al del mi tu su mis"));
        // «El súper abierto», «mi ex celoso», «un mini negro»: ahí es un nombre.
        if !(nombre || adjetivo && !(det && en(w, "super súper ex mini ultra hiper híper inter mega sub semi macro"))) || en(w, "super súper hiper híper") && det && self.es(i - 1, "el al del") && !nombre {
            return;
        }
        // «El mini rojo», «ese súper barato».
        if en(w, "mini super súper") && det && adjetivo && !self.es(i - 1, "un una unos unas") {
            return;
        }
        let p = sin_tilde(w);
        // Con el prefijo, las de una sílaba pasan a ser agudas de dos.
        let aguda = [("bien", "bién"), ("fan", "fán"), ("tren", "trén"), ("plan", "plán"), ("gol", "gol")].iter().find(|x| x.0 == self.t(j)).map_or(self.t(j), |x| x.1);
        let doble = if self.t(j).starts_with('r') && p.ends_with(['a', 'e', 'i', 'o', 'u']) { "r" } else { "" };
        self.pon(true, i, j + 1, PEGADAS, "Los prefijos se escriben pegados a la palabra.", &[&format!("{p}{doble}{aguda}")]);
    }

    /// «¡Venir aquí!», «¡Sentarse todos!», «Irse de aquí ya».
    fn imperativo(&self, i: usize) {
        if !self.es_infinitivo(i) || !(i == 0 || self.x.f[i - 1].tipo == Tipo::Signo && !matches!(self.t(i - 1), "," | "¿" | "(" | ":" | "-" | "—" | "«" | "\"" | ";" | "/")) {
            return;
        }
        let w = self.t(i);
        let j = i + 1;
        let grito = i > 0 && self.t(i - 1) == "¡" && !(i > 1 && self.t(i - 2) == ",");
        let orden = self.es(j, "todos todas ya aquí ahí acá") || self.x.f.get(j).is_some_and(|f| f.es("!")) && (w.ends_with("rse") || self.es(i, "venir salir entrar callar mirar escuchar correr parar esperar subir bajar pasar")) || self.es(j, "de") && self.es(j + 1, "aquí ahí una") || self.es(j, "en a") && self.es(j + 1, "silencio casa");
        if !orden || !(grito || w.ends_with("rse") && (self.es(j, "todos todas ya") || self.es(j, "de") && self.es(j + 1, "aquí ahí una")) && !(j..self.x.f.len()).any(|k| self.es(k, "es era fue sería no"))) {
            return;
        }
        let Some(b) = self.opera(i, "vos") else { return };
        self.pon(grito, i, j, PATRON_GRAMATICA, "Para mandar a varios no va el infinitivo: con «vosotros» es así; con «ustedes», «vengan», «siéntense».", &[&b]);
    }

    /// «Estudió en Santiago, yéndose después a Bogotá»: lo que pasa más tarde no va en gerundio. «Una caja conteniendo libros».
    fn gerundio(&self, i: usize) {
        if !self.es_gerundio(i) || i == 0 {
            return;
        }
        let despues = (i + 1..self.x.f.len().min(i + 8)).take_while(|k| self.x.palabra(*k)).any(|k| self.es(k, "después posteriormente") || self.es(k, "más") && self.es(k + 1, "tarde"));
        let pasado = (0..i).rev().find_map(|k| self.verbos(k).into_iter().find(|v| v.modo == 'I' && v.tiempo == 'S' && v.persona == '3' && self.es_verbo(k)));
        if i > 1 && self.t(i - 1) == "," && despues && self.x.palabra(i - 2) && let Some(v) = pasado {
            let lema = self.lee(i).iter().find(|(_, e)| e.contains("MG") || e.contains("SG") || e.contains("AG")).map(|x| x.0.clone());
            let Some(l) = lema else { return };
            let Some(b) = self.conjuga(&Verbo { lema: l, ..v.clone() }, 'I', 'S', '3', v.numero) else { return };
            let se = ["ndose", "ndolo", "ndola", "ndole", "ndolos", "ndolas", "ndoles"].iter().find(|s| self.t(i).ends_with(**s)).map_or(String::new(), |s| format!("{} ", &s[3..]));
            return self.pon(false, i - 2, i + 1, PATRON_GRAMATICA, "Lo que pasa después no va en gerundio.", &[&format!("{} y {se}{b}", self.x.f[i - 2].txt)]);
        }
        // «Vi un anciano teniendo cien años».
        let quieto = self.es(i, "teniendo conteniendo poseyendo regulando estableciendo midiendo pesando costando");
        if quieto && i > 1 && !(0..i).any(|k| self.lema(k, "llevar seguir estar ser continuar")) && self.nombre(i - 1).is_some() && self.es(i - 2, "un una unos unas") && !self.x.acaba(i + 1) {
            let n = if self.es(i - 2, "unos unas") { 'P' } else { 'S' };
            let Some(l) = self.lee(i).first().map(|x| x.0.clone()) else { return };
            let v = Verbo { lema: l, clase: 'M', modo: 'I', tiempo: 'P', persona: '3', numero: n };
            let t = if pasado.is_some() { 'I' } else { 'P' };
            let Some(b) = self.conjuga(&v, 'I', t, '3', n) else { return };
            self.pon(false, i, i + 1, PATRON_GRAMATICA, "El gerundio no describe un nombre: va una frase con «que».", &[&format!("que {b}")]);
        }
    }

    /// «Lo he visto nunca», «lo sabe nadie», «vino nadie»: detrás del verbo, la palabra negativa pide «no».
    fn sin_no(&self, i: usize) {
        if !self.es(i, "nunca jamás nadie tampoco") || i == 0 || self.pregunta() {
            return;
        }
        let nadie = self.es(i, "nadie");
        let mut a = i;
        // El verbo, con «he visto» y sus pronombres.
        if self.participio(a - 1) && a > 1 && self.lema(a - 2, "haber") {
            a -= 2;
        } else if nadie && a == 1 && !self.verbos(0).is_empty() && !self.es(0, "casi para como") {
            a -= 1;
        } else if self.es_verbo(a - 1) && self.verbos(a - 1).iter().all(|v| v.modo == 'I') {
            a -= 1;
        } else {
            return;
        }
        while a > 0 && self.es(a - 1, "me te se le nos os les lo la los las") {
            a -= 1;
        }
        if !self.x.abre(a) || a > 0 && self.es(a - 1, "que si cuando") || (0..a).any(|k| self.es(k, "no ni sin nunca nada nadie tampoco ningún ninguna apenas más mejor peor menos antes")) || !(self.x.acaba(i + 1) || self.es(i + 1, "a en por con más de del para") || nadie) || self.es(i + 1, "más") && self.es(i + 2, "que") {
            return;
        }
        // «Nadie» delante de otro verbo es su sujeto: «dice nadie sabe qué».
        if nadie && (self.es_verbo(i + 1) || self.es(i + 1, "no me te se")) {
            return;
        }
        let b = self.x.f[a..i].iter().map(|f| f.txt.to_lowercase()).collect::<Vec<_>>().join(" ");
        self.pon(true, a, i, PATRON_GRAMATICA, "Con la palabra negativa detrás, el verbo lleva «no».", &[&format!("no {b}")]);
    }

    /// «Mi hermano, vive en Madrid», «habló de, cine», «dijo varias veces, que», «y encima, se enfadó», «compré: arroz».
    fn comas(&self, i: usize) {
        let j = i + 1;
        let fin = (i..self.x.f.len()).find(|k| matches!(self.t(*k), "." | "?" | "!" | "…" | ";")).unwrap_or(self.x.f.len());
        let coma = |k: usize| self.t(k) == ",";
        let baja = |k: usize| self.x.f.get(k).is_some_and(|f| f.palabra() && !empieza_mayuscula(&f.txt) && f.sep);
        let quita = |b: usize| self.pon(false, i, b, COMA, match () {
            _ if b == j + 1 && self.t(j) == ":" => "Ahí no van dos puntos: nada anuncia lo que sigue.",
            _ => "Ahí no va coma: separa lo que va unido.",
        }, &[self.t(i)]);
        // Entre el sujeto y su verbo.
        if (i == 0 || matches!(self.t(i - 1), "." | "!" | "?" | "…" | ";")) && self.determinante(i).is_some() && let Some(s) = self.sujeto(i) && coma(s.fin) && self.es_verbo(s.fin + 1) && baja(s.fin + 1)
            && !en(&s.nucleo, TIEMPO) && !en(&s.nucleo, "caso verdad cosa vez tema pregunta consejo") && !self.lema(s.fin + 1, DICE) && !(s.fin + 1..fin).any(|k| coma(k)) && !(i..s.fin).any(|k| coma(k))
            && self.verbos(s.fin + 1).iter().any(|v| v.modo == 'I' && v.persona == '3' && v.numero == s.numero) && !self.es(s.fin + 1, "como sobre para entre") && !(i..s.fin).any(|k| self.es_infinitivo(k))
        {
            let k = s.fin - 1;
            self.pon(true, k, s.fin + 1, COMA, "Entre el sujeto y su verbo no va coma.", &[&self.x.f[k].txt.clone()]);
        }
        // «Los que llegaron tarde, no entraron».
        if (i == 0 || matches!(self.t(i - 1), "." | "!" | "?" | "…")) && self.es(i, "los las") && self.es(j, "que") && let Some(c) = (j..fin).find(|k| coma(*k)) && baja(c + 1) && !(c + 1..fin).any(coma) && c < i + 9 {
            let v = c + 1 + usize::from(self.es(c + 1, "no"));
            let primero = (j..c).any(|k| self.es_verbo(k) && self.verbos(k).iter().any(|v| v.numero == 'P'));
            if primero && self.es_verbo(v) && self.verbos(v).iter().all(|v| v.persona == '3' && v.numero == 'P') {
                self.pon(false, c - 1, c + 1, COMA, "Entre el sujeto y su verbo no va coma.", &[&self.x.f[c - 1].txt.clone()]);
            }
        }
        if coma(j) && baja(j + 1) && (self.x.llana(i) || i == 0) {
            let otra = (j + 1..fin).any(coma);
            // «Habló de, cine y política».
            if i > 0 && !otra && self.es(i, "de con en por sin desde hacia") && self.x.palabra(i - 1) && !self.es(i - 1, "por de el la") && !self.es(j + 1, "para por con sin y o ni en de desde hasta contra entre sobre a no etc") && !self.es_verbo(j + 1) {
                quita(j + 1);
            }
            // «Dijo varias veces, que lo quería».
            if self.es(j + 1, "que") && !otra && !self.es(i, "tan tanto tal así más") && !(0..i).any(|k| self.es(k, "tan tanto tanta tantos tantas tal tales más menos no")) {
                let v = (i.saturating_sub(3)..=i).rev().take_while(|k| self.x.palabra(*k)).find(|k| self.lema(*k, DICE) && self.verbos(*k).iter().any(|v| v.modo == 'I' && v.tiempo == 'S') || *k == i && (self.es(*k, "creo pienso opino") || i > 0 && self.es(*k, "digo") && self.x.palabra(i - 1)));
                // «Eso es lo que dice, que llega tarde»: ahí repite; «digo yo, que» es un aparte.
                if v.is_some_and(|v| (v + 1..=i).all(|k| !self.es(k, "que quien a de lo la los las el yo un una mi su tu eso esto algo mismo sí no")) && !(v > 0 && self.t(v - 1) == ",") && !(0..v).rev().take_while(|k| self.x.palabra(*k)).any(|k| self.es(k, "que qué eso esto como según"))) {
                    quita(j + 1);
                }
            }
        }
        // «Y encima, se enfadó»: el inciso se abre y se cierra.
        if self.es(i, "encima además incluso sobre") && coma(j) && i > 1 && self.es(i - 1, "y e pero") && !self.es(j + 1, "con de en por para si cuando a sin") && self.x.palabra(i - 2) && self.es(i, "encima además") {
            let y = self.x.f[i - 1].txt.clone();
            self.pon(false, i - 1, i, COMA, "El inciso va entre dos comas: falta la primera.", &[&format!("{y},")]);
        }
        // «Compré: arroz, leche y pan», «habló de: cine».
        if self.t(j) == ":" && baja(j + 1) && (self.x.llana(i) || i == 0) && self.x.f[j].ini == self.x.f[i].fin {
            let lista = (j + 1..fin).any(|k| coma(k) || self.es(k, "y o"));
            let verbo = self.es_verbo(i) && !self.es_verbo(j + 1) && !(0..i).any(|k| self.es(k, "que qué")) && self.lema(i, "comprar necesitar incluir vender contener visitar querer traer llevar tener ofrecer comer hay");
            if lista && (verbo || i > 0 && self.es(i, "de con en por para") && self.x.palabra(i - 1) && !self.es(i - 1, "ejemplo")) {
                quita(j + 1);
            }
        }
        // «El presidente dijo que “me preocupa la corrupción”».
        if self.es(i, "que") && i > 0 && self.lema(i - 1, "decir afirmar asegurar declarar señalar responder comunicar añadir explicar") && matches!(self.t(j), "«" | "“" | "\"") {
            let k = (j + 1..self.x.f.len().min(j + 5)).find(|k| self.es_verbo(*k));
            let yo = self.es(j + 1, "me mi yo mis") || self.es(j + 1, "no") && self.es(j + 2, "me") || k.is_some_and(|k| self.verbos(k).iter().all(|v| v.persona == '1' && v.numero == 'S'));
            // «Dijo que «no me preocupa» era su frase favorita»: lo citado es el sujeto.
            let cierra = (j + 1..self.x.f.len()).find(|k| matches!(self.t(*k), "»" | "”" | "\""));
            if yo && !cierra.is_some_and(|c| self.es_verbo(c + 1)) {
                let c = &self.x.f[j + 1].txt;
                let c: String = c.chars().next().map(|x| x.to_uppercase().collect::<String>()).unwrap_or_default() + &c.chars().skip(1).collect::<String>();
                let b = format!("{}: {}{c}", self.x.f[i - 1].txt, self.x.f[j].txt);
                self.pon(true, i - 1, j + 2, PATRON_GRAMATICA, "Con «que» delante no se cita en primera persona: o dos puntos y la cita, o se cuenta.", &[&b]);
            }
        }
    }

    /// «Me gusta el Español», «en Inglés».
    fn idioma(&self, i: usize) {
        if i == 0 || !self.es(i, "español inglés francés alemán italiano portugués catalán gallego euskera latín ruso chino japonés árabe castellano") || !self.x.f[i].txt.chars().nth(1).is_some_and(char::is_lowercase) || !empieza_mayuscula(&self.x.f[i].txt) {
            return;
        }
        let otra = |k: usize| self.x.f.get(k).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt));
        let sabe = self.es(i - 1, "en hablar hablo habla hablan hablas aprender aprendo estudiar estudio estudia traducir sé sabe saber");
        let se_habla = (0..self.x.f.len()).any(|k| self.lema(k, "hablar escribir traducir aprender estudiar gustar enseñar entender pronunciar") || self.es(k, "idioma idiomas lengua lenguas"));
        // «Trabaja en CNN en Español» es un nombre; «le pasó el balón al Chino», un mote.
        if otra(i + 1) || otra(i - 1) || i > 1 && otra(i - 2) || !(sabe || self.es(i - 1, "el") && se_habla && self.x.acaba(i + 1)) {
            return;
        }
        let w = self.t(i).to_string();
        self.x.pon(&mut self.o.borrow_mut(), i, i + 1, MAYUSCULA_SOBRA, "Las lenguas se escriben con minúscula.", &[&w]);
        // La propuesta es justo la minúscula.
        if let Some(h) = self.o.borrow_mut().last_mut() {
            h.propuestas = vec![w];
        }
    }
}

fn empieza(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |x| x.to_uppercase().chain(c).collect())
}
