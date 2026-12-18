<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import Asset3D from '#lib/components/ui/Asset3D.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Logo from '#lib/components/ui/Logo.svelte';

	type AuthForm = {
		name?: string;
		email?: string;
		message?: string;
		errors?: Record<string, string>;
	} | null;

	let { mode, form = null }: { mode: 'login' | 'register'; form?: AuthForm } = $props();
	let registering = $derived(mode === 'register');
	let title = $derived(registering ? 'Buat akun' : 'Masuk');
	let passwordVisible = $state(false);
	let submitting = $state(false);
	const err = (field: string) => form?.errors?.[field];

	const inputClass =
		'min-w-0 w-full rounded-sm border border-forest-500 bg-alabaster-50 px-4 py-3 text-ink-900 focus-visible:outline-forest-700';
	const linkClass =
		'font-semibold text-forest-700 underline underline-offset-4 hover:text-ink-900 focus-visible:outline-forest-700';
</script>

<svelte:head>
	<title>{title} — Nuradata 360</title>
</svelte:head>

<div class="section-x min-h-dvh bg-ink-900">
	<div class="container-site flex min-h-dvh flex-col">
		<header class="flex min-h-18 flex-wrap items-center justify-between gap-x-4 gap-y-2 py-3">
			<a href={resolve('/')} aria-label="Nuradata 360 — beranda"><Logo /></a>
			<a
				href={resolve('/')}
				class="font-label font-semibold text-alabaster-200 uppercase hover:text-lemon-300"
			>
				Kembali ke beranda
			</a>
		</header>

		<main class="rule-forest grid grow border-x border-t lg:grid-cols-2">
			<div class="hidden min-w-0 flex-col justify-center px-10 py-16 lg:flex xl:px-14">
				<p class="eyebrow text-forest-300">AI untuk media & social intelligence</p>
				<p class="heading-1 mt-4 max-w-md text-white">Dengar semua percakapan, dari satu layar.</p>
				<Asset3D
					name={registering ? 'orbit' : 'shield'}
					float
					eager
					class="mt-10 w-full max-w-md self-center"
				/>
			</div>

			<div
				class="rule-forest flex min-w-0 items-center justify-center bg-alabaster-100 px-4 py-12 sm:px-10 sm:py-16 lg:border-l"
			>
				<div class="w-full max-w-sm">
					<h1 class="heading-1 text-ink-900">{title}</h1>
					<p class="mt-5 text-ink-800">
						{#if registering}
							Sudah punya akun? <a class={linkClass} href={resolve('/login')}>Masuk</a>
						{:else}
							Belum punya akun? <a class={linkClass} href={resolve('/register')}>Daftar</a>
						{/if}
					</p>

					<form
						class="mt-8 grid gap-5"
						method="post"
						use:enhance={() => {
							submitting = true;
							return async ({ update }) => {
								await update({ reset: false });
								submitting = false;
							};
						}}
					>
						{#if registering}
							<div class="grid gap-2">
								<label class="eyebrow text-sm text-forest-700" for="name">Nama lengkap</label>
								<input
									class={inputClass}
									id="name"
									name="name"
									value={form?.name ?? ''}
									autocomplete="name"
									required
									aria-invalid={err('name') ? 'true' : undefined}
									aria-describedby={err('name') ? 'name-error' : undefined}
								/>
								{#if err('name')}<p id="name-error" class="text-sm text-[#a8483b]">
										{err('name')}
									</p>{/if}
							</div>
						{/if}

						<div class="grid gap-2">
							<label class="eyebrow text-sm text-forest-700" for="email">Email</label>
							<input
								class={inputClass}
								id="email"
								name="email"
								type="email"
								value={form?.email ?? ''}
								autocomplete={registering ? 'email' : 'username'}
								required
								aria-invalid={err('email') ? 'true' : undefined}
								aria-describedby={err('email') ? 'email-error' : undefined}
							/>
							{#if err('email')}<p id="email-error" class="text-sm text-[#a8483b]">
									{err('email')}
								</p>{/if}
						</div>

						<div class="grid gap-2">
							<div class="flex items-center justify-between gap-3">
								<label class="eyebrow text-sm text-forest-700" for="password">Kata sandi</label>
								<button
									type="button"
									class="min-h-8 text-sm {linkClass}"
									aria-controls="password"
									onclick={() => (passwordVisible = !passwordVisible)}
								>
									{passwordVisible ? 'Sembunyikan' : 'Tampilkan'}
								</button>
							</div>
							<input
								class={inputClass}
								id="password"
								name="password"
								type={passwordVisible ? 'text' : 'password'}
								autocomplete={registering ? 'new-password' : 'current-password'}
								minlength={registering ? 8 : undefined}
								required
								aria-invalid={err('password') ? 'true' : undefined}
								aria-describedby={err('password') ? 'password-error' : undefined}
							/>
							{#if registering && !err('password')}
								<p class="text-sm text-ink-600">Minimal 8 karakter.</p>
							{/if}
							{#if err('password')}<p id="password-error" class="text-sm text-[#a8483b]">
									{err('password')}
								</p>{/if}
						</div>

						<Button
							type="submit"
							disabled={submitting}
							class="mt-2 w-full justify-between focus-visible:outline-forest-700"
						>
							{submitting ? 'Memproses…' : title}
						</Button>
					</form>

					<div role="status" aria-live="polite">
						{#if form?.message}
							<p
								class="mt-4 rounded-sm border border-[#a8483b]/40 bg-[#e08a7e]/15 px-4 py-3 text-ink-900"
							>
								{form.message}
							</p>
						{/if}
					</div>
				</div>
			</div>
		</main>
	</div>
</div>
