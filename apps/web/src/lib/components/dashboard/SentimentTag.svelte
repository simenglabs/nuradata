<script lang="ts">
	import { Tag } from '#lib/components/glass/index.js';
	import { SENTIMENT } from './format.js';

	let { label }: { label: 'pos' | 'neu' | 'neg' | null } = $props();
	const s = $derived(label ? SENTIMENT[label] : null);
</script>

<!-- Warna + teks: status tidak bergantung warna saja -->
{#if s}
	<Tag dot={s.cls}>{s.label}</Tag>
{:else}
	<span class="text-[11.5px] text-nodata">Sentiment Sedang Diproses</span>
{/if}
