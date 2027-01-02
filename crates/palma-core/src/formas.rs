//! Palabras y expresiones con una forma recomendada: faltas que existen de tanto escribirse, voces de otras lenguas que ya tienen forma
//! española y lugares que tienen nombre en español. Las listas, los mensajes y los ejemplos son propios; la norma es la de la Academia y la
//! que recomienda la Fundéu.
//!
//! En cada línea, lo que se escribe y, tras `>`, lo que se propone: las formas separadas por comas van emparejadas y la barra separa dos
//! propuestas para la misma. Si las dos son iguales, es que ahí no hay nada que corregir aunque otra regla lo crea.
use crate::avisos::*;
use crate::letras::{como, empieza_mayuscula, es_sigla};
use crate::lexico::{Lexico, Origen};
use crate::reglas::{Frase, Hallazgo, en};
use crate::texto::Tipo;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Faltas: nadie las da por buenas.
const FALTAS: &str = "
un addendum, el addendum > una adenda, la adenda
addenda, addendum, addendas > adenda, adenda, adendas
adductor, adductores > aductor, aductores
aparthotel, aparthoteles > apartotel, apartoteles
auto-stop > autostop
autoatribuirse, autoatribuye, autoatribuyen, autoatribuyó > atribuirse, atribuye, atribuyen, atribuyó
autosuicidio, autosuicidios, autosuicidarse, autosuicidó > suicidio, suicidios, suicidarse, suicidó
buardilla, buardillas > buhardilla, buhardillas
copi-pegar > copipegar
cardio-respiratorio, cardio-respiratoria, cardio-respiratorios, cardio-respiratorias > cardiorrespiratorio, cardiorrespiratoria, cardiorrespiratorios, cardiorrespiratorias
chiíta, chiítas, sunníta, sunnítas > chiita, chiitas, sunita, sunitas
coalicionarse, coalicionaron, coalicionado, coalicionados > coligarse, coligaron, coligado, coligados
compra-venta, compra-ventas > compraventa, compraventas
contricción > contrición
cónyugue, cónyugues > cónyuge, cónyuges
daikiri, daikiris > daiquiri, daiquiris
decathlón, pentathlón, pentathlon, heptathlón, heptathlon, triathlón, triathlon, biathlón, biathlon > decatlón, pentatlón, pentatlón, heptatlón, heptatlón, triatlón, triatlón, biatlón, biatlón
devo, deves, deve, devemos, deven, devía, devían, devia, devian, devería, deverías, deverían, deveríamos, deveria, deverias, deverian, deveriamos, devido, devida, devidos, devidas > debo, debes, debe, debemos, deben, debía, debían, debía, debían, debería, deberías, deberían, deberíamos, debería, deberías, deberían, deberíamos, debido, debida, debidos, debidas
denosta, denostan, denoste, denosten > denuesta, denuestan, denueste, denuesten
desaucio, desaucios, deshaucio, deshaucios > desahucio, desahucios, desahucio, desahucios
desaveniencia, desaveniencias > desavenencia, desavenencias
desestimiento, desestimientos > desistimiento, desistimientos
disgresión, disgresiones, disgresion > digresión, digresiones, digresión
edaísmo, ageísmo > edadismo, edadismo
electroshock, electroshocks, electrochoc > electrochoque, electrochoques, electrochoque
emprendurismo, emprendedurismo > emprendimiento, emprendimiento
estadío, estadíos > estadio, estadios
espúreo, espúrea, espúreos, espúreas > espurio, espuria, espurios, espurias
fraticida, fraticidas, fatricida, fatricidas, fraticidio > fratricida, fratricidas, fratricida, fratricidas, fratricidio
gas-oil > gasoil
geotermal, geotermales > geotérmica/geotérmico, geotérmicas/geotérmicos
idea-fuerza, ideas-fuerza, hombre-rana, hombres-rana, coche-bomba, coches-bomba, buque-escuela, buques-escuela, niño-prodigio, palabra-clave, palabras-clave, fecha-límite, hora-punta, horas-punta, ciudad-dormitorio, ciudades-dormitorio, perro-guía, perros-guía, primo-hermano, primos-hermanos, lista-cremallera > idea fuerza, ideas fuerza, hombre rana, hombres rana, coche bomba, coches bomba, buque escuela, buques escuela, niño prodigio, palabra clave, palabras clave, fecha límite, hora punta, horas punta, ciudad dormitorio, ciudades dormitorio, perro guía, perros guía, primo hermano, primos hermanos, lista cremallera
impasividad > impasibilidad/pasividad
incapié > hincapié
inflacción > inflación
ingerencia, ingerencias > injerencia, injerencias
intérvalo, intérvalos > intervalo, intervalos
kilate, kilates > quilate, quilates
maremotriz, maremotrices > mareomotriz, mareomotrices
masectomía, masectomías > mastectomía, mastectomías
muyaidín, muyaidines, mujahidín, mujahidines, muyahedin > muyahidín, muyahidines, muyahidín, muyahidines, muyahidín
ni-ni, ni-nis > nini, ninis
objección, objecciones > objeción, objeciones
périto, péritos > perito, peritos
poliomelitis, polimielitis > poliomielitis, poliomielitis
priísmo, priísta, priístas > priismo, priista, priistas
pro-activo, pro-activa, pro-activos, pro-activas > proactivo, proactiva, proactivos, proactivas
provinente, provinentes, proviniente, provinientes > proveniente, provenientes, proveniente, provenientes
quitanieve > quitanieves
rifi-rafe, rifi-rafes > rifirrafe, rifirrafes
saharahui, saharahuis > saharaui, saharauis
señaléctica, señaléctico, señalítica > señalética, señalético, señalética
sujección, sujecciones > sujeción, sujeciones
tetrabrick, tetrabricks > tetrabrik, tetrabriks
ultimata, memoranda, referenda, curricula, currícula > ultimátums, memorandos, referendos, currículos, currículos
viertió, viertieron, viertiendo, viertiera > vertió, vertieron, vertiendo, vertiera
zig-zag, zig-zags, tic-tac > zigzag, zigzags, tictac
harpillera, harpilleras > arpillera, arpilleras
asín, asina > así, así
bols, boul, bouls > boles, bol, boles
bulevard, bulevards, boulevard, boulevards > bulevar, bulevares, bulevar, bulevares
zebra, zebras > cebra, cebras
celandés, celandesa, celandeses, celandesas > neozelandés, neozelandesa, neozelandeses, neozelandesas
comicio > comicios
corpora > corpus
correo-e, correos-e > correo electrónico, correos electrónicos
debú, debús > debut, debuts
dentrífrico, dentrífico, dentífrico, dentrificos, dentríficos > dentífrico, dentífrico, dentífrico, dentífricos, dentífricos
diábetes, diabetis > diabetes, diabetes
disconfort > incomodidad/molestia/malestar
disque > dizque
elije, elijes, elijen, elijimos, elijió, elijieron, elijido, elijida, elijir > elige, eliges, eligen, elegimos, eligió, eligieron, elegido, elegida, elegir
eruto, erupto, erutos, eruptos > eructo, eructo, eructos, eructos
spaguetti, spaguettis, spagueti, spaguetis, espaguetti, espaguettis > espaguetis, espaguetis, espagueti, espaguetis, espagueti, espaguetis
espécimenes, especimenes > especímenes, especímenes
espectación > expectación
espectativa, espectativas > expectativa, expectativas
etáreo, etárea, etáreos, etáreas > etario, etaria, etarios, etarias
femenidad, femeneidad > feminidad, feminidad
fluí, fluís, huí, huís > flui, fluis, hui, huis
fregasuelos > friegasuelos
glamouroso, glamourosa, glamourosos, glamourosas > glamuroso, glamurosa, glamurosos, glamurosas
guión, truhán, ión, muón > guion, truhan, ion, muon
ostia, ostias > hostia, hostias
ibídem, ibíd > ibidem, ibid
idiosincracia, ideosincrasia, ideosincracia, indiosincrasia, indiosincracia > idiosincrasia, idiosincrasia, idiosincrasia, idiosincrasia, idiosincrasia
innocuo, innocua, innocuos, innocuas > inocuo, inocua, inocuos, inocuas
kayac, kayacs, cayak, cayaks, cayac > kayak, kayaks, kayak, kayaks, kayak
kebap, kebaps > kebab, kebabs
marijuana > marihuana
mayamero, mayamera, mayameros, mayameras > miamense, miamense, miamenses, miamenses
miembra, miembras > miembro, miembros
dosmil, tresmil, cuatromil, cincomil, seismil, sietemil, ochomil, nuevemil, diezmil > dos mil, tres mil, cuatro mil, cinco mil, seis mil, siete mil, ocho mil, nueve mil, diez mil
murciégalo, murciégalos > murciélago, murciélagos
otubre, setienbre > octubre, septiembre
pai-pai > paipái
papases, mamases, sofases, cafeses, pieses > papás, mamás, sofás, cafés, pies
pivón, pivones > pibón, pibones
pupurri, pupurrí, popurri, popurris > popurrí, popurrí, popurrí, popurrís
predecido, predecida, predecidos, predecidas > predicho, predicha, predichos, predichas
privacía > privacidad
depronto > de pronto
qatarí, qataríes > catarí, cataríes
reinicializar, reinicializa, reinicializó, reinicializado, reinicializando > reiniciar, reinicia, reinició, reiniciado, reiniciando
séniors, júniors > séniores, júniores
semos > somos
sinpa, sinpas > simpa, simpas
subrealismo, subrealista, subrealistas, surealismo, surealista > surrealismo, surrealista, surrealistas, surrealismo, surrealista
toballa, toballas > toalla, toallas
vagamundo, vagamunda, vagamundos, vagamundas > vagabundo, vagabunda, vagabundos, vagabundas
ventiuno, ventiuna, ventiún, ventidós, ventitrés, venticuatro, venticinco, ventiséis, ventisiete, ventiocho, ventinueve > veintiuno, veintiuna, veintiún, veintidós, veintitrés, veinticuatro, veinticinco, veintiséis, veintisiete, veintiocho, veintinueve
yidish, yídish > yidis, yidis
yudoka, yudokas, judoka, judokas > yudoca/judoca, yudocas/judocas, judoca, judocas
quórum, quórums, quorum > cuórum, cuórums, cuórum
docientos, docientas, trecientos, trecientas, cuatrocientes, cienes > doscientos, doscientas, trescientos, trescientas, cuatrocientos, cientos
alante > adelante
ai > ahí
almóndiga, almóndigas > albóndiga, albóndigas
álbums, albums > álbumes, álbumes
antiayer, antiyer, antier > anteayer, anteayer, anteayer
estáte > estate
atiénete, atiénese > atente, atiene
aprete, apretes, apreten, apreta, apretan, apretas, apreto > apriete/aprieta, aprietes, aprieten, aprieta, aprietan, aprietas, aprieto
forzo, forzas, forzan, forze, forzen > fuerzo, fuerzas, fuerzan, fuerce, fuercen
frego, frega, fregan, fregue, freguen > friego, friega, friegan, friegue, frieguen
convezco, convezca, convezcan, convezcas > convenzo, convenza, convenzan, convenzas
agusto > a gusto
através > a través
contrimás, contimás, cuantimás > cuanto más, cuanto más, cuanto más
geráneo, geráneos > geranio, geranios
flamable, flamables > inflamable, inflamables
cocreta, cocretas > croqueta, croquetas
thailandés, thailandesa, tahilandés, tahilandesa, thailandeses > tailandés, tailandesa, tailandés, tailandesa, tailandeses
lyonés, lyonesa > lionés, lionesa
aymara, aymaras > aimara, aimaras
estudianta, estudiantas > estudiante, estudiantes
testiga, testigas > testigo, testigos
todes, niñes, chiques, amigues, hijes, compañeres, alumnes > todos, niños, chicos, amigos, hijos, compañeros, alumnos
badmington > bádminton
aperturar, aperturando, aperturado, aperturada, aperturados, aperturadas > abrir, abriendo, abierto, abierta, abiertos, abiertas
aperturó, aperturaron, aperturaba, aperturaban, aperturará, aperturarán, aperturaría, aperturen, aperturan, aperturamos, aperturé, aperture > abrió, abrieron, abría, abrían, abrirá, abrirán, abriría, abran, abren, abrimos, abrí, abra
á > a
güevo, güevos > huevo, huevos
yelo, yelos > hielo, hielos
andases > andas
antigüísimo, antigüísima, antigüísimos, antigüísimas > antiquísimo, antiquísima, antiquísimos, antiquísimas
agriísimo, agriísima > agrísimo, agrísima
aligator, aligators > aligátor, aligátores
ali-oli, all-i-oli > alioli, alioli
régimenes > regímenes
erutar, eruta, erutó, erutan, erutaba, erutando, erutado > eructar, eructa, eructó, eructan, eructaba, eructando, eructado
revindicar, revindica, revindican, revindicó, revindicaron, revindicaba, revindicaban, revindicando, revindicado, revindicada, revindicación, revindicaciones, revindicamos, revindico > reivindicar, reivindica, reivindican, reivindicó, reivindicaron, reivindicaba, reivindicaban, reivindicando, reivindicado, reivindicada, reivindicación, reivindicaciones, reivindicamos, reivindico
reevaluar, reevalúa, reevalúan, reevaluó, reevaluaron, reevaluando, reevaluado, reevaluada, reevaluados, reevaluadas, reevaluación, reevaluamos, reevalúe > revaluar, revalúa, revalúan, revaluó, revaluaron, revaluando, revaluado, revaluada, revaluados, revaluadas, revaluación, revaluamos, revalúe
";

