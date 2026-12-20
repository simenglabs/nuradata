/**
 * Paket langganan. Setiap tier adalah role PocketBase dengan slug di bawah.
 * Menu awal tiap tier di-seed oleh `scripts/pocketbase/setup-rbac.mjs` (TIER_MENUS): jaga
 * agar sama. Setelah itu superadmin bisa mengubah menu tiap tier di halaman Role & akses.
 */
export type Tier = {
	slug: string;
	name: string;
	price: string;
	tagline: string;
	/** Poin manfaat untuk landing page & kartu upgrade. */
	features: string[];
	menus: string[];
};

const FREE = ['dashboard'];
const STANDARD = [...FREE, 'dashboard.news', 'dashboard.social'];
const ELITE = [...STANDARD, 'dashboard.finance', 'dashboard.emiten'];
const ULTIMATE = [...ELITE, 'dashboard.entities', 'dashboard.geospatial', 'dashboard.chat'];

export const TIERS: Tier[] = [
	{
		slug: 'user',
		name: 'Free',
		price: 'Gratis',
		tagline: 'Ringkasan untuk mencoba',
		features: ['Ringkasan berita & media sosial', 'Volume dan sentimen harian'],
		menus: FREE
	},
	{
		slug: 'standard',
		name: 'Standard',
		price: 'Rp149.000 / bulan',
		tagline: 'Berita online + media sosial',
		features: ['Semua fitur Free', 'Pemantauan berita online', 'Pemantauan media sosial'],
		menus: STANDARD
	},
	{
		slug: 'elite',
		name: 'Elite',
		price: 'Rp349.000 / bulan',
		tagline: 'Standard + keuangan & emiten',
		features: ['Semua fitur Standard', 'Analitik keuangan & aset', 'Detail emiten IDX'],
		menus: ELITE
	},
	{
		slug: 'ultimate',
		name: 'Ultimate',
		price: 'Rp799.000 / bulan',
		tagline: 'Semua fitur terbuka',
		features: [
			'Semua fitur Elite',
			'Entitas & emiten',
			'Peta geospasial',
			'Asisten AI & analisis AI emiten'
		],
		menus: ULTIMATE
	}
];

/** Role internal: tidak berlangganan, tidak kedaluwarsa, tidak dikunci per perangkat. */
export const STAFF_ROLES = ['superadmin', 'admin'];

/** Tier berikutnya yang lebih tinggi (untuk saran upgrade), atau null bila sudah tertinggi. */
export function nextTier(slug: string) {
	const i = TIERS.findIndex((t) => t.slug === slug);
	return i >= 0 ? (TIERS[i + 1] ?? null) : null;
}

export const tierOf = (slug: string) => TIERS.find((t) => t.slug === slug) ?? null;

/** Tier termurah yang membuka menu `key`. */
export const minTierFor = (key: string) => TIERS.find((t) => t.menus.includes(key)) ?? null;

/** Akun Telegram admin untuk berlangganan (pembayaran manual). */
export const TELEGRAM_ADMIN = 'drwww01';

export function telegramLink(text: string) {
	return `https://t.me/${TELEGRAM_ADMIN}?text=${encodeURIComponent(text)}`;
}

/** Tanggal PocketBase ("2026-12-20 10:00:00.000Z") → epoch ms, atau NaN. */
export const pbTime = (value: string | null | undefined) =>
	Date.parse((value ?? '').replace(' ', 'T'));
