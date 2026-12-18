import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type Entities, type EntityScope } from '#lib/server/api.js';
import { parseFilters, RANGES } from '#lib/server/filters.js';
import type { PageServerLoad } from './$types';

const SCOPES: EntityScope[] = ['all', 'news', 'social'];

export const load: PageServerLoad = async ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard.entities');
	const filters = parseFilters(url);
	const s = url.searchParams.get('scope') as EntityScope;
	const scope = SCOPES.includes(s) ? s : 'all';
	const entities = await apiGet<Entities>(locals, '/api/v1/entities', {
		...filters,
		scope,
		limit: 12
	});
	return { filters, ranges: RANGES, scope, entities };
};
