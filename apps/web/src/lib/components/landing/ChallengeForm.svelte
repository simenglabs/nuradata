<script lang="ts">
	import Button from '../ui/Button.svelte';

	const steps = ['Ceritakan kebutuhan Anda', 'Kami pelajari', 'Kami tunjukkan solusinya'];
	let sent = $state(false);

	function submit(e: SubmitEvent) {
		e.preventDefault();
		// TODO: sambungkan ke endpoint API (mis. POST /api/leads)
		sent = true;
	}

	const field =
		'w-full rounded-sm border border-forest-500/60 bg-transparent px-4 py-3 text-alabaster-200 placeholder:text-alabaster-400/70 transition-colors focus:border-lemon-300 focus:outline-none';
</script>

<div class="grid gap-12 lg:grid-cols-2 lg:gap-16">
	<div>
		<p class="eyebrow text-forest-300">Mulai dari masalahnya</p>
		<h2 class="heading-1 mt-4 text-white">Bawa pertanyaan tersulit Anda.</h2>
		<ol class="rule-forest mt-10 border-t">
			{#each steps as s, i (s)}
				<li class="rule-forest flex gap-6 border-b py-5">
					<span class="font-label text-lg font-semibold text-lemon-300">0{i + 1}</span>
					<span class="text-lg font-light text-alabaster-200">{s}</span>
				</li>
			{/each}
		</ol>
	</div>

	<div class="rule-forest rounded-md border p-6 sm:p-8">
		{#if !sent}
			<p class="lead text-alabaster-200">
				Ceritakan tantangan Anda, kami akan segera menghubungi Anda.
			</p>
			<form class="mt-8 grid gap-4" onsubmit={submit}>
				<div class="grid gap-4 sm:grid-cols-2">
					<label class="grid gap-2">
						<span class="eyebrow text-sm text-alabaster-400">Nama</span>
						<input class={field} name="name" required autocomplete="name" />
					</label>
					<label class="grid gap-2">
						<span class="eyebrow text-sm text-alabaster-400">Email kerja</span>
						<input class={field} name="email" type="email" required autocomplete="email" />
					</label>
				</div>
				<label class="grid gap-2">
					<span class="eyebrow text-sm text-alabaster-400">Perusahaan</span>
					<input class={field} name="company" autocomplete="organization" />
				</label>
				<label class="grid gap-2">
					<span class="eyebrow text-sm text-alabaster-400">Tantangan Anda</span>
					<textarea
						class="{field} min-h-32 resize-y"
						name="challenge"
						required
						placeholder="Apa yang ingin Anda pantau?"></textarea>
				</label>
				<div class="mt-2 flex flex-wrap items-center gap-4">
					<Button variant="light" type="submit">Kirim tantangan</Button>
					<Button variant="link-light" href="#">Atau jadwalkan rapat</Button>
				</div>
			</form>
		{:else}
			<div class="py-6" role="status">
				<p class="eyebrow text-lemon-300">Tantangan diterima.</p>
				<h3 class="heading-2 mt-3 text-white">Terima kasih.</h3>
				<p class="mt-4 text-alabaster-400">Tim kami akan segera menghubungi Anda.</p>
			</div>
		{/if}
	</div>
</div>
