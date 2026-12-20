import { error, redirect } from '@sveltejs/kit';
import { can, type SessionUser } from './pocketbase.js';

/** Wajib login; kembalikan user. */
export function requireUser(locals: App.Locals, url: URL): SessionUser {
	if (!locals.user) {
		const qs = new URLSearchParams({ redirectTo: url.pathname + url.search });
		if (locals.kicked) qs.set('reason', locals.kicked);
		redirect(303, `/login?${qs}`);
	}
	return locals.user;
}

/**
 * Wajib login dan punya akses ke menu `key`. Menu dashboard yang terkunci oleh tier
 * diarahkan ke halaman paket. Endpoint (+server) memakai `upgrade: false` agar
 * mendapat 403, bukan redirect HTML.
 */
export function requireMenu(
	locals: App.Locals,
	url: URL,
	key: string,
	{ upgrade = true }: { upgrade?: boolean } = {}
): SessionUser {
	const user = requireUser(locals, url);
	if (!can(user, key)) {
		if (upgrade && key.startsWith('dashboard')) {
			redirect(303, `/app/upgrade?menu=${encodeURIComponent(key)}`);
		}
		error(403, 'Anda tidak punya akses ke halaman ini.');
	}
	return user;
}

/** Wajib superadmin. */
export function requireSuperadmin(locals: App.Locals, url: URL): SessionUser {
	const user = requireUser(locals, url);
	if (user.role !== 'superadmin') error(403, 'Halaman ini khusus superadmin.');
	return user;
}
