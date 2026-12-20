import { fail, redirect, type Cookies, type RequestEvent } from '@sveltejs/kit';
import { dev } from '$app/env';
import { ClientResponseError, createPocketBase, formText, USER_EXPAND } from './pocketbase.js';
import { Limiter, tooMany } from './ratelimit.js';
import { bindSession, KICK_MESSAGES } from './session.js';

const COOKIE = 'nd_auth_challenge';
const DURATION = 10 * 60;
const RESEND_DELAY = 60;
const resendByIp = new Limiter(5, 3);
const resendByEmail = new Limiter(1, 1);
const verifyByIp = new Limiter(10, 8);
const verifyByEmail = new Limiter(5 / 3, 5);

type AuthRoute = '/login' | '/register';
type Challenge = {
	email: string;
	mfaId: string;
	otpId: string;
	expiresAt: number;
	sentAt: number;
};

function read(cookies: Cookies, path: AuthRoute): Challenge | null {
	const raw = cookies.get(COOKIE);
	if (!raw) return null;
	try {
		const value = JSON.parse(raw) as Partial<Challenge> | null;
		if (
			value &&
			typeof value.email === 'string' &&
			value.email.length <= 254 &&
			typeof value.mfaId === 'string' &&
			value.mfaId &&
			typeof value.otpId === 'string' &&
			typeof value.expiresAt === 'number' &&
			value.expiresAt > Date.now() &&
			typeof value.sentAt === 'number'
		) {
			return value as Challenge;
		}
	} catch {
		// Cookie lama atau rusak diperlakukan sebagai sesi yang sudah berakhir.
	}
	cookies.delete(COOKIE, { path });
	return null;
}

function save(cookies: Cookies, path: AuthRoute, challenge: Challenge) {
	cookies.set(COOKIE, JSON.stringify(challenge), {
		path,
		httpOnly: true,
		secure: !dev,
		sameSite: 'lax',
		maxAge: Math.max(1, Math.ceil((challenge.expiresAt - Date.now()) / 1000))
	});
}

const view = (challenge: Challenge) => ({ email: challenge.email, sent: !!challenge.otpId });

export function authChallenge(cookies: Cookies, path: AuthRoute) {
	const challenge = read(cookies, path);
	return challenge ? view(challenge) : null;
}

const statusOf = (err: unknown) => (err instanceof ClientResponseError ? err.status : 0);

async function sendCode(
	event: RequestEvent,
	path: AuthRoute,
	challenge: Challenge,
	resend = false
) {
	try {
		const { otpId } = await event.locals.pb.collection('users').requestOTP(challenge.email);
		const updated = { ...challenge, otpId, sentAt: Date.now() };
		save(event.cookies, path, updated);
		if (resend) {
			return {
				challenge: view(updated),
				deliveryNotice: 'Kode baru diminta. Periksa kotak masuk email Anda.'
			};
		}
	} catch (err) {
		return fail(statusOf(err) === 429 ? 429 : 503, {
			challenge: view(challenge),
			message:
				statusOf(err) === 429
					? 'Terlalu banyak permintaan kode. Tunggu sebentar lalu coba lagi.'
					: 'Kode belum bisa dikirim. Coba kirim ulang.'
		});
	}
	redirect(303, event.url.pathname + event.url.search);
}

export async function beginChallenge(
	event: RequestEvent,
	path: AuthRoute,
	email: string,
	password: string
) {
	// Klien terpisah agar konfigurasi tanpa MFA tidak dapat menerbitkan cookie sesi web.
	const users = createPocketBase().collection('users');
	let mfaId: string;
	try {
		await users.authWithPassword(email, password);
		return fail(503, { email, message: 'Verifikasi email sedang tidak tersedia.' });
	} catch (err) {
		const candidate: unknown = err instanceof ClientResponseError ? err.response?.mfaId : null;
		if (statusOf(err) !== 401 || typeof candidate !== 'string' || !candidate) {
			if (statusOf(err) === 403) {
				return fail(403, { email, message: KICK_MESSAGES.blocked });
			}
			if (statusOf(err) === 400) {
				return fail(400, { email, message: 'Email atau kata sandi salah.' });
			}
			return fail(503, { email, message: 'Layanan autentikasi sedang tidak tersedia.' });
		}
		mfaId = candidate;
	}

	const challenge = { email, mfaId, otpId: '', expiresAt: Date.now() + DURATION * 1000, sentAt: 0 };
	save(event.cookies, path, challenge);
	return sendCode(event, path, challenge);
}

