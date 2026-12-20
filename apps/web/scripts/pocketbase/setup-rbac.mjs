// Setup RBAC Nuradata 360 di PocketBase. Aman dijalankan berulang (idempotent).
//
//   node scripts/pocketbase/setup-rbac.mjs                       # skema + seed role/menu
//   node scripts/pocketbase/setup-rbac.mjs --superadmin=email    # + buat/angkat superadmin
//   node scripts/pocketbase/setup-rbac.mjs --trial-existing=ultimate:30
//       # akun lama (role Free/kosong) diberi tier itu selama N hari, agar tidak langsung terkunci
//
// Butuh POCKETBASE_URL, POCKETBASE_EMAIL, POCKETBASE_PASSWORD (akun superuser) di .env root.
// Kredensial superuser HANYA dipakai script ini, tidak pernah oleh aplikasi web.
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const envFile = path.resolve(here, '../../../../.env');
const env = {
	...Object.fromEntries(
		fs
			.readFileSync(envFile, 'utf8')
			.split('\n')
			.filter((l) => l.includes('=') && !l.trim().startsWith('#'))
			.map((l) => [l.slice(0, l.indexOf('=')).trim(), l.slice(l.indexOf('=') + 1).trim()])
	),
	...process.env
};
const args = Object.fromEntries(
	process.argv
		.slice(2)
		.filter((a) => a.startsWith('--'))
		.map((a) => {
			const [k, ...v] = a.slice(2).split('=');
			return [k, v.join('=') || true];
		})
);

const BASE = env.POCKETBASE_URL?.replace(/\/$/, '');
if (!BASE || !env.POCKETBASE_EMAIL || !env.POCKETBASE_PASSWORD) {
	console.error('POCKETBASE_URL, POCKETBASE_EMAIL, POCKETBASE_PASSWORD wajib ada di .env');
	process.exit(1);
}

let token = '';
async function api(method, p, body) {
	const res = await fetch(BASE + p, {
		method,
		headers: { 'content-type': 'application/json', ...(token ? { authorization: token } : {}) },
		body: body ? JSON.stringify(body) : undefined
	});
	const data = res.status === 204 ? null : await res.json().catch(() => null);
	if (!res.ok) {
		const err = new Error(`${method} ${p} → ${res.status} ${JSON.stringify(data)}`);
		err.status = res.status;
		throw err;
	}
	return data;
}
const getCollection = (name) =>
	api('GET', `/api/collections/${name}`).catch((e) =>
		e.status === 404 ? null : Promise.reject(e)
	);
const q = (s) => encodeURIComponent(s);

// ---------------------------------------------------------------------------
// Data awal. Kunci menu dipakai di kode aplikasi untuk cek izin.
const MENUS = [
	// Sub-menu Dashboard. `inherit`: saat menu baru pertama kali dibuat, role yang sudah
	// punya menu itu ikut diberi akses (agar tidak ada yang kehilangan akses lama).
	{ key: 'dashboard', label: 'Ringkasan', group: 'Dashboard', path: '/app', order: 10 },
	{
		key: 'dashboard.news',
		label: 'Berita',
		group: 'Dashboard',
		path: '/app/news',
		order: 20,
		inherit: 'dashboard'
	},
	{
		key: 'dashboard.social',
		label: 'Media sosial',
		group: 'Dashboard',
		path: '/app/social',
		order: 30,
		inherit: 'dashboard'
	},
	{
		key: 'dashboard.entities',
		label: 'Entitas & emiten',
		group: 'Dashboard',
		path: '/app/entities',
		order: 40,
		inherit: 'dashboard'
	},
	{
		key: 'dashboard.geospatial',
		label: 'Geospasial',
		group: 'Dashboard',
		path: '/app/geospatial',
		order: 45,
		inherit: 'dashboard.entities'
	},
	{
		key: 'dashboard.finance',
		label: 'Keuangan',
		group: 'Dashboard',
		path: '/app/finance',
		order: 50,
		inherit: 'dashboard'
	},
	{
		key: 'dashboard.emiten',
		label: 'Detail emiten',
		group: 'Dashboard',
		path: '/app/emiten',
		order: 55,
		inherit: 'dashboard.finance'
	},
	{
		key: 'dashboard.chat',
		label: 'Asisten AI',
		group: 'Dashboard',
		path: '/app/chat',
		order: 60,
		inherit: 'dashboard'
	},
	{ key: 'admin.users', label: 'Pengguna', group: 'Admin', path: '/app/admin/users', order: 900 },
	{
		key: 'admin.subscriptions',
		label: 'Langganan',
		group: 'Admin',
		path: '/app/admin/subscriptions',
		order: 905
	},
	{
		key: 'admin.roles',
		label: 'Role & akses',
		group: 'Admin',
		path: '/app/admin/roles',
		order: 910
	}
];
// Tier langganan = role. `user` adalah tier Free (role bawaan akun baru & langganan habis).
const TIER_MENUS = {
	user: ['dashboard'],
	standard: ['dashboard', 'dashboard.news', 'dashboard.social'],
	elite: [
		'dashboard',
		'dashboard.news',
		'dashboard.social',
		'dashboard.finance',
		'dashboard.emiten'
	],
	ultimate: [
		'dashboard',
		'dashboard.news',
		'dashboard.social',
		'dashboard.finance',
		'dashboard.emiten',
		'dashboard.entities',
		'dashboard.geospatial',
		'dashboard.chat'
	]
};
const TIER_NAMES = { user: 'Free', standard: 'Standard', elite: 'Elite', ultimate: 'Ultimate' };

