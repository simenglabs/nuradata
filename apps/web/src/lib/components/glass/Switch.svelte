<script lang="ts">
	let {
		checked = $bindable(false),
		label,
		hint,
		onchange
	}: {
		checked?: boolean;
		label: string;
		hint?: string;
		onchange?: (v: boolean) => void;
	} = $props();
	const uid = $props.id();
</script>

<div class="flex items-center justify-between gap-4">
	<span class="min-w-0">
		<span id="{uid}-l" class="block text-[13px] font-medium">{label}</span>
		{#if hint}<span class="block text-[12px] text-muted">{hint}</span>{/if}
	</span>
	<button
		type="button"
		role="switch"
		aria-checked={checked}
		aria-labelledby="{uid}-l"
		onclick={() => {
			checked = !checked;
			onchange?.(checked);
		}}
		class="relative h-[26px] w-[44px] shrink-0 rounded-full border border-line transition-colors duration-300 ease-[var(--nd-ease)] {checked
			? 'bg-primary'
			: 'bg-raised shadow-[inset_0_1px_3px_var(--g-shadow-2)]'}"
	>
		<span
			aria-hidden="true"
			class="absolute top-[2px] left-[2px] size-5 rounded-full bg-white shadow-[0_2px_6px_rgb(0_0_0/0.25)] transition-transform duration-[420ms] ease-[var(--nd-spring)] {checked
				? 'translate-x-[18px]'
				: ''}"
		></span>
	</button>
</div>
