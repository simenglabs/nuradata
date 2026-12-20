import crypto from 'node:crypto';
import { fail } from '@sveltejs/kit';
import { requireMenu } from '#lib/server/guard.js';
import { formText, pbMessage } from '#lib/server/pocketbase.js';
import type { Actions, PageServerLoad } from './$types';

const PER_PAGE = 20;
const MENU = 'admin.users';

type RoleRec = { id: string; slug: string; name: string };
type UserRec = {
	id: string;
	email: string;
	name: string;
	verified: boolean;
	created?: string;
	role: string;
	blocked?: boolean;
	blocked_reason?: string;
	plan_until?: string;
	session_ip?: string;
	session_ua?: string;
	session_at?: string;
	expand?: { role?: RoleRec };
};

export const load: PageServerLoad = async ({ locals, url }) => {
	const me = requireMenu(locals, url, MENU);
	const q = url.searchParams.get('q')?.trim() ?? '';
	const page = Math.max(1, Number(url.searchParams.get('page')) || 1);
	const pb = locals.pb;

	const [list, roles] = await Promise.all([
		pb.collection('users').getList<UserRec>(page, PER_PAGE, {
			sort: '-created',
			expand: 'role',
			filter: q ? pb.filter('email ~ {:q} || name ~ {:q}', { q }) : ''
		}),
		pb.collection('roles').getFullList<RoleRec>({ sort: 'name', fields: 'id,slug,name' })
	]);

	return {
		q,
		page: list.page,
		totalPages: list.totalPages,
		totalItems: list.totalItems,
		isSuperadmin: me.role === 'superadmin',
		meId: me.id,
		roles,
		users: list.items.map((u) => ({
			id: u.id,
			email: u.email,
			name: u.name,
			verified: u.verified,
			created: u.created,
			roleId: u.role || '',
			roleSlug: u.expand?.role?.slug ?? '',
			roleName: u.expand?.role?.name ?? '',
			blocked: u.blocked === true,
			blockedReason: u.blocked_reason ?? '',
			planUntil: u.plan_until ?? '',
			sessionIp: u.session_ip ?? '',
			sessionUa: u.session_ua ?? '',
			sessionAt: u.session_at ?? ''
		}))
	};
};

/** Target aksi blokir/sesi: bukan diri sendiri, dan superadmin tidak bisa disentuh. */
async function checkTarget(locals: App.Locals, meId: string, id: string, action: string) {
	if (!id) return fail(400, { action, message: 'Pengguna tidak ditemukan.' });
	if (id === meId) return fail(400, { action, message: 'Tidak bisa dilakukan pada akun sendiri.' });
	const target = await locals.pb
		.collection('users')
		.getOne<UserRec>(id, { expand: 'role', fields: 'id,expand.role.slug' });
	if (target.expand?.role?.slug === 'superadmin') {
		return fail(403, { action, message: 'Akun superadmin tidak bisa diblokir atau diputus.' });
	}
	return null;
}

