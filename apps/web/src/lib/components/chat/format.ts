import { dateId, idr, idrBig, mult, pctOf } from '#lib/components/emiten/fmt.js';
import type { Scalar, ValueFormat } from './types';

const int = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 0 });
const dec1 = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });
const compact = new Intl.NumberFormat('id-ID', { notation: 'compact', maximumFractionDigits: 1 });

/** Format satu nilai sesuai format kolom/sumbu dari API. */
export function fmtValue(v: Scalar, f: ValueFormat): string {
	if (v === null || v === undefined || v === '') return '—';
	if (typeof v === 'string') return f === 'date' ? dateId(v) : v;
	switch (f) {
		case 'int':
			// Angka kecil (mis. rata-rata 0,4/hari) tetap terbaca.
			return Math.abs(v) < 10 && !Number.isInteger(v) ? dec1.format(v) : int.format(v);
		case 'idr':
			return idr(v);
		case 'idr_big':
			return idrBig(v);
		case 'pct':
			return pctOf(v);
		case 'mult':
			return mult(v);
		default:
			return String(v);
	}
}

/** Label sumbu ringkas (tick). */
export function fmtTick(v: number, f: ValueFormat): string {
	if (f === 'pct') return pctOf(v);
	if (f === 'idr' || f === 'idr_big') return compact.format(v);
	if (f === 'mult') return mult(v);
	return compact.format(v);
}

/**
 * Palet kategori (urutan tetap, tidak diputar ulang), divalidasi dengan validator dataviz:
 * terang vs #fbfcfe dan gelap vs #111a29 — semua cek lolos (CVD ΔE ≥ 9,9, kontras ≥ 3:1).
 * Warna sentimen sengaja TIDAK dipakai di sini: hijau/merah khusus arti positif/negatif.
 * Pola garis memberi pembeda kedua selain warna.
 */
export const SERIES = [
	{ color: 'light-dark(#2459d6, #338ced)', dash: undefined },
	{ color: 'light-dark(#b04a9c, #e24d8b)', dash: '6 4' },
	{ color: 'light-dark(#965510, #d28e05)', dash: '2 3' },
	{ color: 'light-dark(#6a4ce2, #9887ef)', dash: '10 4 2 4' },
	{ color: 'light-dark(#4f7a00, #5fa318)', dash: '1 4' }
] as const;

const SENTIMENT_COLOR: Record<string, string> = {
	pos: 'var(--nd-pos)',
	neu: 'var(--nd-neu)',
	neg: 'var(--nd-neg)'
};

/** Warna seri: seri sentimen memakai warna semantiknya, selain itu slot kategori ke-i. */
export function seriesColor(key: string | undefined, i: number): string {
	return (key && SENTIMENT_COLOR[key]) || SERIES[i % SERIES.length].color;
}
export const seriesDash = (i: number) => SERIES[i % SERIES.length].dash;

/** Tanggal ISO → label pendek; kategori lain apa adanya. */
export const isDateKey = (k: string) => /^\d{4}-\d{2}-\d{2}/.test(k);

const dShort = new Intl.DateTimeFormat('id-ID', {
	day: 'numeric',
	month: 'short',
	timeZone: 'Asia/Jakarta'
});
/** Label sumbu: tanggal → "13 Des"; kategori dipotong agar muat. */
export function axisLabel(k: string, max = 14): string {
	if (isDateKey(k)) return dShort.format(new Date(`${k.slice(0, 10)}T00:00:00+07:00`));
	return k.length > max ? `${k.slice(0, max - 1)}…` : k;
}
/** Label lengkap untuk tooltip/tabel. */
export const fullLabel = (k: string) => (isDateKey(k) ? dateId(k) : k);

/** Batas atas "rapi" (1/2/2,5/5 × 10^n) agar tick sumbu bulat. */
export function niceMax(v: number): number {
	if (v <= 0) return 1;
	const p = 10 ** Math.floor(Math.log10(v));
	return ([1, 2, 2.5, 5, 10].find((m) => m * p >= v) ?? 10) * p;
}
