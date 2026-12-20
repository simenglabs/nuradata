import { parseTheme, PREF_COOKIES } from '#lib/prefs.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = ({ cookies }) => ({
	theme: parseTheme(cookies.get(PREF_COOKIES.theme)),
	reducedTransparency: cookies.get(PREF_COOKIES.transparency) === 'reduced'
});
