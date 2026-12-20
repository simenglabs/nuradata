import { fail } from '@sveltejs/kit';
import { requireMenu } from '#lib/server/guard.js';
import { formText, pbMessage } from '#lib/server/pocketbase.js';
import type { Actions, PageServerLoad } from './$types';

const MENU = 'admin.roles';

type RoleRec = {
	id: string;
	slug: string;
	name: string;
	description: string;
	system: boolean;
	menus: string[];
};
type MenuRec = { id: string; key: string; label: string; group: string; order: number };

const slugify = (s: string) =>
	s
		.toLowerCase()
		.normalize('NFKD')
		.replace(/[^\w\s-]/g, '')
		.trim()
		.replace(/[\s_]+/g, '-')
		.replace(/-+/g, '-')
		.slice(0, 50);

export const load: PageServerLoad = async ({ locals, url }) => {
	const me = requireMenu(locals, url, MENU);
	const pb = locals.pb;
	const [roles, menus] = await Promise.all([
		pb.collection('roles').getFullList<RoleRec>({ sort: 'name' }),
		pb.collection('menus').getFullList<MenuRec>({ sort: 'order,label' })
	]);

	// Jumlah pengguna per role (butuh izin melihat user; kalau tidak, tampilkan tanpa angka).
	const counts: Record<string, number | null> = {};
	await Promise.all(
		roles.map(async (r) => {
			counts[r.id] = await pb
				.collection('users')
				.getList(1, 1, { filter: pb.filter('role = {:id}', { id: r.id }), fields: 'id' })
				.then((l) => l.totalItems)
				.catch(() => null);
		})
	);

	const rank = (r: RoleRec) =>
		({ superadmin: 0, admin: 1, user: 2, standard: 3, elite: 4, ultimate: 5 })[r.slug] ??
		(r.system ? 6 : 7);
	roles.sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name));

	return {
		isSuperadmin: me.role === 'superadmin',
		myRole: me.role,
		roles: roles.map((r) => ({
			id: r.id,
			slug: r.slug,
			name: r.name,
			description: r.description,
			system: r.system,
			menus: r.menus ?? [],
			users: counts[r.id] ?? null
		})),
		menus: menus.map((m) => ({ id: m.id, key: m.key, label: m.label, group: m.group }))
	};
};

export const actions: Actions = {
	/** Simpan seluruh matriks role × menu. Checkbox bernama `perm` dengan nilai `roleId:menuId`. */
	savePermissions: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		const form = await request.formData();
		const checked = new Set(form.getAll('perm').filter((v): v is string => typeof v === 'string'));
		const pb = locals.pb;

		const [roles, menus] = await Promise.all([
			pb.collection('roles').getFullList<RoleRec>(),
			pb.collection('menus').getFullList<MenuRec>({ fields: 'id,key' })
		]);
		const menuKey = new Map(menus.map((m) => [m.id, m.key]));
		let changed = 0;

		try {
			for (const role of roles) {
				if (role.slug === 'superadmin') continue; // selalu semua menu
				const next = menus.map((m) => m.id).filter((mid) => checked.has(`${role.id}:${mid}`));
				const prev = [...(role.menus ?? [])].sort();
				if (JSON.stringify([...next].sort()) === JSON.stringify(prev)) continue;

				// Cegah pengelola role (non-superadmin) mengunci dirinya sendiri.
				if (
					me.role !== 'superadmin' &&
					role.slug === me.role &&
					!next.some((mid) => menuKey.get(mid) === MENU)
				) {
					return fail(400, {
						message: `Akses "Role & akses" tidak bisa dicabut dari role Anda sendiri (${role.name}).`
					});
				}
				await pb.collection('roles').update(role.id, { menus: next });
				changed++;
			}
		} catch (err) {
			return fail(400, { message: pbMessage(err) });
		}
		return {
			ok: true,
			message: changed ? `Akses ${changed} role diperbarui.` : 'Tidak ada perubahan.'
		};
	},

	create: async ({ request, locals, url }) => {
		requireMenu(locals, url, MENU);
		const form = await request.formData();
		const name = formText(form, 'name').trim();
		const description = formText(form, 'description').trim();
		const slug = slugify(formText(form, 'slug') || name);
		if (!name || !slug)
			return fail(400, { action: 'create', name, description, message: 'Nama role wajib diisi.' });
		try {
			await locals.pb.collection('roles').create({ name, slug, description, menus: [] });
		} catch (err) {
			const msg = pbMessage(err);
			return fail(400, {
				action: 'create',
				name,
				description,
				message: /unik|unique|not_unique|sudah/i.test(msg) ? `Slug "${slug}" sudah dipakai.` : msg
			});
		}
		return { ok: true, message: `Role ${name} dibuat. Atur aksesnya di tabel di bawah.` };
	},

	update: async ({ request, locals, url }) => {
		requireMenu(locals, url, MENU);
		const form = await request.formData();
		const id = formText(form, 'id');
		const name = formText(form, 'name').trim();
		const description = formText(form, 'description').trim();
		if (!name) return fail(400, { message: 'Nama role wajib diisi.' });
		try {
			await locals.pb.collection('roles').update(id, { name, description });
		} catch (err) {
			return fail(400, { message: pbMessage(err) });
		}
		return { ok: true, message: 'Role diperbarui.' };
	},

	delete: async ({ request, locals, url }) => {
		requireMenu(locals, url, MENU);
		const form = await request.formData();
		const id = formText(form, 'id');
		try {
			await locals.pb.collection('roles').delete(id);
		} catch (err) {
			return fail(400, { message: pbMessage(err) });
		}
		return { ok: true, message: 'Role dihapus. Penggunanya kembali ke role bawaan.' };
	}
};
