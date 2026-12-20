import { redirect } from '@sveltejs/kit';
import { SESSION_COOKIE } from '#lib/server/session.js';
import type { RequestHandler } from './$types';

// Hanya POST, supaya logout tidak bisa dipicu lewat link/gambar (CSRF dicek SvelteKit).
export const POST: RequestHandler = ({ locals, cookies }) => {
	locals.pb.authStore.clear();
	cookies.delete(SESSION_COOKIE, { path: '/' });
	redirect(303, '/');
};
