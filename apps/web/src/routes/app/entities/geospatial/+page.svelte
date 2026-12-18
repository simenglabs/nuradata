<script lang="ts">
	import { resolve } from '$app/paths';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import FilterBar from '#lib/components/dashboard/FilterBar.svelte';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import Panel from '#lib/components/dashboard/Panel.svelte';
	import SentimentBar from '#lib/components/dashboard/SentimentBar.svelte';
	import Stats from '#lib/components/dashboard/Stats.svelte';
	import VolumeChart from '#lib/components/dashboard/VolumeChart.svelte';
	import { nf, pct } from '#lib/components/dashboard/format.js';
	import { withParams } from '#lib/components/dashboard/url.svelte.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const geo = $derived(data.geo);
	const parent = $derived(geo.parent);
	const regions = $derived(
		geo.regions.toSorted((a, b) => b.count - a.count || a.name.localeCompare(b.name, 'id'))
	);
	const byCode = $derived(new Map(regions.map((region) => [region.code, region])));
	const peak = $derived(regions[0]?.count ?? 0);
	const denominator = $derived(parent ? geo.parent_count : geo.documents);
	const level = $derived(parent ? 'kabupaten/kota' : 'provinsi');
	const scopes = [
		{ value: 'all', label: 'Semua' },
		{ value: 'news', label: 'Berita' },
		{ value: 'social', label: 'Media sosial' }
	] as const;
	const intensity = (count: number, max: number) =>
		count && max ? String(Math.round(24 + 76 * Math.sqrt(count / max))) + '%' : '0%';
</script>

<PageHead
	title="Analitik geospasial"
	lead="Sebaran wilayah yang disebut dalam berita dan percakapan publik"
	days={data.filters.days}
