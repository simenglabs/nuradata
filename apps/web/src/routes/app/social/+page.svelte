<script lang="ts">
	import MessageCircle from '@lucide/svelte/icons/message-circle';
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
		`Percakapan media sosial · ${f.days} hari terakhir${f.source ? ` · ${f.source}` : ''}${f.q ? ` · “${f.q}”` : ''}`
	);
</script>

<PageHead title="Media sosial" {lead} days={f.days} />
<div class="mt-5"><FilterBar filters={f} ranges={data.ranges} sourceLabel="Platform" /></div>

<div class="mt-4">
	<Stats
		items={[
			{ k: 'Percakapan', n: s.total, sub: 'Post sesuai filter', icon: MessageCircle },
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
				sub: `${nf.format(s.sentiment.pos)} dari ${nf.format(t)} post berlabel`,
				icon: TrendingUp
			},
			{
				k: 'Bernada negatif',
				n: ratio(s.sentiment.neg, t),
				fmt: 'pct',
				sub: `${nf.format(s.sentiment.neg)} dari ${nf.format(t)} post berlabel`,
				icon: TrendingDown
			}
		]}
	/>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-12">
	<Panel title="Volume percakapan" sub="Jumlah post per hari (WIB)" class="xl:col-span-8">
		<VolumeChart data={s.volume} label="Volume percakapan sosial" unit="post" series="social" />
	</Panel>
	<Panel title="Distribusi sentimen" sub="Dari post yang berlabel sentimen" class="xl:col-span-4">
		<SentimentDonut counts={s.sentiment} label="Sentimen media sosial" unit="post" />
	</Panel>

	<Panel
		title="Percakapan terbaru"
		sub="{nf.format(data.list.total)} hasil · urut waktu terbit"
		id="daftar"
		class="xl:col-span-8"
	>
		<!-- eslint-disable svelte/no-navigation-without-resolve -- tautan eksternal ke post -->
		<ul class="-mt-1 divide-y divide-line">
			{#each data.list.items as it (it.id)}
				<li class="py-4">
					<div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[12px] text-muted">
						<SentimentTag label={it.sentiment.label} />
						<span class="font-semibold text-fg capitalize">{it.platform}</span>
						<span>{it.kind}</span>
						{#if it.author}<span>@{it.author}</span>{/if}
						<time datetime={it.published_at}>{dateTime.format(new Date(it.published_at))}</time>
					</div>
					<p class="mt-1.5 text-[14px] leading-relaxed break-words">{it.text || '—'}</p>
					{#if it.url}
						<a
							href={it.url}
							target="_blank"
							rel="noopener noreferrer"
							class="mt-1.5 inline-flex items-center gap-1 text-[12.5px] font-medium text-primary hover:underline"
						>
							Buka post <ExternalLink size={13} strokeWidth={1.75} aria-hidden="true" />
							<span class="sr-only">(tab baru)</span>
						</a>
					{/if}
				</li>
			{:else}
				<li class="py-10 text-center text-[13px] text-muted">
					Tidak ada percakapan untuk filter ini. Coba perluas rentang waktu atau reset filter.
				</li>
			{/each}
		</ul>
		<!-- eslint-enable svelte/no-navigation-without-resolve -->
		<Pager total={data.list.total} page={data.list.page} size={data.list.size} label="percakapan" />
	</Panel>

	<div class="xl:col-span-4">
		<Panel title="Platform" sub="Klik platform untuk menyaring halaman" class="xl:sticky xl:top-24">
			<RankingTable
				items={s.sources}
				caption="Platform media sosial"
				col="Platform"
				unit="Post"
				href={(k: string): string => withParams({ source: k, page: null })}
				hrefLabel="Saring platform"
			/>
		</Panel>
	</div>
</div>
