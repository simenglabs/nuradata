<script lang="ts">
	import { tick } from 'svelte';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import Check from '@lucide/svelte/icons/check';
	import Popover from './Popover.svelte';

	type Option = { value: string; label: string };
	let {
		value = $bindable(''),
		options,
		label,
		name,
		disabled = false,
		submit = false,
		onchange,
		size = 'md',
		class: klass = ''
	}: {
		value?: string;
		options: Option[];
		/** Nama untuk pembaca layar */
		label: string;
		/** Bila diisi, nilai ikut terkirim bersama form */
		name?: string;
		disabled?: boolean;
		/** Kirim form induk begitu nilai berubah */
		submit?: boolean;
		onchange?: (v: string) => void;
		size?: 'sm' | 'md';
		class?: string;
	} = $props();

	const uid = $props.id();
	let open = $state(false);
	let active = $state(0);
	let trigger = $state<HTMLButtonElement>();
	let hidden = $state<HTMLInputElement>();
	let list = $state<HTMLElement>();
	const current = $derived(options.find((o) => o.value === value) ?? options[0]);

	async function show() {
		if (disabled || options.length === 0) return;
		active = Math.max(
			0,
			options.findIndex((o) => o.value === value)
		);
		open = true;
		await tick();
		list?.focus({ preventScroll: true });
		list?.children[active]?.scrollIntoView({ block: 'nearest' });
	}
	async function choose(i: number) {
		const option = options[i];
		if (!option) return;
		const v = option.value;
		open = false;
		trigger?.focus();
		if (v === value) return;
		value = v;
		onchange?.(v);
		if (submit) {
			await tick();
			hidden?.form?.requestSubmit();
		}
	}
	function onTriggerKey(e: KeyboardEvent) {
		if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) {
			e.preventDefault();
			void show();
		}
	}
	async function onListKey(e: KeyboardEvent) {
		const n = options.length;
		if (n === 0) return;
		if (e.key === 'ArrowDown') active = (active + 1) % n;
		else if (e.key === 'ArrowUp') active = (active - 1 + n) % n;
		else if (e.key === 'Home') active = 0;
		else if (e.key === 'End') active = n - 1;
		else if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			void choose(active);
			return;
		} else if (e.key === 'Tab') {
			open = false;
			trigger?.focus();
			return;
		} else return;
		e.preventDefault();
		await tick();
		list?.children[active]?.scrollIntoView({ block: 'nearest' });
	}
	function onListClick(e: MouseEvent) {
		if (!(e.target instanceof Element)) return;
		const option = e.target.closest<HTMLElement>('[data-option]');
		if (option) void choose(Number(option.dataset.option));
	}
</script>

{#if name}<input bind:this={hidden} type="hidden" {name} {value} />{/if}
<button
	bind:this={trigger}
	type="button"
	disabled={disabled || options.length === 0}
	aria-haspopup="listbox"
	aria-expanded={open}
	aria-controls={open ? `${uid}-list` : undefined}
	aria-label={current ? `${label}: ${current.label}` : label}
	onclick={() => (open ? (open = false) : show())}
	onkeydown={onTriggerKey}
	class="inline-flex items-center justify-between gap-2 rounded-[12px] border border-line bg-raised pr-2.5 pl-3 font-medium text-fg shadow-[inset_0_1px_0_var(--g-edge),0_1px_2px_var(--g-shadow-1)] backdrop-blur-xl transition-[border-color,transform] duration-200 ease-[var(--nd-ease)] hover:border-control active:scale-[0.98] disabled:opacity-50 {size ===
	'sm'
		? 'h-8 text-[12.5px]'
		: 'h-9 text-[13px]'} {open ? 'border-primary/60' : ''} {klass}"
>
	<span class="truncate">{current?.label}</span>
	<ChevronDown
		size={15}
		strokeWidth={2}
		class="shrink-0 text-muted transition-transform duration-300 ease-[var(--nd-spring)] {open
			? 'rotate-180'
			: ''}"
		aria-hidden="true"
	/>
</button>

<Popover bind:open anchor={trigger} minWidth={180} role="presentation">
	<ul
		bind:this={list}
		id="{uid}-list"
		role="listbox"
		tabindex="-1"
		aria-label={label}
		aria-activedescendant="{uid}-o{active}"
		onkeydown={onListKey}
		onclick={onListClick}
		class="outline-none"
	>
		{#each options as o, i (o.value)}
			{@const sel = o.value === value}
			<li
				id="{uid}-o{i}"
				data-option={i}
				role="option"
				aria-selected={sel}
				class="flex cursor-pointer items-center justify-between gap-3 rounded-[11px] px-3 py-2 text-[13.5px] transition-colors duration-150 {i ===
				active
					? 'bg-primary/12 text-fg'
					: 'text-fg'}"
				onpointerenter={() => (active = i)}
			>
				<span class={sel ? 'font-semibold' : ''}>{o.label}</span>
				{#if sel}<Check size={15} strokeWidth={2.25} class="text-primary" aria-hidden="true" />{/if}
			</li>
		{/each}
	</ul>
</Popover>
