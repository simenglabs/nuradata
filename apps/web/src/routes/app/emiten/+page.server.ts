import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type EmitenList, type EmitenSort } from '#lib/server/api.js';
import { pageParam, parseKeyword } from '#lib/server/filters.js';
import type { PageServerLoad } from './$types';

const SORTS: EmitenSort[] = ['market_cap', 'return_1y', 'roe', 'dividend_yield', 'per', 'pbv'];

export const load: PageServerLoad = async ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard.emiten');
	const sp = url.searchParams;
	const s = sp.get('sort') as EmitenSort;
	const sector = (sp.get('sector') ?? '').trim().slice(0, 64);
	const filters = {
		q: parseKeyword(url).slice(0, 100),
		sector,
		sort: SORTS.includes(s) ? s : ('market_cap' as EmitenSort)
	};
	const list = await apiGet<EmitenList>(locals, '/api/v1/emiten', {
		...filters,
		page: pageParam(url, 'page'),
		size: 25
	});
	return { filters, list };
};
