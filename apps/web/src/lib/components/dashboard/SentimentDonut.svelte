<script lang="ts">
	import { compact, nf, pct, SENTIMENT, SENTIMENT_ORDER } from './format';

	let {
		counts,
		label,
		unit
	}: { counts: { pos: number; neu: number; neg: number }; label: string; unit: string } = $props();
	const total = $derived(counts.pos + counts.neu + counts.neg);

	const R = 42;
	const C = 2 * Math.PI * R;
	// Celah 2px (dalam satuan keliling) antar segmen, hanya bila ada >1 segmen.
	const segs = $derived.by(() => {
		const present = SENTIMENT_ORDER.filter((k) => counts[k] > 0);
		const gap = present.length > 1 ? 2 : 0;
		let offset = 0;
		return present.map((k) => {
			const len = (counts[k] / total) * C;
			const s = { k, dash: Math.max(0, len - gap), offset };
			offset += len;
			return s;
		});
	});
</script>

{#if total}
	<div class="flex flex-wrap items-center gap-x-5 gap-y-4">
		<div class="relative size-32 shrink-0">
			<div
				class="absolute inset-[9px] rounded-full bg-raised shadow-[inset_0_1px_0_var(--g-edge),inset_0_-8px_20px_-12px_var(--g-shadow-2)]"
				aria-hidden="true"
			></div>
			<svg
				viewBox="0 0 100 100"
				class="size-full -rotate-90"
				role="img"
				aria-label="{label}: {SENTIMENT_ORDER.map(
					(k) => `${SENTIMENT[k].label} ${pct(counts[k], total)}`
				).join(', ')}"
			>
				{#each segs as s (s.k)}
					<circle
						class="seg"
						cx="50"
						cy="50"
						r={R}
						fill="none"
						stroke-width="11"
						stroke-linecap="butt"
						style="stroke: {SENTIMENT[s.k].color}; --c: {C}"
						stroke-dasharray="{s.dash} {C - s.dash}"
						stroke-dashoffset={-s.offset}
					>
						<title>
							{SENTIMENT[s.k].label}: {nf.format(counts[s.k])} ({pct(counts[s.k], total)})
						</title>
					</circle>
				{/each}
			</svg>
			<div class="nd-pop absolute inset-0 grid place-content-center text-center" aria-hidden="true">
				<span class="text-[20px] leading-tight font-bold tabular-nums">
					{compact.format(total)}
				</span>
				<span class="text-[12px] text-muted">{unit}</span>
			</div>
		</div>
		<dl class="min-w-44 flex-1 space-y-2.5 text-[13px]">
			{#each SENTIMENT_ORDER as k (k)}
				<div class="flex items-center justify-between gap-3">
					<dt class="flex items-center gap-2 text-muted">
						<span class="size-2.5 rounded-full {SENTIMENT[k].cls}" aria-hidden="true"></span>
						{SENTIMENT[k].label}
					</dt>
					<dd class="text-right whitespace-nowrap tabular-nums">
						<span class="font-semibold">{pct(counts[k], total)}</span>
						<span class="ml-1 text-[12px] text-muted">{nf.format(counts[k])}</span>
					</dd>
				</div>
			{/each}
		</dl>
	</div>
{:else}
	<p class="text-[13px] text-muted">Belum ada dokumen berlabel sentimen pada rentang ini.</p>
{/if}

<style>
	.seg {
		transition:
			stroke-dasharray 700ms var(--nd-ease),
			stroke-dashoffset 700ms var(--nd-ease);
		animation: donut-in 1100ms var(--nd-ease) both;
	}
	@keyframes donut-in {
		from {
			stroke-dasharray: 0 var(--c);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.seg {
			transition: none;
			animation: none;
		}
	}
</style>