/// Faltas que cambian la raíz: lo que se escribe al principio y lo que va en su lugar. Solo si lo que sale existe.
const RAICES: &[(&str, &str)] = &[
    ("arrasc", "rasc"),
    ("erupt", "eruct"),
    ("erut", "eruct"),
    ("revindic", "reivindic"),
    ("reevalu", "revalu"),
    ("reestabl", "restabl"),
    ("reenplaz", "reemplaz"),
    ("cyber", "ciber"),
    ("transplant", "trasplant"),
    ("legitimiz", "legitim"),
    ("legitimic", "legitim"),
    ("ilegitimiz", "ilegitim"),
    ("encrisp", "crisp"),
    ("exhuber", "exuber"),
    ("exhorbit", "exorbit"),
    ("infling", "inflig"),
    ("inflinj", "inflij"),
    ("virti", "verti"),
    ("vertir", "verter"),
];

/// Voces de otras lenguas con una forma española asentada. En cursiva o entre comillas valen como extranjerismos, y ahí se callan.
const CRUDAS: &str = "
baffle, baffles > bafle, bafles
ballottage, ballotage, balottage, balotage > balotaje, balotaje, balotaje, balotaje
boomerang, boomerangs > búmeran/bumerán, búmeranes/bumeranes
boycott, boycotts, boycot > boicot, boicots, boicot
broccoli > brócoli
broker, brokers > bróker, brókeres
bulldozer, bulldozers > buldócer, buldóceres
bungalow, bungalows > bungaló, bungalós
capot > capó
chauvinista, chauvinistas, chauvinismo > chovinista, chovinistas, chovinismo
confetti > confeti
corner, corners, córners > córner, córneres, córneres
crochet > croché
derby, derbys, derbies > derbi, derbis, derbis
dossier, dossiers, dossieres > dosier, dosieres, dosieres
doping > dopaje
euribor > euríbor
alzheimer > alzhéimer
foulard, foulards > fular, fulares
garage, garages > garaje, garajes
gangster, gangsters, gángster, gángsters > gánster, gánsteres, gánster, gánsteres
geyser, geysers > géiser, géiseres
ghetto, ghettos > gueto, guetos
gymkhana, gymkhanas, gymkana, gymkanas, gincana, gincanas, ginkana, ginkanas > yincana, yincanas, yincana, yincanas, yincana, yincanas, yincana, yincanas
jerseys > jerséis
jihad, jihadista, jihadistas, jihadismo > yihad, yihadista, yihadistas, yihadismo
kiosko, kioskos > quiosco, quioscos
ossobuco, ossobucos > osobuco, osobucos
parquet, parquets > parqué, parqués
penalty, penaltys, penalties > penalti, penaltis, penaltis
pudding, puddings > pudin/budín, pudines/budines
puzzle, puzzles > puzle, puzles
scanner, scanners > escáner, escáneres
slogan, slogans > eslogan, eslóganes
sommelier, sommeliers > sumiller, sumilleres
soufflé, soufflés > suflé, suflés
spaghetti, spaghettis > espaguetis, espaguetis
stress > estrés
swastika, swastikas, svástica, svásticas > esvástica, esvásticas, esvástica, esvásticas
watio, watios > vatio, vatios
quark, quarks > cuark, cuarks
quásar, quasar, quásars, quasars > cuásar, cuásar, cuásares, cuásares
";

