import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type Entities, type Overview } from '#lib/server/api.js';
import { parseFilters, RANGES } from '#lib/server/filters.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard');
	const filters = parseFilters(url);
	// Tokoh teratas hanya untuk role yang boleh membuka Entitas (API juga memeriksa).
	const canEntities = !!locals.user?.menus.some((m) => m.key === 'dashboard.entities');
	const [overview, entities] = await Promise.all([
		apiGet<Overview>(locals, '/api/v1/overview', filters),
		canEntities
			? apiGet<Entities>(locals, '/api/v1/entities', { ...filters, scope: 'all', limit: 5 }).catch(
					() => null
				)
			: Promise.resolve(undefined)
	]);
	// undefined = tidak berhak; null = gagal dimuat (data lain tetap tampil).
	return { filters, ranges: RANGES, overview, entities };
};
