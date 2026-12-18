<script lang="ts">
	import { resolve } from '$app/paths';
	import FileText from '@lucide/svelte/icons/file-text';
	import UserRound from '@lucide/svelte/icons/user-round';
	import Landmark from '@lucide/svelte/icons/landmark';
	import MapPin from '@lucide/svelte/icons/map-pin';
	import Info from '@lucide/svelte/icons/info';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import FilterBar from '#lib/components/dashboard/FilterBar.svelte';
	import Stats from '#lib/components/dashboard/Stats.svelte';
	import Panel from '#lib/components/dashboard/Panel.svelte';
	import RankingTable from '#lib/components/dashboard/RankingTable.svelte';
	import { nf } from '#lib/components/dashboard/format.js';
	import { withParams } from '#lib/components/dashboard/url.svelte.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const e = $derived(data.entities);
	const f = $derived(data.filters);
	const SCOPES = [
		{ v: 'all', t: 'Semua' },
		{ v: 'news', t: 'Berita' },
		{ v: 'social', t: 'Sosial' }
	] as const;
	const scopeText = $derived(
		data.scope === 'news'
			? 'berita daring'
			: data.scope === 'social'
				? 'media sosial'
				: 'berita + sosial'
	);
	const groups = $derived([
		{ t: 'Tokoh', items: e.person, mono: false },
		{ t: 'Organisasi', items: e.organization, mono: false },
		{ t: 'Lokasi', items: e.location, mono: false },
		{ t: 'Emiten', items: e.emiten, mono: true }
	]);
	const top = (items: { key: string; count: number }[]) =>
		items[0]
			? { v: nf.format(items[0].count), sub: `${items[0].key} · dokumen` }
			: { v: '—', sub: 'Belum ada data' };
	// Drill-down ke dokumen sumber: sosial → halaman sosial, lainnya → berita.
	const evidence = (name: string) =>
		`${resolve(data.scope === 'social' ? '/app/social' : '/app/news')}?${new URLSearchParams({
			days: String(f.days),
			q: name,
			...(f.sentiment ? { sentiment: f.sentiment } : {})
		})}`;
	const seg =
		'grid h-8 place-items-center rounded-[9px] px-3 text-[13px] font-medium transition-colors duration-150';
</script>

<PageHead
	title="Entitas & emiten"
	lead="Peringkat dokumen berdasarkan entitas · {scopeText} · {f.days} hari terakhir"
	days={f.days}
>
	{#snippet actions()}
		<!-- eslint-disable svelte/no-navigation-without-resolve -- route sudah di-resolve sebelum menambahkan filter -->
		<a class="nd-btn nd-btn-secondary" href={resolve('/app/entities/geospatial') + withParams({})}>
			<MapPin size={16} aria-hidden="true" /> Geospasial
		</a>
		<!-- eslint-enable svelte/no-navigation-without-resolve -->
	{/snippet}
</PageHead>
<div class="mt-5">
	<FilterBar
		filters={f}
		ranges={data.ranges}
		hidden={data.scope === 'all' ? {} : { scope: data.scope }}
	>
		{#snippet lead()}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- query string pada halaman ini -->
			<div
				class="flex items-center rounded-[12px] border border-line bg-raised p-0.5"
				role="group"
				aria-label="Cakupan data"
			>
				{#each SCOPES as sc (sc.v)}
					<a
						href={withParams({ scope: sc.v === 'all' ? null : sc.v })}
						class="{seg} {data.scope === sc.v
							? 'bg-surface text-primary shadow-sm'
							: 'text-muted hover:text-fg'}"
						aria-current={data.scope === sc.v ? 'true' : undefined}
					>
						{sc.t}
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
				k: 'Dokumen dianalisis',
				v: nf.format(e.documents),
				sub: `Cakupan: ${scopeText}`,
				icon: FileText
			},
			{ k: 'Tokoh teratas', ...top(e.person), icon: UserRound },
			{ k: 'Organisasi teratas', ...top(e.organization), icon: Landmark },
			{ k: 'Lokasi teratas', ...top(e.location), icon: MapPin }
		]}
	/>
</div>

<div class="mt-4 grid gap-4 lg:grid-cols-2">
	{#each groups as g (g.t)}
		<Panel title="{g.t} paling disebut" sub="Dokumen unik · bar relatif terhadap peringkat teratas">
			<RankingTable
				items={g.items}
				caption="{g.t} paling disebut"
				col={g.t}
				mono={g.mono}
				href={evidence}
				hrefLabel="Lihat dokumen"
			/>
		</Panel>
	{/each}
</div>

<p class="mt-4 flex items-start gap-2 text-[12.5px] text-muted">
	<Info size={15} strokeWidth={1.75} class="mt-px shrink-0" aria-hidden="true" />
	<span>
		Jumlah adalah dokumen unik, bukan jumlah sebutan. Variasi nama tokoh yang dikenal digabung dan
		dihitung sekali per dokumen. Sentimen artikel belum tentu sentimen terhadap entitas, jadi tidak
		ditampilkan per entitas. Klik nama untuk membuka dokumen sumbernya.
	</span>
</p>
