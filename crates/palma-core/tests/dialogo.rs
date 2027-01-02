//! Las rayas de los diálogos, con los datos de verdad. Sin ellos, las pruebas se saltan.
use palma_core::patrones::Patrones;
use palma_core::revisa::Palma;

fn palma() -> Option<Palma> {
    let lee = |f: &str| std::fs::read(format!("{}/../../datos/{f}", env!("CARGO_MANIFEST_DIR"))).ok();
    let mut l = Palma::nuevo(palma_core::datos::lee(&lee("palma.dat")?).unwrap());
    l.completa(Patrones::lee(&lee("languagetool.dat")?).unwrap());
    Some(l)
}

/// El texto con la primera propuesta de cada aviso, hasta que no queda ninguno.
fn arregla(l: &Palma, t: &str) -> String {
    let mut t = t.to_string();
    for _ in 0..3 {
        let mut u: Vec<u16> = t.encode_utf16().collect();
        for (h, _) in l.revisa_a_fondo(&t, false).0.iter().rev().filter(|(h, _)| !h.propuestas.is_empty()) {
            u.splice(h.ini as usize..h.fin as usize, h.propuestas[0].encode_utf16());
        }
        t = String::from_utf16_lossy(&u);
    }
    t
}

#[test]
fn faltas() {
    let Some(l) = palma() else { return };
    for (mal, bien) in [
        ("—Ojalá deje de llover —dijo Nuria con voz cansada—.", "—Ojalá deje de llover —dijo Nuria con voz cansada."),
        ("—Lo mejor es no pensarlo —añadió Elvira.— Hoy o mañana, pero sin pensarlo.", "—Lo mejor es no pensarlo —añadió Elvira—. Hoy o mañana, pero sin pensarlo."),
        ("—¡Otra vez sin luz! —Exclamó enfadada doña Berta.", "—¡Otra vez sin luz! —exclamó enfadada doña Berta."),
        ("—Me voy a casa. —dijo Carlos.", "—Me voy a casa —dijo Carlos."),
        ("—Me voy a casa. —Dijo Carlos.", "—Me voy a casa —dijo Carlos."),
        ("—De acuerdo, —dijo Carlos—, iré mañana.", "—De acuerdo —dijo Carlos—, iré mañana."),
        ("—De acuerdo, —dijo Carlos— iré mañana.", "—De acuerdo —dijo Carlos—, iré mañana."),
        ("—De acuerdo —dijo Carlos;— iré mañana.", "—De acuerdo —dijo Carlos—; iré mañana."),
        ("—No tengo prisa. —dejó la maleta y se sentó en un banco.", "—No tengo prisa. —Dejó la maleta y se sentó en un banco."),
        ("—No tengo prisa —Dejó la maleta y se sentó en un banco.", "—No tengo prisa. —Dejó la maleta y se sentó en un banco."),
        ("—No tengo prisa —dejó la maleta y se sentó en un banco.", "—No tengo prisa. —Dejó la maleta y se sentó en un banco."),
        ("—Se acabó. —Se levantó de la silla— No quiero llegar tarde.", "—Se acabó. —Se levantó de la silla—. No quiero llegar tarde."),
        ("—¡Lo que me pides —Gritó— es un verdadero disparate!", "—¡Lo que me pides —gritó— es un verdadero disparate!"),
        ("—Ayer fui al mercado —me confesó, y añadió:— Compré naranjas muy baratas.", "—Ayer fui al mercado —me confesó, y añadió—: Compré naranjas muy baratas."),
        ("-De acuerdo -dijo Carlos-; iré mañana.", "—De acuerdo —dijo Carlos—; iré mañana."),
        ("--De acuerdo --dijo Carlos--; iré mañana.", "—De acuerdo —dijo Carlos—; iré mañana."),
        ("– De acuerdo – dijo Carlos –; iré mañana.", "—De acuerdo —dijo Carlos—; iré mañana."),
        ("— De acuerdo — dijo Carlos —; iré mañana.", "—De acuerdo —dijo Carlos—; iré mañana."),
        ("— ¿Vienes? — preguntó Ana.", "—¿Vienes? —preguntó Ana."),
        ("—¿Ha llegado ya el tren? —Preguntó el guardia.", "—¿Ha llegado ya el tren? —preguntó el guardia."),
        ("—No lo sé. —contestó ella sin levantar la vista.", "—No lo sé —contestó ella sin levantar la vista."),
        ("—No lo sé. —Respondió mi abuela.", "—No lo sé —respondió mi abuela."),
        ("—Te lo advierto, —le dijo—: no vuelvas por aquí.", "—Te lo advierto —le dijo—: no vuelvas por aquí."),
        ("—Ya voy —gritó Marta desde la cocina— No tardo nada.", "—Ya voy —gritó Marta desde la cocina—. No tardo nada."),
        ("—Ya voy —gritó Marta desde la cocina.— No tardo nada.", "—Ya voy —gritó Marta desde la cocina—. No tardo nada."),
        ("—Bien —contestó Juan— ¿Tú qué tal?", "—Bien —contestó Juan—. ¿Tú qué tal?"),
        ("—Hola, Silvia —dijo Juan,— ¿qué tal?", "—Hola, Silvia —dijo Juan—, ¿qué tal?"),
        ("—La sopa está lista —dijo Silvia ; al menos, eso parece.", "—La sopa está lista —dijo Silvia; al menos, eso parece."),
        ("—De acuerdo— dijo Carlos.", "—De acuerdo —dijo Carlos."),
        ("—De acuerdo— dijo Carlos —. Mañana lo hago.", "—De acuerdo —dijo Carlos—. Mañana lo hago."),
        ("—De acuerdo —dijo Carlos —. Mañana lo hago.", "—De acuerdo —dijo Carlos—. Mañana lo hago."),
        ("—¿Nos vamos? —se levantó de la silla.", "—¿Nos vamos? —Se levantó de la silla."),
        ("—No te preocupes. —le devolvió las llaves, ofendida—. Puedo arreglar el coche yo sola.", "—No te preocupes. —Le devolvió las llaves, ofendida—. Puedo arreglar el coche yo sola."),
        ("—No te preocupes —Le devolvió las llaves, ofendida— Puedo arreglar el coche yo sola.", "—No te preocupes. —Le devolvió las llaves, ofendida—. Puedo arreglar el coche yo sola."),
        ("—Aquí tienes —La mujer abrió el cajón y sacó una llave.", "—Aquí tienes. —La mujer abrió el cajón y sacó una llave."),
        ("—Adiós —Juan cerró la puerta sin hacer ruido.", "—Adiós. —Juan cerró la puerta sin hacer ruido."),
        ("—Lo siento, —susurró.", "—Lo siento —susurró."),
        ("—Lo siento. —susurró—. No quería asustarte.", "—Lo siento —susurró—. No quería asustarte."),
        ("—Nunca he estado en Cádiz. —admitió el viajero—. Me gustaría ir.", "—Nunca he estado en Cádiz —admitió el viajero—. Me gustaría ir."),
        ("—Solo he traído dos —Le mostró las entradas— para la función de la tarde.", "—Solo he traído dos —le mostró las entradas— para la función de la tarde."),
        ("-¿Cuándo volverás?\n-No lo sé -dijo él.\n-¡No tardes mucho!", "—¿Cuándo volverás?\n—No lo sé —dijo él.\n—¡No tardes mucho!"),
        ("-¿Y tú? -preguntó el niño-. ¿Por qué no comes?", "—¿Y tú? —preguntó el niño—. ¿Por qué no comes?"),
        ("–¿Y tú? –preguntó el niño–. ¿Por qué no comes?", "—¿Y tú? —preguntó el niño—. ¿Por qué no comes?"),
        ("-No tengo hambre -respondió la niña.", "—No tengo hambre —respondió la niña."),
        ("—Tengo sueño —dijo Lucía. ¿Te importa que apague la luz?", "—Tengo sueño —dijo Lucía—. ¿Te importa que apague la luz?"),
        ("—Tengo sueño —dijo Lucía. Si quieres, te dejo la lámpara.", "—Tengo sueño —dijo Lucía—. Si quieres, te dejo la lámpara."),
        ("—De acuerdo. —quiso saber el juez—. ¿Y después?", "—De acuerdo —quiso saber el juez—. ¿Y después?"),
        ("—Sí. —sonrió Silvia.", "—Sí —sonrió Silvia."),
        ("—¡Fuera de aquí! —Le gritó el portero.", "—¡Fuera de aquí! —le gritó el portero."),
        ("—Mira —dijo la niña— Ha empezado a nevar.", "—Mira —dijo la niña—. Ha empezado a nevar."),
        ("―Me voy a casa. ―dijo Carlos―. Estoy cansado.", "―Me voy a casa ―dijo Carlos―. Estoy cansado."),
        ("«Es urgente, —señaló la alcaldesa—, que se arreglen las farolas».", "«Es urgente —señaló la alcaldesa—, que se arreglen las farolas»."),
        ("«Hola, Silvia —dijo Juan.— ¿Qué tal?».", "«Hola, Silvia —dijo Juan—. ¿Qué tal?»."),
        ("—Hola.\n— Adiós — dijo ella.\n—Hasta luego. —dijo él.", "—Hola.\n—Adiós —dijo ella.\n—Hasta luego —dijo él."),
        ("—¡No encuentro la linterna! —gritó Irene atenta a la tormenta—. ¡Tienes que encender una vela!", "—¡No encuentro la linterna! —gritó Irene, atenta a la tormenta—. ¡Tienes que encender una vela!"),
        ("—Ya es tarde —dijo el cartero ajeno a lo que pasaba en la casa.", "—Ya es tarde —dijo el cartero, ajeno a lo que pasaba en la casa."),
        ("—No aguanto más —dijo María. —¿Quieres que nos vayamos?", "—No aguanto más —dijo María—. ¿Quieres que nos vayamos?"),
        ("—Cállate —Ordenó el sargento.", "—Cállate —ordenó el sargento."),
        ("—Cállate... —Ordenó el sargento— o te arrepentirás.", "—Cállate... —ordenó el sargento— o te arrepentirás."),
        ("—Eso no es verdad; —protestó Irene.", "—Eso no es verdad —protestó Irene."),
        ("—¿Cuándo sale el barco?—preguntó el marinero.", "—¿Cuándo sale el barco? —preguntó el marinero."),
        ("—A las ocho—respondió la taquillera—. No llegue tarde.", "—A las ocho —respondió la taquillera—. No llegue tarde."),
        ("—A las ocho. —La taquillera ni siquiera levantó la cabeza.— No llegue tarde.", "—A las ocho. —La taquillera ni siquiera levantó la cabeza—. No llegue tarde."),
        ("-Buenos días -saludó el panadero-. ¿Lo de siempre?", "—Buenos días —saludó el panadero—. ¿Lo de siempre?"),
        ("- Buenos días - saludó el panadero -. ¿Lo de siempre?", "—Buenos días —saludó el panadero—. ¿Lo de siempre?"),
        ("—Buenos días -saludó el panadero-. ¿Lo de siempre?", "—Buenos días —saludó el panadero—. ¿Lo de siempre?"),
        ("—No puede ser —murmuró para sí el inspector—.", "—No puede ser —murmuró para sí el inspector."),
        ("—No puede ser. —El inspector se rascó la barba—.", "—No puede ser. —El inspector se rascó la barba."),
        ("—No puede ser —murmuró el inspector —", "—No puede ser —murmuró el inspector."),
        ("—Yo no fui, —mintió el chico.", "—Yo no fui —mintió el chico."),
        ("—Pasa, —Abrió la puerta y encendió la luz.", "—Pasa. —Abrió la puerta y encendió la luz."),
        ("—Siéntate. —abrió la ventana—. Hace calor aquí.", "—Siéntate. —Abrió la ventana—. Hace calor aquí."),
        ("—¿Qué haces aquí? —Quiso saber su madre.", "—¿Qué haces aquí? —quiso saber su madre."),
        ("-Hola.\n-¿Qué quieres? -preguntó ella.\n-Nada.", "—Hola.\n—¿Qué quieres? —preguntó ella.\n—Nada."),
        ("—¿Ha salido ya el de las ocho? —Preguntó al guardia.", "—¿Ha salido ya el de las ocho? —preguntó al guardia."),
        ("—¡Fuera de ahí! —Gritó al perro.", "—¡Fuera de ahí! —gritó al perro."),
        ("—No puede ser, —dijo Ana— tengo que llegar hoy.", "—No puede ser —dijo Ana—, tengo que llegar hoy."),
        ("-No puede ser, -dijo Ana- tengo que llegar hoy.", "—No puede ser —dijo Ana—, tengo que llegar hoy."),
        ("—Yo no he sido; —contestó el chico muy serio— fue mi hermana.", "—Yo no he sido —contestó el chico muy serio—; fue mi hermana."),
        ("—No puede ser —dijo Ana— tengo que llegar hoy.", "—No puede ser —dijo Ana—, tengo que llegar hoy."),
        ("—Quise llamarte —dijo Luis— pero no tenía batería.", "—Quise llamarte —dijo Luis—, pero no tenía batería."),
        ("—Sí —contestó el niño— ya he comido.", "—Sí —contestó el niño—, ya he comido."),
        ("—Lo siento —murmuró ella— no quería molestar.", "—Lo siento —murmuró ella—, no quería molestar."),
        ("—No hay pan —dijo Marta— así que cenaremos sopa.", "—No hay pan —dijo Marta—, así que cenaremos sopa."),
        ("—La casa —dijo Ana— es muy bonito.", "—La casa —dijo Ana— es muy bonita."),
        ("—Mis hermanos —explicó Rosa— vive en Sevilla.", "—Mis hermanos —explicó Rosa— viven en Sevilla."),
        ("—Las llaves del coche —dijo Pedro— estaban perdidos.", "—Las llaves del coche —dijo Pedro— estaban perdidas."),
        ("—Si —dijo Marta— has roto el jarrón.", "—Sí —dijo Marta—, has roto el jarrón."),
        ("—No te preocupes —dijo su madre— mañana lo arreglamos.", "—No te preocupes —dijo su madre—, mañana lo arreglamos."),
        ("—Vale —respondió Hugo— nos vemos en la plaza.", "—Vale —respondió Hugo—, nos vemos en la plaza."),
        ("—Estoy cansada —se quejó Lola— me voy a la cama.", "—Estoy cansada —se quejó Lola—, me voy a la cama."),
        ("—Mi abuela —recordó Julia— nacieron en Burgos.", "—Mi abuela —recordó Julia— nació en Burgos."),
        ("—Los libros nuevos —dijo el maestro— están guardadas en el armario.", "—Los libros nuevos —dijo el maestro— están guardados en el armario."),
        ("—El tren sale a las ocho —avisó Carlos— no podemos entretenernos.", "—El tren sale a las ocho —avisó Carlos—, no podemos entretenernos."),
        ("—Te lo dije —gruñó el viejo— eso no iba a funcionar.", "—Te lo dije —gruñó el viejo—, eso no iba a funcionar."),
    ] {
        assert_eq!(arregla(&l, mal), bien, "{mal}");
    }
}

