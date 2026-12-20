import PocketBase, { ClientResponseError } from 'pocketbase';
import { POCKETBASE_URL } from '$app/env/private';
import { pbTime, STAFF_ROLES } from '#lib/tiers.js';

/** Nama cookie sesi. Hanya berisi token PocketBase, httpOnly. */
export const AUTH_COOKIE = 'pb_auth';
/** Sama dengan durasi token collection `users` di PocketBase (5 hari). */
export const AUTH_COOKIE_MAX_AGE = 60 * 60 * 24 * 5;

export type MenuItem = {
	key: string;
	label: string;
	group: string;
	path: string;
	icon: string;
	order: number;
};

export type SessionUser = {
	id: string;
	email: string;
	name: string;
	verified: boolean;
	avatar: string;
	/** slug role, mis. 'superadmin' | 'admin' | 'user' */
	role: string;
	roleName: string;
	/** Menu yang boleh diakses, terurut. */
	menus: MenuItem[];
	/** Akhir masa langganan (format PocketBase), kosong = tanpa batas. */
	planUntil: string;
	/** Langganan sudah habis: akses turun ke role bawaan (Free). */
	planExpired: boolean;
};

/** Relasi yang perlu di-expand agar role & menu ikut terbaca. */
export const USER_EXPAND = 'role,role.menus';
/** Role untuk akun yang belum diberi role, dan untuk langganan yang habis (tier Free). */
export const DEFAULT_ROLE = 'user';

/**
 * Langganan habis bila `plan_until` sudah lewat. Role internal (superadmin/admin) tidak pernah
 * kedaluwarsa. Logika yang sama ada di API Rust (`apps/api/src/auth.rs`).
 */
export function isPlanExpired(record: Record<string, unknown> | null, now = Date.now()) {
	if (!record) return false;
	const role = asRec(asRec(record.expand)?.role);
	if (STAFF_ROLES.includes(text(role?.slug))) return false;
	const until = pbTime(text(record.plan_until));
	return Number.isFinite(until) && until <= now;
}

export function createPocketBase() {
	const pb = new PocketBase(POCKETBASE_URL);
	// Satu instance per request: jangan biarkan SDK membatalkan request paralel.
	pb.autoCancellation(false);
	return pb;
}

type Rec = Record<string, unknown>;
const text = (v: unknown) => (typeof v === 'string' ? v : '');
const asRec = (v: unknown): Rec | null => (v && typeof v === 'object' ? (v as Rec) : null);

function toMenus(role: Rec | null): MenuItem[] {
	const raw = asRec(role?.expand)?.menus;
	const list = Array.isArray(raw) ? raw : [];
	return list
		.map((m) => asRec(m))
		.filter((m): m is Rec => m !== null)
		.map((m) => ({
			key: text(m.key),
			label: text(m.label),
			group: text(m.group),
			path: text(m.path),
			icon: text(m.icon),
			order: typeof m.order === 'number' ? m.order : 0
		}))
		.sort((a, b) => a.order - b.order || a.label.localeCompare(b.label));
}

/**
 * Bentuk sesi dari record user. `fallbackRole` dipakai bila user belum punya role
 * (record role `user` yang sudah di-expand menus-nya).
 */
export function toSessionUser(
	record: Rec | null,
	fallbackRole: Rec | null = null,
	planExpired = false
): SessionUser | null {
	if (!record) return null;
	const role = planExpired ? fallbackRole : (asRec(asRec(record.expand)?.role) ?? fallbackRole);
	return {
		id: text(record.id),
		email: text(record.email),
		name: text(record.name),
		verified: record.verified === true,
		avatar: text(record.avatar),
		role: text(role?.slug),
		roleName: text(role?.name),
		menus: toMenus(role),
		planUntil: text(record.plan_until),
		planExpired
	};
}

/** Cek izin berdasarkan kunci menu. Superadmin selalu boleh. */
export function can(user: SessionUser | null, key: string) {
	if (!user) return false;
	return user.role === 'superadmin' || user.menus.some((m) => m.key === key);
}

/** Ambil pesan error per field dari respons validasi PocketBase. */
export function fieldErrors(err: unknown): Record<string, string> {
	if (!(err instanceof ClientResponseError)) return {};
	const data = (err.response?.data ?? {}) as Record<string, { code?: string; message?: string }>;
	const out: Record<string, string> = {};
	for (const [field, e] of Object.entries(data)) {
		out[field] = translate(e?.code, e?.message);
	}
	return out;
}

function translate(code?: string, fallback?: string) {
	switch (code) {
		case 'validation_not_unique':
			return 'Email ini sudah terdaftar.';
		case 'validation_is_email':
		case 'validation_invalid_email':
			return 'Format email tidak valid.';
		case 'validation_length_out_of_range':
		case 'validation_min_text_constraint':
			return 'Kata sandi minimal 8 karakter.';
		case 'validation_values_mismatch':
			return 'Konfirmasi kata sandi tidak sama.';
		case 'validation_required':
			return 'Wajib diisi.';
		default:
			return fallback ?? 'Nilai tidak valid.';
	}
}

/** Ambil nilai teks dari FormData dengan aman. */
export function formText(form: FormData, key: string) {
	const v = form.get(key);
	return typeof v === 'string' ? v : '';
}

export { ClientResponseError };

/** Pesan ringkas untuk error PocketBase pada aksi admin. */
export function pbMessage(err: unknown, fallback = 'Terjadi kesalahan. Coba lagi.') {
	if (!(err instanceof ClientResponseError)) return fallback;
	if (err.status === 403 || err.status === 404)
		return 'Anda tidak diizinkan melakukan tindakan ini.';
	if (err.status === 400) {
		const fe = Object.values(fieldErrors(err));
		return fe.length ? fe.join(' ') : 'Data tidak valid, atau tindakan ini tidak diizinkan.';
	}
	return fallback;
}
