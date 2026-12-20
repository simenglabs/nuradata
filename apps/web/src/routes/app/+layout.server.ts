import { requireUser } from '#lib/server/guard.js';
import { parseKeyword } from '#lib/server/filters.js';
import { parseTheme, PREF_COOKIES } from '#lib/prefs.js';
import { allMenus } from '#lib/server/menus.js';
import { minTierFor, STAFF_ROLES, tierOf } from '#lib/tiers.js';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, route, url, cookies }) => {
	const user = requireUser(locals, url);
	// Menu dashboard yang belum termasuk paket: tetap tampil di sidebar dengan gembok.
	const staff = STAFF_ROLES.includes(user.role);
	const owned = new Set(user.menus.map((m) => m.key));
	const lockedMenus = staff
		? []
		: (await allMenus(locals.pb))
				.filter((m) => m.key.startsWith('dashboard') && !owned.has(m.key))
				.map((m) => ({ ...m, tier: minTierFor(m.key)?.name ?? '' }));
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
		lockedMenus,
		/** Nama paket aktif (kosong untuk role internal / role kustom). */
		tierName: tierOf(user.role)?.name ?? '',
		showUpgrade: !staff && user.role !== 'ultimate',
		showSearch,
		keyword: showSearch ? parseKeyword(url) : '',
		prefs: {
			theme: parseTheme(cookies.get(PREF_COOKIES.theme)),
			reducedTransparency: cookies.get(PREF_COOKIES.transparency) === 'reduced',
			sidebarCollapsed: cookies.get(PREF_COOKIES.sidebar) === 'collapsed'
		}
	};
};
