import { fail } from '@sveltejs/kit';
import { requireSuperadmin } from '#lib/server/guard.js';
import { formText, pbMessage } from '#lib/server/pocketbase.js';
import { pbTime, STAFF_ROLES, TIERS } from '#lib/tiers.js';
import type { Actions, PageServerLoad } from './$types';

type RoleRec = { id: string; slug: string; name: string };
type UserRec = {
	id: string;
	email: string;
	name: string;
	role: string;
	plan_until: string;
	blocked: boolean;
	expand?: { role?: RoleRec };
};
type SubRec = {
	id: string;
	starts: string;
	ends: string;
	amount: number;
	note: string;
	created: string;
	expand?: { user?: { email: string }; role?: RoleRec; admin?: { email: string } };
};

const DURATIONS = [1, 3, 6, 12];
const PAID = TIERS.filter((t) => t.slug !== 'user').map((t) => t.slug);

export const load: PageServerLoad = async ({ locals, url }) => {
	requireSuperadmin(locals, url);
	const pb = locals.pb;
	const [roles, members, history] = await Promise.all([
		pb.collection('roles').getFullList<RoleRec>({ fields: 'id,slug,name' }),
		pb.collection('users').getList<UserRec>(1, 200, {
			filter: "plan_until != ''",
			sort: 'plan_until',
			expand: 'role',
			fields: 'id,email,name,role,plan_until,blocked,expand.role.slug,expand.role.name'
		}),
		pb.collection('subscriptions').getList<SubRec>(1, 50, {
			sort: '-created',
			expand: 'user,role,admin'
		})
	]);

	return {
		email: url.searchParams.get('email') ?? '',
		durations: DURATIONS,
		tiers: PAID.map((slug) => roles.find((r) => r.slug === slug)).filter((r): r is RoleRec => !!r),
		members: members.items
			.filter((u) => !STAFF_ROLES.includes(u.expand?.role?.slug ?? ''))
			.map((u) => ({
				id: u.id,
				email: u.email,
				name: u.name,
				tier: u.expand?.role?.name ?? 'Free',
				planUntil: u.plan_until,
				blocked: u.blocked
			})),
		history: history.items.map((h) => ({
			id: h.id,
			email: h.expand?.user?.email ?? '(akun dihapus)',
			tier: h.expand?.role?.name ?? '—',
			starts: h.starts,
			ends: h.ends,
			amount: h.amount,
			note: h.note,
			admin: h.expand?.admin?.email ?? '',
			created: h.created
		}))
	};
};

function addMonths(from: Date, months: number) {
	const d = new Date(from);
	const day = d.getUTCDate();
	d.setUTCMonth(d.getUTCMonth() + months);
	// 31 Jan + 1 bulan → akhir Februari, bukan awal Maret.
	if (d.getUTCDate() < day) d.setUTCDate(0);
	return d;
}

export const actions: Actions = {
	/** Aktifkan / perpanjang tier setelah pembayaran manual dikonfirmasi. */
	grant: async ({ request, locals, url }) => {
		const me = requireSuperadmin(locals, url);
		const pb = locals.pb;
		const form = await request.formData();
		const email = formText(form, 'email').trim().toLowerCase();
		const roleId = formText(form, 'role');
		const months = Number(formText(form, 'months'));
		const customUntil = formText(form, 'until');
		const amount = Math.max(0, Math.round(Number(formText(form, 'amount')) || 0));
		const note = formText(form, 'note').trim().slice(0, 500);
		const keep = { action: 'grant', email, note };

		if (!email) return fail(400, { ...keep, message: 'Email wajib diisi.' });
		try {
			const [role, user] = await Promise.all([
				pb.collection('roles').getOne<RoleRec>(roleId, { fields: 'id,slug,name' }),
				pb
					.collection('users')
					.getFirstListItem<UserRec>(pb.filter('email = {:email}', { email }), {
						expand: 'role',
						fields: 'id,email,role,plan_until,expand.role.slug'
					})
					.catch(() => null)
			]);
			if (!PAID.includes(role.slug)) return fail(400, { ...keep, message: 'Pilih tier berbayar.' });
			if (!user) return fail(404, { ...keep, message: `Akun ${email} tidak ditemukan.` });
			if (STAFF_ROLES.includes(user.expand?.role?.slug ?? '')) {
				return fail(400, { ...keep, message: 'Akun admin/superadmin tidak perlu berlangganan.' });
			}

			// Tier sama dan masih aktif → diperpanjang dari tanggal berakhir; selain itu mulai hari ini.
			const now = new Date();
			const current = pbTime(user.plan_until);
			const extend = user.role === role.id && Number.isFinite(current) && current > now.getTime();
			const starts = extend ? new Date(current) : now;

			let ends: Date;
			if (customUntil) {
				ends = new Date(`${customUntil}T23:59:59+07:00`);
				if (!Number.isFinite(ends.getTime()) || ends <= now) {
					return fail(400, { ...keep, message: 'Tanggal berakhir harus di masa depan.' });
				}
			} else if (DURATIONS.includes(months)) {
				ends = addMonths(starts, months);
			} else {
				return fail(400, { ...keep, message: 'Pilih durasi atau tanggal berakhir.' });
			}

			await pb
				.collection('users')
				.update(user.id, { role: role.id, plan_until: ends.toISOString() });
			await pb.collection('subscriptions').create({
				user: user.id,
				role: role.id,
				starts: starts.toISOString(),
				ends: ends.toISOString(),
				amount,
				note,
				admin: me.id
			});
			const until = new Intl.DateTimeFormat('id-ID', {
				dateStyle: 'long',
				timeZone: 'Asia/Jakarta'
			}).format(ends);
			return {
				action: 'grant',
				ok: true,
				message: `${email}: ${role.name} ${extend ? 'diperpanjang' : 'aktif'} sampai ${until}.`
			};
		} catch (err) {
			return fail(400, { ...keep, message: pbMessage(err) });
		}
	},

	/** Hentikan langganan sekarang: akun kembali ke Free. */
	revoke: async ({ request, locals, url }) => {
		requireSuperadmin(locals, url);
		const id = formText(await request.formData(), 'id');
		if (!id) return fail(400, { action: 'revoke', message: 'Pengguna tidak ditemukan.' });
		try {
			await locals.pb.collection('users').update(id, { role: null, plan_until: '' });
		} catch (err) {
			return fail(400, { action: 'revoke', message: pbMessage(err) });
		}
		return { action: 'revoke', ok: true, message: 'Langganan dihentikan, akun kembali ke Free.' };
	}
};
