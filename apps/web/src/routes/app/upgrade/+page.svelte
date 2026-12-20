<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import Lock from '@lucide/svelte/icons/lock';
	import Send from '@lucide/svelte/icons/send';
	import { pbTime, TELEGRAM_ADMIN, telegramLink } from '#lib/tiers.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const dateFmt = new Intl.DateTimeFormat('id-ID', { dateStyle: 'long' });
	const until = $derived.by(() => {
		const t = pbTime(data.planUntil);
		return Number.isFinite(t) ? dateFmt.format(t) : '';
	});
	const rank = (slug: string | null) => data.tiers.findIndex((t) => t.slug === slug);

	const message = (tierName: string, renew: boolean) =>
		[
			`Halo admin Nuradata 360, saya ingin ${renew ? 'memperpanjang' : 'berlangganan'} paket ${tierName}.`,
			`Email akun: ${data.email}`
		].join('\n');
</script>

<svelte:head><title>Paket langganan — Nuradata 360</title></svelte:head>

<div>
	<p class="text-[12px] font-semibold tracking-[0.08em] text-muted uppercase">Langganan</p>
	<h1 class="mt-1 text-[26px] font-bold tracking-[-0.01em] sm:text-[30px]">Pilih paket</h1>
	<p class="mt-1 max-w-2xl text-[14px] text-muted">
		Pembayaran dilakukan manual lewat Telegram. Pilih paket, kirim pesan ke admin, lalu ikuti
		instruksi pembayaran. Paket aktif setelah pembayaran dikonfirmasi admin.
	</p>
</div>

{#if data.wanted}
	<div class="nd-panel mt-6 flex items-start gap-3 border-warn/50 px-4 py-3 text-[14px]">
		<Lock size={18} strokeWidth={1.75} class="mt-0.5 shrink-0 text-warn" aria-hidden="true" />
		<p>
			Menu <strong>{data.wanted.label}</strong> belum termasuk paket Anda.
			{#if data.wanted.tierName}Menu ini tersedia mulai paket <strong>
					{data.wanted.tierName}
				</strong>.{/if}
		</p>
	</div>
{/if}

{#if data.planExpired}
	<div class="nd-panel mt-4 border-neg/50 px-4 py-3 text-[14px]">
		Masa langganan Anda sudah berakhir{until ? ` pada ${until}` : ''}. Akun kembali ke paket Free.
		Perpanjang untuk membuka kembali menu Anda.
	</div>
{:else if data.current && data.current !== 'user' && until}
	<p class="mt-4 text-[14px] text-muted">Paket Anda aktif sampai <strong>{until}</strong>.</p>
{/if}

<div class="mt-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
	{#each data.tiers as t (t.slug)}
		{@const isCurrent = data.current === t.slug && !data.planExpired}
		{@const highlight = data.wanted?.tier === t.slug}
		<section
			class="nd-panel flex flex-col p-5 {highlight ? 'border-primary' : ''}"
			aria-labelledby="tier-{t.slug}"
		>
			<div class="flex items-center justify-between gap-2">
				<h2 id="tier-{t.slug}" class="text-[18px] font-bold">{t.name}</h2>
				{#if isCurrent}
					<span
						class="rounded-md border border-line px-2 py-0.5 text-[11px] font-semibold text-muted"
					>
						Paket Anda
					</span>
				{:else if highlight}
					<span class="rounded-md bg-primary px-2 py-0.5 text-[11px] font-semibold text-on-primary">
						Disarankan
					</span>
				{/if}
			</div>
			<p class="mt-1 text-[13px] text-muted">{t.tagline}</p>
			<p class="mt-4 text-[20px] font-bold tabular-nums">{t.price}</p>
			<ul class="mt-4 flex-1 space-y-2 text-[13.5px]">
				{#each t.features as f (f)}
					<li class="flex items-start gap-2">
						<Check size={16} strokeWidth={2} class="mt-0.5 shrink-0 text-pos" aria-hidden="true" />
						{f}
					</li>
				{/each}
			</ul>
			{#if t.slug !== 'user'}
				{@const renew = data.current === t.slug}
				{#if renew || rank(t.slug) > rank(data.current)}
					<!-- eslint-disable svelte/no-navigation-without-resolve -- tautan eksternal Telegram -->
					<a
						class="nd-btn {highlight ? 'nd-btn-primary' : 'nd-btn-secondary'} mt-5 gap-2"
						href={telegramLink(message(t.name, renew))}
						target="_blank"
						rel="noopener noreferrer"
					>
						<Send size={16} strokeWidth={1.75} aria-hidden="true" />
						{renew ? 'Perpanjang' : `Pilih ${t.name}`} via Telegram
					</a>
					<!-- eslint-enable svelte/no-navigation-without-resolve -->
				{/if}
			{/if}
		</section>
	{/each}
</div>

<section class="nd-panel mt-6 p-5" aria-labelledby="cara-berlangganan">
	<h2 id="cara-berlangganan" class="text-[16px] font-bold">Cara berlangganan</h2>
	<ol class="mt-3 list-decimal space-y-1.5 pl-5 text-[14px] text-muted">
		<li>
			Klik tombol paket di atas. Telegram terbuka dengan pesan berisi paket dan email akun Anda.
		</li>
		<li>
			Kirim pesan ke admin <strong class="text-fg">@{TELEGRAM_ADMIN}</strong>. Jika pesan tidak
			terisi otomatis, sebutkan paket dan email akun Anda.
		</li>
		<li>Admin membalas dengan total biaya dan instruksi pembayaran.</li>
		<li>Kirim bukti pembayaran di chat yang sama.</li>
		<li>
			Setelah dikonfirmasi, admin mengaktifkan paket. Muat ulang halaman ini untuk membuka menu.
		</li>
	</ol>
</section>
