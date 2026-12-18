/** Hanya izinkan redirect internal (cegah open redirect). */
export function safeRedirect(target: string | null | undefined, fallback = '/app') {
	if (!target || !target.startsWith('/') || target.startsWith('//') || target.startsWith('/\\')) {
		return fallback;
	}
	return target;
}
