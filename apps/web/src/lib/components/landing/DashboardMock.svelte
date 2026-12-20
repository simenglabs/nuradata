<script lang="ts">
	import ChartNoAxesCombined from '@lucide/svelte/icons/chart-no-axes-combined';
	import VolumeChart from '../dashboard/VolumeChart.svelte';
	import { SENTIMENT, SENTIMENT_ORDER } from '../dashboard/format.js';
	import Glass from '../glass/Glass.svelte';
	import Segmented from '../glass/Segmented.svelte';
	import { issue, trend } from './story-data.js';

	const tabs = [
		{ value: 'news', label: 'Berita' },
		{ value: 'social', label: 'Media sosial' }
	];
	const illustrations = {
		news: {
			unit: 'artikel',
			label: 'Tren pemberitaan',
			levels: trend.map(({ day, news }) => ({ key: `2025-05-${day.slice(0, 2)}`, count: news }))
		},
		social: {
			unit: 'post',
			label: 'Tren percakapan sosial',
			levels: trend.map(({ day, social }) => ({ key: `2025-05-${day.slice(0, 2)}`, count: social }))
		}
	};
	let selected = $state<'news' | 'social'>('news');
	const sample = $derived(illustrations[selected]);
</script>

<Glass
	material="thick"
	as="section"
	aria-labelledby="preview-heading"
	class="min-w-0 rounded-[24px] p-3.5 sm:p-5"
>
	<div class="mb-4 flex flex-wrap items-center justify-between gap-2.5">
		<div class="flex min-w-0 items-center gap-2.5">
			<div
				class="grid size-9 shrink-0 place-items-center rounded-[11px] border border-line bg-raised text-primary"
				aria-hidden="true"
			>
				<ChartNoAxesCombined size={18} strokeWidth={1.75} />
			</div>
			<h2 id="preview-heading" class="text-sm leading-tight font-semibold">{issue}</h2>
		</div>
		<span
			class="rounded-full border border-line bg-surface px-2.5 py-1 text-[11px] font-medium text-muted"
		>
			12–18 Mei · Data ilustratif
		</span>
	</div>

	<Segmented
		items={tabs}
		value={selected}
		label="Sumber pratinjau"
		onselect={(value) => (selected = value === 'social' ? 'social' : 'news')}
	/>

	<div class="mt-3 rounded-[15px] border border-line bg-surface p-3.5 sm:p-4">
		<h3 class="text-[13px] font-semibold">{sample.label}</h3>
		<div class="mt-2">
			<VolumeChart
				data={sample.levels}
				label="Ilustrasi {sample.label.toLowerCase()}"
				unit={sample.unit}
				series={selected}
				showDetails={false}
			/>
		</div>
		<div class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2 border-t border-line pt-3">
			<h3 class="text-[13px] font-semibold">Sentimen</h3>
			<ul class="flex flex-wrap items-center gap-x-3 gap-y-2 text-xs text-muted">
				{#each SENTIMENT_ORDER as key (key)}
					<li class="flex items-center gap-1.5">
						<span class="size-2 rounded-full {SENTIMENT[key].cls}" aria-hidden="true"></span>
						{SENTIMENT[key].label}
					</li>
				{/each}
			</ul>
		</div>
	</div>
</Glass>