export const actions: Actions = {
	/** Ganti role/tier: hanya superadmin (tier adalah paket berbayar). */
	setRole: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		if (me.role !== 'superadmin') {
			return fail(403, { action: 'setRole', message: 'Hanya superadmin yang bisa mengubah role.' });
		}
		const form = await request.formData();
		const id = formText(form, 'id');
		const role = formText(form, 'role');
		if (!id) return fail(400, { action: 'setRole', message: 'Pengguna tidak ditemukan.' });
		if (id === me.id) {
			return fail(400, { action: 'setRole', message: 'Anda tidak bisa mengubah role sendiri.' });
		}
		try {
			await locals.pb.collection('users').update(id, { role: role || null });
		} catch (err) {
			return fail(400, { action: 'setRole', message: pbMessage(err) });
		}
		return { action: 'setRole', ok: true, message: 'Role diperbarui.' };
	},

	block: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		const form = await request.formData();
		const id = formText(form, 'id');
		const reason = formText(form, 'reason').trim().slice(0, 300);
		try {
			const denied = await checkTarget(locals, me.id, id, 'block');
			if (denied) return denied;
			// Kosongkan sesi juga, supaya akun langsung keluar dari perangkatnya.
			await locals.pb
				.collection('users')
				.update(id, { blocked: true, blocked_reason: reason, session_id: '' });
		} catch (err) {
			return fail(400, { action: 'block', message: pbMessage(err) });
		}
		return { action: 'block', ok: true, message: 'Akun diblokir dan dikeluarkan dari sesinya.' };
	},

	unblock: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		const form = await request.formData();
		const id = formText(form, 'id');
		try {
			const denied = await checkTarget(locals, me.id, id, 'unblock');
			if (denied) return denied;
			await locals.pb.collection('users').update(id, { blocked: false, blocked_reason: '' });
		} catch (err) {
			return fail(400, { action: 'unblock', message: pbMessage(err) });
		}
		return { action: 'unblock', ok: true, message: 'Blokir dibuka.' };
	},

	/** Paksa keluar: hapus kunci sesi, perangkat yang sedang login langsung keluar. */
	resetSession: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		const form = await request.formData();
		const id = formText(form, 'id');
		try {
			const denied = await checkTarget(locals, me.id, id, 'resetSession');
			if (denied) return denied;
			await locals.pb
				.collection('users')
				.update(id, { session_id: '', session_ip: '', session_ua: '', session_at: '' });
		} catch (err) {
			return fail(400, { action: 'resetSession', message: pbMessage(err) });
		}
		return { action: 'resetSession', ok: true, message: 'Sesi diputus.' };
	},

	create: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		const form = await request.formData();
		const name = formText(form, 'name').trim();
		const email = formText(form, 'email').trim().toLowerCase();
		const role = formText(form, 'role');
		if (!email) return fail(400, { action: 'create', name, email, message: 'Email wajib diisi.' });
		if (me.role !== 'superadmin' && role) {
			return fail(403, {
				action: 'create',
				name,
				email,
				message: 'Hanya superadmin yang bisa menentukan role. Akun baru dibuat sebagai Free.'
			});
		}
		try {
			const password = crypto.randomBytes(15).toString('base64url');
			await locals.pb.collection('users').create({
				name,
				email,
				password,
				passwordConfirm: password,
				emailVisibility: false,
				...(role ? { role } : {})
			});
			return {
				action: 'create',
				ok: true,
				message: `Akun ${email} dibuat.`,
				secret: { email, password }
			};
		} catch (err) {
			return fail(400, { action: 'create', name, email, message: pbMessage(err) });
		}
	},

	resetPassword: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		if (me.role !== 'superadmin') {
			return fail(403, {
				action: 'resetPassword',
				message: 'Hanya superadmin yang bisa mereset password.'
			});
		}
		const form = await request.formData();
		const id = formText(form, 'id');
		const email = formText(form, 'email');
		if (id === me.id) {
			return fail(400, {
				action: 'resetPassword',
				message: 'Gunakan halaman profil untuk password sendiri.'
			});
		}
		try {
			const password = crypto.randomBytes(15).toString('base64url');
			await locals.pb.collection('users').update(id, { password, passwordConfirm: password });
			return {
				action: 'resetPassword',
				ok: true,
				message: `Password ${email} direset.`,
				secret: { email, password }
			};
		} catch (err) {
			return fail(400, { action: 'resetPassword', message: pbMessage(err) });
		}
	},

	delete: async ({ request, locals, url }) => {
		const me = requireMenu(locals, url, MENU);
		const form = await request.formData();
		const id = formText(form, 'id');
		if (id === me.id)
			return fail(400, {
				action: 'delete',
				message: 'Anda tidak bisa menghapus akun sendiri di sini.'
			});
		try {
			await locals.pb.collection('users').delete(id);
		} catch (err) {
			return fail(400, { action: 'delete', message: pbMessage(err) });
		}
		return { action: 'delete', ok: true, message: 'Pengguna dihapus.' };
	}
};
