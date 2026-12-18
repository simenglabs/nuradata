import { fail, redirect } from '@sveltejs/kit';
import { ClientResponseError, formText, USER_EXPAND } from '#lib/server/pocketbase.js';
import { safeRedirect } from '#lib/server/redirect.js';
import { loginByEmail, loginByIp, tooMany } from '#lib/server/ratelimit.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = ({ locals, url }) => {
	if (locals.user) redirect(303, safeRedirect(url.searchParams.get('redirectTo')));
};

export const actions: Actions = {
	default: async ({ request, locals, url, getClientAddress }) => {
		const form = await request.formData();
		const email = formText(form, 'email').trim();
		const password = formText(form, 'password');

		if (!email || !password) {
			return fail(400, { email, message: 'Email dan kata sandi wajib diisi.' });
		}

		const wait =
			loginByIp.take(getClientAddress()) || loginByEmail.take(email.toLowerCase().slice(0, 254));
		if (wait) return fail(429, { email, message: tooMany(wait) });

		try {
			await locals.pb
				.collection('users')
				.authWithPassword(email, password, { expand: USER_EXPAND });
		} catch (err) {
			if (err instanceof ClientResponseError && err.status === 400) {
				return fail(400, { email, message: 'Email atau kata sandi salah.' });
			}
			console.error('[auth] login gagal', err);
			return fail(503, { email, message: 'Layanan masuk sedang tidak tersedia. Coba lagi nanti.' });
		}

		redirect(303, safeRedirect(url.searchParams.get('redirectTo')));
	}
};
