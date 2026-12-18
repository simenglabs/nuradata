import { requireMenu } from '#lib/server/guard.js';
import { apiGet, type Page, type NewsItem, type Summary } from '#lib/server/api.js';
import { pageParam, parseFilters, parseSource, RANGES } from '#lib/server/filters.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard.news');
	const filters = { ...parseFilters(url), source: parseSource(url) };
	const [summary, list] = await Promise.all([
		apiGet<Summary>(locals, '/api/v1/news/summary', filters),
		apiGet<Page<NewsItem>>(locals, '/api/v1/news', {
			...filters,
			page: pageParam(url, 'page'),
			size: 15
		})
	]);
	return { filters, ranges: RANGES, summary, list };
};
