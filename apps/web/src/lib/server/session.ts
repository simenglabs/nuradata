import crypto from 'node:crypto';
import type { Cookies } from '@sveltejs/kit';
import { dev } from '$app/env';
import { AUTH_COOKIE_MAX_AGE } from './pocketbase.js';

/**
 * Kunci 1 akun = 1 perangkat + 1 IP (kecuali superadmin).
 *
 * Saat login, server membuat id sesi acak, menyimpannya di record user (`session_id`,
 * `session_ip`, `session_ua`, `session_at`) dan di cookie httpOnly. Setiap request,
 * hooks membandingkan cookie & IP dengan record. Login di perangkat lain menimpa id sesi,
 * sehingga perangkat lama otomatis keluar. Pindah IP juga mengeluarkan sesi.
 */
export const SESSION_COOKIE = 'nd_sid';

/** Alasan sesi diputus; ditampilkan di halaman login. */
export type KickReason = 'device' | 'ip' | 'blocked';

export const KICK_MESSAGES: Record<KickReason, string> = {
	device: 'Akun Anda masuk dari perangkat lain, jadi sesi di perangkat ini diakhiri.',
	ip: 'Alamat IP Anda berubah. Demi keamanan, silakan masuk lagi.',
	blocked: 'Akun Anda diblokir. Hubungi admin untuk informasi lebih lanjut.'
};

/** Record hanya menyimpan hash id sesi, jadi admin yang bisa melihat user tidak melihat id-nya. */
const hashSid = (sid: string) => crypto.createHash('sha256').update(sid).digest('base64url');

export const isKickReason = (v: string | null): v is KickReason =>
	v === 'device' || v === 'ip' || v === 'blocked';

/** Kunci sesi ke perangkat & IP ini. Dipanggil tepat setelah login berhasil. */
export async function bindSession(
	locals: App.Locals,
	cookies: Cookies,
	ip: string,
	userAgent: string
) {
	const record = locals.pb.authStore.record;
	if (!record) return;
	if ((record.expand as { role?: { slug?: string } } | undefined)?.role?.slug === 'superadmin') {
		return;
	}
	const sid = crypto.randomBytes(24).toString('base64url');
	await locals.pb.collection('users').update(record.id, {
		session_id: hashSid(sid),
		session_ip: ip,
		session_ua: userAgent.slice(0, 300),
		session_at: new Date().toISOString()
	});
	cookies.set(SESSION_COOKIE, sid, {
		path: '/',
		httpOnly: true,
		secure: !dev,
		sameSite: 'lax',
		maxAge: AUTH_COOKIE_MAX_AGE
	});
}

/** Cek sesi aktif terhadap record user. `null` = sah. */
export function checkSession(
	record: Record<string, unknown>,
	roleSlug: string,
	sid: string | undefined,
	ip: string
): KickReason | null {
	if (record.blocked === true) return 'blocked';
	if (roleSlug === 'superadmin') return null;
	if (!sid || typeof record.session_id !== 'string' || record.session_id !== hashSid(sid)) {
		return 'device';
	}
	if (record.session_ip !== ip) return 'ip';
	return null;
}
