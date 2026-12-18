import { page } from '$app/state';
import { SvelteURLSearchParams } from 'svelte/reactivity';

/** Query string halaman saat ini + perubahan (`null`/'' menghapus kunci). */
export function withParams(change: Record<string, string | number | null>) {
	const sp = new SvelteURLSearchParams(page.url.searchParams.toString());
	for (const [k, v] of Object.entries(change)) {
		if (v === null || v === '') sp.delete(k);
		else sp.set(k, String(v));
	}
	const s = sp.toString();
	return s ? `?${s}` : '?';
}
