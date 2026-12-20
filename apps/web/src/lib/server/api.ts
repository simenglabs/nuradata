import { error } from '@sveltejs/kit';
import { API_URL } from '$app/env/private';

/** Panggil API Rust atas nama pengguna yang sedang login (token PocketBase diteruskan). */
export async function apiGet<T>(
	locals: App.Locals,
	path: string,
	params: Record<string, string | number | undefined> = {},
	/** Batas waktu (ms); bawaan 25 detik. Analisis AI butuh lebih lama. */
	timeoutMs = 25_000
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
			signal: AbortSignal.timeout(timeoutMs)
		});
	} catch (err) {
		console.error('[api] tidak bisa dihubungi', url, err);
		error(503, 'Layanan data sedang tidak tersedia.');
	}
	if (res.status === 401) error(401, 'Sesi berakhir. Silakan masuk lagi.');
	if (res.status === 403) error(403, 'Anda tidak punya akses ke data ini.');
	if (res.status === 404) error(404, 'Data tidak ditemukan.');
	if (res.status === 429) error(429, 'Terlalu banyak permintaan. Coba lagi sebentar lagi.');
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

export type AssetClass = 'saham' | 'komoditas' | 'forex' | 'obligasi' | 'crypto';
export type AssetRow = Bucket & { sentiment: SentimentCounts };
export type Finance = {
	days: number;
	class: AssetClass | null;
	/** Berita lolos filter pada rentang ini */
	scanned: number;
	/** …yang sudah diproses penanda aset */
	tagged: number;
	/** …yang menyebut aset keuangan */
	documents: number;
	sentiment: SentimentCounts;
	volume: Bucket[];
	sources: Bucket[];
	classes: AssetRow[];
	emiten: AssetRow[];
	komoditas: AssetRow[];
	indeks: AssetRow[];
	forex: AssetRow[];
	obligasi: AssetRow[];
	crypto: AssetRow[];
};

/** Satu baris screener (subset kolom) untuk daftar emiten. */
export type EmitenRow = {
	ticker: string;
	name: string;
	sector: string | null;
	industry: string | null;
	price: number | null;
	market_cap: number | null;
	per_ttm: number | null;
	pbv: number | null;
	roe: number | null;
	dividend_yield: number | null;
	return_1y: number | null;
	snapshot_date: string | null;
};
export type EmitenSort = 'market_cap' | 'return_1y' | 'roe' | 'dividend_yield' | 'per' | 'pbv';
export type EmitenList = {
	total: number;
	page: number;
	size: number;
	items: EmitenRow[];
	sectors: Bucket[];
};

export type EmitenInsight = {
	/** cached/generated: ada isi · failed/busy: gagal sementara (bisa membawa isi lama) · disabled: key kosong */
	status: 'cached' | 'generated' | 'failed' | 'busy' | 'disabled';
	content?: string | null;
	model?: string | null;
	generated_at?: number | null;
	data_date?: string | null;
	/** Isi lama dipakai karena pembuatan baru gagal/sedang berjalan. */
	stale?: boolean;
	message?: string | null;
	attempts?: { model: string; error: string }[];
};

export type ValuationMethod = {
	key: 'per_band' | 'pbv_band' | 'graham' | 'ddm' | 'pbv_roe';
	name: string;
	value: number | null;
	low: number | null;
	high: number | null;
	note: string;
};
export type Valuation = {
	price: number;
	fair: number | null;
	low: number | null;
	high: number | null;
	margin_of_safety: number | null;
	verdict: 'murah' | 'wajar' | 'mahal' | 'kurang_data';
	methods_used: number;
	methods: ValuationMethod[];
	assumptions: { cost_of_equity: number; growth: number | null };
};
/** Dokumen fundamental apa adanya dari ES (angka per field; IDR). */
export type Fundamentals = Record<string, number | string | boolean | null | undefined>;
export type EmitenDetail = {
	ticker: string;
	company: {
		ticker: string;
		name: string;
		sector: string | null;
		industry: string | null;
		city: string | null;
		employees: number | null;
		website: string | null;
		first_trade_date: string | null;
		summary: string | null;
		report_currency: string | null;
	};
	screener: Fundamentals | null;
	quote: {
		price: number;
		date: string | null;
		prev_close: number | null;
		refresh: {
			status: 'fresh' | 'updated' | 'failed' | 'throttled';
			fetched_at: number | null;
			market_time: number | null;
			message: string | null;
		};
	};
	/** [tanggal, harga penutupan], urut naik. */
	prices: [string, number][];
	annual: Fundamentals[];
	quarterly: Fundamentals[];
	dividends: {
		ex_date: string;
		dividend_per_share: number;
		price_ex_date: number | null;
		yield: number | null;
	}[];
	valuation: Valuation;
	news: {
		days: number;
		total: number;
		sentiment: SentimentCounts;
		items: {
			id: string;
			title: string;
			url: string;
			source: string;
			published_at: string;
			sentiment: 'pos' | 'neu' | 'neg' | null;
		}[];
	};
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