export async function finishChallenge(
	event: RequestEvent,
	path: AuthRoute,
	form: FormData,
	target: string
) {
	const { cookies, locals, request, url, getClientAddress } = event;
	const operation = formText(form, 'operation');
	if (operation === 'cancel') {
		cookies.delete(COOKIE, { path });
		if (path === '/register') redirect(303, '/login');
		redirect(303, url.pathname + url.search);
	}

	const challenge = read(cookies, path);
	if (!challenge) {
		if (path === '/register') redirect(303, '/login?verification=expired');
		return fail(400, {
			challenge: null,
			message: 'Sesi kode sudah berakhir. Masukkan kata sandi untuk meminta kode baru.'
		});
	}
	const current = { challenge: view(challenge) };
	const ip = getClientAddress();
	const email = challenge.email.toLowerCase();

	if (operation === 'resend') {
		const cooldown = Math.max(
			0,
			Math.ceil((challenge.sentAt + RESEND_DELAY * 1000 - Date.now()) / 1000)
		);
		const wait = cooldown || resendByIp.take(ip) || resendByEmail.take(email);
		if (wait) return fail(429, { ...current, message: tooMany(wait) });
		return sendCode(event, path, challenge, true);
	}
	if (operation !== 'verify' || !challenge.otpId) {
		return fail(400, { ...current, message: 'Minta kode verifikasi terlebih dahulu.' });
	}

	const code = formText(form, 'code').trim();
	if (!/^\d{6}$/.test(code)) {
		return fail(400, { ...current, errors: { code: 'Masukkan kode 6 digit.' } });
	}
	const wait = verifyByIp.take(ip) || verifyByEmail.take(email);
	if (wait) return fail(429, { ...current, message: tooMany(wait) });

	const pb = createPocketBase();
	try {
		const { record } = await pb.collection('users').authWithOTP(challenge.otpId, code, {
			mfaId: challenge.mfaId,
			expand: USER_EXPAND
		});
		if (record.blocked === true) {
			cookies.delete(COOKIE, { path });
			return fail(403, { challenge: null, message: KICK_MESSAGES.blocked });
		}
		const recordEmail: unknown = record.email;
		if (
			record.verified !== true ||
			typeof recordEmail !== 'string' ||
			recordEmail.toLowerCase() !== email
		) {
			cookies.delete(COOKIE, { path });
			return fail(400, { challenge: null, message: 'Verifikasi gagal. Silakan masuk kembali.' });
		}
	} catch (err) {
		const status = statusOf(err);
		if (status === 400) {
			return fail(400, { ...current, errors: { code: 'Kode salah atau sudah kedaluwarsa.' } });
		}
		if (status === 401) {
			cookies.delete(COOKIE, { path });
			if (path === '/register') redirect(303, '/login?verification=expired');
			return fail(400, {
				challenge: null,
				message: 'Sesi kode sudah berakhir. Silakan masuk ulang.'
			});
		}
		if (status === 403) {
			cookies.delete(COOKIE, { path });
			return fail(403, { challenge: null, message: 'Verifikasi ditolak. Silakan masuk kembali.' });
		}
		if (status === 429) {
			return fail(429, { ...current, message: 'Terlalu banyak percobaan. Coba lagi nanti.' });
		}
		return fail(503, { ...current, message: 'Verifikasi sedang tidak tersedia. Coba lagi nanti.' });
	}
	try {
		await bindSession({ ...locals, pb }, cookies, ip, request.headers.get('user-agent') ?? '');
	} catch {
		cookies.delete(COOKIE, { path });
		if (path === '/register') redirect(303, '/login?verification=expired');
		return fail(503, {
			challenge: null,
			message: 'Sesi belum bisa dibuat. Silakan masuk kembali.'
		});
	}
	locals.pb.authStore.save(pb.authStore.token, pb.authStore.record);
	cookies.delete(COOKIE, { path });
	redirect(303, target);
}
