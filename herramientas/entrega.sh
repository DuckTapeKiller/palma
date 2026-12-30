#!/bin/zsh
# Construye todo y lo deja en «4 – Lucio listo para usar».
set -e
B="${0:A:h:h}"; D="${B:h}/4 – Lucio listo para usar"
"$B/herramientas/motor.sh" > /dev/null
(cd "$B/extension" && npm run --silent tipos && npm run --silent lint && node build.mjs)
(cd "$B/obsidian" && npm run --silent build)
mkdir -p "$D"
for d in "Extensión de Chrome" "Extensión de Firefox" "Plugin de Obsidian"; do rm -rf "$D/$d"; mkdir -p "$D/$d"; done
cp -R "$B/extension/dist/chrome/" "$D/Extensión de Chrome/"
(cd "$B/extension/dist/firefox" && zip -qr -X "$D/Extensión de Firefox/lucio.zip" .)
mkdir "$D/Plugin de Obsidian/lucio"
cp "$B/obsidian/"{main.js,manifest.json,styles.css} "$D/Plugin de Obsidian/lucio/"
du -sh "$D"/*