/// Lo mismo, pero con la forma española menos asentada o con otro sentido posible: solo se sugiere.
const CRUDAS_DUDOSAS: &str = "
cheddar > chédar
chopped > chóped
container, containers > contenedor, contenedores
crawl > crol
cutter, cutters > cúter, cúteres
foto-finish > foto de llegada
freaky, freakies > friki, frikis
gays > gais
groggy > grogui
masters > másteres
offset > ófset
paddle > pádel
rally, rallys, rallies > rali, ralis, ralis
scooter, scooters > escúter, escúteres
selfie, selfies > selfi, selfis
sexy, sexys > sexi, sexis
snorkel > esnórquel
spray, sprays > espray, espráis
sprint, sprints > esprint, esprints
stand, stands > estand, estands
volt, volts, ampere, amperes > voltio, voltios, amperio, amperios
dandy, dandys, dandies > dandi, dandis, dandis
harpa, harpas, harpía, harpías, harmonía, harmonioso > arpa, arpas, arpía, arpías, armonía, armonioso
champagne > champán
shampoo > champú
croissant, croissants > cruasán, cruasanes
croupier, croupiers > crupier, crupieres
smoking, smokings > esmoquin, esmóquines
snob, snobs > esnob, esnobs
spoiler, spoilers > espóiler, espóileres
standard, standards > estándar, estándares
status > estatus
striptease, stripteases > estriptis, estriptis
ferry, ferrys, ferries > ferri, ferris, ferris
beige > beis
bistrot, bistrots > bistró, bistrós
bonsay, bonsays > bonsái, bonsáis
brandy, brandys > brandi, brandis
auditórium, auditóriums > auditorio, auditorios
biquini, biquinis > bikini, bikinis
cocktail, cocktails > cóctel, cócteles
restorán, restoranes > restaurante, restaurantes
desconforme, desconformes > disconforme, disconformes
pretensioso, pretensiosa > pretencioso, pretenciosa
zombie, zombies > zombi, zombis
zapping > zapeo
esprays > espráis
autostop > autoestop
";

