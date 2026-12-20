import { requireUser } from '#lib/server/guard.js';
import { parseKeyword } from '#lib/server/filters.js';
import { parseTheme, PREF_COOKIES } from '#lib/prefs.js';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = ({ locals, route, url, cookies }) => {
	const user = requireUser(locals, url);
	const showSearch = [
		'/app',
		'/app/news',
		'/app/social',
		'/app/entities',
		'/app/geospatial',
		'/app/finance',
		'/app/emiten'
	].includes(route.id ?? '');
	return {
		user,
		showSearch,
		keyword: showSearch ? parseKeyword(url) : '',
		prefs: {
			theme: parseTheme(cookies.get(PREF_COOKIES.theme)),
			reducedTransparency: cookies.get(PREF_COOKIES.transparency) === 'reduced',
			sidebarCollapsed: cookies.get(PREF_COOKIES.sidebar) === 'collapsed'
		}
	};
};
