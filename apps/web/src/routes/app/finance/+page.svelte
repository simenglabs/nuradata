<script lang="ts">
	import { resolve } from '$app/paths';
	import ChartCandlestick from '@lucide/svelte/icons/chart-candlestick';
	import ScanSearch from '@lucide/svelte/icons/scan-search';
	import TrendingUp from '@lucide/svelte/icons/trending-up';
	import TrendingDown from '@lucide/svelte/icons/trending-down';
	import Info from '@lucide/svelte/icons/info';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import FilterBar from '#lib/components/dashboard/FilterBar.svelte';
	import Stats from '#lib/components/dashboard/Stats.svelte';
	import Panel from '#lib/components/glass/Card.svelte';
	import VolumeChart from '#lib/components/dashboard/VolumeChart.svelte';
	import SentimentDonut from '#lib/components/dashboard/SentimentDonut.svelte';
	import AssetTable from '#lib/components/dashboard/AssetTable.svelte';
	import RankingTable from '#lib/components/dashboard/RankingTable.svelte';
	import { nf, ratio } from '#lib/components/dashboard/format.js';
	import { withParams } from '#lib/components/dashboard/url.svelte.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const fin = $derived(data.finance);
	const f = $derived(data.filters);
	const labelled = $derived(fin.sentiment.pos + fin.sentiment.neu + fin.sentiment.neg);
	const coverage = $derived(ratio(fin.tagged, fin.scanned));

	const CLASS_LABEL: Record<string, string> = {
		saham: 'Saham',
		komoditas: 'Komoditas',
		forex: 'Valuta asing',
		obligasi: 'Suku bunga & obligasi',
		crypto: 'Kripto'
	};
	const TABS = [
		{ v: null, t: 'Semua' },
		{ v: 'saham', t: 'Saham' },
		{ v: 'komoditas', t: 'Komoditas' },
		{ v: 'forex', t: 'Forex' },
		{ v: 'obligasi', t: 'Obligasi' },
		{ v: 'crypto', t: 'Kripto' }
	] as const;

	// Kode aset → nama tampilan, dan kata kunci untuk mencari berita sumbernya.
	const NAMES: Record<string, [string, string]> = {
		CRUDE_OIL: ['Minyak mentah', 'minyak'],
		GOLD: ['Emas', 'emas'],
		COAL: ['Batu bara', 'batu bara'],
		CPO: ['CPO (sawit)', 'sawit'],
		NATURAL_GAS: ['Gas alam', 'gas'],
		NICKEL: ['Nikel', 'nikel'],
		SILVER: ['Perak', 'perak'],
		COPPER: ['Tembaga', 'tembaga'],
		BAUXITE_ALUMINIUM: ['Bauksit & aluminium', 'bauksit'],
		RUBBER: ['Karet', 'karet'],
		TIN: ['Timah', 'timah'],
		BI_RATE: ['BI Rate', 'BI Rate'],
		FED_RATE: ['Fed Rate', 'The Fed'],
		SBN: ['SBN', 'SBN'],
		SBN_RITEL: ['SBN Ritel', 'SBN ritel'],
		SRBI: ['SRBI', 'SRBI'],
		US_TREASURY: ['US Treasury', 'Treasury'],
		OBLIGASI_KORPORASI: ['Obligasi korporasi', 'obligasi korporasi'],
		SP500: ['S&P 500', 'S&P 500'],
		DJIA: ['Dow Jones', 'Dow Jones'],
		HANGSENG: ['Hang Seng', 'Hang Seng'],
		NIKKEI: ['Nikkei', 'Nikkei']
	};
	const name = (k: string) => NAMES[k]?.[0] ?? k;
	const className = (k: string) => CLASS_LABEL[k] ?? k;
	const classHref = (k: string) => withParams({ class: k });
	const emitenHref = (k: string) => resolve('/app/emiten/[ticker]', { ticker: k });
	const evidence = (k: string) =>
		`${resolve('/app/news')}?${new URLSearchParams({
			days: String(f.days),
			q: NAMES[k]?.[1] ?? k,
			...(f.sentiment ? { sentiment: f.sentiment } : {})
		})}`;

	const groups = $derived(
		[
			{ t: 'Emiten', sub: 'Saham emiten BEI', items: fin.emiten, cls: 'saham' },
			{
				t: 'Komoditas',
				sub: 'Energi, logam, dan agrikultur',
				items: fin.komoditas,
				cls: 'komoditas'
			},
			{ t: 'Indeks', sub: 'Indeks saham domestik & global', items: fin.indeks, cls: 'saham' },
			{
				t: 'Suku bunga & obligasi',
				sub: 'Kebijakan bunga, SBN, treasury',
				items: fin.obligasi,
				cls: 'obligasi'
			},
			{ t: 'Valuta asing', sub: 'Mata uang yang disebut', items: fin.forex, cls: 'forex' },
			{ t: 'Kripto', sub: 'Aset kripto', items: fin.crypto, cls: 'crypto' }
		].filter((g) => !data.assetClass || g.cls === data.assetClass)
	);
	const seg =
		'grid h-8 place-items-center rounded-[9px] px-3 text-[13px] font-medium whitespace-nowrap transition-colors duration-150';
