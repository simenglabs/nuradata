import { error } from '@sveltejs/kit';
import { API_URL } from '$app/env/private';
import type { RequestHandler } from './$types';

const ID = /^[A-Za-z0-9_-]{1,128}$/;
const IMAGE_TYPES = new Set(['image/jpeg', 'image/png', 'image/gif', 'image/webp', 'image/avif']);

/**
 * Proxy gambar berita: browser → SvelteKit (cookie sesi) → API Rust (Bearer) → situs berita.
 * Browser tidak pernah menghubungi situs berita langsung, dan token tidak pernah keluar ke klien.
 */
export const GET: RequestHandler = async ({ locals, params }) => {
	// Login & izin menu dashboard.news diperiksa API Rust (token di-cache 60 detik).
	if (!locals.pb.authStore.isValid) error(401, 'Silakan masuk.');
	if (!ID.test(params.id)) error(400, 'id tidak valid');

	let res: Response;
	try {
		res = await fetch(`${API_URL}/api/v1/news/${params.id}/image`, {
			headers: { authorization: `Bearer ${locals.pb.authStore.token}` },
			signal: AbortSignal.timeout(25_000)
		});
	} catch {
		error(503, 'Gambar tidak tersedia');
	}
	if (res.status === 429) {
		return new Response(null, {
			status: 429,
			headers: { 'retry-after': res.headers.get('retry-after') ?? '30' }
		});
	}
	const type = res.headers.get('content-type') ?? '';
	if (!res.ok || !IMAGE_TYPES.has(type)) {
		await res.body?.cancel();
		return new Response(null, {
			status: res.status === 404 ? 404 : 502,
			headers: { 'cache-control': 'private, max-age=3600' }
		});
	}
	return new Response(res.body, {
		headers: {
			'content-type': type,
			'cache-control': 'private, max-age=86400',
			'x-content-type-options': 'nosniff',
			'content-security-policy': "default-src 'none'; sandbox",
			'cross-origin-resource-policy': 'same-origin'
		}
	});
};
