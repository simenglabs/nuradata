/** Preferensi tampilan per perangkat, disimpan di cookie agar SSR bisa memasangnya sebelum paint. */
export const THEMES = ['system', 'light', 'dark'] as const;
export type Theme = (typeof THEMES)[number];

export const PREF_COOKIES = {
	theme: 'nd_theme',
	transparency: 'nd_transparency',
	sidebar: 'nd_sidebar'
} as const;

export const parseTheme = (v: string | undefined | null): Theme =>
	THEMES.includes(v as Theme) ? (v as Theme) : 'system';

/** Tulis cookie preferensi dari browser (bukan httpOnly; hanya berisi pilihan tampilan). */
export function savePref(name: (typeof PREF_COOKIES)[keyof typeof PREF_COOKIES], value: string) {
	const secure = location.protocol === 'https:' ? '; secure' : '';
	document.cookie = `${name}=${value}; path=/; max-age=31536000; samesite=lax${secure}`;
}
