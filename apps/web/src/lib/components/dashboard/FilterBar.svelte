<script lang="ts">
	import type { Snippet } from 'svelte';
	import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
	import { Button, Chip, Glass, Segmented, Select } from '#lib/components/glass/index.js';
	import { SENTIMENT, SENTIMENT_ORDER } from './format.js';
	import { withParams } from './url.svelte.js';

	type Filters = { days: number; q: string; sentiment: string; source?: string };
	let {
		filters,
		ranges = [7, 30, 90],
		hidden = {},
		lead,
		sourceLabel = 'Sumber'
	}: {
		filters: Filters;
		ranges?: readonly number[];
		/** Parameter lain yang ikut dipertahankan saat form dikirim. */
		hidden?: Record<string, string>;
		/** Kontrol tambahan di awal bar (mis. tab cakupan). */
		lead?: Snippet;
		sourceLabel?: string;
	} = $props();

	const chips = $derived(
		[
			filters.q && {
				label: `Kata kunci: “${filters.q}”`,
				href: withParams({ q: null, page: null })
			},
			filters.sentiment && {
				label: `Sentimen: ${SENTIMENT[filters.sentiment as keyof typeof SENTIMENT].label}`,
				href: withParams({ sentiment: null, page: null })
			},
			filters.source && {
				label: `${sourceLabel}: ${filters.source}`,
				href: withParams({ source: null, page: null })
			}
		].filter((c): c is { label: string; href: string } => !!c)
	);
	const sentimentOptions = [
		{ value: '', label: 'Semua sentimen' },
		...SENTIMENT_ORDER.map((k) => ({ value: k, label: SENTIMENT[k].label }))
	];
</script>

<!-- Satu baris filter di atas semua chart; material kaca (layer kontrol) -->
<Glass class="nd-rise flex flex-wrap items-center gap-2 rounded-[20px] p-2" style="--i:1">
	{@render lead?.()}
	<Segmented
		label="Rentang waktu"
		tone="primary"
		value={String(filters.days)}
		items={ranges.map((r) => ({
			value: String(r),
			label: `${r} hari`,
			href: withParams({ days: r, page: null })
		}))}
	/>

	<form method="get" class="flex items-center" data-sveltekit-reset="false">
		<input type="hidden" name="days" value={filters.days} />
		{#each Object.entries(hidden) as [k, v] (k)}<input type="hidden" name={k} value={v} />{/each}
		{#if filters.q}<input type="hidden" name="q" value={filters.q} />{/if}
		{#if filters.source}<input type="hidden" name="source" value={filters.source} />{/if}
		<Select
			name="sentiment"
			label="Sentimen"
			value={filters.sentiment}
			options={sentimentOptions}
			submit
			class="min-w-40"
		/>
		<noscript><button class="ml-2 underline">Terapkan</button></noscript>
	</form>

	{#if chips.length}
		<ul class="flex max-w-full min-w-0 flex-wrap items-center gap-1.5" aria-label="Filter aktif">
			{#each chips as c (c.label)}
				<li class="max-w-full min-w-0"><Chip label={c.label} href={c.href} /></li>
			{/each}
		</ul>
		<Button
			variant="ghost"
			size="sm"
			icon={RotateCcw}
			href={withParams({ q: null, sentiment: null, source: null, page: null })}
			class="ml-auto"
		>
			Reset filter
		</Button>
	{:else}
		<span class="ml-auto hidden px-2 text-[12.5px] text-muted md:inline">
			Filter aktif: {filters.days} hari
		</span>
	{/if}
</Glass>
