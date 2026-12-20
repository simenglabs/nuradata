import { error } from '@sveltejs/kit';
import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type EmitenDetail } from '#lib/server/api.js';
import { loadInsight } from '#lib/server/insight.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url, params }) => {
	requireMenu(locals, url, 'dashboard.emiten');
	const ticker = params.ticker.toUpperCase();
	if (!/^[A-Z0-9]{2,6}$/.test(ticker)) error(404, 'Kode emiten tidak dikenal.');
	// Membuka halaman ini memperbarui harga di ES bila sudah basi (lihat API).
	const detail = await apiGet<EmitenDetail>(locals, `/api/v1/emiten/${ticker}`);
	// Dimulai setelah detail selesai (harga sudah tersimpan), lalu dialirkan (streaming):
	// halaman tampil dulu, analisis AI menyusul.
	return { detail, insight: loadInsight(locals, ticker) };
};
