<script lang="ts">
	import { parseInsight, type Inline } from '#lib/components/emiten/insight.js';

	/** Markdown sederhana dari model AI, dirender tanpa {@html}. */
	let { content }: { content: string } = $props();
	const blocks = $derived(parseInsight(content));
</script>

{#snippet text(parts: Inline[])}
	{#each parts as p, i (i)}{#if p.bold}<strong class="font-semibold text-fg">
				{p.text}
			</strong>{:else}{p.text}{/if}{/each}
{/snippet}

<div class="text-[14px] leading-relaxed">
	{#each blocks as b, i (i)}
		{#if b.kind === 'h'}
			<h3 class="mt-3 mb-1 text-[13px] font-semibold text-primary first:mt-0">
				{@render text(b.text)}
			</h3>
		{:else if b.kind === 'p'}
			<p class="mb-2 last:mb-0">{@render text(b.text)}</p>
		{:else}
			<ul class="mb-2 list-disc space-y-1 pl-5 marker:text-primary last:mb-0">
				{#each b.items as it, j (j)}<li>{@render text(it)}</li>{/each}
			</ul>
		{/if}
	{/each}
</div>
