import { fail, redirect } from '@sveltejs/kit';
import { authChallenge, beginChallenge, finishChallenge } from '#lib/server/auth-challenge.js';
import { formText } from '#lib/server/pocketbase.js';
import { safeRedirect } from '#lib/server/redirect.js';
import { loginByEmail, loginByIp, tooMany } from '#lib/server/ratelimit.js';
import { isKickReason, KICK_MESSAGES } from '#lib/server/session.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = ({ locals, url, cookies, setHeaders }) => {
	if (locals.user) redirect(303, safeRedirect(url.searchParams.get('redirectTo')));
	setHeaders({ 'cache-control': 'no-store' });
	const reason = url.searchParams.get('reason');
	const notice = isKickReason(reason)
		? KICK_MESSAGES[reason]
		: url.searchParams.get('verification') === 'expired'
			? 'Sesi kode sudah berakhir. Masuk dengan akun yang baru dibuat untuk meminta kode baru.'
			: '';
	return { notice, challenge: authChallenge(cookies, '/login') };
};

export const actions: Actions = {
	default: async (event) => {
		const { request, locals, url, getClientAddress } = event;
		const target = safeRedirect(url.searchParams.get('redirectTo'));
		if (locals.user) redirect(303, target);
		const form = await request.formData();
		if (formText(form, 'operation')) return finishChallenge(event, '/login', form, target);

		const email = formText(form, 'email').trim().toLowerCase();
		const password = formText(form, 'password');
		if (!email || email.length > 254 || !password) {
			return fail(400, { email, message: 'Isi email dan kata sandi yang valid.' });
		}

		const wait = loginByIp.take(getClientAddress()) || loginByEmail.take(email);
		if (wait) return fail(429, { email, message: tooMany(wait) });
		return beginChallenge(event, '/login', email, password);
	}
};
