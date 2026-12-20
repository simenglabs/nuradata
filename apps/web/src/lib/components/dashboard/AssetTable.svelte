<script lang="ts">
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import { nf, pct, SENTIMENT, SENTIMENT_ORDER } from './format';

	type Row = { key: string; count: number; sentiment: { pos: number; neu: number; neg: number } };
	let {
		items,
		caption,
		col = 'Aset',
		label = (k: string) => k,
		empty = 'Belum ada berita yang menyebut aset ini pada rentang ini.',
		href
	}: {
		items: Row[];
		/** Judul tabel untuk pembaca layar */
		caption: string;
		col?: string;
		/** Nama tampilan untuk kode aset (mis. CRUDE_OIL → Minyak mentah) */
		label?: (key: string) => string;
		empty?: string;
		/** Drill-down ke berita sumber per baris */
		href?: (key: string) => string;
	} = $props();

	const labelled = (s: Row['sentiment']) => s.pos + s.neu + s.neg;
	/** Skor net = % positif − % negatif dari berita berlabel; null bila tak ada label. */
	const net = (s: Row['sentiment']) => {
		const t = labelled(s);
		return t ? Math.round(((s.pos - s.neg) / t) * 100) : null;
	};
</script>

{#if items.length}
	<div class="-mx-1 overflow-x-auto">
		<table class="w-full min-w-[360px] text-[13.5px]">
			<caption class="sr-only">{caption}</caption>
			<thead>
				<tr class="border-b border-line text-left text-[12px] text-muted">
					<th scope="col" class="px-1 pb-2 font-medium">{col}</th>
					<th scope="col" class="w-16 px-1 pb-2 text-right font-medium">Berita</th>
					<th scope="col" class="hidden w-[34%] px-2 pb-2 font-medium sm:table-cell">Sentimen</th>
					<th
						scope="col"
						class="w-14 px-1 pb-2 text-right font-medium"
						title="% positif − % negatif"
					>
						Net
					</th>
				</tr>
			</thead>
			<tbody>
				{#each items as it (it.key)}
					{@const t = labelled(it.sentiment)}
					{@const n = net(it.sentiment)}
					<tr class="group border-b border-line last:border-b-0">
						<th scope="row" class="max-w-0 px-1 py-2.5 text-left font-medium">
							{#if href}
								<!-- eslint-disable svelte/no-navigation-without-resolve -- href dibangun pemanggil dengan resolve() -->
								<a
									href={href(it.key)}
									class="flex min-w-0 items-center gap-1.5 rounded-md hover:text-primary"
									title="Lihat berita: {label(it.key)}"
								>
									<span class="truncate">{label(it.key)}</span>
									<ArrowRight
										size={14}
										strokeWidth={1.75}
										class="shrink-0 opacity-0 transition-opacity group-hover:opacity-100"
										aria-hidden="true"
									/>
								</a>
								<!-- eslint-enable svelte/no-navigation-without-resolve -->
							{:else}
								<span class="block truncate">{label(it.key)}</span>
							{/if}
						</th>
						<td class="px-1 py-2.5 text-right font-semibold tabular-nums">{nf.format(it.count)}</td>
						<td class="hidden px-2 py-2.5 sm:table-cell">
							{#if t}
								<div
									class="flex h-1.5 gap-px"
									role="img"
									aria-label={SENTIMENT_ORDER.map(
										(k) => `${SENTIMENT[k].label} ${pct(it.sentiment[k], t)}`
									).join(', ')}
								>
									{#each SENTIMENT_ORDER as k (k)}
										{#if it.sentiment[k]}
											<div
												class="{SENTIMENT[k].cls} first:rounded-l-full last:rounded-r-full"
												style="width: {(it.sentiment[k] / t) * 100}%"
												title="{SENTIMENT[k].label}: {nf.format(it.sentiment[k])} ({pct(
													it.sentiment[k],
													t
												)})"
											></div>
										{/if}
									{/each}
								</div>
							{:else}
								<span class="text-[12px] text-muted">Belum berlabel</span>
							{/if}
						</td>
						<td
							class="px-1 py-2.5 text-right font-semibold tabular-nums {n === null
								? 'text-muted'
								: n > 0
									? 'text-pos'
									: n < 0
										? 'text-neg'
										: ''}"
						>
							{n === null ? '—' : `${n > 0 ? '+' : ''}${n}`}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
{:else}
	<p class="py-6 text-center text-[13px] text-muted">{empty}</p>
{/if}
