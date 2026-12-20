import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type AssetClass, type Finance } from '#lib/server/api.js';
import { parseFilters, RANGES } from '#lib/server/filters.js';
import type { PageServerLoad } from './$types';

const CLASSES: AssetClass[] = ['saham', 'komoditas', 'forex', 'obligasi', 'crypto'];

export const load: PageServerLoad = async ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard.finance');
	const filters = parseFilters(url);
	const c = url.searchParams.get('class') as AssetClass;
	const assetClass = CLASSES.includes(c) ? c : null;
	const finance = await apiGet<Finance>(locals, '/api/v1/finance', {
		...filters,
		class: assetClass ?? undefined,
		limit: 12
	});
	return { filters, ranges: RANGES, assetClass, finance };
};
