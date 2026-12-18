import { error } from '@sveltejs/kit';
import { API_URL } from '$app/env/private';

/** Panggil API Rust atas nama pengguna yang sedang login (token PocketBase diteruskan). */
export async function apiGet<T>(
	locals: App.Locals,
	path: string,
	params: Record<string, string | number | undefined> = {}
): Promise<T> {
	const qs = new URLSearchParams();
	for (const [k, v] of Object.entries(params)) {
		if (v !== undefined && v !== '') qs.set(k, String(v));
	}
	const url = `${API_URL}${path}${qs.size ? `?${qs}` : ''}`;
	let res: Response;
	try {
		res = await fetch(url, {
			headers: { authorization: `Bearer ${locals.pb.authStore.token}` },
			signal: AbortSignal.timeout(25_000)
		});
	} catch (err) {
		console.error('[api] tidak bisa dihubungi', url, err);
		error(503, 'Layanan data sedang tidak tersedia.');
	}
	if (res.status === 401) error(401, 'Sesi berakhir. Silakan masuk lagi.');
	if (res.status === 403) error(403, 'Anda tidak punya akses ke data ini.');
	if (!res.ok) {
		console.error('[api]', res.status, url, await res.text().catch(() => ''));
		error(res.status === 400 ? 400 : 502, 'Gagal memuat data.');
	}
	return (await res.json()) as T;
}

export type Bucket = { key: string; count: number };
export type SentimentCounts = { pos: number; neu: number; neg: number };

export type Summary = {
	total: number;
	sentiment: SentimentCounts;
	volume: Bucket[];
	/** Sumber berita, atau platform untuk media sosial. Kosong di ringkasan. */
	sources: Bucket[];
};
export type Overview = { days: number; news: Summary; social: Summary };
export type EntityScope = 'all' | 'news' | 'social';
export type GeoAnalytics = {
	documents: number;
	with_location: number;
	parent_count: number;
	covered: number;
	sentiment: SentimentCounts;
	volume: Bucket[];
	regions: { code: string; name: string; kind: 'kota' | 'kabupaten' | null; count: number }[];
	parent: { kode: string; nama: string } | null;
	map: { view_box: string; shapes: { code: string; path: string }[] };
};
export type Entities = {
	days: number;
	scope: EntityScope;
	documents: number;
	person: Bucket[];
	organization: Bucket[];
	location: Bucket[];
	emiten: Bucket[];
};

type Sentiment = { label: 'pos' | 'neu' | 'neg' | null; score: number | null };
export type NewsItem = {
	id: string;
	title: string;
	url: string;
	source: string;
	category: string | null;
	published_at: string;
	sentiment: Sentiment;
	snippet: string;
};
export type SocialItem = {
	id: string;
	platform: string;
	kind: string;
	author: string | null;
	url: string | null;
	published_at: string;
	sentiment: Sentiment;
	text: string;
};
export type Page<T> = { total: number; page: number; size: number; items: T[] };
