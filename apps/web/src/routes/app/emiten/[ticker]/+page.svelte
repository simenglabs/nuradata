<script lang="ts">
	import { resolve } from '$app/paths';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import Newspaper from '@lucide/svelte/icons/newspaper';
	import RefreshCw from '@lucide/svelte/icons/refresh-cw';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import Info from '@lucide/svelte/icons/info';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import Panel from '#lib/components/glass/Card.svelte';
	import SentimentBar from '#lib/components/dashboard/SentimentBar.svelte';
	import SentimentTag from '#lib/components/dashboard/SentimentTag.svelte';
	import PriceChart from '#lib/components/emiten/PriceChart.svelte';
	import Insight from '#lib/components/emiten/Insight.svelte';
	import { nf } from '#lib/components/dashboard/format.js';
	import {
		dateId,
		idr,
		idrBig,
		mult,
		pctOf,
		plain,
		quarterLabel,
		timeId,
		toneOf
	} from '#lib/components/emiten/fmt.js';
	import type { Fundamentals } from '#lib/server/api.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const d = $derived(data.detail);
	const c = $derived(d.company);
	const s = $derived<Fundamentals>(d.screener ?? {});
	const v = $derived(d.valuation);
	const q = $derived(d.quote);
	const isBank = $derived((c.industry ?? '').startsWith('Banks'));

	const change = $derived(q.prev_close ? q.price / q.prev_close - 1 : null);
	const VERDICT = {
		murah: { t: 'Di bawah harga wajar', cls: 'bg-pos/15 text-pos' },
		wajar: { t: 'Sekitar harga wajar', cls: 'bg-neu/20 text-fg' },
		mahal: { t: 'Di atas harga wajar', cls: 'bg-neg/15 text-neg' },
		kurang_data: { t: 'Data belum cukup', cls: 'bg-raised text-muted' }
	} as const;
	const REFRESH = {
		fresh: 'Harga tersimpan masih terbaru',
		updated: 'Harga baru diambil dari Yahoo Finance',
		failed: 'Gagal mengambil harga terbaru',
		throttled: 'Harga baru saja dicoba diambil'
	} as const;

	// Posisi pada skala rentang harga wajar (min metode … max metode, diperlebar mencakup harga).
	const scale = $derived.by(() => {
		if (!v.fair || !v.low || !v.high) return null;
		const lo = Math.min(v.low, q.price) * 0.9;
		const hi = Math.max(v.high, q.price) * 1.1;
		const at = (x: number) => ((x - lo) / (hi - lo)) * 100;
		return { at, lo, hi };
	});
	const methods = $derived(v.methods);

	type Row = { k: string; v: string; tone?: string; hint?: string };
	const n = (key: string) => {
		const x = s[key];
		return typeof x === 'number' ? x : null;
	};
	const ratioGroups = $derived<{ t: string; rows: Row[] }[]>([
		{
			t: 'Valuasi',
			rows: [
				{ k: 'PER TTM', v: mult(n('per_ttm')), hint: 'Harga ÷ laba per saham 12 bulan' },
				{ k: 'PER forward', v: mult(n('per_forward')) },
				{ k: 'PBV', v: mult(n('pbv')), hint: 'Harga ÷ nilai buku per saham' },
				{ k: 'P/S TTM', v: mult(n('ps_ttm')) },
				{ k: 'EV/EBITDA', v: mult(n('ev_ebitda')) },
				{ k: 'PEG', v: plain(n('peg')) }
			]
		},
		{
			t: 'Profitabilitas',
			rows: [
				{ k: 'ROE', v: pctOf(n('roe')) },
				{ k: 'ROA', v: pctOf(n('roa')) },
				...(isBank
					? []
					: [
							{ k: 'Margin kotor', v: pctOf(n('gross_margin')) },
							{ k: 'Margin operasi', v: pctOf(n('operating_margin')) }
						]),
				{ k: 'Margin bersih', v: pctOf(n('net_margin')) },
				{ k: 'EPS TTM', v: idr(n('eps_ttm')) }
			]
		},
		{
			t: 'Pertumbuhan',
			rows: [
				{
					k: 'Pendapatan YoY',
					v: pctOf(n('revenue_growth_yoy'), true),
					tone: toneOf(n('revenue_growth_yoy'))
				},
				{
					k: 'Laba YoY',
					v: pctOf(n('earnings_growth_yoy'), true),
					tone: toneOf(n('earnings_growth_yoy'))
				},
				{
					k: 'CAGR pendapatan',
					v: pctOf(n('revenue_cagr_fy'), true),
					tone: toneOf(n('revenue_cagr_fy'))
				},
				{
					k: 'CAGR laba',
					v: pctOf(n('net_income_cagr_fy'), true),
					tone: toneOf(n('net_income_cagr_fy'))
				}
			]
		},
		{
			t: 'Kesehatan keuangan',
			rows: [
				{ k: 'DER', v: mult(n('der')), hint: 'Utang berbunga ÷ ekuitas' },
				{ k: 'Current ratio', v: plain(n('current_ratio')) },
				{ k: 'Quick ratio', v: plain(n('quick_ratio')) },
				{ k: 'Kas', v: idrBig(n('total_cash')) },
				{ k: 'Total utang', v: idrBig(n('total_debt')) },
				{ k: 'Free cash flow TTM', v: idrBig(n('free_cashflow_ttm')) }
			]
		},
		{
			t: 'Dividen',
			rows: [
				{ k: 'Dividend yield', v: pctOf(n('dividend_yield')) },
				{ k: 'Rata-rata yield 5 thn', v: pctOf(n('dividend_yield_5y_avg')) },
				{ k: 'DPS 12 bulan', v: idr(n('dps_12m')) },
				{ k: 'Payout ratio', v: pctOf(n('payout_ratio')) },
				{
					k: 'Tahun membagi (5 thn)',
					v: n('dividend_years_paid_5y') === null ? '—' : `${n('dividend_years_paid_5y')} kali`
				}
			]
		},
		{
			t: 'Pasar',
			rows: [
				{ k: 'Market cap', v: idrBig(n('market_cap')) },
				{ k: 'Beta', v: plain(n('beta')) },
				{ k: 'Tertinggi 52 mgg', v: idr(n('high_52w')) },
				{ k: 'Terendah 52 mgg', v: idr(n('low_52w')) },
				{ k: 'Return 1 tahun', v: pctOf(n('return_1y'), true), tone: toneOf(n('return_1y')) },
				{ k: 'Return 3 tahun', v: pctOf(n('return_3y'), true), tone: toneOf(n('return_3y')) }
			]
		}
	]);

	// Tabel tahunan: metrik × tahun buku.
	type Fmt = (x: number | string | boolean | null | undefined) => string;
	const signedPct: Fmt = (x) => pctOf(x, true);
	const annualRows = $derived<{ k: string; key: string; fmt: Fmt; tone?: boolean }[]>([
		{ k: 'Pendapatan', key: 'revenue', fmt: idrBig },
		...(isBank ? [{ k: 'Pendapatan bunga bersih', key: 'net_interest_income', fmt: idrBig }] : []),
		{ k: 'Laba bersih', key: 'net_income', fmt: idrBig },
		{ k: 'Laba bersih YoY', key: 'net_income_yoy', fmt: signedPct, tone: true },
		{ k: 'EPS', key: 'eps', fmt: idr },
		{ k: 'BVPS', key: 'bvps', fmt: idr },
		{ k: 'ROE', key: 'roe', fmt: pctOf },
		{ k: 'Margin bersih', key: 'net_margin', fmt: pctOf },
		{ k: 'DER', key: 'der', fmt: mult },
		{ k: 'Arus kas operasi', key: 'operating_cashflow', fmt: idrBig },
		{ k: 'Free cash flow', key: 'free_cashflow', fmt: idrBig },
		{ k: 'Dividen dibayar', key: 'dividends_paid', fmt: idrBig },
		{ k: 'PER akhir tahun', key: 'per', fmt: mult },
		{ k: 'PBV akhir tahun', key: 'pbv', fmt: mult }
	]);
	const quarterRows: { k: string; key: string; fmt: Fmt; tone?: boolean }[] = [
		{ k: 'Pendapatan', key: 'revenue', fmt: idrBig },
		{ k: 'Laba bersih', key: 'net_income', fmt: idrBig },
		{ k: 'Laba bersih YoY', key: 'net_income_yoy', fmt: signedPct, tone: true },
		{ k: 'EPS TTM', key: 'eps_ttm', fmt: idr },
		{ k: 'ROE TTM', key: 'roe_ttm', fmt: pctOf },
		{ k: 'Margin bersih TTM', key: 'net_margin_ttm', fmt: pctOf },
		{ k: 'PER TTM', key: 'per_ttm', fmt: mult }
	];
	const toneCell = (x: unknown) => (typeof x === 'number' ? toneOf(x) : '');
	const newsHref = $derived(
		`${resolve('/app/news')}?${new URLSearchParams({ days: '90', q: d.ticker })}`
	);
