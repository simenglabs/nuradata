<script lang="ts">
	import { resolve } from '$app/paths';
	import Newspaper from '@lucide/svelte/icons/newspaper';
	import MessageCircle from '@lucide/svelte/icons/message-circle';
	import TrendingDown from '@lucide/svelte/icons/trending-down';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import FilterBar from '#lib/components/dashboard/FilterBar.svelte';
	import Stats from '#lib/components/dashboard/Stats.svelte';
	import Panel from '#lib/components/glass/Card.svelte';
	import SentimentBar from '#lib/components/dashboard/SentimentBar.svelte';
	import SentimentDonut from '#lib/components/dashboard/SentimentDonut.svelte';
	import VolumeChart from '#lib/components/dashboard/VolumeChart.svelte';
	import RankingTable from '#lib/components/dashboard/RankingTable.svelte';
	import { menuIcon } from '#lib/components/app/nav.js';
	import { nf, ratio } from '#lib/components/dashboard/format.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const o = $derived(data.overview);
	const f = $derived(data.filters);
	const labeled = (s: { pos: number; neu: number; neg: number }) => s.pos + s.neu + s.neg;

	const DESC: Record<string, string> = {
		'dashboard.news': 'Volume, sumber, sentimen, dan daftar artikel',
		'dashboard.social': 'Percakapan dan platform media sosial',
		'dashboard.entities': 'Tokoh, organisasi, lokasi, dan emiten',
		'dashboard.geospatial': 'Peta sebutan wilayah dan tren per provinsi'
	};
	// Hanya sub-menu yang boleh diakses role pengguna.
	const subpages = $derived(data.user?.menus.filter((m) => m.key in DESC) ?? []);
	const keep = $derived(
		new URLSearchParams({
			days: String(f.days),
			...(f.q ? { q: f.q } : {}),
			...(f.sentiment ? { sentiment: f.sentiment } : {})
		}).toString()
	);
	const newsFor = (name: string) =>
		`${resolve('/app/news')}?${new URLSearchParams({ days: String(f.days), q: name })}`;
	const lead = $derived(
		`Berita daring dan media sosial · ${f.days} hari terakhir${f.q ? ` · “${f.q}”` : ''}`
	);
</script>

<PageHead title="Ringkasan intelijen" {lead} days={f.days} />
<div class="mt-5"><FilterBar filters={f} ranges={data.ranges} /></div>

<div class="mt-4">
	<Stats
		items={[
			{
				k: 'Artikel berita',
				n: o.news.total,
				sub: 'Dokumen berita daring',
				icon: Newspaper
			},
			{
				k: 'Percakapan sosial',
				n: o.social.total,
				sub: 'Post media sosial',
				icon: MessageCircle
			},
			{
				k: 'Berita negatif',
				n: ratio(o.news.sentiment.neg, labeled(o.news.sentiment)),
				fmt: 'pct',
				sub: `${nf.format(o.news.sentiment.neg)} dari ${nf.format(labeled(o.news.sentiment))} artikel berlabel`,
				icon: TrendingDown
			},
			{
				k: 'Sosial negatif',
				n: ratio(o.social.sentiment.neg, labeled(o.social.sentiment)),
				fmt: 'pct',
				sub: `${nf.format(o.social.sentiment.neg)} dari ${nf.format(labeled(o.social.sentiment))} post berlabel`,
				icon: TrendingDown
			}
		]}
	/>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-12">
	<!-- Small multiples: skala berita dan sosial jauh berbeda, jadi tidak digabung dua sumbu -->
	<Panel
		title="Volume pemberitaan"
		sub="Jumlah dokumen per hari (WIB) · skala sumbu masing-masing"
		class="xl:col-span-8"
	>
		<div class="grid gap-6 lg:grid-cols-2 xl:grid-cols-1 2xl:grid-cols-2">
			{#each [{ t: 'Berita daring', s: o.news, unit: 'artikel', series: 'news' as const }, { t: 'Media sosial', s: o.social, unit: 'post', series: 'social' as const }] as c (c.t)}
				<figure>
					<div class="mb-2 flex items-center justify-between gap-3 text-[13px]">
						<span class="flex items-center gap-2 font-medium">
							<span
								class="w-4 border-t-2 {c.series === 'news'
									? 'border-news'
									: 'border-dashed border-social'}"
								aria-hidden="true"
							></span>
							{c.t}
						</span>
						<span class="text-muted tabular-nums">{nf.format(c.s.total)} {c.unit}</span>
					</div>
					<VolumeChart data={c.s.volume} label="Volume {c.t}" unit={c.unit} series={c.series} />
				</figure>
			{/each}
		</div>
	</Panel>

	<Panel
		title="Distribusi sentimen"
		sub="Dari dokumen yang berlabel sentimen"
		class="xl:col-span-4"
	>
		<h3 class="mb-3 text-[13px] font-medium text-muted">Berita daring</h3>
		<SentimentDonut counts={o.news.sentiment} label="Sentimen berita" unit="artikel" />
		<h3 class="mt-6 mb-3 border-t border-line pt-5 text-[13px] font-medium text-muted">
			Media sosial
		</h3>
		<SentimentBar counts={o.social.sentiment} label="Sentimen media sosial" compact />
	</Panel>

	{#if data.entities !== undefined}
		<Panel
			title="Tokoh paling disebut"
			sub="Dokumen unik yang menyebut tokoh · berita + sosial"
			class="xl:col-span-7"
		>
			{#snippet action()}
				<a
					href="{resolve('/app/entities')}?{keep}"
					class="nd-btn nd-btn-quiet h-8 min-h-8 shrink-0 px-2.5 text-[12.5px]"
				>
					Lihat semua <ChevronRight size={14} strokeWidth={1.75} aria-hidden="true" />
				</a>
			{/snippet}
			{#if data.entities}
				<RankingTable
					items={data.entities.person}
					caption="Tokoh paling disebut"
					col="Tokoh"
					href={newsFor}
					hrefLabel="Lihat berita"
				/>
			{:else}
				<p class="py-6 text-center text-[13px] text-muted">
					Data entitas gagal dimuat. Muat ulang halaman untuk mencoba lagi.
				</p>
			{/if}
		</Panel>
	{/if}

	{#if subpages.length}
		<Panel
			title="Jelajahi intelijen"
			sub="Analisis lebih dalam dengan filter yang sama"
			class={data.entities !== undefined ? 'xl:col-span-5' : 'xl:col-span-12'}
		>
			<ul class="-mx-2 space-y-1">
				{#each subpages as m (m.key)}
					{@const Icon = menuIcon(m.key)}
					<li>
						<!-- eslint-disable svelte/no-navigation-without-resolve -- path dari data menu + filter aktif -->
						<a
							href="{m.path}?{keep}"
							class="group flex items-center gap-3 rounded-[12px] px-2 py-2.5 transition-colors hover:bg-raised"
						>
							<span
								class="grid size-9 shrink-0 place-items-center rounded-[10px] border border-line bg-raised text-primary"
								aria-hidden="true"
							>
								<Icon size={18} strokeWidth={1.75} />
							</span>
							<span class="min-w-0 flex-1">
								<span class="block text-[14px] font-semibold">{m.label}</span>
								<span class="block truncate text-[12.5px] text-muted">{DESC[m.key]}</span>
							</span>
							<ChevronRight
								size={16}
								strokeWidth={1.75}
								class="text-muted transition-transform group-hover:translate-x-0.5"
								aria-hidden="true"
							/>
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</li>
				{/each}
			</ul>
		</Panel>
	{/if}
</div>
