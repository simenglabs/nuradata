import { error } from '@sveltejs/kit';
import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type GeoAnalytics } from '#lib/server/api.js';
import { parseFilters, RANGES } from '#lib/server/filters.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard.geospatial');
	const filters = parseFilters(url);
	const scopeParam = url.searchParams.get('scope');
	const scope = scopeParam === 'news' || scopeParam === 'social' ? scopeParam : 'all';
	const province = url.searchParams.get('province') ?? '';
	if (province && !/^\d{2}$/.test(province)) error(400, 'Kode provinsi tidak valid.');

	const geo = await apiGet<GeoAnalytics>(locals, '/api/v1/geospatial', {
		...filters,
		scope,
		province
	});
	return { filters, ranges: RANGES, scope, geo };
};
