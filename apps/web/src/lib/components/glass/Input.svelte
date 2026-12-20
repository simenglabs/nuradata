<script lang="ts">
	import type { Component, Snippet } from 'svelte';
	import type { HTMLInputAttributes } from 'svelte/elements';

	let {
		ref = $bindable(),
		value = $bindable(),
		icon: Icon,
		trailing,
		class: klass = '',
		inputClass = '',
		...rest
	}: {
		ref?: HTMLInputElement;
		value?: string | number | string[] | null;
		icon?: Component;
		trailing?: Snippet;
		class?: string;
		inputClass?: string;
	} & Omit<HTMLInputAttributes, 'class' | 'value'> = $props();
</script>

<div class="relative flex items-center {klass}">
	{#if Icon}
		<Icon
			size={17}
			strokeWidth={1.75}
			class="pointer-events-none absolute left-3 text-muted"
			aria-hidden="true"
		/>
	{/if}
	<input
		bind:this={ref}
		bind:value
		class="h-10 w-full min-w-0 rounded-[12px] border border-line bg-raised text-[14px] text-fg shadow-[inset_0_1px_2px_var(--g-shadow-1)] transition-[border-color,background-color,box-shadow] duration-200 ease-[var(--nd-ease)] placeholder:text-muted hover:border-control focus:border-primary/60 focus:bg-surface focus:ring-4 focus:ring-primary/15 focus:outline-none focus-visible:outline-none disabled:opacity-60 [&::-webkit-search-cancel-button]:hidden {Icon
			? 'pl-10'
			: 'pl-3'} {trailing ? 'pr-14' : 'pr-3'} {inputClass}"
		{...rest}
	/>
	{#if trailing}<div class="absolute right-2 flex items-center">{@render trailing()}</div>{/if}
</div>
