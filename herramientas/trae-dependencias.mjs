// Trae de la carpeta pública las versiones que ha subido Dependabot: node herramientas/trae-dependencias.mjs <carpeta>
// Solo cambia obsidian/package.json y obsidian/package-lock.json, y solo si lo único distinto son las versiones.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = join(dirname(fileURLToPath(import.meta.url)), '../obsidian');
const alli = process.argv[2];
if (!alli) throw new Error('Falta la carpeta del repositorio público.');

const json = (d, f) => readFileSync(join(d, f), 'utf8');
const paquete = json(alli, 'package.json').replace('node construye.mjs', 'node ../herramientas/obsidian.mjs');
const nuestro = JSON.parse(json(aqui, 'package.json'));
const suyo = JSON.parse(paquete);
const sin = ({ devDependencies, ...resto }) => JSON.stringify([resto, Object.keys(devDependencies).sort()]);
if (sin(nuestro) !== sin(suyo)) throw new Error('No se ha tocado nada: allí ha cambiado algo más que las versiones de las herramientas.');

const numeros = (v) => (v.match(/\d+/g) ?? []).map(Number);
const menor = (a, b) => { const [x, y] = [numeros(a), numeros(b)]; for (let i = 0; i < 3; i++) if ((x[i] ?? 0) !== (y[i] ?? 0)) return (x[i] ?? 0) < (y[i] ?? 0); return false; };
const cambios = Object.keys(suyo.devDependencies).filter((k) => suyo.devDependencies[k] !== nuestro.devDependencies[k]);
const viejas = cambios.filter((k) => menor(suyo.devDependencies[k], nuestro.devDependencies[k]));
if (viejas.length > 0) throw new Error(`No se ha tocado nada: aquí es más nuevo ${viejas.join(', ')}.`);

const cerrojo = json(alli, 'package-lock.json');
const instalada = (t) => JSON.parse(t).packages['node_modules/eslint-plugin-obsidianmd'].version;
if (menor(instalada(cerrojo), instalada(json(aqui, 'package-lock.json')))) throw new Error('No se ha tocado nada: aquí es más nuevo eslint-plugin-obsidianmd.');
writeFileSync(join(aqui, 'package.json'), paquete);
writeFileSync(join(aqui, 'package-lock.json'), cerrojo);
console.log(`eslint-plugin-obsidianmd ${instalada(cerrojo)}. Falta: npm --prefix obsidian ci && npm --prefix obsidian run build`);
