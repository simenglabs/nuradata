import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type Page, type SocialItem, type Summary } from '#lib/server/api.js';
import { pageParam, parseFilters, parseSource, RANGES } from '#lib/server/filters.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard.social');
	const filters = { ...parseFilters(url), source: parseSource(url) };
	const [summary, list] = await Promise.all([
		apiGet<Summary>(locals, '/api/v1/social/summary', filters),
		apiGet<Page<SocialItem>>(locals, '/api/v1/social', {
			...filters,
			page: pageParam(url, 'page'),
			size: 15
		})
	]);
	return { filters, ranges: RANGES, summary, list };
};