>
	{#snippet actions()}
		<!-- eslint-disable svelte/no-navigation-without-resolve -- route sudah di-resolve sebelum menambahkan filter -->
		<a
			class="nd-btn nd-btn-secondary"
			href={resolve('/app/entities') + withParams({ province: null })}
		>
			<ArrowLeft size={16} aria-hidden="true" /> Entitas & emiten
		</a>
		<!-- eslint-enable svelte/no-navigation-without-resolve -->
	{/snippet}
</PageHead>

<div class="mt-5">
	<FilterBar
		filters={data.filters}
		ranges={data.ranges}
		hidden={{
			...(data.scope === 'all' ? {} : { scope: data.scope }),
			...(parent ? { province: parent.kode } : {})
		}}
	>
		{#snippet lead()}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- query string halaman ini -->
			<div
				class="flex items-center rounded-[12px] border border-line bg-raised p-0.5"
				role="group"
				aria-label="Cakupan data"
			>
				{#each scopes as scope (scope.value)}
					<a
						href={withParams({ scope: scope.value === 'all' ? null : scope.value })}
						class="grid h-8 place-items-center rounded-[9px] px-3 text-[13px] font-medium {data.scope ===
						scope.value
							? 'bg-surface text-primary shadow-sm'
							: 'text-muted hover:text-fg'}"
						aria-current={data.scope === scope.value ? 'true' : undefined}
					>
						{scope.label}
					</a>
				{/each}
			</div>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		{/snippet}
	</FilterBar>
</div>

<div class="mt-4">
	<Stats
		items={[
			{
				k: parent ? 'Dokumen terkait provinsi' : 'Dokumen dianalisis',
				v: nf.format(denominator)
			},
			{
				k: 'Dokumen terpetakan',
				v: nf.format(geo.covered),
				sub: 'Cocok ke kode ' + level
			},
			{
				k: 'Cakupan pemetaan',
				v: denominator ? pct(geo.covered, denominator) : '—',
				sub: parent
					? 'Dari dokumen yang menyebut wilayah di provinsi ini'
					: nf.format(geo.with_location) + ' dokumen memiliki sebutan lokasi'
			}
		]}
	/>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
	<Panel
		title={parent?.nama ?? 'Peta Indonesia'}
		sub={parent
			? 'Volume dokumen per kabupaten/kota'
			: 'Pilih provinsi untuk melihat kabupaten/kota'}
	>
		{#snippet action()}
			{#if parent}
				<!-- eslint-disable svelte/no-navigation-without-resolve -- query string halaman ini -->
				<a class="nd-btn nd-btn-secondary shrink-0" href={withParams({ province: null })}>
					<ArrowLeft size={14} aria-hidden="true" /> Indonesia
				</a>
				<!-- eslint-enable svelte/no-navigation-without-resolve -->
			{/if}
		{/snippet}
		<figure>
			<svg
				viewBox={geo.map.view_box}
				class="block h-56 w-full rounded-[14px] border border-line bg-raised p-3 sm:h-80"
				role={parent ? 'img' : 'group'}
				aria-label={parent
					? 'Peta kabupaten dan kota di ' + parent.nama
					: 'Peta provinsi Indonesia'}
			>
				{#each geo.map.shapes as shape (shape.code)}
					{@const region = byCode.get(shape.code)}
					{#if region}
						{@const label = region.name + ', ' + nf.format(region.count) + ' dokumen'}
						{@const color =
							'color-mix(in srgb, var(--nd-primary) ' +
							intensity(region.count, peak) +
							', var(--nd-surface))'}
						{#snippet boundary()}
							<path
								d={shape.path}
								fill={color}
								fill-rule="evenodd"
								stroke="var(--nd-control)"
								stroke-width="0.5"
								vector-effect="non-scaling-stroke"
							>
								<title>{label}</title>
							</path>
						{/snippet}
						{#if parent}
							{@render boundary()}
						{:else}
							<!-- eslint-disable svelte/no-navigation-without-resolve -- query string halaman ini -->
							<a
								href={withParams({ province: region.code })}
								aria-label={label}
								class="outline-none hover:[&>path]:stroke-primary focus-visible:[&>path]:stroke-primary focus-visible:[&>path]:stroke-2"
							>
								{@render boundary()}
							</a>
							<!-- eslint-enable svelte/no-navigation-without-resolve -->
						{/if}
					{/if}
				{/each}
			</svg>
			<figcaption class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-muted">
				<span class="flex items-center gap-2">
					<span class="size-3 rounded border border-control bg-surface" aria-hidden="true"></span>
					0 dokumen
				</span>
				{#if peak}
					<span class="flex items-center gap-2">
						<span
							class="h-2 w-16 rounded-full"
							style="background: linear-gradient(to right, color-mix(in srgb, var(--nd-primary) 24%, var(--nd-surface)), var(--nd-primary));"
							aria-hidden="true"
						></span>
						1–{nf.format(peak)} dokumen
					</span>
				{/if}
				<a
					class="ml-auto underline underline-offset-4 hover:text-fg"
					href={parent
						? 'https://geoservices.big.go.id/rbi/rest/services/BATASWILAYAH/BATAS_KABKOTA_AR/MapServer/0'
						: 'https://geoservices.big.go.id/gis/rest/services/STIG/Batas_Provinsi/MapServer/0'}
					target="_blank"
					rel="noopener noreferrer"
				>
					Batas wilayah BIG
				</a>
			</figcaption>
		</figure>
	</Panel>

	<Panel title={parent ? 'Kabupaten/kota' : 'Provinsi'} sub="Diurutkan berdasarkan dokumen unik">
		{#if !peak}
			<p class="mb-3 text-sm text-muted">Belum ada dokumen terpetakan untuk filter ini.</p>
		{/if}
		<ol class="max-h-[340px] divide-y divide-line overflow-y-auto pr-1">
			{#each regions as region (region.code)}
				{@const name =
					region.kind === 'kabupaten' && !region.name.startsWith('Kabupaten ')
						? 'Kabupaten ' + region.name
						: region.name}
				<li>
					{#if parent}
						<div class="flex items-center justify-between gap-3 px-2 py-2.5 text-sm">
							<span>{name}</span>
							<span class="shrink-0 font-semibold tabular-nums">{nf.format(region.count)}</span>
						</div>
					{:else}
						<!-- eslint-disable svelte/no-navigation-without-resolve -- query string halaman ini -->
						<a
							href={withParams({ province: region.code })}
							class="flex items-center justify-between gap-3 rounded-lg px-2 py-2.5 text-sm hover:bg-raised"
						>
							<span>{name}</span>
							<span class="flex shrink-0 items-center gap-2 font-semibold tabular-nums">
								{nf.format(region.count)}
								<ChevronRight size={14} class="text-muted" aria-hidden="true" />
							</span>
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					{/if}
				</li>
			{/each}
		</ol>
	</Panel>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
	<Panel title="Tren harian" sub="Jumlah dokumen terpetakan per hari">
		{#if geo.covered}
			<VolumeChart data={geo.volume} label="Tren dokumen terpetakan" unit="dokumen" />
		{:else}
			<p class="text-sm text-muted">Belum ada dokumen terpetakan untuk filter ini.</p>
		{/if}
	</Panel>
	<Panel title="Sentimen dokumen" sub="Distribusi pada dokumen terpetakan">
		<SentimentBar counts={geo.sentiment} label="Sentimen dokumen terpetakan" />
	</Panel>
</div>

<p class="mt-4 text-[12.5px] text-muted">
	Peta menunjukkan wilayah yang disebut dalam teks. Satu dokumen dihitung sekali per wilayah.
	Sebutan ambigu hanya masuk ke provinsi jika semua kandidat berada di provinsi yang sama.
</p>
