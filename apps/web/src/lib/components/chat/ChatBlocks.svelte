<script lang="ts">
	import { resolve } from '$app/paths';
	import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
	import SentimentBar from '#lib/components/dashboard/SentimentBar.svelte';
	import SentimentTag from '#lib/components/dashboard/SentimentTag.svelte';
	import ChatChart from './ChatChart.svelte';
	import { fmtValue } from './format';
	import type { ChatBlock, Scalar, TableBlock } from './types';

	let { blocks }: { blocks: ChatBlock[] } = $props();

	const stats = $derived(blocks.filter((b) => b.type === 'stats'));
	const links = $derived(blocks.filter((b) => b.type === 'link'));
	/** Grafik & sentimen: dua kolom di layar lebar; tabel & teks: lebar penuh. */
	const visuals = $derived(blocks.filter((b) => b.type === 'chart' || b.type === 'sentiment'));
	const wide = $derived(blocks.filter((b) => b.type === 'table' || b.type === 'text'));

	const sentimentOf = (v: Scalar) => (v === 'pos' || v === 'neu' || v === 'neg' ? v : null);
	const isUrl = (v: Scalar) => typeof v === 'string' && /^https?:\/\//.test(v);
	const numeric = (b: TableBlock, key: string) =>
		!['text', 'ticker', 'date', 'sentiment'].includes(
			b.columns.find((c) => c.key === key)?.format ?? 'text'
		);
	const tickerHref = (t: Scalar) =>
		typeof t === 'string' && /^[A-Z0-9]{2,6}$/.test(t)
			? resolve('/app/emiten/[ticker]', { ticker: t })
			: null;
</script>

<div class="space-y-4">
	{#each stats as s, i (i)}
		{#if s.type === 'stats'}
			<dl class="grid grid-cols-2 gap-3 sm:grid-cols-4">
				{#each s.items as it (it.label)}
					<div class="rounded-[14px] border border-line bg-raised px-3 py-2.5">
						<dt class="text-[11.5px] text-muted">{it.label}</dt>
						<dd class="mt-0.5 text-[17px] font-semibold tabular-nums">
							{fmtValue(it.value, it.format)}
						</dd>
					</div>
				{/each}
			</dl>
		{/if}
	{/each}

	{#if visuals.length}
		<div class="grid gap-4 {visuals.length > 1 ? 'lg:grid-cols-2' : ''}">
			{#each visuals as b, i (i)}
				<div class="min-w-0 rounded-[16px] border border-line bg-surface/40 p-4">
					{#if b.type === 'chart'}
						<ChatChart block={b} />
					{:else if b.type === 'sentiment'}
						<p class="mb-3 text-[13px] font-semibold">{b.title}</p>
						<SentimentBar counts={b.counts} label={b.title} />
					{/if}
				</div>
			{/each}
		</div>
	{/if}

	{#each wide as b, i (i)}
		{#if b.type === 'text'}
			<p class="text-[13px] text-muted">{b.content}</p>
		{:else if b.type === 'table'}
			<div class="min-w-0 rounded-[16px] border border-line bg-surface/40 p-4">
				<p class="mb-2 text-[13px] font-semibold">{b.title}</p>
				{#if b.rows.length}
					<div class="overflow-x-auto">
						<table class="w-full text-[12.5px]">
							<thead>
								<tr class="border-b border-line text-left text-muted">
									{#each b.columns as c (c.key)}
										<th
											scope="col"
											class="py-1.5 pr-3 font-medium {numeric(b, c.key) ? 'text-right' : ''}"
										>
											{c.label}
										</th>
									{/each}
								</tr>
							</thead>
							<tbody>
								{#each b.rows as r, j (j)}
									<tr class="border-b border-line/60 last:border-0">
										{#each b.columns as c (c.key)}
											<td
												class="py-1.5 pr-3 align-top {numeric(b, c.key)
													? 'text-right whitespace-nowrap tabular-nums'
													: ''}"
											>
												{#if c.format === 'sentiment'}
													<SentimentTag label={sentimentOf(r[c.key])} />
												{:else if c.format === 'ticker' && tickerHref(r[c.key])}
													<a
														class="font-semibold text-primary hover:underline"
														href={tickerHref(r[c.key])}
													>
														{r[c.key]}
													</a>
												{:else if c.key === 'title' && isUrl(r.url)}
													<!-- eslint-disable svelte/no-navigation-without-resolve -- tautan berita eksternal -->
													<a
														class="line-clamp-2 hover:text-primary hover:underline"
														href={String(r.url)}
														target="_blank"
														rel="noopener noreferrer"
													>
														{r[c.key]}
													</a>
													<!-- eslint-enable svelte/no-navigation-without-resolve -->
												{:else if c.format === 'date' || c.format === 'text' || c.format === 'ticker'}
													<span class={c.format === 'date' ? 'whitespace-nowrap text-muted' : ''}>
														{fmtValue(r[c.key], c.format)}
													</span>
												{:else}
													{fmtValue(r[c.key], c.format)}
												{/if}
											</td>
										{/each}
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{:else}
					<p class="text-[13px] text-muted">Tidak ada baris data.</p>
				{/if}
			</div>
		{/if}
	{/each}

	{#each links as l, i (i)}
		{#if l.type === 'link'}
			<a
				class="inline-flex items-center gap-1.5 text-[13px] font-medium text-primary hover:underline"
				href={resolve('/app/emiten/[ticker]', { ticker: l.ticker })}
			>
				{l.label}
				<ArrowUpRight size={14} aria-hidden="true" />
			</a>
		{/if}
	{/each}
</div>
