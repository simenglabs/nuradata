<script lang="ts">
	import { nf, pct, SENTIMENT, SENTIMENT_ORDER } from './format';

	let {
		counts,
		label,
		compact = false
	}: {
		counts: { pos: number; neu: number; neg: number };
		label: string;
		compact?: boolean;
	} = $props();
	const total = $derived(counts.pos + counts.neu + counts.neg);
</script>

<div>
	{#if total}
		<!-- 100% bertumpuk, celah 2px antar segmen, urutan tetap pos │ neu │ neg -->
		<div
			class="nd-wipe flex h-2.5 gap-0.5"
			role="img"
			aria-label="{label}: {SENTIMENT_ORDER.map(
				(k) => `${SENTIMENT[k].label} ${pct(counts[k], total)}`
			).join(', ')} dari {nf.format(total)} dokumen berlabel"
		>
			{#each SENTIMENT_ORDER as k (k)}
				{#if counts[k]}
					<div
						class="{SENTIMENT[k]
							.cls} transition-[width] duration-700 ease-[var(--nd-ease)] first:rounded-l-full last:rounded-r-full"
						style="width: {(counts[k] / total) * 100}%"
						title="{SENTIMENT[k].label}: {nf.format(counts[k])} ({pct(counts[k], total)})"
					></div>
				{/if}
			{/each}
		</div>
		{#if compact}
			<p class="mt-2 text-[12.5px] text-muted tabular-nums">
				{#each SENTIMENT_ORDER as k, i (k)}{i ? ' · ' : ''}{pct(counts[k], total)}
					{SENTIMENT[k].label.toLowerCase()}{/each}
			</p>
		{:else}
			<dl class="mt-3 grid grid-cols-3 gap-2 text-[13px]">
				{#each SENTIMENT_ORDER as k (k)}
					<div>
						<dt class="flex items-center gap-2 text-muted">
							<span class="size-2 rounded-full {SENTIMENT[k].cls}" aria-hidden="true"></span>
							{SENTIMENT[k].label}
						</dt>
						<dd class="mt-0.5 font-semibold tabular-nums">
							{pct(counts[k], total)}
							<span class="font-normal text-muted">· {nf.format(counts[k])}</span>
						</dd>
					</div>
				{/each}
			</dl>
		{/if}
	{:else}
		<p class="text-[13px] text-muted">Belum ada dokumen berlabel sentimen pada rentang ini.</p>
	{/if}
</div>
