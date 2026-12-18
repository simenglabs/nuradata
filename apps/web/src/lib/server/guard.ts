import { error, redirect } from '@sveltejs/kit';
import { can, type SessionUser } from './pocketbase.js';

/** Wajib login; kembalikan user. */
export function requireUser(locals: App.Locals, url: URL): SessionUser {
	if (!locals.user) {
		redirect(303, `/login?redirectTo=${encodeURIComponent(url.pathname + url.search)}`);
	}
	return locals.user;
}

/** Wajib login dan punya akses ke menu `key`. */
export function requireMenu(locals: App.Locals, url: URL, key: string): SessionUser {
	const user = requireUser(locals, url);
	if (!can(user, key)) error(403, 'Anda tidak punya akses ke halaman ini.');
	return user;
}
