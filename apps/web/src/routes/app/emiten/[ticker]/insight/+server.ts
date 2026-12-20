import { error, json } from '@sveltejs/kit';
import { requireMenu } from '#lib/server/guard.js';
import { loadInsight } from '#lib/server/insight.js';
import type { RequestHandler } from './$types';

/** Tombol "Perbarui analisis": buat ulang analisis AI (API membatasi 1×/5 menit per emiten). */
export const GET: RequestHandler = async ({ locals, url, params }) => {
	requireMenu(locals, url, 'dashboard.emiten', { upgrade: false });
	const ticker = params.ticker.toUpperCase();
	if (!/^[A-Z0-9]{2,6}$/.test(ticker)) error(404, 'Kode emiten tidak dikenal.');
	return json(await loadInsight(locals, ticker, url.searchParams.get('refresh') === '1'));
};