</script>

<PageHead
	title="Keuangan"
	lead="Berita yang menyebut saham, komoditas, forex, suku bunga, dan kripto · {data.assetClass
		? CLASS_LABEL[data.assetClass]
		: 'semua kelas aset'} · {f.days} hari terakhir"
	days={f.days}
/>
<div class="mt-5">
	<FilterBar
		filters={f}
		ranges={data.ranges}
		hidden={data.assetClass ? { class: data.assetClass } : {}}
	>
		{#snippet lead()}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- query string pada halaman ini -->
			<div
				class="flex items-center overflow-x-auto rounded-[12px] border border-line bg-raised p-0.5"
				role="group"
				aria-label="Kelas aset"
			>
				{#each TABS as tab (tab.t)}
					<a
						href={withParams({ class: tab.v })}
						class="{seg} {data.assetClass === tab.v
							? 'bg-surface text-primary shadow-sm'
							: 'text-muted hover:text-fg'}"
						aria-current={data.assetClass === tab.v ? 'true' : undefined}
					>
						{tab.t}
					</a>
				{/each}
			</div>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		{/snippet}
	</FilterBar>
</div>

{#if coverage !== null && coverage < 90}
	<p
		class="mt-4 flex items-start gap-2 rounded-[14px] border border-line bg-raised px-4 py-3 text-[13px]"
		role="note"
	>
		<TriangleAlert
			size={16}
			strokeWidth={1.75}
			class="mt-px shrink-0 text-neg"
			aria-hidden="true"
		/>
		<span>
			Penanda aset baru memproses <strong class="tabular-nums">{nf.format(fin.tagged)}</strong> dari
			<span class="tabular-nums">{nf.format(fin.scanned)}</span> berita pada rentang ini. Angka di bawah
			mencerminkan berita yang sudah diproses; tren harian bisa naik karena pemrosesan, bukan karena pemberitaan.
		</span>
	</p>
{/if}

<div class="mt-4">
	<Stats
		items={[
			{
				k: 'Berita keuangan',
				n: fin.documents,
				sub: 'Menyebut minimal satu aset',
				icon: ChartCandlestick
			},
			{
				k: 'Cakupan penanda aset',
				n: coverage,
				fmt: 'pct',
				sub: `${nf.format(fin.tagged)} dari ${nf.format(fin.scanned)} berita diproses`,
				icon: ScanSearch
			},
			{
				k: 'Bernada positif',
				n: ratio(fin.sentiment.pos, labelled),
				fmt: 'pct',
				sub: `${nf.format(fin.sentiment.pos)} dari ${nf.format(labelled)} berita berlabel`,
				icon: TrendingUp
			},
			{
				k: 'Bernada negatif',
				n: ratio(fin.sentiment.neg, labelled),
				fmt: 'pct',
				sub: `${nf.format(fin.sentiment.neg)} dari ${nf.format(labelled)} berita berlabel`,
				icon: TrendingDown
			}
		]}
	/>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-12">
	<Panel title="Volume berita keuangan" sub="Jumlah berita per hari (WIB)" class="xl:col-span-8">
		<VolumeChart data={fin.volume} label="Volume berita keuangan" unit="berita" series="news" />
	</Panel>
	<Panel title="Distribusi sentimen" sub="Dari berita yang berlabel sentimen" class="xl:col-span-4">
		<SentimentDonut counts={fin.sentiment} label="Sentimen berita keuangan" unit="berita" />
	</Panel>

	{#if !data.assetClass}
		<Panel title="Kelas aset" sub="Satu berita bisa masuk ke beberapa kelas" class="xl:col-span-7">
			<AssetTable
				items={fin.classes}
				caption="Berita per kelas aset"
				col="Kelas"
				label={className}
				href={classHref}
			/>
		</Panel>
		<Panel title="Sumber teratas" sub="Media yang paling banyak memberitakan" class="xl:col-span-5">
			<RankingTable
				items={fin.sources}
				caption="Sumber berita keuangan"
				col="Sumber"
				unit="Berita"
			/>
		</Panel>
	{/if}
</div>

<div class="mt-4 grid gap-4 lg:grid-cols-2">
	{#each groups as g (g.t)}
		<Panel title={g.t} sub={g.sub}>
			<AssetTable
				items={g.items}
				caption="{g.t} paling diberitakan"
				col={g.t}
				label={name}
				href={g.t === 'Emiten' ? emitenHref : evidence}
			/>
		</Panel>
	{/each}
</div>

<p class="mt-4 flex items-start gap-2 text-[12.5px] text-muted">
	<Info size={15} strokeWidth={1.75} class="mt-px shrink-0" aria-hidden="true" />
	<span>
		Sentimen adalah nada artikel yang menyebut aset, bukan sinyal harga atau rekomendasi investasi.
		Net = % positif − % negatif dari berita berlabel. Satu berita sindikasi yang dimuat banyak situs
		dihitung per situs. Klik nama aset untuk membuka berita sumbernya.
	</span>
</p>
