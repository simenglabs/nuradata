import { fail, redirect } from '@sveltejs/kit';
import { ClientResponseError, fieldErrors, formText, USER_EXPAND } from '#lib/server/pocketbase.js';
import { registerByIp, tooMany } from '#lib/server/ratelimit.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = ({ locals }) => {
	if (locals.user) redirect(303, '/app');
};

export const actions: Actions = {
	default: async ({ request, locals, getClientAddress }) => {
		const form = await request.formData();
		const name = formText(form, 'name').trim();
		const email = formText(form, 'email').trim();
		const password = formText(form, 'password');

		const errors: Record<string, string> = {};
		if (!name) errors.name = 'Wajib diisi.';
		if (!email) errors.email = 'Wajib diisi.';
		if (password.length < 8) errors.password = 'Kata sandi minimal 8 karakter.';
		if (Object.keys(errors).length) return fail(400, { name, email, errors });

		const wait = registerByIp.take(getClientAddress());
		if (wait) return fail(429, { name, email, message: tooMany(wait) });

		try {
			await locals.pb.collection('users').create({
				name,
				email,
				password,
				passwordConfirm: password
			});
		} catch (err) {
			if (err instanceof ClientResponseError && err.status === 400) {
				const fe = fieldErrors(err);
				return fail(400, {
					name,
					email,
					errors: fe,
					message: Object.keys(fe).length ? undefined : 'Pendaftaran gagal. Periksa data Anda.'
				});
			}
			console.error('[auth] registrasi gagal', err);
			return fail(503, {
				name,
				email,
				message: 'Layanan pendaftaran sedang tidak tersedia. Coba lagi nanti.'
			});
		}

		// Langsung masuk setelah akun dibuat.
		try {
			await locals.pb
				.collection('users')
				.authWithPassword(email, password, { expand: USER_EXPAND });
		} catch (err) {
			console.error('[auth] login setelah registrasi gagal', err);
			redirect(303, '/login');
		}

		redirect(303, '/app');
	}
};
