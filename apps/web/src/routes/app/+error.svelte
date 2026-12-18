<script lang="ts">
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import CircleX from '@lucide/svelte/icons/circle-x';
	import RefreshCw from '@lucide/svelte/icons/refresh-cw';

	const status = $derived(page.status);
	const title = $derived(
		status === 403
			? 'Akses ditolak'
			: status === 404
				? 'Halaman tidak ditemukan'
				: status === 401
					? 'Sesi berakhir'
					: 'Data gagal dimuat'
	);
</script>

<svelte:head><title>{title} — Nuradata 360</title></svelte:head>

<div class="nd-panel mx-auto mt-6 max-w-xl p-8 text-center">
	<span
		class="mx-auto grid size-12 place-items-center rounded-[14px] border border-line bg-raised text-neg"
		aria-hidden="true"
	>
		<CircleX size={22} strokeWidth={1.75} />
	</span>
	<p class="mt-4 text-[12px] font-semibold text-muted tabular-nums">Kode {status}</p>
	<h1 class="mt-1 text-[22px] font-bold">{title}</h1>
	<p class="mt-2 text-[14px] text-muted">
		{page.error?.message ?? 'Terjadi kesalahan.'}
		{#if status >= 500}Tidak ada angka yang ditampilkan agar tidak menyesatkan.{/if}
	</p>
	<div class="mt-6 flex justify-center gap-2">
		{#if status >= 500}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- muat ulang URL yang sama -->
			<a
				href={page.url.pathname + page.url.search}
				class="nd-btn nd-btn-primary"
				data-sveltekit-reload
			>
				<RefreshCw size={16} strokeWidth={1.75} aria-hidden="true" /> Coba lagi
			</a>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		{/if}
		<a href={resolve('/app')} class="nd-btn nd-btn-secondary">Kembali ke ringkasan</a>
	</div>
</div>
