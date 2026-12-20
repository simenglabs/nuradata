<script lang="ts">
	import { enhance } from '$app/forms';
	import Flash from '#lib/components/admin/Flash.svelte';
	import { pbTime, TELEGRAM_ADMIN } from '#lib/tiers.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();
	let busy = $state<string | null>(null);
	let useDate = $state(false);

	const dateFmt = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium' });
	const fmt = (value: string) => {
		const t = pbTime(value);
		return Number.isFinite(t) ? dateFmt.format(t) : '—';
	};
	const rupiah = new Intl.NumberFormat('id-ID', {
		style: 'currency',
		currency: 'IDR',
		maximumFractionDigits: 0
	});
	const now = Date.now();
	const WEEK = 7 * 86_400_000;
	const status = (value: string) => {
		const t = pbTime(value);
		if (!Number.isFinite(t)) return { label: '—', cls: 'text-muted' };
		if (t <= now) return { label: 'Habis', cls: 'text-neg' };
		if (t - now <= WEEK) return { label: 'Segera habis', cls: 'text-warn' };
		return { label: 'Aktif', cls: 'text-pos' };
	};

	const input = 'nd-control h-10 w-full px-3 text-[14px]';
	const submitting =
		(key: string, confirmText?: string) =>
		({ cancel }: { cancel: () => void }) => {
			if (confirmText && !confirm(confirmText)) return cancel();
			busy = key;
			return async ({ update }: { update: (o?: { reset?: boolean }) => Promise<void> }) => {
				await update({ reset: key === 'grant' });
				busy = null;
			};
		};
</script>

<svelte:head><title>Langganan — Nuradata 360</title></svelte:head>

<div>
	<p class="text-[12px] font-semibold tracking-[0.08em] text-muted uppercase">Administrasi</p>
	<h1 class="mt-1 text-[26px] font-bold tracking-[-0.01em] sm:text-[30px]">Langganan</h1>
	<p class="mt-1 max-w-2xl text-[14px] text-muted">
		Pembayaran diterima manual lewat Telegram @{TELEGRAM_ADMIN}. Setelah pembayaran dikonfirmasi,
		aktifkan tier di sini. Saat masa berakhir, akun otomatis kembali ke Free.
	</p>
</div>

<div class="mt-8"><Flash result={form} /></div>

<form
	method="post"
	action="?/grant"
	class="nd-panel grid gap-4 p-5 sm:grid-cols-2 xl:grid-cols-3"
	use:enhance={submitting('grant')}
