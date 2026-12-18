export const nf = new Intl.NumberFormat('id-ID');
export const compact = new Intl.NumberFormat('id-ID', {
	notation: 'compact',
	maximumFractionDigits: 1
});
export const pct = (n: number, total: number) =>
	total
		? `${new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 }).format((n / total) * 100)}%`
		: '0%';
export const day = new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short' });
export const dayLong = new Intl.DateTimeFormat('id-ID', {
	weekday: 'short',
	day: 'numeric',
	month: 'short',
	year: 'numeric'
});
export const dateTime = new Intl.DateTimeFormat('id-ID', {
	dateStyle: 'medium',
	timeStyle: 'short',
	timeZone: 'Asia/Jakarta'
});

export const SENTIMENT = {
	pos: { label: 'Positif', cls: 'bg-pos', color: 'var(--nd-pos)' },
	neu: { label: 'Netral', cls: 'bg-neu', color: 'var(--nd-neu)' },
	neg: { label: 'Negatif', cls: 'bg-neg', color: 'var(--nd-neg)' }
} as const;
/** Urutan tetap: positif │ netral │ negatif (kutub tak pernah bersebelahan). */
export const SENTIMENT_ORDER = ['pos', 'neu', 'neg'] as const;

const dShort = new Intl.DateTimeFormat('id-ID', {
	day: 'numeric',
	month: 'short',
	timeZone: 'Asia/Jakarta'
});
const dFull = new Intl.DateTimeFormat('id-ID', {
	day: 'numeric',
	month: 'short',
	year: 'numeric',
	timeZone: 'Asia/Jakarta'
});
/** Rentang tanggal N hari terakhir (WIB), mis. "19 Nov – 18 Des 2026". */
export function periodLabel(days: number, now = new Date()) {
	const from = new Date(now.getTime() - (days - 1) * 86_400_000);
	return `${dShort.format(from)} – ${dFull.format(now)}`;
}

const pct1 = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });
/** Formatter untuk nilai yang dianimasikan (Tween): bilangan bulat & persen. */
export const fmtInt = (n: number) => nf.format(Math.round(n));
export const fmtPct = (n: number) => `${pct1.format(n)}%`;
/** Persentase 0–100, atau null bila penyebut nol (bukan 0% palsu). */
export const ratio = (n: number, total: number) => (total ? (n / total) * 100 : null);