/// Expresiones enteras.
const EXPRESIONES: &str = "
durante que > mientras
desde hace que > desde que
independientemente que > independientemente de que
parqué > parqué
a cappella > a capela
a capella > a capela
a espera de > a la espera de
a la alza > al alza
bajo el punto de mira > en el punto de mira
boca a oreja > boca a boca
cardio respiratorio > cardiorrespiratorio
cardio respiratoria > cardiorrespiratoria
centro chut > centrochut
con motivo a > con motivo de
con motivo al > con motivo del
corpore in sepulto > corpore insepulto
de corpore insepulto > corpore insepulto
de ipso facto > ipso facto
de viento en popa > viento en popa
electrón voltio > electronvoltio
en vía de extinción > en vías de extinción
en vía de desarrollo > en vías de desarrollo
en vía de solución > en vías de solución
en vía de recuperación > en vías de recuperación
en vía de ser > en vías de ser
entre un y otro > entre uno y otro
foto finish > foto de llegada
gas oil > gasoil
horas puntas > horas punta
tecnologías puntas > tecnologías punta
informe calígrafo > informe caligráfico
informes calígrafos > informes caligráficos
prueba calígrafa > prueba caligráfica
pruebas calígrafas > pruebas caligráficas
kilómetros hora > kilómetros por hora
las miles de > los miles de
las millones de > los millones de
unas miles de > unos miles de
unas millones de > unos millones de
los pro y los contra > los pros y los contras
malos entendidos > malentendidos
modus operandis > modus operandi
mutatis mutandi > mutatis mutandis
mutatis mutantis > mutatis mutandis
más óptimo > óptimo/mejor
más óptima > óptima/mejor
más óptimos > óptimos/mejores
más óptimas > óptimas/mejores
muy óptimo > óptimo/muy bueno
muy óptima > óptima/muy buena
pecata minuta > peccata minuta
peor perjudicado > más perjudicado
peor perjudicada > más perjudicada
peor perjudicados > más perjudicados
peor perjudicadas > más perjudicadas
pese que > pese a que
pro activo > proactivo
pro activa > proactiva
recensión económica > recesión económica
rifi rafe > rifirrafe
stricto senso > stricto sensu
strictu sensu > stricto sensu
strictu senso > stricto sensu
un punto y final > un punto final
el punto y final > el punto final
urbi et orbe > urbi et orbi
veni vidi vinci > veni vidi vici
vox populi > vox populi
vox pópuli > vox populi
voz populi > vox populi
voz pópuli > vox populi
zig zag > zigzag
a boleo > a voleo
si a caso > si acaso
por si a caso > por si acaso
de sobremanera > sobremanera
en sobremanera > sobremanera
a sottovoce > sottovoce
castaño a oscuro > castaño oscuro
en loor de multitud > en olor de multitud
en loor de multitudes > en olor de multitudes
ad honores > ad honorem
ad honórem > ad honorem
ad infinítum > ad infinitum
ad líbitum > ad libitum
ad náuseam > ad nauseam
ad látere > a latere
ad latere > a latere
a voz de pronto > a bote pronto
a costas de > a costa de
a costas del > a costa del
dizque que > dizque
la en hora buena > la enhorabuena
estado del arte > estado de la cuestión
groso modo > grosso modo
por motu proprio > motu proprio
por motu propio > motu proprio
en virtud a > en virtud de
a virtud de > en virtud de
tour operador > turoperador
tour operadores > turoperadores
bis a bis > vis a vis
cha cha chá > chachachá
cha cha cha > chachachá
auto servicio > autoservicio
a la que vengas > cuando vengas
";