#[test]
fn bien_escritos() {
    let Some(l) = palma() else { return };
    for t in [
        "—Ojalá deje de llover —dijo Nuria con voz cansada. Al otro día, Nuria salió sin paraguas.",
        "—Lo mejor es no pensarlo —añadió Elvira—. Hoy o mañana, pero sin pensarlo.",
        "—¡Otra vez sin luz! —exclamó enfadada doña Berta.",
        "—¿Ha cerrado ya la farmacia? —preguntó preocupado el abuelo.",
        "—Si me lo hubieras contado… —murmuró mientras miraba a su hermano, que recogía los platos en silencio.",
        "—No me queda pan —afirmó seria—. Por mucho que insistas, no puedo venderte ninguno.",
        "—De acuerdo —dijo Carlos—; iré yo, pero mañana conduces tú.",
        "—Así será —respondió contento—, te lo prometo.",
        "—Escúchame —dijo muy serio—: no pienso prestarte otra vez la bicicleta.",
        "—No tengo prisa. —Dejó la maleta y se sentó en un banco. Dos horas después, seguía leyendo el mismo periódico.",
        "—¿Nos vamos? —Se levantó de la silla.",
        "—Si pudiera verlo tu abuela… —Una sonrisa le cruzó la cara mientras miraba, callado, el jardín.",
        "—No hace falta. —Le devolvió las llaves, ofendida—. Puedo arreglar el coche yo sola.",
        "—¿Nos vamos? —Se levantó de la silla—. No quiero llegar tarde. El tren no espera.",
        "—¡Lo que me pides —agitaba la carta delante de todos— es un verdadero disparate!",
        "—¡Lo que me pides —gritó— es un verdadero disparate!",
        "—Solo he traído dos —le mostró las entradas— para la función de la tarde.",
        "—Ayer fui al mercado —me confesó, y añadió—: Compré naranjas muy baratas.",
        "«Es urgente —señaló la alcaldesa— que se arreglen las farolas de la plaza del mercado».",
        "Lucía.― ¿Quién llama?",
        "—Hola —saludó Juan.",
        "—¿Qué tal? —dijo Silvia—. ¿Ya has cenado?",
        "—¡Sí! —contestó Juan—. ¿Tú?",
        "—Muy despacio… —respondió Silvia—, o eso parece.",
        "—Hola, Silvia —dijo Juan—, ¿qué tal?",
        "—La sopa está lista —dijo Silvia—; al menos, eso parece.",
        "—¿Queda café? —quiso saber Juan.",
        "—Sí —sonrió Silvia.",
        "—Hola, Silvia. —Juan dejó el abrigo en la silla—. ¿Qué tal?",
        "—Pasa. —Silvia vio que Juan tiritaba y dijo—: ¿Tienes frío?",
        "—Sí. —Juan dijo esto frotándose las manos.",
        "«Hola, Silvia —dijo Juan—. ¿Qué tal?».",
        "—Mi prima —la pequeña, la que toca el violín— llega mañana.",
        "Llamó a Teresa —su vecina—. Por desgracia, no estaba.",
        "El museo ha comprado este año varios cuadros —todos ellos de pintores de la ciudad—.",
        "—Se fue a Lugo —por lo menos eso contó—.",
        "—La cuenta, por favor. —Pidió la cuenta con un gesto y miró la hora.",
        "—Ya está. —Contó el dinero dos veces antes de guardarlo.",
        "—¿Te gusta? —La miró a los ojos.",
        "—Aquí no hay nadie —me dijo Ana en voz baja.",
        "—Aquí no hay nadie —dije yo.",
        "—Vivo en Madrid, en la calle Mayor, etc. —dijo el hombre.",
        "—¡No encuentro la linterna! —gritó Irene, atenta a la tormenta—. ¡Tienes que encender una vela!",
        "—Tenemos que hablar —dice Pedro—. Ahora mismo.",
        "—No —dijo—. No quiero.",
        "—Mañana —prosiguió el capitán, encendiendo la pipa— saldremos al amanecer.",
        "—¿Quién es? —Una voz ronca contestó desde el otro lado.",
        "—Me marcho. —Y se marchó.",
        "—Eso —dijo ella— no es asunto tuyo.",
        "—¿Por qué? —dijo Marta. Se quedó mirando el río—. ¿Por qué no me lo contaste?",
        "—Hola.\n—Adiós —dijo ella.\n—Hasta luego —dijo él.",
        "— agudas",
        "— Palabras llanas",
        "El tren Madrid-Sevilla sale a las 10:00 - 10:15.",
        "Real Madrid - Barcelona, 2-1.",
        "—Mañana iré a verla —le aseguró Elena a su padre—, aunque llueva.",
        "—Nadie lo sabe —se lamentó el viejo—. Ni siquiera yo.",
        "—¡Mamá! —La niña corrió hacia ella—. ¡Mira lo que he encontrado!",
        "—¿Adónde vas? —le pregunté, pero no me contestó.",
        "—¿No vienes? —Marta lo esperaba en la puerta con el abrigo puesto.",
        "—No... —balbuceó—. No lo sé.",
        "—Dice que no viene —le conté a mi hermana—. Está enfadado.",
        "—Tengo frío. No tardo nada en coger el abrigo.",
        "—Lo siento. No puedo ayudarle.",
        "—¿Y después? —Estaremos bien. —¿Seguro?",
        "—Déjalo —intervino el abuelo, que había estado callado hasta entonces—. Ya es mayor.",
        "—El médico (un hombre bajito) me lo dijo —explicó Rosa—; no hay nada que hacer.",
        "—Rosa —dijo él— Mercedes no ha venido.",
        "—Buenos días, doctor Ruiz.",
        "—«No volveré» —leyó Andrés en voz alta—. ¿Qué significa esto?",
        "El ministro —así lo dijo ayer la portavoz— no acudirá a la reunión.",
        "Compró pan, leche y huevos -lo de siempre- y volvió a casa.",
        "-5 grados marcaba el termómetro.",
        "- Comprar pan.\n- Llamar a Juan - es urgente.\n- Pagar la luz.",
        "Qué bien lo pasamos ayer :-) - La próxima vez te aviso :-D",
        "------ corte aquí ------",
        "—¿Nadie lo ha visto? —Preguntó por él en todas las tiendas del barrio.",
        "—¿Nos vamos? —Preguntó la hora y se levantó.",
        "—Lo que quiero —dijo Ana— es dormir.",
        "—El hombre que vino ayer —dijo Ana— es mi tío.",
        "—Mi hermano —dijo Ana— tiene razón.",
        "—Quiero —dijo Ana— que me lo expliques.",
        "—No sé —dijo Ana— si podré llegar.",
        "—Vino ayer —dijo Ana— a traerme las llaves.",
        "—Dime —dijo Ana— qué te ha pasado.",
        "—Te espero —dijo Ana— en la puerta de la iglesia.",
        "—He comprado —dijo Ana— tres kilos de patatas.",
        "—Me voy —dijo Ana— y no pienso volver.",
        "—Creo —dijo Ana— que se ha perdido.",
        "—La casa —dijo Ana— es muy bonita.",
        "—Mis hermanas —le explicó Rosa— están contentas.",
        "—No puede ser —dijo Ana—, tengo que llegar hoy.",
        "—Decir eso —replicó Ana— es muy fácil.",
        "—Las llaves del coche —dijo Pedro— estaban perdidas.",
        "—Ese hombre —susurró Lola— está loco.",
        "—Ayer por la tarde —contó Hugo— fuimos al cine.",
        "—En la mesa de la cocina —dijo Julia— hay una carta para ti.",
        "—Mi padre y mi madre —explicó Carlos— viven en el campo.",
        "—Si vienes mañana —dijo Marta— te enseñaré la casa.",
        "—Cuando llegue el tren —dijo el guardia— abriremos las puertas.",
        "—No creo —dijo Julia— que llueva esta noche.",
        "—Tu madre —dijo la vecina— siempre tiene prisa.",
        "—Tengo —dijo Hugo— dos entradas para el concierto.",
        "—Eso que dices —contestó Lola— no tiene sentido.",
        "—Nadie —dijo el juez— está por encima de la ley.",
        "—Lo mejor de este pueblo —dijo Carlos— es la playa.",
        "—Hay que salir —dijo Marta— antes de que amanezca.",
        "—Me gusta —dijo Julia— cómo escribes.",
        "—El perro de mi vecino —se quejó Hugo— ladra toda la noche.",
        "—Los que llegaron tarde —dijo el maestro— no pudieron entrar.",
        "—Trabajar aquí —dijo Lola— es un infierno.",
    ] {
        let o: Vec<String> = l.revisa_a_fondo(t, false).0.into_iter().filter(|(h, _)| h.regla == "dialogo").map(|(h, _)| format!("{} → {:?}", h.escrito, h.propuestas)).collect();
        assert!(o.is_empty(), "{t}: {o:?}");
    }
}

/// Cada renglón de un párrafo de Markdown es una intervención, y en una lista no hay diálogo.
#[test]
fn en_una_nota() {
    let Some(l) = palma() else { return };
    let n = |t: &str| l.revisa_a_fondo(t, true).0.iter().filter(|(h, _)| h.regla == "dialogo").count();
    assert_eq!(n("-Hola.\n-¿Vienes? -preguntó ella.\n\n-No."), 4);
    assert_eq!(n("- Comprar pan.\n- Llamar a Juan - es urgente."), 0);
}