const ROLES = [
	{
		slug: 'superadmin',
		name: 'Super Admin',
		description: 'Akses penuh, termasuk mengatur role dan menu.',
		system: true,
		menus: MENUS.map((m) => m.key)
	},
	{
		slug: 'admin',
		name: 'Admin',
		description: 'Mengelola pengguna.',
		system: true,
		menus: [
			'dashboard',
			'dashboard.news',
			'dashboard.social',
			'dashboard.entities',
			'dashboard.geospatial',
			'dashboard.finance',
			'dashboard.emiten',
			'dashboard.chat',
			'admin.users'
		]
	},
	// Tier langganan. Menu awal sama dengan TIERS di src/lib/tiers.ts.
	...Object.entries(TIER_MENUS).map(([slug, menus]) => ({
		slug,
		name: TIER_NAMES[slug],
		description: `Paket ${TIER_NAMES[slug]}.`,
		system: true,
		menus
	}))
];

const IS_AUTH = "@request.auth.id != ''";
const unset = (...fields) => fields.map((f) => `@request.body.${f}:isset = false`).join(' && ');
// Field yang hanya boleh diubah superadmin (tier, langganan) atau pengelola user (blokir).
const SELF_LOCKED = unset('role', 'plan_until', 'blocked', 'blocked_reason');
const STAFF_LOCKED = unset('role', 'plan_until');
const IS_SUPERADMIN = "@request.auth.role.slug = 'superadmin'";
// Izin dinamis: mengikuti menu yang diberikan ke role si pemanggil.
const CAN_USERS = "@request.auth.role.menus.key ?= 'admin.users'";
const CAN_ROLES = "@request.auth.role.menus.key ?= 'admin.roles'";
// Pengelola user (bukan superadmin) tidak boleh menyentuh/membuat superadmin.
const TARGET_NOT_SA = "role.slug != 'superadmin'";
const BODY_NO_SYSTEM = '(@request.body.system:isset = false || @request.body.system = false)';