</script>

<PageHead
	title="{d.ticker} · {c.name}"
	lead={[c.sector, c.industry].filter(Boolean).join(' · ')}
	eyebrow="Detail emiten"
>
	{#snippet actions()}
		<a class="nd-btn nd-btn-secondary" href={resolve('/app/emiten')}>
			<ArrowLeft size={16} aria-hidden="true" /> Daftar emiten
		</a>
		<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href sudah di-resolve -->
		<a class="nd-btn nd-btn-secondary" href={newsHref}>
			<Newspaper size={16} aria-hidden="true" /> Berita
		</a>
	{/snippet}
</PageHead>

<!-- Harga + harga wajar -->
<div class="mt-5 grid gap-4 xl:grid-cols-12">
	<Panel
		title="Harga terakhir"
		sub={q.date ? `Penutupan/terakhir ${dateId(q.date)}` : undefined}
		class="xl:col-span-4"
	>
		<p class="text-[34px] leading-none font-bold tracking-[-0.02em] tabular-nums">{idr(q.price)}</p>
		{#if change !== null}
			<p class="mt-2 text-[14px] font-semibold tabular-nums {toneOf(change)}">
				{change >= 0 ? '+' : '−'}{idr(Math.abs(q.price - (q.prev_close ?? q.price)))}
				({pctOf(change, true)}) <span class="font-normal text-muted">vs penutupan sebelumnya</span>
			</p>
		{/if}
		<p class="mt-4 flex items-start gap-2 text-[12.5px] text-muted">
			{#if q.refresh.status === 'failed'}
				<TriangleAlert size={15} class="mt-px shrink-0 text-neg" aria-hidden="true" />
			{:else}
				<RefreshCw size={15} class="mt-px shrink-0" aria-hidden="true" />
			{/if}
			<span>
				{REFRESH[q.refresh.status]}{q.refresh.message ? ` — ${q.refresh.message}` : ''}.
				{#if q.refresh.market_time}Harga bursa {timeId(q.refresh.market_time)}.{/if}
				{#if q.refresh.fetched_at}Diambil {timeId(q.refresh.fetched_at)}.{/if}
			</span>
		</p>
	</Panel>

	<Panel title="Harga wajar" sub="Nilai tengah dari {v.methods_used} metode" class="xl:col-span-8">
		{#if v.fair}
			<div class="flex flex-wrap items-end gap-x-8 gap-y-3">
				<div>
					<p class="text-[34px] leading-none font-bold tracking-[-0.02em] tabular-nums">
						{idr(v.fair)}
					</p>
					<p class="mt-2 text-[13px] text-muted tabular-nums">
						Rentang metode {idr(v.low)} – {idr(v.high)}
					</p>
				</div>
				<div>
					<p class="text-[12px] text-muted">Margin of safety</p>
					<p class="text-[22px] font-bold tabular-nums {toneOf(v.margin_of_safety)}">
						{pctOf(v.margin_of_safety, true)}
					</p>
				</div>
				<span class="rounded-full px-3 py-1 text-[13px] font-semibold {VERDICT[v.verdict].cls}">
					{VERDICT[v.verdict].t}
				</span>
			</div>
			{#if scale}
				<!-- Skala: pita rentang metode, penanda harga wajar & harga sekarang -->
				<div
					class="relative mt-8 mb-6 h-2 rounded-full bg-raised"
					role="img"
					aria-label="Harga {idr(q.price)} dibanding rentang wajar {idr(v.low)}–{idr(
						v.high
					)}, nilai tengah {idr(v.fair)}"
				>
					<div
						class="absolute inset-y-0 rounded-full bg-pos/35"
						style="left: {scale.at(v.low!)}%; width: {scale.at(v.high!) - scale.at(v.low!)}%"
					></div>
					{#each methods.filter((m) => m.value) as m (m.key)}
						<div
							class="absolute top-1/2 size-2 -translate-1/2 rounded-full bg-pos"
							style="left: {scale.at(m.value!)}%"
							title="{m.name}: {idr(m.value)}"
						></div>
					{/each}
					<div
						class="absolute -top-1.5 h-5 w-0.5 -translate-x-1/2 bg-pos"
						style="left: {scale.at(v.fair)}%"
					></div>
					<div
						class="absolute -top-6 -translate-x-1/2 text-[11px] font-semibold whitespace-nowrap text-pos"
						style="left: {scale.at(v.fair)}%"
					>
						Wajar
					</div>
					<div
						class="absolute -top-1.5 h-5 w-0.5 -translate-x-1/2 bg-fg"
						style="left: {scale.at(q.price)}%"
					></div>
					<div
						class="absolute top-4 -translate-x-1/2 text-[11px] font-semibold whitespace-nowrap"
						style="left: {scale.at(q.price)}%"
					>
						Harga {idr(q.price)}
					</div>
				</div>
			{/if}
		{:else}
			<p class="py-4 text-[13px] text-muted">
				Belum ada metode yang bisa dihitung (laba, nilai buku, dan dividen tidak tersedia/negatif).
			</p>
		{/if}
	</Panel>
</div>

<div class="mt-4">
	{#key d.ticker}
		<Insight insight={data.insight} ticker={d.ticker} />
	{/key}
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-12">
	<Panel
		title="Pergerakan harga"
		sub="Harga penutupan harian · pita hijau = rentang harga wajar"
		class="xl:col-span-7"
	>
		<PriceChart
			prices={d.prices}
			fair={v.fair}
			low={v.low}
			high={v.high}
			label="Harga {d.ticker}"
		/>
	</Panel>

	<Panel
		title="Metode harga wajar"
		sub="r = {pctOf(v.assumptions.cost_of_equity)} · g = {pctOf(v.assumptions.growth)}"
		class="xl:col-span-5"
	>
		<ul class="-mt-1 divide-y divide-line">
			{#each methods as m (m.key)}
				<li class="py-3">
					<div class="flex items-baseline justify-between gap-3">
						<p class="text-[13.5px] font-semibold">{m.name}</p>
						{#if m.value}
							<p class="text-[14px] font-semibold tabular-nums">
								{idr(m.value)}
								<span class="ml-1 text-[12px] {toneOf(m.value / q.price - 1)}">
									{pctOf(m.value / q.price - 1, true)}
								</span>
							</p>
						{:else}
							<p class="text-[12.5px] text-muted">Tidak dipakai</p>
						{/if}
					</div>
					<p class="mt-0.5 text-[12px] text-muted">
						{m.note}{#if m.low && m.high}
							· rentang {idr(m.low)}–{idr(m.high)}{/if}
					</p>
				</li>
			{/each}
			{#if n('target_price_mean')}
				<li class="py-3">
					<div class="flex items-baseline justify-between gap-3">
						<p class="text-[13.5px] font-semibold">Target analis (pembanding)</p>
						<p class="text-[14px] font-semibold tabular-nums">{idr(n('target_price_mean'))}</p>
					</div>
					<p class="mt-0.5 text-[12px] text-muted">
						Rata-rata {n('analyst_count') ?? '?'} analis · rekomendasi {String(
							s.recommendation ?? '—'
						).replace('_', ' ')}
						· tidak ikut dihitung
					</p>
				</li>
			{/if}
		</ul>
	</Panel>
</div>

<!-- Rasio kunci -->
<div class="mt-4 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
	{#each ratioGroups as g, i (g.t)}
		<Panel title={g.t} {i}>
			<dl class="-mt-1 divide-y divide-line text-[13.5px]">
				{#each g.rows as r (r.k)}
					<div class="flex items-center justify-between gap-3 py-2" title={r.hint}>
						<dt class="text-muted">{r.k}</dt>
						<dd class="font-semibold tabular-nums {r.tone ?? ''}">{r.v}</dd>
					</div>
				{/each}
			</dl>
		</Panel>
	{/each}
</div>

<!-- Laporan keuangan -->
<div class="mt-4">
	<Panel
		title="Kinerja tahunan"
		sub="Tahun buku · nilai dalam IDR{c.report_currency === 'USD' ? ' (dikonversi dari USD)' : ''}"
	>
		{#if d.annual.length}
			<div class="-mx-1 overflow-x-auto">
				<table class="w-full min-w-[640px] text-[13.5px]">
					<caption class="sr-only">Kinerja tahunan {d.ticker}</caption>
					<thead>
						<tr class="border-b border-line text-right text-[12px] text-muted">
							<th scope="col" class="px-1 pb-2 text-left font-medium">Metrik</th>
							{#each d.annual as a (a.fiscal_year)}
								<th scope="col" class="px-2 pb-2 font-medium tabular-nums">{a.fiscal_year}</th>
							{/each}
						</tr>
					</thead>
					<tbody>
						{#each annualRows as r (r.key)}
							<tr class="border-b border-line last:border-b-0">
								<th scope="row" class="px-1 py-2 text-left font-medium text-muted">{r.k}</th>
								{#each d.annual as a (a.fiscal_year)}
									<td class="px-2 py-2 text-right tabular-nums {r.tone ? toneCell(a[r.key]) : ''}">
										{r.fmt(a[r.key])}
									</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{:else}
			<p class="py-6 text-center text-[13px] text-muted">Belum ada data tahunan.</p>
		{/if}
	</Panel>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-12">
	<Panel
		title="Kinerja kuartalan"
		sub="TTM = 12 bulan terakhir per akhir kuartal"
		class="xl:col-span-8"
	>
		{#if d.quarterly.length}
			<div class="-mx-1 overflow-x-auto">
				<table class="w-full min-w-[560px] text-[13.5px]">
					<caption class="sr-only">Kinerja kuartalan {d.ticker}</caption>
					<thead>
						<tr class="border-b border-line text-right text-[12px] text-muted">
							<th scope="col" class="px-1 pb-2 text-left font-medium">Metrik</th>
							{#each d.quarterly as a (a.period_end)}
								<th scope="col" class="px-2 pb-2 font-medium whitespace-nowrap">
									{quarterLabel(a.period_end)}
								</th>
							{/each}
						</tr>
					</thead>
					<tbody>
						{#each quarterRows as r (r.key)}
							<tr class="border-b border-line last:border-b-0">
								<th scope="row" class="px-1 py-2 text-left font-medium text-muted">{r.k}</th>
								{#each d.quarterly as a (a.period_end)}
									<td class="px-2 py-2 text-right tabular-nums {r.tone ? toneCell(a[r.key]) : ''}">
										{r.fmt(a[r.key])}
									</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{:else}
			<p class="py-6 text-center text-[13px] text-muted">Belum ada data kuartalan.</p>
		{/if}
	</Panel>

	<Panel title="Riwayat dividen" sub="Per tanggal ex-dividen" class="xl:col-span-4">
		{#if d.dividends.length}
			<ul class="-mt-1 max-h-[340px] divide-y divide-line overflow-y-auto pr-1 text-[13.5px]">
				{#each d.dividends as dv (dv.ex_date)}
					<li class="flex items-center justify-between gap-3 py-2">
						<span class="text-muted">{dateId(dv.ex_date)}</span>
						<span class="font-semibold tabular-nums">
							{idr(dv.dividend_per_share)}
							{#if dv.yield}<span class="ml-1 text-[12px] font-normal text-muted">
									{pctOf(dv.yield)}
								</span>{/if}
						</span>
					</li>
				{/each}
			</ul>
		{:else}
			<p class="py-6 text-center text-[13px] text-muted">Belum pernah membagi dividen.</p>
		{/if}
	</Panel>
</div>

<div class="mt-4 grid gap-4 xl:grid-cols-12">
	<Panel
		title="Sentimen berita"
		sub="{nf.format(d.news.total)} berita menyebut {d.ticker} · {d.news.days} hari terakhir"
		class="xl:col-span-7"
	>
		<SentimentBar counts={d.news.sentiment} label="Sentimen berita {d.ticker}" />
		{#if d.news.items.length}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- tautan eksternal ke artikel -->
			<ul class="mt-4 divide-y divide-line">
				{#each d.news.items as it (it.id)}
					<li class="py-2.5">
						<div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[12px] text-muted">
							<SentimentTag label={it.sentiment} />
							<span class="font-semibold text-fg">{it.source}</span>
							<span>{dateId(it.published_at)}</span>
						</div>
						<a
							href={it.url}
							target="_blank"
							rel="noopener noreferrer"
							class="group mt-1 block text-[14px] leading-snug font-semibold hover:text-primary"
						>
							{it.title}
							<ExternalLink
								size={12}
								strokeWidth={1.75}
								class="ml-0.5 inline align-[-1px] text-muted"
								aria-hidden="true"
							/><span class="sr-only">(tab baru)</span>
						</a>
					</li>
				{/each}
			</ul>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		{/if}
	</Panel>

	<Panel title="Profil perusahaan" class="xl:col-span-5">
		<dl class="grid grid-cols-2 gap-x-4 gap-y-2 text-[13px]">
			<dt class="text-muted">Kota</dt>
			<dd class="text-right">{c.city ?? '—'}</dd>
			<dt class="text-muted">Karyawan</dt>
			<dd class="text-right tabular-nums">{c.employees ? nf.format(c.employees) : '—'}</dd>
			<dt class="text-muted">Tercatat sejak</dt>
			<dd class="text-right">{dateId(c.first_trade_date)}</dd>
			<dt class="text-muted">Mata uang laporan</dt>
			<dd class="text-right">{c.report_currency ?? '—'}</dd>
			<dt class="text-muted">Kepemilikan insider</dt>
			<dd class="text-right tabular-nums">{pctOf(n('insider_pct'))}</dd>
			<dt class="text-muted">Kepemilikan institusi</dt>
			<dd class="text-right tabular-nums">{pctOf(n('institution_pct'))}</dd>
		</dl>
		{#if c.website}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- situs eksternal -->
			<a
				href={c.website}
				target="_blank"
				rel="noopener noreferrer"
				class="mt-3 inline-flex items-center gap-1 text-[13px] text-primary hover:underline"
			>
				{c.website.replace(/^https?:\/\//, '')}
				<ExternalLink size={12} aria-hidden="true" />
			</a>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		{/if}
		{#if c.summary}
			<p class="mt-3 line-clamp-6 text-[13px] leading-relaxed text-muted" lang="en">{c.summary}</p>
		{/if}
	</Panel>
</div>

<p class="mt-4 flex items-start gap-2 text-[12.5px] text-muted">
	<Info size={15} strokeWidth={1.75} class="mt-px shrink-0" aria-hidden="true" />
	<span>
		Harga wajar adalah estimasi dari data historis dan asumsi (biaya ekuitas {pctOf(
			v.assumptions.cost_of_equity
		)}, pertumbuhan maksimum 5%), bukan rekomendasi investasi. Band PER/PBV memakai 5 tahun terakhir
		sehingga mencerminkan valuasi masa lalu emiten itu sendiri. Harga diperbarui otomatis dari Yahoo
		Finance saat halaman dibuka bila data tersimpan sudah basi.
	</span>
</p>