/// Expresiones que alguna vez están bien.
const EXPRESIONES_DUDOSAS: &str = "
día de antes > día antes
kilovatio por hora > kilovatio hora
kilovatios por hora > kilovatios hora
niños prodigios > niños prodigio
globos sondas > globos sonda
en seguida > enseguida
entre tanto > entretanto
contra reloj > contrarreloj
a posta > aposta
tan es así que > tanto es así que
en hora buena > enhorabuena
hacia adelante > hacia delante
tiquis miquis > tiquismiquis
mal educado > maleducado
mal educada > maleducada
mal educados > maleducados
mal educadas > maleducadas
";

/// Anglicismos y otras voces corrientes con equivalente español. La regla viene apagada.
const EXTRANJERAS: &str = "
el password, un password, del password, al password > la contraseña, una contraseña, de la contraseña, a la contraseña
el marketing, del marketing, al marketing > la mercadotecnia, de la mercadotecnia, a la mercadotecnia
el display, un display > la pantalla, una pantalla
el hobby, un hobby > la afición, una afición
el remake, un remake > la nueva versión, una nueva versión
el checklist, un checklist > la lista de verificación, una lista de verificación
la newsletter, una newsletter > el boletín, un boletín
la checklist, una checklist > la lista de verificación, una lista de verificación
backstage > bastidores
best seller, best sellers > superventas, superventas
best-seller, best-sellers > superventas, superventas
big data > macrodatos
blockbuster, blockbusters > éxito de taquilla, éxitos de taquilla
blooper, bloopers > pifia, pifias
bonus track > tema extra
box office > taquilla
bullying > acoso escolar
business class > clase preferente
call center > centro de llamadas
car sharing > vehículo compartido
carpooling > vehículo compartido
cash flow > flujo de caja
celebrity, celebrities > famoso, famosos
check in > registro/facturación
check-in > registro/facturación
check out > salida
check-out > salida
checklist, checklists > lista de verificación, listas de verificación
cheerleader, cheerleaders > animadora, animadoras
community manager > responsable de comunidad
contactless > sin contacto
crowdfunding > micromecenazgo
customizar, customizado, customizada, customizados, customizadas > personalizar, personalizado, personalizada, personalizados, personalizadas
display, displays > pantalla, pantallas
e-commerce > comercio electrónico
expertise > experiencia/pericia
fair play > juego limpio
fake news > noticias falsas
fast food > comida rápida
feedback > respuesta/comentarios
fracking > fracturación hidráulica
freelance, freelances > autónomo, autónomos
hacker, hackers > pirata informático, piratas informáticos
headhunter, headhunters > cazatalentos, cazatalentos
highlight, highlights > lo más destacado, lo más destacado
hoax > bulo
hobby, hobbies, hobbys > afición, aficiones, aficiones
hub, hubs > centro de operaciones, centros de operaciones
impeachment > proceso de destitución
influencer, influencers > influente, influentes
joint venture > empresa conjunta
know-how > saber hacer
know how > saber hacer
leasing > arrendamiento con opción de compra
lifting > estiramiento facial
lobby, lobbies, lobbys > grupo de presión, grupos de presión, grupos de presión
making of > cómo se hizo
malware > programa maligno
marketing > mercadotecnia/márquetin
mass media > medios de comunicación
meeting, meetings > reunión, reuniones
minijob, minijobs > miniempleo, miniempleos
mobbing > acoso laboral
newsletter, newsletters > boletín, boletines
online > en línea
pack, packs > paquete/lote, paquetes/lotes
password, passwords > contraseña, contraseñas
paywall > muro de pago
piercing, piercings > pirsin, pírsines
planning > planificación
play-off, play-offs, playoff, playoffs > eliminatoria, eliminatorias, eliminatoria, eliminatorias
prime time > horario de máxima audiencia
ranking, rankings > clasificación, clasificaciones
reality show > programa de telerrealidad
remake, remakes > nueva versión, nuevas versiones
renting > alquiler
resort, resorts > complejo turístico, complejos turísticos
roaming > itinerancia
runner, runners > corredor, corredores
running > correr
self service > autoservicio
self-service > autoservicio
sex symbol > símbolo sexual
shopping > compras
slide, slides > diapositiva, diapositivas
smartphone, smartphones > teléfono inteligente, teléfonos inteligentes
smartwatch > reloj inteligente
spin off > serie derivada/empresa derivada
spin-off > serie derivada/empresa derivada
spoiler, spoilers > destripe, destripes
sponsor, sponsors > patrocinador, patrocinadores
staff > personal/plantilla
stand by > espera
stand-by > espera
stock, stocks > existencias, existencias
stock options > opciones sobre acciones
streaming > emisión en directo/emisión en continuo
tablet, tablets > tableta, tabletas
think tank > laboratorio de ideas
ticket, tickets > tique/entrada, tiques/entradas
top ten > los diez mejores
trending topic > tendencia
webinar, webinars > seminario web, seminarios web
workshop, workshops > taller, talleres
";

