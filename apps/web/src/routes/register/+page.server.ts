import { fail, redirect } from '@sveltejs/kit';
import { authChallenge, beginChallenge, finishChallenge } from '#lib/server/auth-challenge.js';
import { ClientResponseError, fieldErrors, formText } from '#lib/server/pocketbase.js';
import { registerByIp, tooMany } from '#lib/server/ratelimit.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = ({ locals, cookies, setHeaders }) => {
	if (locals.user) redirect(303, '/app');
	setHeaders({ 'cache-control': 'no-store' });
	return { challenge: authChallenge(cookies, '/register') };
};

export const actions: Actions = {
	default: async (event) => {
		const { request, locals, getClientAddress } = event;
		if (locals.user) redirect(303, '/app');
		const form = await request.formData();
		if (formText(form, 'operation')) return finishChallenge(event, '/register', form, '/app');

		const name = formText(form, 'name').trim();
		const email = formText(form, 'email').trim().toLowerCase();
		const password = formText(form, 'password');

		const errors: Record<string, string> = {};
		if (!name || name.length > 255) errors.name = 'Isi nama lengkap (maksimal 255 karakter).';
		if (!email || email.length > 254) errors.email = 'Isi alamat email yang valid.';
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
			return fail(503, {
				name,
				email,
				message: 'Layanan pendaftaran sedang tidak tersedia. Coba lagi nanti.'
			});
		}

		return beginChallenge(event, '/register', email, password);
	}
};
