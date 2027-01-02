<div align="center">

<img src="imagenes/palma.svg" width="112" height="112" alt="Palma's logo, a palm tree">

# Palma

**A Spanish and English checker that never sends your writing anywhere.**

For Chrome, Firefox and Obsidian.

[What it does](#what-it-does) · [Install](#install) · [Build](#build-it-yourself) · [How it works](#how-it-works) · [Accuracy](#accuracy) · [Contribute](#contribute) · [Licence](#licence-and-credits) · [Add a language](#add-a-language)

*Notas técnicas en español: [LEEME.md](LEEME.md)*

</div>

<br>

<p align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="imagenes/card-es-dark.png">
<img width="410" src="imagenes/card-es-light.png" alt="Palma suggests hablé for hable in a Spanish sentence, and explains why in Spanish">
</picture>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="imagenes/card-en-dark.png">
<img width="410" src="imagenes/card-en-light.png" alt="Palma suggests Yo with a capital letter and a comma, and explains why in English">
</picture>
</p>

## What it does

Palma underlines mistakes as you type. Click one and a small card explains it and offers the correction.

It works out the language of each sentence by itself, so you can mix Spanish and English in the same paragraph. Each card is written in the language of the sentence it corrects.

In the browser, **Check thoroughly**, in Palma's menu, lists every correction in the text and adds the ones Palma is less sure of, marked as possible. That is where the two [small language models](#the-two-small-models) work. In Obsidian there is nothing to press: when you stop typing, Palma reads the note and marks the doubtful ones with a dashed underline.

| You write | Palma suggests |
| --- | --- |
| Ayer hable con tu hermano. | Ayer **hablé** con tu hermano. |
| Haber si vienes mañana. | **A ver** si vienes mañana. |
| Hubieron muchas personas en la fiesta. | **Hubo** muchas personas en la fiesta. |
| Depende en el tiempo que haga. | Depende **del** tiempo que haga. |
| Vienes mañana a la playa? | **¿Vienes** mañana a la playa? |
| Me dijo "vuelvo pronto" y se fue. | Me dijo **«vuelvo pronto»** y se fue. |
| yo what do you mean= ? | **Yo,** what do you **mean?** |
| I would of called you yesterday. | I would **have** called you yesterday. |
| She have a apple in the kitchen. | She **has an** apple in the kitchen. |

You can choose:

- **Your Spanish**: Spain, Mexico, the River Plate or the rest of Latin America.
- **Your English**: British, American, Canadian, Australian or Indian.
- **Your quotation marks in Spanish**: «angled» or “curly”.
- **The language of the menus**, whatever you write in.
- **Which rules you want.** The card turns off any rule. In the settings, Spanish rules are listed one by one and English rules by group.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="imagenes/settings-dark.png">
<img src="imagenes/settings-light.png" alt="The settings page: a box to try Palma, the languages, your dictionary and the varieties you write">
</picture>

### Privacy

All the checking happens on your computer. Palma has no server and no accounts, and it works offline. It stores your settings, the words you add and the corrections you ignore, and it never reads password fields. The browser extension carries everything it needs. The Obsidian plugin can download the two small models from GitHub, once, if you press the button that offers them; your text is never sent.

### In the browser

A small circle sits in the corner of the text you are writing: red with the number of corrections, green when there is nothing to correct. Click it for the list of corrections. Under the list, one line opens the synonyms of the word at the cursor, if it has any, grouped by meaning and already in the form the sentence needs. Synonyms are also on the card of a correction and in the right-click menu. You can hide the circle on one site, or everywhere with the switch in the extension's menu.

### In Obsidian

The card takes its colours and fonts from your theme.

<img src="imagenes/obsidian.png" alt="The same card in four Obsidian themes: the default one, Brutalist, Aubade and Blade Runner">

The plugin also gives synonyms, in Spanish and in English. Right-click a word and choose **Synonyms**, and Palma lists them by meaning, already in the form the sentence needs.

<img src="imagenes/synonyms.png" alt="The synonyms of the Spanish word canción and of the English word walked, grouped by meaning">

The plugin has [its own repository](https://github.com/DuckTapeKiller/palma-obsidian), filled from this one.

## Install

For Obsidian, install Palma from its community plugins. It is not in the Chrome or Firefox stores yet, so for a browser you [build it](#build-it-yourself) and load the result by hand.

| Where | How |
| --- | --- |
| **Chrome** 120 or later | Open `chrome://extensions`, turn on **Developer mode**, choose **Load unpacked** and pick `extension/dist/chrome`. |
| **Firefox** 140 or later | Open `about:debugging#/runtime/this-firefox`, choose **Load Temporary Add-on** and pick `extension/dist/firefox/manifest.json`. Firefox removes it when you close the browser. |
| **Obsidian** 1.14 or later | Open **Settings → Community plugins → Browse**, search for [**Palma**](https://community.obsidian.md/plugins/palma), install it and turn it on. If you build it yourself, copy `main.js`, `manifest.json` and `styles.css` from `obsidian` into `<your vault>/.obsidian/plugins/palma`. |

Reload any web page that was already open. In the browser, <kbd>Ctrl</kbd> <kbd>.</kbd> (<kbd>⌘</kbd> <kbd>.</kbd> on a Mac) moves to the next correction without the mouse. In Obsidian the same thing is a command, and you can give it any shortcut.

## Build it yourself

You need [Rust](https://rustup.rs), [Node](https://nodejs.org) 22.22.2 or later and `zsh`. These steps were tried on a Mac, starting from a clean copy of the repository.

**1. Get the tools.** Run this once, from the repository's folder.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked --root .herramientas
(cd extension && npm ci)
(cd obsidian && npm ci)
```

**2. Build the engine.** The extension and the plugin both need it, so it goes first.

```bash
herramientas/motor.sh
```

**3. Build what you want to use.**

```bash
(cd extension && node build.mjs)     # extension/dist/chrome and extension/dist/firefox
(cd obsidian && npm run build)       # obsidian/main.js
```

### Test

```bash
# Spanish (and telling the languages apart), then English
cargo test --release -p palma-core
cargo test --release -p palma-ingles
# The reader for the small models
cargo test --release -p palma-modelo

# The extension: types, style and unit tests
cd extension
npm run tipos && npm run lint && npm run prueba

# The extension in real Chrome and Firefox
node build.mjs --pruebas
node test/e2e.mjs && node test/firefox.mjs
```

The browser tests use throwaway profiles and never touch yours. They cover plain text boxes and the editors ProseMirror, Lexical, Quill, Slate, React, CKEditor and TinyMCE. The WordPress and Obsidian tests are described in [LEEME.md](LEEME.md).

## How it works

```mermaid
flowchart LR
    T(["Your text"]) --> D{"Which language is<br>each sentence in?"}
    D -->|Spanish| ES["Palma's Spanish engine<br>+ LanguageTool rules"]
    D -->|English| EN["Palma's message rules<br>+ LanguageTool rules<br>+ Harper"]
    D -->|Another language| N["Left alone"]
    ES --> C(["One list of corrections"])
    EN --> C
```

The engine is written in Rust and compiled to WebAssembly. English lives in a module of its own, which is loaded only when some English turns up.

- **Spanish** has Palma's own engine. It uses the RLA-ES dictionaries for Spain and Latin America, a small statistical model that decides accents from the sentence (*hable* or *hablé*), and its own grammar and punctuation rules, plus 645 rules from LanguageTool.
- **English** joins three sources. Palma's rules for quick messages go first, then 4,738 pattern rules (4,682 from LanguageTool and 56 of ours), then [Harper](https://github.com/Automattic/harper) 3.5.0, unchanged.
- **For the doubtful ones, it also reads whole sentences** with a small language model for each language: in the browser with "Check thoroughly", in Obsidian when you stop typing.
- **When in doubt, it says nothing.** A wrong correction does more harm than a missed one. If Palma cannot tell whether a sentence is Spanish or English, it treats it as Spanish, but stays quiet about words that look foreign.

<details>
<summary><b>What is in each folder</b></summary>

<br>

The code and its comments are in Spanish.

| Folder | What it holds |
| --- | --- |
| `crates/palma-core` | The Spanish engine and the language detector (`idioma.rs`) |
| `crates/palma-ingles` | The English module |
| `crates/palma-wasm` | The engine as the browser and Obsidian see it |
| `crates/palma-datos` | The program that makes the data, trains the model and measures |
| `crates/palma-modelo` | The reader for the two small models |
| `crates/craft-afijos` | A reader for Hunspell dictionaries, taken from craft-libs |
| `datos` | Words, models and rules, with notes on [how each file is made](datos/LEEME.md) |
| `extension` | The Chrome and Firefox extension, and the code it shares with the plugin |
| `obsidian` | The Obsidian plugin |
| `herramientas` | Scripts to build, test and deliver |
| `terceros/harper` | Harper, unchanged |

</details>

### The two small models

Rules see a few words at a time. Some mistakes only show when you read the whole sentence, so Palma has a small language model for Spanish and another for English, of about 66 MB each. They do not write or rewrite anything. For each word they choose from a fixed list of changes, such as *in* to *on* or a missing *the*, and Palma turns the choice into a possible correction.

- They run on your computer. In the browser, they run only when you ask Palma to check thoroughly; in Obsidian, when you stop typing.
- Each one is loaded when a text in its language appears, so if you write only in Spanish the English one is never opened.
- In Chrome and Firefox they come with the extension. In Obsidian you download them with a button, because the plugin has to stay small.

[datos/modelo/LEEME.md](datos/modelo/LEEME.md) explains, in Spanish, how they were trained and how to do it again.

## Accuracy

These figures were taken on 31 December 2026.

| Text | Length | As you write | Checking thoroughly |
| --- | --- | --- | --- |
| English essays by students (JFLEG) | 14,096 words | 547 mistakes corrected; 10 of 629 alerts were wrong | 676 corrected; 24 of 819 alerts were wrong |
| English web pages by native writers (CWEB) | 149,064 words | 236 corrected; 260 alerts were not needed | 339 corrected; 354 alerts were not needed |
| Spanish messages from online forums | 6,936 words | 385 of 697 mistakes found, 345 of them with the right correction first; 81 alerts the answer key does not count | 488 of 697 found; 143 alerts the answer key does not count |

None of these sentences were used to adjust the rules or to train the models. The answer key of the Spanish test is still provisional: 44 of the extra alerts point at things it does not mark as mistakes: straight quotation marks (28), a missing comma before *pero* or *sino* (15) and a full stop (1).

Palma has clear limits:

- As you write, it misses more than four in ten mistakes in the Spanish test. Checking thoroughly, it misses three in ten.
- What it marks as possible is often right as it stands. Read the sentence before you accept.
- It does not judge style, tone or facts.
- A short sentence in a language very close to Spanish, such as Portuguese, can be mistaken for Spanish.

## Contribute

The most useful thing you can send is a sentence: one that Palma corrects wrongly, or one with a mistake it misses. Open an issue with the sentence, what Palma did and what it should have done.

For code, add the sentence to the tests first: `crates/palma-core/tests/revisa.rs` for Spanish, `crates/palma-ingles/src/lib.rs` for English. Every rule needs sentences it must correct and similar ones it must leave alone.

If Palma is useful to you, you can support it on [Ko-fi](https://ko-fi.com/ducktapekiller).

## Licence and credits

Palma's code is published under the [Apache 2.0](LICENSE) licence. The Spanish word data (`palma.dat`) are under CC BY-SA 4.0, and the LanguageTool files (`languagetool.dat` and `languagetool-en.dat`) under LGPL 2.1 or later. The synonyms (`sinonimos.txt`), from the RLA-ES thesaurus, are under LGPL 2.1. The English ones (`sinonimos-en.txt`) come from Open English WordNet, under CC BY 4.0 and the [WordNet licence](datos/sinonimos-en/LICENSE-WordNet.md), and from the Moby Thesaurus, in the public domain.

The two small models are derived from other people's work and carry their own terms:

- **Spanish**: a cut-down [BETO](https://github.com/dccuchile/beto), by the University of Chile (CC BY 4.0), trained again on sentences from Tatoeba. It is published under CC BY 4.0. BETO's authors warn that they "are not sure that all the datasets used to train BETO have licenses compatible with CC BY 4.0 (specially for commercial use)". If you plan to use it commercially, check the original texts first.
- **English**: [DistilBERT](https://huggingface.co/distilbert/distilbert-base-cased), by Hugging Face (Apache 2.0), trained again on UK Hansard, openly licensed news, Wikipedia and Tatoeba. It is published under CC BY-SA 4.0.

Palma grew out of [Harper](https://github.com/Automattic/harper), by Automattic, which still does part of the English checking. It also relies on [LanguageTool](https://github.com/languagetool-org/languagetool), the RLA-ES dictionaries and thesaurus, UniMorph, AnCora, Universal Dependencies, Wikipedia and Tatoeba. [NOTICE](NOTICE) has the full credits.

## Add a language

There are three ways to do it, from the smallest job to the largest.

| You want to | You need |
| --- | --- |
| [Translate Palma's menus](#1-translate-the-menus) | The language, and a little TypeScript |
| [Add a country's Spanish or English](#2-add-a-countrys-variety) | A dictionary you can cite, and a little Rust |
| [Check a new language](#3-check-a-new-language) | Rust, open data for that language, and patience |

### 1. Translate the menus

1. In `extension/src/textos.ts`, add your language to `Idioma` and `IDIOMAS`, then copy the `EN` block and translate it.
2. Run `npm run tipos` in `extension`. TypeScript lists every table that still lacks your language.
3. Search the same file for `i === 'en'`. Those few sentences with numbers and names are chosen by hand, and TypeScript cannot warn you about them. `idiomaDe`, which picks the starting language, is another.
4. Add the button for your language to `extension/src/paginas/ajustes.html` and `menu.html`, and its code to the list in `extension/src/dom.ts`. In `obsidian/src/ajustes.ts` the button appears by itself, but the line that reads the saved setting has to accept the new code.

### 2. Add a country's variety

For Spanish, `crates/palma-core/src/variedad.rs` holds what changes from one country to another: a few accents (*vídeo* or *video*) and the use of *vos*. Words particular to one country are accepted everywhere, so they do not go there.

English varieties come from Harper, and Palma offers the ones Harper has.

A new variety also needs its code in `extension/src/tipos.ts` and its name in `extension/src/textos.ts`.

### 3. Check a new language

French, Portuguese, Italian, Catalan, German, Dutch and Galician have a head start: Palma already recognises them, so that it can leave them alone.

Please open an issue before you begin. Palma now chooses between two languages, and the first person to add a third will have to change that part (step 2). It is worth agreeing how.

#### Step 1. Gather open data

| What | What it is for | Where to look |
| --- | --- | --- |
| A spelling dictionary | Knowing which words exist | Hunspell dictionaries |
| Pattern rules and a tagged dictionary | Grammar and confused words | [LanguageTool](https://github.com/languagetool-org/languagetool) |
| Tagged sentences | Learning to choose from the context | [Universal Dependencies](https://universaldependencies.org) |
| Plain text, one sentence per line | Counting words, recognising the language | Wikipedia |
| Well-written text you have not used for anything else | Counting false alarms | Your choice |

Check the licence of each one and write it in [NOTICE](NOTICE). Texts under copyright can be used to measure on your own computer, but they must not enter the repository.

#### Step 2. Recognise it

- If the language is new to Palma, add it to the list in `datos/idiomas/entrena.py` and rebuild the table as [datos/LEEME.md](datos/LEEME.md) explains.
- In `crates/palma-core/src/idioma.rs`, `Puntos` keeps one score for Spanish, one for English and one for everything else, and `decide` answers Spanish, English or neither. Your language needs a score and an answer of its own.
- `crates/palma-core/src/revisa.rs` sets the English passages aside for the other module. It has to set yours aside too, and say which language each one is in.

#### Step 3. Write the module

Create a crate next to `crates/palma-ingles` and use that one as the model. Being separate, it is loaded only by people who write in that language. The rest of Palma expects these functions:

| Function | What it does |
| --- | --- |
| `nuevo(variety)` | Starts the module |
| `completa(data)` | Receives the rules file, if there is one. Without it, the module must still work |
| `ajusta(off, variety)` | Receives the rules that are turned off, one per line, and the variety |
| `revisa(text, places, good)` | Checks a passage and returns the corrections |
| `acaba()` | Marks the end of a text, so that old results can be forgotten |

In `revisa`, `places` gives the position of each character in the original text, and `good` lists the words to accept. It returns JSON:

```json
[{
  "ini": 2, "fin": 10,
  "regla": "en:SpellCheck",
  "clase": "ortografia",
  "mensaje": "“recieved” is not in the British English dictionary.",
  "escrito": "recieved",
  "propuestas": ["received", "receive", "relieved"]
}]
```

`ini` and `fin` are positions in the original text, counted as JavaScript counts them (UTF-16). `clase` is one of `ortografia`, `tildes`, `confusiones`, `gramatica` and `puntuacion`. Start the name of every rule with the code of your language, as in `fr:`.

You do not have to begin from nothing. `palma_core::patrones` reads and applies LanguageTool rules together with their dictionary. The two converters, `datos/languagetool/convierte.py` and `datos/languagetool-en/convierte.py`, turn LanguageTool's XML into the format it reads. Each was written for one language, so adapt the closer one.

#### Step 4. Connect it

| File | What to add |
| --- | --- |
| `herramientas/motor.sh` | Compile the module and copy its data |
| `extension/build.mjs`, `herramientas/obsidian.mjs` | Include its files in the extension and the plugin |
| `extension/src/bilingue.ts` | Send it its passages and join its corrections to the rest |
| `extension/src/fondo.ts`, `obsidian/src/obrero.ts` | Load it the first time it is needed |
| `obsidian/src/motor.ts`, `obsidian/src/incrustado.d.ts` | Hand its files to the plugin |
| `extension/src/tipos.ts`, `extension/src/ajustes.ts`, `obsidian/src/ajustes.ts` | Its setting, on or off |
| `extension/src/textos.ts` | The words on the card, and `idiomaDelAviso`, which picks the card's language |

#### Step 5. Prove that it works

A language is ready when:

- each rule has sentences it corrects and similar ones it leaves alone;
- Spanish and English give the same results as before;
- a paragraph that mixes the new language with the other two is checked correctly;
- you have measured it on texts that were not used to write the rules, and you give three figures: mistakes found, mistakes missed, and false alarms per 1,000 words.

If a rule raises more false alarms than it finds mistakes, leave it out.
