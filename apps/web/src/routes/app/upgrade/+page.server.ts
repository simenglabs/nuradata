import { requireUser } from '#lib/server/guard.js';
import { allMenus } from '#lib/server/menus.js';
import { minTierFor, STAFF_ROLES, TIERS, tierOf } from '#lib/tiers.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	const user = requireUser(locals, url);
	const menus = await allMenus(locals.pb);
	const label = new Map(menus.map((m) => [m.key, m.label]));

	const key = url.searchParams.get('menu') ?? '';
	const wanted = key && label.has(key) ? { label: label.get(key)!, tier: minTierFor(key) } : null;

	return {
		email: user.email,
		current: STAFF_ROLES.includes(user.role) ? null : (tierOf(user.role)?.slug ?? null),
		planUntil: user.planUntil,
		planExpired: user.planExpired,
		wanted: wanted && {
			label: wanted.label,
			tier: wanted.tier?.slug ?? '',
			tierName: wanted.tier?.name ?? ''
		},
		tiers: TIERS.map((t) => ({
			slug: t.slug,
			name: t.name,
			price: t.price,
			tagline: t.tagline,
			features: t.menus.map((k) => label.get(k) ?? k)
		}))
	};
};
