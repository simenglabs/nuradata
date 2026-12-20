import type { Handle } from '@sveltejs/kit/hooks';
import { dev } from '$app/env';
import {
	AUTH_COOKIE,
	AUTH_COOKIE_MAX_AGE,
	createPocketBase,
	DEFAULT_ROLE,
	isPlanExpired,
	toSessionUser,
	USER_EXPAND
} from '#lib/server/pocketbase.js';
import { parseTheme, PREF_COOKIES } from '#lib/prefs.js';
import { checkSession, SESSION_COOKIE } from '#lib/server/session.js';

const SECURITY_HEADERS = {
	'x-content-type-options': 'nosniff',
	'x-frame-options': 'DENY',
	'referrer-policy': 'strict-origin-when-cross-origin',
	'permissions-policy': 'camera=(), microphone=(), geolocation=(), payment=()',
	'cross-origin-opener-policy': 'same-origin'
};

/** Proxy gambar: sesi divalidasi API Rust (di-cache), tidak perlu authRefresh per gambar. */
const isImageProxy = (path: string) => path.startsWith('/app/news/image/');

export const handle: Handle = async ({ event, resolve }) => {
	// Tema landing dan workspace dipasang saat SSR supaya warna konsisten sejak paint pertama.
	const themed =
		event.route.id === '/' || event.route.id === '/app' || event.route.id?.startsWith('/app/');
	const theme = themed ? parseTheme(event.cookies.get(PREF_COOKIES.theme)) : '';
	const reduced = themed && event.cookies.get(PREF_COOKIES.transparency) === 'reduced';
	const response = await authenticate({
		event,
		resolve: (e, opts) =>
			resolve(e, {
				...opts,
				transformPageChunk: async (input) => {
					const html = opts?.transformPageChunk ? await opts.transformPageChunk(input) : input.html;
					return html
						?.replace('%nd.theme%', theme)
						.replace('%nd.transparency%', reduced ? 'reduced' : '');
				}
			})
	});
	for (const [k, v] of Object.entries(SECURITY_HEADERS)) {
		if (!response.headers.has(k)) response.headers.set(k, v);
	}
	if (!dev) {
		response.headers.set('strict-transport-security', 'max-age=31536000; includeSubDomains');
	}
	return response;
};

const authenticate: Handle = async ({ event, resolve }) => {
	const pb = createPocketBase();
	event.locals.pb = pb;

	// Setiap perubahan sesi (login, refresh, logout) langsung ditulis ke cookie.
	pb.authStore.onChange((token) => {
		if (token) {
			event.cookies.set(AUTH_COOKIE, token, {
				path: '/',
				httpOnly: true,
				secure: !dev,
				sameSite: 'lax',
				maxAge: AUTH_COOKIE_MAX_AGE
			});
		} else {
			event.cookies.delete(AUTH_COOKIE, { path: '/' });
		}
	});

	const token = event.cookies.get(AUTH_COOKIE);
	if (token) {
		pb.authStore.save(token, null);
		if (pb.authStore.isValid && isImageProxy(event.url.pathname)) {
			event.locals.user = null;
			return resolve(event);
		}
		if (pb.authStore.isValid) {
			try {
				// Validasi token ke server sekaligus perpanjang masa berlakunya.
				await pb.collection('users').authRefresh({ expand: USER_EXPAND });
			} catch {
				pb.authStore.clear();
			}
		} else {
			pb.authStore.clear();
		}
	}

	let record = pb.authStore.isValid ? pb.authStore.record : null;
	if (record) {
		// Blokir akun + kunci 1 perangkat/1 IP (lihat session.ts).
		const roleSlug = (record.expand as { role?: { slug?: string } } | undefined)?.role?.slug ?? '';
		const kicked = checkSession(
			record,
			roleSlug,
			event.cookies.get(SESSION_COOKIE),
			event.getClientAddress()
		);
		if (kicked) {
			pb.authStore.clear();
			event.cookies.delete(SESSION_COOKIE, { path: '/' });
			event.locals.kicked = kicked;
			record = null;
		}
	}

	let fallbackRole = null;
	const planExpired = isPlanExpired(record);
	if (record && (!record.role || planExpired)) {
		// Akun tanpa role (mis. baru daftar) atau langganan habis → role bawaan (Free).
		fallbackRole = await pb
			.collection('roles')
			.getFirstListItem(pb.filter('slug = {:slug}', { slug: DEFAULT_ROLE }), { expand: 'menus' })
			.catch(() => null);
	}
	event.locals.user = toSessionUser(record, fallbackRole, planExpired);
	return resolve(event);
};
