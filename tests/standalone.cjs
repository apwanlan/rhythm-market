// The saved file must contain the complete engine and the exact same player as the website.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const get = name => fs.readFileSync(path.join(__dirname, '../dist/web', name), 'utf8');
const file = 'RhythmMarket-Offline-Maker.html';
const hosted = get('index.html'), local = get(file);
assert(hosted.includes('download="' + file + '"') && hosted.includes('href="./' + file + '"'));
assert(local.includes('data-offline>') && !local.includes('id="downloadMaker"'));
assert(!/(?:href|src)="(?:https?:|\/\/)/i.test(local));
assert(local.includes("connect-src 'none'"));
assert(!/@@[A-Z]+@@/.test(local));
const scripts = page => [...page.matchAll(/<script[^>]*>([\s\S]*?)<\/script>/g)].map(m=>m[1]);
assert.deepEqual(scripts(local),scripts(hosted));
for (const tag of local.matchAll(/<script>([\s\S]*?)<\/script>/g)) new vm.Script(tag[1]);
console.log('Hosted download, offline resources and identical runtimes verified.');

const manifest = fs.readFileSync(path.join(__dirname, '../web/Cargo.toml'), 'utf8');
const version = manifest.match(/^version = "([0-9.]+)"/m)[1];
assert(local.includes('v'+version));
const wasm = Buffer.from(local.match(/id="wasm">([^<]+)<\/script>/)[1], 'base64');
assert(!/\/(workspace|home|Users|root|private|mnt)\//.test(wasm.toString('utf8')));
console.log('Version and WebAssembly build-path checks passed.');
