#!/bin/zsh
# Construye todo y lo deja en «4 – Palma lista para usar».
set -e
B="${0:A:h:h}"; D="${B:h}/4 – Palma lista para usar"
"$B/herramientas/motor.sh" > /dev/null
(cd "$B/extension" && npm run --silent tipos && npm run --silent lint && node build.mjs)
(cd "$B/obsidian" && npm run --silent build)
mkdir -p "$D"
for d in "Extensión de Chrome" "Extensión de Firefox" "Plugin de Obsidian"; do rm -rf "$D/$d"; mkdir -p "$D/$d"; done
cp -R "$B/extension/dist/chrome/" "$D/Extensión de Chrome/"
(cd "$B/extension/dist/firefox" && zip -qr -X "$D/Extensión de Firefox/palma.zip" .)
mkdir "$D/Plugin de Obsidian/palma"
cp "$B/obsidian/"{main.js,manifest.json,styles.css} "$B/"{LICENSE,NOTICE} "$D/Plugin de Obsidian/palma/"
cp "$B/terceros/harper/LICENSE" "$D/Plugin de Obsidian/palma/LICENSE-Harper.txt"
cp "$B/datos/languagetool/COPYING.txt" "$D/Plugin de Obsidian/palma/LICENSE-LanguageTool.txt"
cp "$B/datos/sinonimos-en/LICENSE-WordNet.md" "$D/Plugin de Obsidian/palma/LICENSE-WordNet.md"
du -sh "$D"/*
