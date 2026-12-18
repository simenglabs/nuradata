// Render asset 3D Nuradata 360 menjadi WebP + PNG transparan di static/3d/.
// Pemakaian:  node scripts/3d/render.mjs [scene...] [--size=1200] [--out=static/3d] [--bg=dark|light]
// Butuh Google Chrome terpasang (CHROME_PATH untuk menimpa lokasinya).
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const webRoot = path.resolve(here, '../..');
const threeRoot = path.join(webRoot, 'node_modules/three');

const args = process.argv.slice(2);
const opt = Object.fromEntries(
	args.filter((a) => a.startsWith('--')).map((a) => a.slice(2).split('='))
);
const size = +(opt.size ?? 1200);
const outDir = path.resolve(webRoot, opt.out ?? 'static/3d');
const bg = opt.bg;
const all = ['orbit', 'collect', 'understand', 'deliver', 'sentiment', 'shield', 'globe'];
const names = args.filter((a) => !a.startsWith('--'));
const todo = names.length ? names : all;

// --- server statis kecil ---
const types = { '.html': 'text/html', '.js': 'text/javascript' };
const server = http.createServer((req, res) => {
	const url = new URL(req.url, 'http://x');
	const file = url.pathname.startsWith('/three/')
		? path.join(threeRoot, url.pathname.slice(7))
		: path.join(here, url.pathname);
	if (!file.startsWith(here) && !file.startsWith(threeRoot)) return res.writeHead(403).end();
	fs.readFile(file, (err, buf) => {
		if (err) return res.writeHead(404).end();
		res.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'application/octet-stream' });
		res.end(buf);
	});
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const port = server.address().port;

// --- Chrome headless via CDP ---
const chromePath =
	process.env.CHROME_PATH ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'nd3d-'));
const chrome = spawn(chromePath, [
	'--headless=new',
	'--remote-debugging-port=0',
	`--user-data-dir=${profile}`,
	'--use-angle=swiftshader',
	'--enable-unsafe-swiftshader',
	'about:blank'
]);
const wsUrl = await new Promise((resolve, reject) => {
	let buf = '';
	chrome.stderr.on('data', (d) => {
		buf += d;
		const m = buf.match(/DevTools listening on (ws:\/\/\S+)/);
		if (m) resolve(m[1]);
	});
	setTimeout(() => reject(new Error('Chrome tidak merespons')), 15000);
});
const httpBase = wsUrl.replace(/^ws/, 'http').replace(/\/devtools\/browser\/.*/, '');

async function renderScene(name) {
	const t = await (await fetch(`${httpBase}/json/new?about:blank`, { method: 'PUT' })).json();
	const ws = new WebSocket(t.webSocketDebuggerUrl);
	let id = 0;
	const pend = {};
	const send = (method, params = {}) =>
		new Promise((r) => {
			const i = ++id;
			pend[i] = r;
			ws.send(JSON.stringify({ id: i, method, params }));
		});
	ws.onmessage = (e) => {
		const m = JSON.parse(e.data);
		if (pend[m.id]) {
			pend[m.id](m.result ?? m);
			delete pend[m.id];
		}
	};
	await new Promise((r) => (ws.onopen = r));
	await send('Runtime.enable');
	const q = new URLSearchParams({ scene: name, size: String(size), ...(bg ? { bg } : {}) });
	await send('Page.navigate', { url: `http://127.0.0.1:${port}/render.html?${q}` });
	for (let i = 0; i < 200; i++) {
		const r = await send('Runtime.evaluate', {
			expression: 'window.__done === true',
			returnByValue: true
		});
		if (r.result?.value) break;
		await new Promise((r) => setTimeout(r, 100));
	}
	const enc = async (type, quality) =>
		(
			await send('Runtime.evaluate', {
				expression: `document.querySelector('canvas').toDataURL('${type}', ${quality})`,
				returnByValue: true
			})
		).result.value;
	const webp = await enc('image/webp', 0.9);
	const png = await enc('image/png', 1);
	ws.close();
	if (!webp?.startsWith('data:image/webp')) throw new Error(`${name}: render gagal`);
	const suffix = bg ? `-${bg}` : '';
	fs.writeFileSync(
		path.join(outDir, `${name}${suffix}.webp`),
		Buffer.from(webp.split(',')[1], 'base64')
	);
	fs.writeFileSync(
		path.join(outDir, `${name}${suffix}.png`),
		Buffer.from(png.split(',')[1], 'base64')
	);
	const kb = (f) => Math.round(fs.statSync(path.join(outDir, f)).size / 1024);
	console.log(
		`✓ ${name}${suffix}  webp ${kb(`${name}${suffix}.webp`)} KB · png ${kb(`${name}${suffix}.png`)} KB`
	);
}

fs.mkdirSync(outDir, { recursive: true });
try {
	for (const n of todo) await renderScene(n);
} finally {
	const exited = new Promise((r) => chrome.once('exit', r));
	chrome.kill();
	await exited;
	server.close();
	fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