/// Lugares con nombre español. Van con mayúscula.
const LUGARES: &str = "
Abidjan > Abiyán
Abkhazia > Abjasia
Abuja > Abuya
Accra > Acra
Addis Abeba > Adís Abeba
Addis Ababa > Adís Abeba
Alexandretta > Alejandreta
Antwerpen > Amberes
Ashgabat > Asjabad
Assisi > Asís
Auvergne > Auvernia
Avignon > Aviñón
Bahrain > Baréin
Bahrein > Baréin
Bahréin > Baréin
Basel > Basilea
Basra > Basora
Beijing > Pekín
Bordeaux > Burdeos
Botswana > Botsuana
Bourgogne > Borgoña
British Columbia > Columbia Británica
Brugge > Brujas
Cambodia > Camboya
Cape Town > Ciudad del Cabo
Capetown > Ciudad del Cabo
Carcassonne > Carcasona
Chechnya > Chechenia
Cherbourg > Cherburgo
Cologne > Colonia
Köln > Colonia
Copenhagen > Copenhague
Cornwall > Cornualles
Corse > Córcega
Curaçao > Curazao
Dagestan > Daguestán
Djibouti > Yibuti
Dordogne > Dordoña
Dresden > Dresde
Edinburgh > Edimburgo
Fidji > Fiyi
Fiji > Fiyi
Firenze > Florencia
Frankfurt > Fráncfort
Genève > Ginebra
Gent > Gante
Groningen > Groninga
Göteborg > Gotemburgo
Gujarat > Guyarat
Hawaii > Hawái
Hebrides > Hébridas
Ingushetia > Ingusetia
Izmir > Esmirna
Jakarta > Yakarta
Kashmir > Cachemira
Kharkov > Járkov
Khartum > Jartum
Khartoum > Jartum
Kherson > Jersón
Kinshasa > Kinsasa
Kraków > Cracovia
Kyoto > Kioto
La Rochelle > La Rochela
Lausanne > Lausana
Le Havre > El Havre
Lesotho > Lesoto
Leuven > Lovaina
Louvain > Lovaina
Liège > Lieja
Ljubljana > Liubliana
Lorraine > Lorena
Louisiana > Luisiana
Mainz > Maguncia
Marseille > Marsella
Messina > Mesina
Milano > Milán
Missouri > Misuri
Moldova > Moldavia
Munich > Múnich
München > Múnich
Napoli > Nápoles
New England > Nueva Inglaterra
New Jersey > Nueva Jersey
New Mexico > Nuevo México
New Orleans > Nueva Orleans
New York > Nueva York
Nice > Niza
Nijmegen > Nimega
North Carolina > Carolina del Norte
South Carolina > Carolina del Sur
North Dakota > Dakota del Norte
South Dakota > Dakota del Sur
Nouakchott > Nuakchot
Nîmes > Nimes
Oostende > Ostende
Ossetia > Osetia
Ouagadougou > Uagadugú
Padova > Padua
Paquistán > Pakistán
Pennsylvania > Pensilvania
Perpignan > Perpiñán
Philadelphia > Filadelfia
Piemonte > Piamonte
Pyongyang > Pionyang
Qatar > Catar
Québec > Quebec
Ravenna > Rávena
Regensburg > Ratisbona
Reykjavik > Reikiavik
Rhône > Ródano
Rio de Janeiro > Río de Janeiro
Rouen > Ruan
Roussillon > Rosellón
Saarland > Sarre
Sakhalin > Sajalín
Salzburg > Salzburgo
Schenguen > Schengen
Strasbourg > Estrasburgo
Taiwan > Taiwán
Tashkent > Taskent
Tbilisi > Tiflis
Tblisi > Tiflis
Thüringen > Turingia
Tokyo > Tokio
Torino > Turín
Toulon > Tolón
Trier > Tréveris
Tübingen > Tubinga
Venezia > Venecia
Versailles > Versalles
Vilnius > Vilna
Wrocław > Breslavia
Yangtze > Yangtsé
Zeeland > Zelanda
Zimbabwe > Zimbabue
Zurich > Zúrich
Zürich > Zúrich
Brazil > Brasil
Celandia > Nueva Zelanda
Nueva Celanda > Nueva Zelanda
Centro América > Centroamérica
Latino América > Latinoamérica
Sud América > Sudamérica
Sur América > Suramérica
Norte América > Norteamérica
Dunkerke > Dunkerque
Iraq > Irak
Shangái > Shanghái
Shanghai > Shanghái
Thailandia > Tailandia
Tahilandia > Tailandia
Tunicia > Túnez
Lyón > Lyon
Muscat > Mascate
Bosnia Hercegovina > Bosnia-Herzegovina
Bosnia-Hercegovina > Bosnia-Herzegovina
Latino-América > Latinoamérica
Centro-América > Centroamérica
Taipei > Taipéi
";

/// Lugares en los que también se usa la otra forma, o cuyo cambio de nombre se discute.
const LUGARES_DUDOSOS: &str = "
Bangladesh > Bangladés
Kolkata > Calcuta
Kyiv > Kiev
Mumbai > Bombay
Myanmar > Birmania
Nueva Delhi > Nueva Deli
Odessa > Odesa
";

