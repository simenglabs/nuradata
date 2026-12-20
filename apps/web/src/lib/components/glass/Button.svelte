<script lang="ts">
	import type { Component, Snippet } from 'svelte';
	import type { HTMLAnchorAttributes, HTMLButtonAttributes } from 'svelte/elements';

	type Props = {
		variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
		size?: 'sm' | 'md' | 'lg' | 'icon' | 'icon-sm';
		href?: string;
		icon?: Component;
		iconRight?: Component;
		loading?: boolean;
		class?: string;
		children?: Snippet;
	} & Omit<HTMLAnchorAttributes & HTMLButtonAttributes, 'class' | 'children'>;

	let {
		variant = 'secondary',
		size = 'md',
		href,
		icon: Icon,
		iconRight: IconRight,
		loading = false,
		class: klass = '',
		children,
		...rest
	}: Props = $props();

	const SIZE = {
		sm: 'h-8 gap-1.5 px-3 text-[12.5px] rounded-[10px]',
		md: 'h-9 gap-2 px-3.5 text-[13px] rounded-[12px]',
		lg: 'h-10 gap-2 px-4 text-[13.5px] rounded-[12px]',
		icon: 'size-9 rounded-[12px]',
		'icon-sm': 'size-8 rounded-[10px]'
	};
	const VARIANT = {
		// Kaca berwarna: gradien primer + highlight atas + bayangan berwarna
		primary:
			'btn-primary text-on-primary shadow-[inset_0_1px_0_rgb(255_255_255/0.35),0_1px_2px_rgb(0_0_0/0.14),0_8px_20px_-8px_var(--nd-primary)] hover:brightness-110',
		secondary:
			'border border-line bg-raised text-fg shadow-[inset_0_1px_0_var(--g-edge),0_1px_2px_var(--g-shadow-1)] backdrop-blur-xl hover:border-control',
		ghost: 'text-muted hover:bg-raised hover:text-fg',
		danger: 'text-neg hover:bg-neg/12'
	};
	const iconSize = $derived(size === 'sm' || size === 'icon-sm' ? 15 : 17);
	const cls = $derived(
		`relative inline-flex shrink-0 items-center justify-center font-semibold whitespace-nowrap select-none
		transition-[transform,background-color,border-color,color,filter,box-shadow] duration-200 ease-[var(--nd-ease)]
		active:scale-[0.96] disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50
		${SIZE[size]} ${VARIANT[variant]} ${klass}`
	);
</script>

{#snippet inner()}
	{#if loading}
		<svg class="size-4 animate-spin" viewBox="0 0 24 24" fill="none" aria-hidden="true">
			<circle cx="12" cy="12" r="9" stroke="currentColor" stroke-opacity=".25" stroke-width="3" />
			<path
				d="M21 12a9 9 0 0 0-9-9"
				stroke="currentColor"
				stroke-width="3"
				stroke-linecap="round"
			/>
		</svg>
	{:else if Icon}
		<Icon size={iconSize} strokeWidth={1.75} aria-hidden="true" />
	{/if}
	{@render children?.()}
	{#if IconRight}<IconRight size={iconSize} strokeWidth={1.75} aria-hidden="true" />{/if}
{/snippet}

{#if href}
	<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href di-resolve oleh pemanggil -->
	<a {href} class={cls} {...rest as HTMLAnchorAttributes}>{@render inner()}</a>
{:else}
	<button class={cls} aria-busy={loading || undefined} {...rest as HTMLButtonAttributes}>
		{@render inner()}
	</button>
{/if}

<style>
	:global(.btn-primary) {
		background: linear-gradient(
			180deg,
			color-mix(in srgb, var(--nd-primary) 82%, white),
			var(--nd-primary) 70%
		);
	}
</style>
