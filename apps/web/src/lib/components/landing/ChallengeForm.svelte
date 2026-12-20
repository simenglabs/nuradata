<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import Button from '../glass/Button.svelte';
	import Input from '../glass/Input.svelte';

	const steps = [
		'Ceritakan kebutuhan Anda',
		'Kami pelajari konteksnya',
		'Kami tunjukkan solusinya'
	];
	let unavailable = $state(false);

	function submit(event: SubmitEvent) {
		event.preventDefault();
		// Pengiriman lead menunggu integrasi backend.
		unavailable = true;
	}
</script>

<div class="grid gap-6 lg:grid-cols-2 lg:gap-12">
	<div class="self-center">
		<h2
			class="max-w-md text-[clamp(1.8rem,4vw,2.75rem)] leading-tight font-bold tracking-[-0.035em]"
		>
			Bawa pertanyaan tersulit Anda.
		</h2>
		<p class="mt-3 max-w-md leading-relaxed text-muted">
			Ceritakan reputasi, isu, atau percakapan yang ingin Anda pantau.
		</p>
		<ul class="mt-6 grid gap-3">
			{#each steps as step (step)}
				<li class="flex items-center gap-3">
					<span
						class="grid size-7 shrink-0 place-items-center rounded-[9px] bg-primary/10 text-primary"
						aria-hidden="true"
					>
						<Check size={15} strokeWidth={2} />
					</span>
					{step}
				</li>
			{/each}
		</ul>
	</div>

	<form
		method="post"
		class="min-w-0 rounded-[20px] border border-line bg-surface p-4 sm:p-6"
		onsubmit={submit}
	>
		<h3 class="text-lg font-semibold">Minta demo</h3>
		<div class="mt-5 grid gap-4">
			<div class="grid gap-4 sm:grid-cols-2">
				<div class="grid gap-1.5">
					<label for="demo-name" class="text-[13px] font-medium">Nama</label>
					<Input id="demo-name" name="name" required autocomplete="name" />
				</div>
				<div class="grid gap-1.5">
					<label for="demo-email" class="text-[13px] font-medium">Email kerja</label>
					<Input id="demo-email" name="email" type="email" required autocomplete="email" />
				</div>
			</div>
			<div class="grid gap-1.5">
				<label for="demo-company" class="text-[13px] font-medium">Perusahaan</label>
				<Input id="demo-company" name="company" autocomplete="organization" />
			</div>
			<div class="grid gap-1.5">
				<label for="demo-challenge" class="text-[13px] font-medium">Tantangan Anda</label>
				<textarea
					id="demo-challenge"
					name="challenge"
					required
					rows="3"
					placeholder="Apa yang ingin Anda pantau?"
					class="w-full resize-y rounded-[12px] border border-line bg-raised px-3 py-2.5 text-fg placeholder:text-muted hover:border-control focus:border-primary/60"
				></textarea>
			</div>
			<div>
				<Button type="submit" variant="primary" size="lg" iconRight={ArrowRight}>
					Kirim tantangan
				</Button>
			</div>
		</div>
		<div role="status">
			{#if unavailable}
				<p class="mt-4 text-[13px] text-muted">Pengiriman permintaan demo belum tersedia.</p>
			{/if}
		</div>
	</form>
</div>