/// Delante de estas palabras el nombre es el de una calle, un equipo o un producto.
const NO_LUGAR: &str = "el del al un una la los las di of the von van da calle avenida plaza paseo hotel bar restaurante cine teatro equipo club marca revista estadio estación edificio banco gran estilo queso italiano francés inglés alemán portugués ver veo ves ve vi viste vio vimos vieron visto viendo verá leer leyó";

struct Forma {
    bien: Vec<&'static str>,
    firme: bool,
    regla: &'static str,
    /// Voz de otra lengua: en cursiva o entre comillas no se toca.
    cruda: bool,
}

/// Lo que se busca, por su primera palabra: las demás y lo que se dice.
type Tabla = HashMap<&'static str, Vec<(Vec<&'static str>, Forma)>>;

fn tablas() -> &'static (Tabla, Tabla) {
    static T: OnceLock<(Tabla, Tabla)> = OnceLock::new();
    T.get_or_init(|| {
        let (mut palabras, mut lugares) = (Tabla::new(), Tabla::new());
        let lee = |t: &mut Tabla, l: &'static str, firme: bool, regla: &'static str, cruda: bool| {
            for (mal, bien) in l.lines().filter_map(|x| x.split_once(" > ")) {
                for (m, b) in mal.split(", ").zip(bien.split(", ")) {
                    let mut w = m.split(' ');
                    let primera = w.next().unwrap();
                    t.entry(primera).or_default().push((w.collect(), Forma { bien: b.split('/').collect(), firme, regla, cruda }));
                }
            }
        };
        lee(&mut palabras, FALTAS, true, PALABRA, false);
        lee(&mut palabras, CRUDAS, true, PALABRA, true);
        lee(&mut palabras, CRUDAS_DUDOSAS, false, PALABRA, true);
        lee(&mut palabras, EXPRESIONES, true, LOCUCION, false);
        lee(&mut palabras, EXPRESIONES_DUDOSAS, false, LOCUCION, false);
        lee(&mut palabras, EXTRANJERAS, true, EXTRANJERISMO, true);
        lee(&mut lugares, LUGARES, true, LUGAR, true);
        lee(&mut lugares, LUGARES_DUDOSOS, false, LUGAR, true);
        (palabras, lugares)
    })
}

/// Un aviso de estas listas, y si es seguro. `cruda`: no vale en cursiva.
pub(crate) struct Formado {
    pub aviso: Hallazgo,
    pub firme: bool,
    pub cruda: bool,
}

/// `suya`: las palabras que ha añadido la persona. `muda` no cuenta: dos voces extranjeras seguidas ya lo están.
pub(crate) fn mira(x: &Frase, suya: impl Fn(&str) -> bool) -> Vec<Formado> {
    let (palabras, lugares) = tablas();
    let mut o: Vec<Formado> = vec![];
    let mut hasta = 0;
    for i in 0..x.f.len() {
        if i < hasta || !x.palabra(i) || suya(&x.b[i]) {
            continue;
        }
        let t = x.f[i].txt.as_str();
        // La más larga de las que empiezan aquí.
        let busca = |l: &'static [(Vec<&'static str>, Forma)], igual: &dyn Fn(usize, &str) -> bool| l.iter().filter(|(r, _)| r.iter().enumerate().all(|(k, w)| x.f.get(i + k + 1).is_some_and(|f| f.sep) && igual(i + k + 1, w))).max_by_key(|(r, _)| r.len());
        let inicial = empieza_mayuscula(t);
        if inicial && let Some((r, f)) = lugares.get(t).and_then(|l| busca(l, &|k, w| x.f[k].txt == w)) {
            let fin = i + r.len() + 1;
            if es_lugar(x, i, fin) {
                hasta = fin;
                o.push(pon(x, i, fin, f, f.bien.iter().map(|w| w.to_string()).collect()));
            }
            continue;
        }
        // «Las ONGs»: la sigla no cambia, el plural lo dice el artículo.
        if let Some(s) = t.strip_suffix('s').filter(|s| s.chars().count() > 1 && s.chars().all(char::is_uppercase)) {
            let f = Forma { bien: vec![], firme: false, regla: PALABRA, cruda: true };
            let mut h = pon(x, i, i + 1, &f, vec![s.to_string()]);
            h.aviso.mensaje = "Las siglas no llevan «s» de plural.".into();
            o.push(h);
            continue;
        }
        // Con mayúscula en medio de la frase es un nombre: «Derby County», «Paddle».
        if es_sigla(t) && t.len() > 1 || inicial && (!x.abre(i) && i > 0 || x.f.get(i + 1).is_some_and(|f| f.palabra() && empieza_mayuscula(&f.txt))) {
            continue;
        }
        if let Some((r, f)) = palabras.get(x.b[i].as_str()).and_then(|l| busca(l, &|k, w| x.b[k] == w)) {
            let fin = i + r.len() + 1;
            if !(f.cruda && entre_signos(x, i, fin)) && !cabe(x, i, fin) && !x.f[i..fin].iter().skip(1).any(|f| suya(&f.txt.to_lowercase())) {
                hasta = fin;
                let bien: Vec<String> = f.bien.iter().map(|w| como(t, w)).collect();
                let igual = x.b[i..fin].join(" ") == f.bien[0];
                let mut h = pon(x, i, fin, f, bien);
                if igual {
                    h.aviso.propuestas.clear();
                }
                o.push(h);
            }
            continue;
        }
        if let Some(w) = raiz(x.lx, &x.b[i]) {
            let mut bien = vec![como(t, &w)];
            if let Some(r) = w.strip_prefix("infli") {
                // «Inflingir» mezcla dos verbos: se infringe lo que manda una norma y se inflige un daño.
                let otra = como(t, &format!("infrin{r}"));
                let norma = (i + 1..x.f.len().min(i + 5)).any(|k| x.es(k, NORMAS));
                bien.insert(usize::from(!norma), otra);
            }
            let f = Forma { bien: vec![], firme: true, regla: PALABRA, cruda: false };
            o.push(pon(x, i, i + 1, &f, bien));
        }
    }
    o
}

