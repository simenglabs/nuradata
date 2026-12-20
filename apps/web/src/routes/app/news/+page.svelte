<script lang="ts">
	import Newspaper from '@lucide/svelte/icons/newspaper';
	import CalendarDays from '@lucide/svelte/icons/calendar-days';
	import TrendingUp from '@lucide/svelte/icons/trending-up';
	import TrendingDown from '@lucide/svelte/icons/trending-down';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import FilterBar from '#lib/components/dashboard/FilterBar.svelte';
	import Stats from '#lib/components/dashboard/Stats.svelte';
	import Panel from '#lib/components/glass/Card.svelte';
	import SentimentDonut from '#lib/components/dashboard/SentimentDonut.svelte';
	import VolumeChart from '#lib/components/dashboard/VolumeChart.svelte';
	import RankingTable from '#lib/components/dashboard/RankingTable.svelte';
	import Pager from '#lib/components/dashboard/Pager.svelte';
	import NewsThumb from '#lib/components/dashboard/NewsThumb.svelte';
	import SentimentTag from '#lib/components/dashboard/SentimentTag.svelte';
	import { dateTime, nf, ratio } from '#lib/components/dashboard/format.js';
	import { withParams } from '#lib/components/dashboard/url.svelte.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const s = $derived(data.summary);
	const f = $derived(data.filters);
	const t = $derived(s.sentiment.pos + s.sentiment.neu + s.sentiment.neg);
	const perDay = $derived(s.volume.length ? Math.round(s.total / s.volume.length) : 0);
	const lead = $derived(
		`Artikel berita daring · ${f.days} hari terakhir${f.source ? ` · ${f.source}` : ''}${f.q ? ` · “${f.q}”` : ''}`
	);
</script>

<PageHead title="Berita daring" {lead} days={f.days} />
<div class="mt-5"><FilterBar filters={f} ranges={data.ranges} sourceLabel="Sumber" /></div>

<div class="mt-4">
	<Stats
		items={[
			{ k: 'Artikel', n: s.total, sub: 'Hasil filter saat ini', icon: Newspaper },
			{
				k: 'Rata-rata per hari',
				n: perDay,
				sub: `Dari ${s.volume.length} hari data`,
				icon: CalendarDays
			},
			{
				k: 'Bernada positif',
				n: ratio(s.sentiment.pos, t),
				fmt: 'pct',
				sub: `${nf.format(s.sentiment.pos)} dari ${nf.format(t)} artikel berlabel`,
				icon: TrendingUp
			},
			{
				k: 'Bernada negatif',
				n: ratio(s.sentiment.neg, t),
				fmt: 'pct',
				sub: `${nf.format(s.sentiment.neg)} dari ${nf.format(t)} artikel berlabel`,
				icon: TrendingDown
			}
		]}
	/>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-12">
	<Panel title="Volume artikel" sub="Jumlah artikel per hari (WIB)" class="xl:col-span-8">
		<VolumeChart data={s.volume} label="Volume berita" unit="artikel" series="news" />
	</Panel>
	<Panel
		title="Distribusi sentimen"
		sub="Dari artikel yang berlabel sentimen"
		class="xl:col-span-4"
	>
		<SentimentDonut counts={s.sentiment} label="Sentimen berita" unit="artikel" />
	</Panel>

	<Panel
		title="Artikel terbaru"
		sub="{nf.format(data.list.total)} hasil · urut waktu terbit"
		id="daftar"
		class="xl:col-span-8"
	>
		<!-- eslint-disable svelte/no-navigation-without-resolve -- tautan eksternal ke artikel -->
		<ul class="-mt-1 divide-y divide-line">
			{#each data.list.items as it (it.id)}
				<li class="flex gap-4 py-4">
					<NewsThumb id={it.id} />
					<div class="min-w-0 flex-1">
						<div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[12px] text-muted">
							<SentimentTag label={it.sentiment.label} />
							<span class="font-semibold text-fg">{it.source}</span>
							{#if it.category}<span>{it.category}</span>{/if}
							<time datetime={it.published_at}>{dateTime.format(new Date(it.published_at))}</time>
						</div>
						<a
							href={it.url}
							target="_blank"
							rel="noopener noreferrer"
							class="group mt-1.5 block text-[15px] leading-snug font-semibold hover:text-primary"
						>
							{it.title}
							<ExternalLink
								size={13}
								strokeWidth={1.75}
								class="ml-0.5 inline align-[-1px] text-muted group-hover:text-primary"
								aria-hidden="true"
							/><span class="sr-only">(tab baru)</span>
						</a>
						<p class="mt-1 line-clamp-2 text-[13px] text-muted">{it.snippet}</p>
					</div>
				</li>
			{:else}
				<li class="py-10 text-center text-[13px] text-muted">
					Tidak ada artikel untuk filter ini. Coba perluas rentang waktu atau reset filter.
				</li>
			{/each}
		</ul>
		<!-- eslint-enable svelte/no-navigation-without-resolve -->
		<Pager total={data.list.total} page={data.list.page} size={data.list.size} label="artikel" />
	</Panel>

	<div class="xl:col-span-4">
		<Panel
			title="Sumber teratas"
			sub="Klik sumber untuk menyaring halaman"
			class="xl:sticky xl:top-24"
		>
			<RankingTable
				items={s.sources}
				caption="Sumber berita teratas"
				col="Sumber"
				unit="Artikel"
				href={(k: string): string => withParams({ source: k, page: null })}
				hrefLabel="Saring sumber"
			/>
		</Panel>
	</div>
</div>
