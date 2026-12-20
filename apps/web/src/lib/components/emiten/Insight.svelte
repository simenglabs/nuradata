<script lang="ts">
	import { resolve } from '$app/paths';
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import RefreshCw from '@lucide/svelte/icons/refresh-cw';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
	import Panel from '#lib/components/glass/Card.svelte';
	import { Button } from '#lib/components/glass/index.js';
	import type { EmitenInsight } from '#lib/server/api.js';
	import { parseInsight, type Inline } from './insight';

	let { insight, ticker }: { insight: Promise<EmitenInsight>; ticker: string } = $props();

	/** Hasil tombol "Perbarui" menggantikan hasil awal (streaming). */
	let override = $state<EmitenInsight | null>(null);
	let refreshing = $state(false);

	async function refresh() {
		refreshing = true;
		try {
			const res = await fetch(`${resolve('/app/emiten/[ticker]/insight', { ticker })}?refresh=1`);
			override = res.ok
				? ((await res.json()) as EmitenInsight)
				: { status: 'failed', message: 'Gagal memperbarui analisis.' };
		} catch {
			override = { status: 'failed', message: 'Gagal memperbarui analisis.' };
		} finally {
			refreshing = false;
		}
	}
</script>

{#snippet text(parts: Inline[])}
	{#each parts as p, i (i)}{#if p.bold}<strong class="font-semibold text-fg">
				{p.text}
			</strong>{:else}{p.text}{/if}{/each}
{/snippet}

{#snippet body(v: EmitenInsight)}
	{#if v.status === 'disabled'}
		<p class="text-[13px] text-muted">
			{v.message ?? 'Analisis AI belum aktif.'}
		</p>
	{:else}
		{#if v.message && (v.status === 'failed' || v.status === 'busy' || v.stale)}
			<p
				class="mb-4 flex items-start gap-2 rounded-[12px] border border-line bg-raised px-3 py-2 text-[12.5px]"
				role="status"
			>
				<TriangleAlert size={15} class="mt-px shrink-0 text-neg" aria-hidden="true" />
				<span>{v.message}{v.stale && v.content ? ' Menampilkan analisis sebelumnya.' : ''}</span>
			</p>
		{/if}
		{#if v.content}
			<div class="max-w-4xl text-[14px] leading-relaxed">
				{#each parseInsight(v.content) as b, i (i)}
					{#if b.kind === 'h'}
						<h3
							class="mt-4 mb-1 text-[13px] font-semibold tracking-[0.04em] text-primary uppercase first:mt-0"
						>
							{@render text(b.text)}
						</h3>
					{:else if b.kind === 'p'}
						<p class="mb-2 text-muted">{@render text(b.text)}</p>
					{:else}
						<ul class="mb-2 list-disc space-y-1 pl-5 text-muted marker:text-primary">
							{#each b.items as it, j (j)}<li>{@render text(it)}</li>{/each}
						</ul>
					{/if}
				{/each}
			</div>
			<p class="mt-4 border-t border-line pt-3 text-[12px] text-muted">
				Bisa keliru; periksa angka di panel lain. Bukan rekomendasi investasi.
			</p>
		{/if}
	{/if}
{/snippet}

<Panel title="Analisis AI" sub="Ringkasan singkat dari harga wajar, fundamental, dan berita">
	{#snippet action()}
		<Button
			variant="ghost"
			size="sm"
			icon={RefreshCw}
			onclick={refresh}
			disabled={refreshing}
			aria-label="Buat ulang analisis AI"
		>
			{refreshing ? 'Membuat…' : 'Perbarui'}
		</Button>
	{/snippet}
	{#if refreshing}
		<div class="flex items-center gap-2 text-[13px] text-muted" role="status">
			<Sparkles size={16} class="animate-pulse text-primary" aria-hidden="true" />
			Menyusun ulang analisis… (biasanya beberapa detik)
		</div>
	{:else if override}
		{@render body(override)}
	{:else}
		{#await insight}
			<div role="status" aria-live="polite">
				<p class="flex items-center gap-2 text-[13px] text-muted">
					<Sparkles size={16} class="animate-pulse text-primary" aria-hidden="true" />
					Menyusun analisis… (biasanya beberapa detik)
				</p>
				<div class="mt-4 space-y-2" aria-hidden="true">
					{#each [92, 100, 84, 96, 70] as w, i (i)}
						<div class="h-3 animate-pulse rounded-full bg-raised" style="width: {w}%"></div>
					{/each}
				</div>
			</div>
		{:then v}
			{@render body(v)}
		{/await}
	{/if}
</Panel>
