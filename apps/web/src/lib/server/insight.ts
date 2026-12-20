import { apiGet, type EmitenInsight } from './api.js';

/** Analisis AI bisa mencoba beberapa model berurutan (fallback) — beri waktu lebih. */
const INSIGHT_TIMEOUT_MS = 80_000;

/** Ambil analisis AI emiten; tidak pernah melempar (kegagalan jadi status `failed`). */
export function loadInsight(locals: App.Locals, ticker: string, refresh = false) {
	return apiGet<EmitenInsight>(
		locals,
		`/api/v1/emiten/${ticker}/insight`,
		{ refresh: refresh ? '1' : undefined },
		INSIGHT_TIMEOUT_MS
	).catch((): EmitenInsight => ({
		status: 'failed',
		message: 'Analisis AI tidak dapat dimuat saat ini.'
	}));
}
