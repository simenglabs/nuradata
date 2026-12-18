import { redirect } from '@sveltejs/kit';
import type { RequestHandler } from './$types';

// Hanya POST, supaya logout tidak bisa dipicu lewat link/gambar (CSRF dicek SvelteKit).
export const POST: RequestHandler = ({ locals }) => {
	locals.pb.authStore.clear();
	redirect(303, '/');
};
