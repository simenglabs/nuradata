<script lang="ts">
	import type { Snippet } from 'svelte';
	import { pop, portal } from './motion.js';

	let {
		open = $bindable(false),
		anchor,
		align = 'start',
		width,
		minWidth = 0,
		role = 'dialog',
		label,
		id,
		ref = $bindable(),
		class: klass = '',
		children
	}: {
		open?: boolean;
		/** Elemen pemicu; posisi dihitung dari sini */
		anchor?: HTMLElement;
		align?: 'start' | 'end';
		width?: number;
		minWidth?: number;
		role?: string;
		label?: string;
		id?: string;
		ref?: HTMLElement;
		class?: string;
		children: Snippet;
	} = $props();

	let pos = $state({ top: 0, left: 0, w: 0, up: false });

	function place() {
		if (!anchor) return;
		const r = anchor.getBoundingClientRect();
		const h = ref?.offsetHeight ?? 260;
		const w = Math.max(minWidth, width ?? r.width);
		const up = r.bottom + h + 12 > innerHeight && r.top > h + 12;
		const left = Math.max(8, Math.min(align === 'end' ? r.right - w : r.left, innerWidth - w - 8));
		pos = { top: up ? r.top - h - 8 : r.bottom + 8, left, w, up };
	}
	$effect(() => {
		if (!open) return;
		place();
		const id = requestAnimationFrame(place);
		return () => cancelAnimationFrame(id);
	});

	function close(focusAnchor = false) {
		open = false;
		if (focusAnchor) anchor?.focus();
	}
	function onPointer(e: PointerEvent) {
		const t = e.target as Node;
		if (open && !ref?.contains(t) && !anchor?.contains(t)) close();
	}
	function onKey(e: KeyboardEvent) {
		if (open && e.key === 'Escape') {
			e.preventDefault();
			close(true);
		}
	}
	function onScroll(e: Event) {
		if (open && !ref?.contains(e.target as Node)) close();
	}
</script>

<svelte:window
	onpointerdown={onPointer}
	onkeydown={onKey}
	onscrollcapture={onScroll}
	onresize={() => open && close()}
/>

{#if open}
	<div
		{@attach portal}
		bind:this={ref}
		{id}
		{role}
		aria-label={label}
		class="nd-glass-thick fixed z-[90] rounded-[18px] p-1.5 font-ui text-[14px] text-fg {klass}"
		style="top:{pos.top}px;left:{pos.left}px;width:{pos.w}px"
		in:pop={{ from: pos.up ? 'bottom' : 'top' }}
	>
		{@render children()}
	</div>
{/if}
