<script lang="ts">
	import ColumnChart from './charts/ColumnChart.svelte';
	import DonutChart from './charts/DonutChart.svelte';
	import HBarChart from './charts/HBarChart.svelte';
	import LineChart from './charts/LineChart.svelte';
	import ScatterChart from './charts/ScatterChart.svelte';
	import { fmtValue, fullLabel, isDateKey, seriesColor, seriesDash } from './format.js';
	import type { ChartBlock } from './types.js';

	/** Satu visual dinamis: jenis & kolom dipilih AI (divalidasi API), dirender di sini. */
	let { block }: { block: ChartBlock } = $props();

	const keys = $derived(block.series[0]?.points.map((p) => String(p[0])) ?? []);
	const hasData = $derived(
		block.series.some((s) => s.points.some((p) => typeof p[1] === 'number'))
	);
	/** Batang bertumpuk: tanggal / label pendek → vertikal; nama panjang → horizontal. */
	const vertical = $derived(
		keys.length > 0 &&
			(isDateKey(keys[0]) || (keys.length <= 10 && keys.every((k) => k.length <= 10)))
	);
	const lineLike = $derived(block.kind === 'line' || block.kind === 'area');
	const showLegend = $derived(
		block.kind !== 'donut' && block.kind !== 'scatter' && block.series.length > 1
	);
</script>

<figure class="min-w-0">
	<figcaption class="mb-3 text-[13px] font-semibold">{block.title}</figcaption>
	{#if !hasData}
		<p class="text-[13px] text-muted">Tidak ada data untuk digambar.</p>
	{:else}
		{#if showLegend}
			<ul class="mb-3 flex flex-wrap gap-x-4 gap-y-1 text-[12px]">
				{#each block.series as s, i (i)}
					<li class="flex items-center gap-1.5">
						{#if lineLike}
							<svg width="18" height="6" aria-hidden="true">
								<line
									x1="0"
									x2="18"
									y1="3"
									y2="3"
									style="stroke: {seriesColor(s.key, i)}"
									stroke-width="2.25"
									stroke-dasharray={seriesDash(i)}
								/>
							</svg>
						{:else}
							<span class="size-2.5 rounded-[3px]" style="background: {seriesColor(s.key, i)}"
							></span>
						{/if}
						{s.name}
					</li>
				{/each}
			</ul>
		{/if}

		{#if lineLike}
			<LineChart {block} />
		{:else if block.kind === 'donut'}
			<DonutChart {block} />
		{:else if block.kind === 'scatter'}
			<ScatterChart {block} />
		{:else if block.kind === 'hbar' || (block.kind === 'stacked_bar' && !vertical)}
			<HBarChart {block} stacked={block.kind === 'stacked_bar'} />
		{:else}
			<ColumnChart {block} stacked={block.kind === 'stacked_bar'} />
		{/if}

		<!-- Tabel untuk pembaca layar (dibungkus div: tabel mengabaikan tinggi 1px sr-only) -->
		<div class="sr-only">
			<table>
				<caption>{block.title}</caption>
				{#if block.kind === 'scatter'}
					<thead><tr><th>Item</th><th>{block.x.label}</th><th>{block.y?.label}</th></tr></thead>
					<tbody>
						{#each block.series[0]?.points ?? [] as p, i (i)}
							<tr>
								<td>{p[2] ?? ''}</td>
								<td>{fmtValue(p[0], block.x.format)}</td>
								<td>{fmtValue(p[1], block.y?.format ?? block.format)}</td>
							</tr>
						{/each}
					</tbody>
				{:else}
					<thead>
						<tr>
							<th>{block.x.label}</th>
							{#each block.series as s, i (i)}<th>{s.name}</th>{/each}
						</tr>
					</thead>
					<tbody>
						{#each keys as k, ci (ci)}
							<tr>
								<td>{fullLabel(k)}</td>
								{#each block.series as s, si (si)}
									{@const v = s.points[ci]?.[1]}
									<td>{fmtValue(typeof v === 'number' ? v : null, block.format)}</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				{/if}
			</table>
		</div>
	{/if}
</figure>
