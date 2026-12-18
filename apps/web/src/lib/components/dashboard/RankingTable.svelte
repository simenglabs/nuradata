<script lang="ts">
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import { nf, pct } from './format';

	type Bucket = { key: string; count: number };
	let {
		items,
		caption,
		col = 'Entitas',
		unit = 'Dokumen',
		empty = 'Belum ada data pada rentang ini.',
		mono = false,
		href,
		hrefLabel = 'Lihat dokumen'
	}: {
		items: Bucket[];
		/** Judul tabel untuk pembaca layar */
		caption: string;
		col?: string;
		unit?: string;
		empty?: string;
		mono?: boolean;
		/** Drill-down ke dokumen sumber per baris (opsional) */
		href?: (key: string) => string;
		hrefLabel?: string;
	} = $props();
	// Bar relatif terhadap nilai tertinggi di tabel ini.
	const max = $derived(Math.max(1, ...items.map((i) => i.count)));
</script>

{#if items.length}
	<div class="-mx-1 overflow-x-auto">
		<table class="w-full min-w-[320px] text-[13.5px]">
			<caption class="sr-only">{caption}</caption>
			<thead>
				<tr class="border-b border-line text-left text-[12px] text-muted">
					<th scope="col" class="w-9 px-1 pb-2 font-medium">#</th>
					<th scope="col" class="px-1 pb-2 font-medium">{col}</th>
					<th scope="col" class="hidden w-[28%] px-1 pb-2 font-medium sm:table-cell">
						Volume relatif
					</th>
					<th scope="col" class="w-20 px-1 pb-2 text-right font-medium">{unit}</th>
				</tr>
			</thead>
			<tbody>
				{#each items as it, i (it.key)}
					<tr class="group border-b border-line last:border-b-0">
						<td class="px-1 py-2.5 text-muted tabular-nums">{String(i + 1).padStart(2, '0')}</td>
						<th scope="row" class="max-w-0 px-1 py-2.5 text-left font-medium">
							{#if href}
								<!-- eslint-disable svelte/no-navigation-without-resolve -- href dibangun pemanggil dengan resolve() -->
								<a
									href={href(it.key)}
									class="flex min-w-0 items-center gap-1.5 rounded-md hover:text-primary"
									title="{hrefLabel}: {it.key}"
								>
									<span class="truncate {mono ? 'font-mono text-[13px] tracking-wide' : ''}">
										{it.key}
									</span>
									<ArrowRight
										size={14}
										strokeWidth={1.75}
										class="shrink-0 opacity-0 transition-opacity group-hover:opacity-100"
										aria-hidden="true"
									/>
								</a>
								<!-- eslint-enable svelte/no-navigation-without-resolve -->
							{:else}
								<span class="block truncate {mono ? 'font-mono text-[13px] tracking-wide' : ''}">
									{it.key}
								</span>
							{/if}
						</th>
						<td class="hidden px-1 py-2.5 sm:table-cell">
							<div class="h-1.5 rounded-full bg-raised" title="{pct(it.count, max)} dari teratas">
								<div
									class="h-1.5 rounded-full bg-primary"
									style="width: {Math.max(2, (it.count / max) * 100)}%"
								></div>
							</div>
						</td>
						<td class="px-1 py-2.5 text-right font-semibold tabular-nums">{nf.format(it.count)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
{:else}
	<p class="py-6 text-center text-[13px] text-muted">{empty}</p>
{/if}