>
	<h2 class="text-[16px] font-bold sm:col-span-2 xl:col-span-3">Aktifkan / perpanjang paket</h2>
	<label class="grid min-w-0 gap-2">
		<span class="nd-label">Email akun</span>
		<input
			class={input}
			name="email"
			type="email"
			required
			autocomplete="off"
			value={form?.action === 'grant' && !form.ok ? (form.email ?? '') : data.email}
		/>
	</label>
	<label class="grid min-w-0 gap-2">
		<span class="nd-label">Tier</span>
		<select class={input} name="role" required>
			{#each data.tiers as t (t.id)}<option value={t.id}>{t.name}</option>{/each}
		</select>
	</label>
	<div class="grid min-w-0 gap-2">
		<span class="nd-label flex items-center justify-between">
			{useDate ? 'Berakhir pada' : 'Durasi'}
			<button
				type="button"
				class="text-[12px] font-medium text-primary underline-offset-2 hover:underline"
				onclick={() => (useDate = !useDate)}
			>
				{useDate ? 'Pakai durasi' : 'Pakai tanggal'}
			</button>
		</span>
		{#if useDate}
			<input class={input} name="until" type="date" required aria-label="Tanggal berakhir" />
		{:else}
			<select class={input} name="months" aria-label="Durasi">
				{#each data.durations as m (m)}<option value={m}>{m} bulan</option>{/each}
			</select>
		{/if}
	</div>
	<label class="grid min-w-0 gap-2">
		<span class="nd-label">Nominal dibayar (Rp)</span>
		<input class={input} name="amount" type="number" min="0" step="1000" inputmode="numeric" />
	</label>
	<label class="grid min-w-0 gap-2 xl:col-span-2">
		<span class="nd-label">Catatan</span>
		<input
			class={input}
			name="note"
			maxlength="500"
			placeholder="mis. transfer BCA 20/12, chat Telegram @username"
			value={form?.action === 'grant' && !form.ok ? (form.note ?? '') : ''}
		/>
	</label>
	<div class="flex items-center gap-3 sm:col-span-2 xl:col-span-3">
		<button class="nd-btn nd-btn-primary" type="submit" disabled={busy === 'grant'}>
			{busy === 'grant' ? 'Menyimpan…' : 'Aktifkan'}
		</button>
		<p class="text-[13px] text-muted">
			Tier sama yang masih aktif diperpanjang dari tanggal berakhirnya. Tier berbeda mulai hari ini.
		</p>
	</div>
</form>

<h2 class="mt-10 mb-3 text-[16px] font-bold">Pelanggan</h2>
<div class="nd-panel overflow-x-auto">
	<table class="w-full min-w-[720px] text-left text-[13.5px]">
		<thead class="border-b border-line bg-raised text-[12px] font-medium text-muted">
			<tr>
				<th class="px-4 py-3">Pengguna</th>
				<th class="px-4 py-3">Tier</th>
				<th class="px-4 py-3">Berakhir</th>
				<th class="px-4 py-3">Status</th>
				<th class="px-4 py-3 text-right">Aksi</th>
			</tr>
		</thead>
		<tbody class="divide-y divide-line">
			{#each data.members as m (m.id)}
				{@const s = status(m.planUntil)}
				<tr>
					<td class="px-4 py-3">
						<p class="font-medium">{m.name || '—'}</p>
						<p class="text-muted">{m.email}{m.blocked ? ' · diblokir' : ''}</p>
					</td>
					<td class="px-4 py-3">{m.tier}</td>
					<td class="px-4 py-3 tabular-nums">{fmt(m.planUntil)}</td>
					<td class="px-4 py-3 {s.cls}">{s.label}</td>
					<td class="px-4 py-3">
						<form
							method="post"
							action="?/revoke"
							class="flex justify-end"
							use:enhance={submitting(
								'revoke-' + m.id,
								`Hentikan langganan ${m.email}? Akun langsung kembali ke Free.`
							)}
						>
							<input type="hidden" name="id" value={m.id} />
							<button
								class="nd-btn nd-btn-danger h-8 min-h-8 px-2.5"
								disabled={busy === 'revoke-' + m.id}
							>
								Hentikan
							</button>
						</form>
					</td>
				</tr>
			{:else}
				<tr><td colspan="5" class="px-4 py-10 text-center text-muted">Belum ada pelanggan.</td></tr>
			{/each}
		</tbody>
	</table>
</div>

<h2 class="mt-10 mb-3 text-[16px] font-bold">Riwayat pembayaran</h2>
<div class="nd-panel overflow-x-auto">
	<table class="w-full min-w-[860px] text-left text-[13.5px]">
		<thead class="border-b border-line bg-raised text-[12px] font-medium text-muted">
			<tr>
				<th class="px-4 py-3">Dicatat</th>
				<th class="px-4 py-3">Pengguna</th>
				<th class="px-4 py-3">Tier</th>
				<th class="px-4 py-3">Periode</th>
				<th class="px-4 py-3 text-right">Nominal</th>
				<th class="px-4 py-3">Catatan</th>
			</tr>
		</thead>
		<tbody class="divide-y divide-line">
			{#each data.history as h (h.id)}
				<tr>
					<td class="px-4 py-3 text-muted tabular-nums">
						{fmt(h.created)}
						{#if h.admin}<p class="text-[12px]">oleh {h.admin}</p>{/if}
					</td>
					<td class="px-4 py-3">{h.email}</td>
					<td class="px-4 py-3">{h.tier}</td>
					<td class="px-4 py-3 tabular-nums">{fmt(h.starts)} – {fmt(h.ends)}</td>
					<td class="px-4 py-3 text-right tabular-nums">
						{h.amount ? rupiah.format(h.amount) : '—'}
					</td>
					<td class="max-w-64 px-4 py-3 text-muted">{h.note || '—'}</td>
				</tr>
			{:else}
				<tr><td colspan="6" class="px-4 py-10 text-center text-muted">Belum ada riwayat.</td></tr>
			{/each}
		</tbody>
	</table>
</div>