const NORMAS: &str = "ley leyes norma normas normativa regla reglas reglamento código constitución acuerdo acuerdos contrato tratado derecho derechos artículo artículos orden órdenes patente patentes prohibición secreto";

fn raiz(lx: &Lexico, b: &str) -> Option<String> {
    let existe = |w: &str| lx.busca(w).is_some_and(|e| matches!(e.origen, Origen::Diccionario | Origen::Unimorph));
    RAICES.iter().filter_map(|(mal, bien)| b.strip_prefix(mal).map(|r| format!("{bien}{r}"))).find(|w| w != b && existe(w)).filter(|_| !existe(b) || b.starts_with("transplant") || b.starts_with("legitimi"))
}

fn pon(x: &Frase, a: usize, b: usize, f: &Forma, bien: Vec<String>) -> Formado {
    let mensaje = match f.regla {
        LUGAR => format!("En español se llama «{}».", bien[0]),
        EXTRANJERISMO => format!("En español puedes decir «{}».", bien[0]),
        LOCUCION => format!("Se dice «{}».", bien[0]),
        _ if f.cruda => format!("Ya tiene forma española: «{}».", bien[0]),
        _ => format!("La forma correcta es «{}».", bien[0]),
    };
    Formado { aviso: Hallazgo { ini: x.f[a].ini, fin: x.f[b - 1].fin, regla: f.regla, mensaje, propuestas: bien }, firme: f.firme, cruda: f.cruda }
}

/// Entre comillas o paréntesis va lo que se cita.
fn entre_signos(x: &Frase, a: usize, b: usize) -> bool {
    a > 0 && matches!(x.f[a - 1].txt.as_str(), "«" | "“" | "‘" | "\"" | "'" | "/" | "*" | "_" | "@" | "#") || x.f.get(b).is_some_and(|f| matches!(f.txt.as_str(), "»" | "”" | "’" | "\"" | "'" | "/" | "*" | "_"))
}

/// Las expresiones que, en ese lugar, son otra cosa.
fn cabe(x: &Frase, i: usize, fin: usize) -> bool {
    let (ant, sig) = (if i > 0 { x.t(i - 1) } else { "" }, x.t(fin));
    match x.b[i].as_str() {
        // «Nos llevaba a espera de…» no existe, pero «a la espera» sí; «dio lugar a espera de varias horas».
        "a" if x.es(i + 1, "espera") => en(ant, "lugar debido"),
        // «Una bocanada de viento en popa».
        "de" if x.es(i + 1, "viento") => !(1..=3).any(|d| d <= i && en(x.t(i - d), "ir voy vas va vamos vais van iba iban fue fueron irá irán vaya marcha marchan marchaba navega navegan navegaba sigue siguen todo")),
        // «Por más que pese que…»: el verbo «pesar».
        "pese" => !x.abre(i) && !en(ant, "y pero"),
        // «Quince kilómetros, hora y media», con la coma olvidada.
        "kilómetros" => en(sig, "y"),
        "día" => x.t(fin) != "de",
        _ => false,
    }
}

/// Un nombre de lugar dentro de una frase española, y no parte de otro nombre: «en New York», pero no «New York Times» ni «el Torino».
fn es_lugar(x: &Frase, i: usize, fin: usize) -> bool {
    if entre_signos(x, i, fin) || x.f.get(fin).is_some_and(|f| !f.sep && f.tipo != Tipo::Signo || f.es(":") || f.palabra() && (empieza_mayuscula(&f.txt) || es_sigla(&f.txt))) {
        return false;
    }
    let corriente = |k: usize| x.palabra(k) && (k == 0 || !empieza_mayuscula(&x.f[k].txt)) && !x.muda[k] && x.lx.busca(&x.b[k]).is_some();
    if i == 0 {
        return corriente(fin);
    }
    // «…, Frankfurt, 1977»: una ficha de biblioteca.
    if x.ant(i, 1) == "," {
        return corriente(i - 1 - 1) || i > 1 && x.f.iter().skip(fin).take(4).all(|f| f.tipo != Tipo::Cifra) && (0..i).any(&corriente);
    }
    if !corriente(i - 1) {
        return matches!(x.f[i - 1].txt.as_str(), "¿" | "¡" | "(") && corriente(fin);
    }
    // «Las señoritas de Avignon», «el Tour de Corse», «Porto do Son».
    if x.es(i - 1, "de") && i > 1 && x.es(i - 2, "señoritas tour giro rally rallye queso") || x.es(fin, "do da dos das di of del der am an") {
        return false;
    }
    if en(x.t(i - 1), NO_LUGAR) {
        // «La New York de los ochenta» y «el Qatar de hoy» también son el lugar, pero «el Torino» es el equipo.
        return false;
    }
    // «Université de Bordeaux», «Philharmonie de Genève».
    !(x.es(i - 1, "de y") && i > 1 && x.palabra(i - 2) && empieza_mayuscula(&x.f[i - 2].txt) && i > 2 && x.lx.busca(&x.b[i - 2]).is_none())
}
