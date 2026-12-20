<script lang="ts">
	import { untrack, type Component } from 'svelte';
	import { Tween } from 'svelte/motion';
	import { cubicOut } from 'svelte/easing';
	import Glass from './Glass.svelte';
	import { dur } from './motion.js';

	let {
		label,
		value,
		format,
		sub,
		icon: Icon,
		i = 0
	}: {
		label: string;
		/** null = data tidak tersedia (tampil "—", bukan nol palsu) */
		value: number | null;
		format: (n: number) => string;
		sub?: string;
		icon?: Component;
		i?: number;
	} = $props();

	// Nilai awal = nilai SSR (tanpa kedip); perubahan filter dianimasikan menghitung.
	const tw = new Tween(
		untrack(() => value ?? 0),
		{ duration: 0, easing: cubicOut }
	);
	$effect(() => {
		if (value !== null) void tw.set(value, { duration: dur(700) });
	});
</script>

<Glass
	material="thick"
	sheen
	class="nd-rise flex min-w-0 flex-col rounded-[22px] p-4 transition-transform duration-300 ease-[var(--nd-ease)] hover:-translate-y-0.5 sm:p-5"
	style="--i:{i}"
>
	<dt class="flex items-start justify-between gap-2 text-[12.5px] font-semibold sm:text-[13px]">
		<span class="min-w-0 wrap-break-word">{label}</span>
		{#if Icon}
			<span
				class="grid size-8 shrink-0 place-items-center rounded-[10px] border border-line bg-raised text-primary shadow-[inset_0_1px_0_var(--g-edge)]"
				aria-hidden="true"
			>
				<Icon size={16} strokeWidth={1.75} />
			</span>
		{/if}
	</dt>
	<dd
		class="mt-2 text-[24px] leading-[1.15] font-bold tracking-[-0.02em] wrap-break-word tabular-nums sm:text-[32px]"
	>
		{value === null ? '—' : format(tw.current)}
	</dd>
	{#if sub}<dd class="mt-1.5 line-clamp-2 text-[12px] text-muted sm:text-[12.5px]">{sub}</dd>{/if}
</Glass>