export const RULES = {
	users: {
		listRule: `id = @request.auth.id || ${IS_SUPERADMIN} || ${CAN_USERS}`,
		viewRule: `id = @request.auth.id || ${IS_SUPERADMIN} || ${CAN_USERS}`,
		// Pendaftaran publik tetap dibuka, tapi tidak boleh menentukan role/tier/langganan/blokir.
		// Pengelola user (non-superadmin) hanya membuat akun Free.
		createRule: `(${SELF_LOCKED}) || ${IS_SUPERADMIN} || (${CAN_USERS} && ${STAFF_LOCKED})`,
		// Profil & sesi sendiri tanpa role/tier/blokir; superadmin bebas; pengelola user boleh
		// memblokir / memutus sesi user lain non-superadmin, tapi tidak mengubah role/tier.
		updateRule: `(id = @request.auth.id && ${SELF_LOCKED}) || ${IS_SUPERADMIN} || (${CAN_USERS} && id != @request.auth.id && ${TARGET_NOT_SA} && ${STAFF_LOCKED})`,
		deleteRule: `id = @request.auth.id || ${IS_SUPERADMIN} || (${CAN_USERS} && id != @request.auth.id && ${TARGET_NOT_SA})`,
		// Ubah email/password/verified milik user lain: hanya superadmin.
		manageRule: IS_SUPERADMIN,
		// Akun yang diblokir tidak bisa login maupun refresh token (berlaku juga untuk API Rust).
		authRule: 'blocked = false'
	},
	subscriptions: {
		// Riwayat langganan: user melihat miliknya; hanya superadmin yang mencatat/menghapus.
		listRule: `user = @request.auth.id || ${IS_SUPERADMIN}`,
		viewRule: `user = @request.auth.id || ${IS_SUPERADMIN}`,
		createRule: IS_SUPERADMIN,
		updateRule: null,
		deleteRule: IS_SUPERADMIN
	},
	roles: {
		listRule: IS_AUTH,
		viewRule: IS_AUTH,
		createRule: `(${IS_SUPERADMIN} || ${CAN_ROLES}) && ${BODY_NO_SYSTEM}`,
		// Role superadmin hanya bisa diubah superadmin; slug role sistem terkunci; flag system hanya via script.
		updateRule: `(${IS_SUPERADMIN} || (${CAN_ROLES} && slug != 'superadmin')) && @request.body.system:isset = false && (system = false || @request.body.slug:isset = false)`,
		deleteRule: `(${IS_SUPERADMIN} || ${CAN_ROLES}) && system = false`
	},
	menus: {
		// Menu didefinisikan oleh kode aplikasi; perubahan lewat script ini.
		listRule: IS_AUTH,
		viewRule: IS_AUTH,
		createRule: null,
		updateRule: null,
		deleteRule: null
	}
};

