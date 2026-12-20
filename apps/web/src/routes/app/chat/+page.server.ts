import { requireMenu } from '#lib/server/guard.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = ({ locals, url }) => {
	requireMenu(locals, url, 'dashboard.chat');
	return {};
};
