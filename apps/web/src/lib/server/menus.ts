import type PocketBase from 'pocketbase';
import type { MenuItem } from './pocketbase.js';

/** Daftar semua menu jarang berubah (hanya lewat script setup): cache singkat per proses. */
const TTL = 5 * 60_000;
let cache: { at: number; menus: MenuItem[] } | null = null;

export async function allMenus(pb: PocketBase): Promise<MenuItem[]> {
	if (cache && Date.now() - cache.at < TTL) return cache.menus;
	const list = await pb
		.collection('menus')
		.getFullList<MenuItem>({ sort: 'order,label', fields: 'key,label,group,path,icon,order' })
		.catch(() => null);
	if (!list) return cache?.menus ?? [];
	cache = { at: Date.now(), menus: list };
	return list;
}