// ---------------------------------------------------------------------------
async function main() {
	token = (
		await api('POST', '/api/collections/_superusers/auth-with-password', {
			identity: env.POCKETBASE_EMAIL,
			password: env.POCKETBASE_PASSWORD
		})
	).token;
	console.log('✓ masuk sebagai superuser');

	// 1) menus
	let menus = await getCollection('menus');
	if (!menus) {
		menus = await api('POST', '/api/collections', {
			name: 'menus',
			type: 'base',
			fields: [
				{ name: 'key', type: 'text', required: true, max: 100, pattern: '^[a-z0-9_.-]+$' },
				{ name: 'label', type: 'text', required: true, max: 100 },
				{ name: 'group', type: 'text', max: 100 },
				{ name: 'path', type: 'text', max: 200 },
				{ name: 'icon', type: 'text', max: 50 },
				{ name: 'order', type: 'number', onlyInt: true },
				{ name: 'created', type: 'autodate', onCreate: true },
				{ name: 'updated', type: 'autodate', onCreate: true, onUpdate: true }
			],
			indexes: ['CREATE UNIQUE INDEX idx_menus_key ON menus (`key`)']
		});
		console.log('✓ collection menus dibuat');
	} else console.log('· collection menus sudah ada');

	// 2) roles
	let roles = await getCollection('roles');
	if (!roles) {
		roles = await api('POST', '/api/collections', {
			name: 'roles',
			type: 'base',
			fields: [
				{ name: 'slug', type: 'text', required: true, max: 50, pattern: '^[a-z0-9_-]+$' },
				{ name: 'name', type: 'text', required: true, max: 100 },
				{ name: 'description', type: 'text', max: 300 },
				{ name: 'system', type: 'bool' },
				{
					name: 'menus',
					type: 'relation',
					collectionId: menus.id,
					maxSelect: 999,
					cascadeDelete: false
				},
				{ name: 'created', type: 'autodate', onCreate: true },
				{ name: 'updated', type: 'autodate', onCreate: true, onUpdate: true }
			],
			indexes: ['CREATE UNIQUE INDEX idx_roles_slug ON roles (slug)']
		});
		console.log('✓ collection roles dibuat');
	} else console.log('· collection roles sudah ada');

	// 3) users.role + rule anti eskalasi hak akses
	const users = await getCollection('users');
	const USER_FIELDS = [
		{ name: 'role', type: 'relation', collectionId: roles.id, maxSelect: 1, cascadeDelete: false },
		// Blokir akun
		{ name: 'blocked', type: 'bool' },
		{ name: 'blocked_reason', type: 'text', max: 300 },
		// Akhir masa langganan tier; kosong = tanpa batas
		{ name: 'plan_until', type: 'date' },
		// Kunci 1 perangkat + 1 IP (hash id sesi, IP, user agent, waktu login)
		{ name: 'session_id', type: 'text', max: 100 },
		{ name: 'session_ip', type: 'text', max: 100 },
		{ name: 'session_ua', type: 'text', max: 300 },
		{ name: 'session_at', type: 'date' }
	];
	const missing = USER_FIELDS.filter((f) => !users.fields.some((u) => u.name === f.name));
	await api('PATCH', '/api/collections/users', {
		fields: [...users.fields, ...missing],
		...RULES.users,
		passwordAuth: { enabled: true, identityFields: ['email'] },
		oauth2: { ...users.oauth2, enabled: false },
		mfa: { enabled: true, duration: 600, rule: '' },
		otp: {
			...users.otp,
			enabled: true,
			duration: 600,
			length: 6,
			emailTemplate: {
				subject: 'Kode verifikasi Nuradata 360',
				body: '<p>Kode verifikasi Anda adalah <strong>{OTP}</strong>.</p><p>Kode ini berlaku selama 10 menit. Jangan bagikan kode ini kepada siapa pun.</p>'
			}
		}
	});
	console.log(
		missing.length
			? `✓ field users ditambahkan: ${missing.map((f) => f.name).join(', ')} + rule diperbarui`
			: '✓ rule users diperbarui'
	);

	// 3b) riwayat langganan
	const subs = await getCollection('subscriptions');
	if (!subs) {
		await api('POST', '/api/collections', {
			name: 'subscriptions',
			type: 'base',
			fields: [
				{
					name: 'user',
					type: 'relation',
					collectionId: users.id,
					maxSelect: 1,
					required: true,
					cascadeDelete: true
				},
				{
					name: 'role',
					type: 'relation',
					collectionId: roles.id,
					maxSelect: 1,
					required: true,
					cascadeDelete: false
				},
				{ name: 'starts', type: 'date' },
				{ name: 'ends', type: 'date', required: true },
				{ name: 'amount', type: 'number', min: 0 },
				{ name: 'note', type: 'text', max: 500 },
				{
					name: 'admin',
					type: 'relation',
					collectionId: users.id,
					maxSelect: 1,
					cascadeDelete: false
				},
				{ name: 'created', type: 'autodate', onCreate: true },
				{ name: 'updated', type: 'autodate', onCreate: true, onUpdate: true }
			],
			indexes: ['CREATE INDEX idx_subscriptions_user ON subscriptions (user)'],
			...RULES.subscriptions
		});
		console.log('✓ collection subscriptions dibuat');
	} else {
		await api('PATCH', '/api/collections/subscriptions', RULES.subscriptions);
		console.log('· collection subscriptions sudah ada (rule diperbarui)');
	}

	// 4) rule menus & roles (setelah users.role ada, karena rule merujuknya)
	for (const name of ['menus', 'roles']) {
		await api('PATCH', `/api/collections/${name}`, RULES[name]);
	}
	console.log('✓ rule menus & roles diperbarui (izin mengikuti menu role)');

	// 5) seed menu — label/grup/path/urutan mengikuti kode; menu baru diwariskan (lihat `inherit`)
	const menuIds = {};
	const created = [];
	for (const { inherit, ...m } of MENUS) {
		const found = await api('GET', `/api/collections/menus/records?filter=${q(`key='${m.key}'`)}`);
		const old = found.items[0];
		if (!old) {
			const rec = await api('POST', '/api/collections/menus/records', m);
			menuIds[m.key] = rec.id;
			if (inherit) created.push({ key: m.key, inherit });
			console.log(`✓ menu ${m.key} dibuat`);
			continue;
		}
		menuIds[m.key] = old.id;
		const changed = ['label', 'group', 'path', 'order'].some(
			(k) => (old[k] ?? '') !== (m[k] ?? '')
		);
		if (changed) {
			await api('PATCH', `/api/collections/menus/records/${old.id}`, m);
			console.log(`✓ menu ${m.key} diperbarui`);
		} else console.log(`· menu ${m.key} sudah ada`);
	}
	for (const { key, inherit } of created) {
		const holders = await api(
			'GET',
			`/api/collections/roles/records?perPage=500&filter=${q(`menus ~ '${menuIds[inherit]}'`)}`
		);
		for (const r of holders.items) {
			if (r.menus.includes(menuIds[key])) continue;
			await api('PATCH', `/api/collections/roles/records/${r.id}`, { 'menus+': menuIds[key] });
			console.log(`✓ role ${r.slug} mewarisi ${key} dari ${inherit}`);
		}
	}

	// 6) seed role (menu role yang sudah ada tidak ditimpa — bisa sudah diatur superadmin)
	const roleIds = {};
	for (const r of ROLES) {
		const found = await api(
			'GET',
			`/api/collections/roles/records?filter=${q(`slug='${r.slug}'`)}`
		);
		if (found.items[0]) {
			roleIds[r.slug] = found.items[0].id;
			if (r.slug === 'user' && found.items[0].name !== r.name) {
				// Sekali saja: role `user` lama (semua menu) menjadi tier Free.
				await api('PATCH', `/api/collections/roles/records/${found.items[0].id}`, {
					name: r.name,
					description: r.description,
					menus: r.menus.map((k) => menuIds[k])
				});
				console.log(`✓ role user dijadikan tier ${r.name} (menu: ${r.menus.join(', ')})`);
				continue;
			}
			if (r.slug === 'superadmin') {
				// superadmin selalu punya semua menu
				await api('PATCH', `/api/collections/roles/records/${found.items[0].id}`, {
					menus: Object.values(menuIds)
				});
			}
			console.log(`· role ${r.slug} sudah ada`);
			continue;
		}
		const rec = await api('POST', '/api/collections/roles/records', {
			...r,
			menus: r.menus.map((k) => menuIds[k])
		});
		roleIds[r.slug] = rec.id;
		console.log(`✓ role ${r.slug} dibuat`);
	}

	// 7) masa transisi untuk akun lama
	if (typeof args['trial-existing'] === 'string') {
		const [tier, days] = args['trial-existing'].split(':');
		if (!roleIds[tier] || !(Number(days) > 0)) {
			throw new Error('--trial-existing=<standard|elite|ultimate>:<hari>');
		}
		const until = new Date(Date.now() + Number(days) * 86_400_000).toISOString();
		const filter = q(`role = '' || role = '${roleIds.user}'`);
		let count = 0;
		// Akun yang sudah diubah tidak lagi cocok filter, jadi selalu ambil halaman pertama.
		for (;;) {
			const free = await api(
				'GET',
				`/api/collections/users/records?perPage=200&fields=id&filter=${filter}`
			);
			if (!free.items.length) break;
			for (const u of free.items) {
				await api('PATCH', `/api/collections/users/records/${u.id}`, {
					role: roleIds[tier],
					plan_until: until
				});
			}
			count += free.items.length;
		}
		console.log(`✓ ${count} akun Free diberi ${tier} sampai ${until}`);
	}

	// 8) superadmin
	if (typeof args.superadmin === 'string') {
		const email = args.superadmin.trim().toLowerCase();
		const found = await api(
			'GET',
			`/api/collections/users/records?filter=${q(`email='${email}'`)}`
		);
		if (found.items[0]) {
			await api('PATCH', `/api/collections/users/records/${found.items[0].id}`, {
				role: roleIds.superadmin,
				verified: true
			});
			console.log(`✓ ${email} sudah ada → diangkat jadi superadmin (password tidak diubah)`);
		} else {
			const password = crypto.randomBytes(18).toString('base64url');
			await api('POST', '/api/collections/users/records', {
				email,
				name: typeof args.name === 'string' ? args.name : 'Super Admin',
				password,
				passwordConfirm: password,
				verified: true,
				emailVisibility: false,
				role: roleIds.superadmin
			});
			console.log(`✓ superadmin dibuat: ${email}`);
			console.log(`  password sementara: ${password}`);
			console.log('  → segera ganti setelah login pertama.');
		}
	}
}

if (import.meta.url === `file://${process.argv[1]}`)
	main().catch((e) => {
		console.error('✗', e.message);
		process.exit(1);
	});
