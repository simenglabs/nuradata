/** Format angka pasar modal (IDR) untuk halaman emiten. */
const int = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 0 });
const dec1 = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });
const dec2 = new Intl.NumberFormat('id-ID', { minimumFractionDigits: 1, maximumFractionDigits: 2 });
const short = new Intl.NumberFormat('id-ID', { notation: 'compact', maximumFractionDigits: 1 });

type N = number | string | boolean | null | undefined;
const num = (v: N): number | null => (typeof v === 'number' && Number.isFinite(v) ? v : null);

/** Harga per saham: "Rp3.040". */
export const idr = (v: N) => {
	const n = num(v);
	return n === null ? '—' : `Rp${n < 100 ? dec2.format(n) : int.format(n)}`;
};
/** Nilai besar ringkas: "Rp7,7 T". */
export const idrBig = (v: N) => {
	const n = num(v);
	return n === null ? '—' : `${n < 0 ? '−' : ''}Rp${short.format(Math.abs(n))}`;
};
/** Rasio pecahan → persen: 0,187 → "18,7%". */
export const pctOf = (v: N, signed = false) => {
	const n = num(v);
	if (n === null) return '—';
	const s = dec1.format(n * 100);
	return `${signed && n > 0 ? '+' : ''}${s}%`;
};
/** Kelipatan valuasi: "10,4×". */
export const mult = (v: N) => {
	const n = num(v);
	return n === null ? '—' : `${dec2.format(n)}×`;
};
/** Angka biasa (mis. current ratio). */
export const plain = (v: N) => {
	const n = num(v);
	return n === null ? '—' : dec2.format(n);
};
export const toneOf = (v: N) => {
	const n = num(v);
	return n === null || n === 0 ? '' : n > 0 ? 'text-pos' : 'text-neg';
};

const dFmt = new Intl.DateTimeFormat('id-ID', {
	day: 'numeric',
	month: 'short',
	year: 'numeric',
	timeZone: 'Asia/Jakarta'
});
const dtFmt = new Intl.DateTimeFormat('id-ID', {
	day: 'numeric',
	month: 'short',
	hour: '2-digit',
	minute: '2-digit',
	timeZone: 'Asia/Jakarta'
});
/** "YYYY-MM-DD" → "18 Des 2026". */
export const dateId = (s: string | null | undefined) =>
	s ? dFmt.format(new Date(`${s.slice(0, 10)}T00:00:00+07:00`)) : '—';
/** epoch detik → "18 Des 16.14". */
export const timeId = (epoch: number | null | undefined) =>
	epoch ? `${dtFmt.format(new Date(epoch * 1000))} WIB` : '—';
/** Label kuartal: "2026-09-30" → "Q3 2026". */
export const quarterLabel = (s: N) =>
	typeof s === 'string' ? `Q${Math.ceil(Number(s.slice(5, 7)) / 3)} ${s.slice(0, 4)}` : '—';
