<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		dot,
		class: klass = '',
		children
	}: {
		/** Kelas warna titik (mis. bg-pos) */ dot?: string;
		class?: string;
		children: Snippet;
	} = $props();
</script>

<span
	class="inline-flex items-center gap-1.5 rounded-full border border-line bg-raised px-2 py-0.5 text-[11.5px] font-medium text-fg shadow-[inset_0_1px_0_var(--g-edge)] {klass}"
>
	{#if dot}<span class="size-1.5 rounded-full {dot}" aria-hidden="true"></span>{/if}
	{@render children()}
</span>
