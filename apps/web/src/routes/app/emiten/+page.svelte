<script lang="ts">
	import { resolve } from '$app/paths';
	import Search from '@lucide/svelte/icons/search';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import Panel from '#lib/components/glass/Card.svelte';
	import Pager from '#lib/components/dashboard/Pager.svelte';
	import { Glass, Input, Select } from '#lib/components/glass/index.js';
	import { nf } from '#lib/components/dashboard/format.js';
	import { idr, idrBig, mult, pctOf, toneOf } from '#lib/components/emiten/fmt.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const f = $derived(data.filters);
	const list = $derived(data.list);

	const SORT_OPTIONS = [
		{ value: 'market_cap', label: 'Kapitalisasi terbesar' },
		{ value: 'return_1y', label: 'Return 1 tahun tertinggi' },
		{ value: 'roe', label: 'ROE tertinggi' },
		{ value: 'dividend_yield', label: 'Dividend yield tertinggi' },
		{ value: 'per', label: 'PER terendah' },
		{ value: 'pbv', label: 'PBV terendah' }
	];
	const sectorOptions = $derived([
		{ value: '', label: 'Semua sektor' },
		...list.sectors.map((s) => ({ value: s.key, label: `${s.key} (${nf.format(s.count)})` }))
	]);
	const detail = (t: string) => resolve('/app/emiten/[ticker]', { ticker: t });
</script>

<PageHead
	title="Detail emiten"
	lead="Fundamental, harga wajar, dan sentimen berita per saham BEI · {nf.format(
		list.total
	)} emiten"
/>

<Glass class="nd-rise mt-5 rounded-[20px] p-2" style="--i:1">
	<form method="get" class="flex flex-wrap items-center gap-2" data-sveltekit-reset="false">
		<Input
			name="q"
			value={f.q}
			icon={Search}
			placeholder="Cari kode atau nama emiten…"
			aria-label="Cari emiten"
			class="min-w-56 flex-1"
			maxlength={100}
		/>
		<Select
			name="sector"
			label="Sektor"
			value={f.sector}
			options={sectorOptions}
			submit
			class="min-w-48"
		/>
		<Select
			name="sort"
			label="Urutkan"
			value={f.sort}
			options={SORT_OPTIONS}
			submit
			class="min-w-52"
		/>
		<noscript><button class="ml-2 underline">Terapkan</button></noscript>
	</form>
</Glass>

<div class="mt-4">
	<Panel title="Daftar emiten" sub="Data screener terbaru · klik baris untuk analisis lengkap">
		{#if list.items.length}
			<div class="-mx-1 overflow-x-auto">
				<table class="w-full min-w-[820px] text-[13.5px]">
					<caption class="sr-only">Daftar emiten</caption>
					<thead>
						<tr class="border-b border-line text-left text-[12px] text-muted">
							<th scope="col" class="px-1 pb-2 font-medium">Emiten</th>
							<th scope="col" class="px-1 pb-2 font-medium">Sektor</th>
							<th scope="col" class="px-1 pb-2 text-right font-medium">Harga</th>
							<th scope="col" class="px-1 pb-2 text-right font-medium">Market cap</th>
							<th scope="col" class="px-1 pb-2 text-right font-medium">PER</th>
							<th scope="col" class="px-1 pb-2 text-right font-medium">PBV</th>
							<th scope="col" class="px-1 pb-2 text-right font-medium">ROE</th>
							<th scope="col" class="px-1 pb-2 text-right font-medium">Yield</th>
							<th scope="col" class="px-1 pb-2 text-right font-medium">Return 1T</th>
						</tr>
					</thead>
					<tbody>
						{#each list.items as it (it.ticker)}
							<tr class="group border-b border-line last:border-b-0 hover:bg-raised">
								<th scope="row" class="max-w-0 px-1 py-2.5 text-left font-medium">
									<a
										href={detail(it.ticker)}
										class="flex min-w-0 items-center gap-2 hover:text-primary"
									>
										<span class="font-mono text-[13px] font-semibold tracking-wide">
											{it.ticker}
										</span>
										<span class="truncate font-normal text-muted">{it.name}</span>
										<ArrowRight
											size={14}
											strokeWidth={1.75}
											class="shrink-0 opacity-0 transition-opacity group-hover:opacity-100"
											aria-hidden="true"
										/>
									</a>
								</th>
								<td class="max-w-40 truncate px-1 py-2.5 text-muted">{it.sector ?? '—'}</td>
								<td class="px-1 py-2.5 text-right tabular-nums">{idr(it.price)}</td>
								<td class="px-1 py-2.5 text-right tabular-nums">{idrBig(it.market_cap)}</td>
								<td class="px-1 py-2.5 text-right tabular-nums">{mult(it.per_ttm)}</td>
								<td class="px-1 py-2.5 text-right tabular-nums">{mult(it.pbv)}</td>
								<td class="px-1 py-2.5 text-right tabular-nums">{pctOf(it.roe)}</td>
								<td class="px-1 py-2.5 text-right tabular-nums">{pctOf(it.dividend_yield)}</td>
								<td
									class="px-1 py-2.5 text-right font-semibold tabular-nums {toneOf(it.return_1y)}"
								>
									{pctOf(it.return_1y, true)}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<div class="mt-4">
				<Pager total={list.total} page={list.page} size={list.size} label="emiten" />
			</div>
		{:else}
			<p class="py-10 text-center text-[13px] text-muted">Tidak ada emiten yang cocok.</p>
		{/if}
	</Panel>
</div>
