export const RANGES = [7, 30, 90] as const;
export type Sentiment = '' | 'pos' | 'neu' | 'neg';
export type Filters = { days: number; q: string; sentiment: Sentiment };

export function parseKeyword(url: URL) {
	const keyword = url.searchParams.get('q')?.trim() ?? '';
	const bytes = new TextEncoder().encode(keyword);
	// The data API limits the UTF-8 byte length. Streaming drops an incomplete trailing character.
	return bytes.length <= 200
		? keyword
		: new TextDecoder().decode(bytes.subarray(0, 200), { stream: true });
}

/** Filter bersama sub-menu Dashboard, divalidasi dari query string. */
export function parseFilters(url: URL): Filters {
	const sp = url.searchParams;
	const d = Number(sp.get('days'));
	const s = sp.get('sentiment') ?? '';
	return {
		days: (RANGES as readonly number[]).includes(d) ? d : 30,
		q: parseKeyword(url),
		sentiment: s === 'pos' || s === 'neu' || s === 'neg' ? s : ''
	};
}

export const pageParam = (url: URL, key: string) =>
	Math.max(1, Number(url.searchParams.get(key)) || 1);

/** Sumber berita / platform sosial untuk drill-down (hanya halaman Berita & Sosial). */
export function parseSource(url: URL) {
	const s = url.searchParams.get('source')?.trim() ?? '';
	return /^[\w.-]{1,64}$/.test(s) ? s : '';
}
