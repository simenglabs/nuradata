<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import Eye from '@lucide/svelte/icons/eye';
	import EyeOff from '@lucide/svelte/icons/eye-off';
	import Mail from '@lucide/svelte/icons/mail';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import Asset3D from '#lib/components/ui/Asset3D.svelte';
	import Logo from '#lib/components/ui/Logo.svelte';

	type Challenge = { email: string; sent: boolean };
	type AuthForm = {
		name?: string;
		email?: string;
		message?: string;
		deliveryNotice?: string;
		errors?: Record<string, string>;
		challenge?: Challenge | null;
	} | null;

	let {
		mode,
		form = null,
		challenge: loadedChallenge = null,
		notice = ''
	}: {
		mode: 'login' | 'register';
		form?: AuthForm;
		challenge?: Challenge | null;
		notice?: string;
	} = $props();
	let registering = $derived(mode === 'register');
	let challenge = $derived(form?.challenge === undefined ? loadedChallenge : form.challenge);
	let title = $derived(
		challenge
			? registering
				? 'Verifikasi email'
				: 'Verifikasi dua langkah'
			: registering
				? 'Buat akun'
				: 'Masuk'
	);
	let passwordVisible = $state(false);
	let submitting = $state(false);
	const err = (field: string) => form?.errors?.[field];

	const inputClass =
		'w-full min-w-0 rounded-lg border border-forest-500/40 bg-white px-3.5 py-3 text-base text-ink-950 outline-none placeholder:text-ink-600 focus:border-forest-700 focus:ring-2 focus:ring-forest-500/30 aria-invalid:border-red-700';
	const linkClass =
		'font-semibold text-forest-700 underline decoration-forest-500/60 underline-offset-4 hover:text-ink-950 focus-visible:outline-forest-700';
</script>

<svelte:head>
	<title>{title} · Nuradata 360</title>
</svelte:head>

<div
	class="min-h-dvh bg-alabaster-50 text-ink-950 lg:grid lg:grid-cols-[minmax(0,0.92fr)_minmax(0,1.08fr)]"
>
	<aside
		class="auth-brand isolate flex flex-col overflow-hidden bg-ink-950 p-6 text-alabaster-50 sm:px-10 lg:min-h-dvh lg:p-12 xl:p-16"
	>
		<a href={resolve('/')} aria-label="Nuradata 360 — beranda" class="relative z-10 w-fit">
			<Logo />
		</a>
		<div class="relative hidden grow flex-col justify-center pt-8 lg:flex">
			<div class="relative mx-auto grid w-full max-w-[29rem] place-items-center">
				<div class="auth-orbits absolute inset-[8%] rounded-full" aria-hidden="true"></div>
				<Asset3D name="orbit" eager class="relative w-full max-w-[26rem]" />
			</div>
			<div class="relative mx-auto w-full max-w-[29rem] pb-3">
				<p
					class="max-w-[11ch] text-[clamp(2.7rem,4.5vw,4.7rem)] leading-[0.97] font-medium tracking-[-0.055em]"
				>
					Pahami apa yang sedang dibicarakan.
				</p>
				<p class="mt-5 max-w-[30ch] text-lg leading-relaxed text-alabaster-200/85">
					Pantau berita dan percakapan di media sosial dalam satu ruang kerja.
				</p>
			</div>
		</div>
	</aside>

	<div class="flex min-w-0 flex-col">
		<header class="mx-auto flex w-full max-w-[53rem] px-6 pt-5 sm:px-10 lg:pt-9">
			<a
				href={resolve('/')}
				class="group inline-flex min-h-10 items-center gap-2 rounded-sm text-sm font-semibold text-ink-700 hover:text-ink-950 focus-visible:outline-forest-700"
			>
				<ArrowLeft size={17} aria-hidden="true" />
				Kembali ke beranda
			</a>
		</header>

		<main class="mx-auto grid w-full max-w-lg grow content-center px-5 pt-6 pb-12 sm:px-8 lg:pt-8">
			<section
				class="rounded-2xl border border-forest-500/25 bg-white/75 px-6 py-7 shadow-[0_16px_55px_-34px_#3d4b4670] sm:px-9 sm:py-9"
				aria-labelledby="auth-title"
			>
				{#if challenge}
					<div
						class="mb-5 grid size-12 place-items-center rounded-xl bg-alabaster-100 text-forest-700"
					>
						<Mail size={23} aria-hidden="true" />
					</div>
				{/if}
				<h1
					id="auth-title"
					class="text-[2.6rem] leading-none font-semibold tracking-[-0.045em] sm:text-[3.1rem]"
				>
					{title}
				</h1>
				<p class="mt-3 leading-relaxed text-ink-600">
					{#if challenge}
						{#if challenge.sent}
							Masukkan kode 6 digit yang dikirim ke <strong
								class="font-semibold break-all text-ink-900"
							>
								{challenge.email}
							</strong>.
						{:else}
							Minta kode untuk <strong class="font-semibold break-all text-ink-900">
								{challenge.email}
							</strong>.
						{/if}
					{:else if registering}
						Gunakan email aktif untuk menerima kode verifikasi.
					{:else}
						Lanjutkan ke ruang kerja Nuradata 360.
					{/if}
				</p>

				{#if form?.message || form?.deliveryNotice || (notice && !challenge)}
					<p
						role={form?.message ? 'alert' : 'status'}
						class="mt-5 rounded-lg border px-3.5 py-3 text-sm {form?.message
							? 'border-red-200 bg-red-50 text-red-900'
							: 'border-forest-500/25 bg-alabaster-50 text-ink-800'}"
					>
						{form?.message || form?.deliveryNotice || notice}
					</p>
				{/if}

				<form
					class="mt-7 grid gap-5"
					method="post"
					use:enhance={() => {
						submitting = true;
						return async ({ result, update }) => {
							try {
								await update({ reset: result.type === 'success' });
							} finally {
								submitting = false;
							}
						};
					}}
				>
					{#if challenge}
						{#if challenge.sent}
							<div class="grid gap-2">
								<label class="text-sm font-semibold" for="code">Kode verifikasi</label>
								<input
									class="{inputClass} font-mono text-xl tracking-[0.32em]"
									id="code"
									name="code"
									type="text"
									inputmode="numeric"
									autocomplete="one-time-code"
									pattern={'[0-9]{6}'}
									maxlength="6"
									placeholder="000000"
									required
									aria-invalid={!!err('code')}
									aria-describedby={err('code') ? 'code-error' : undefined}
								/>
								{#if err('code')}<p id="code-error" role="alert" class="text-sm text-red-800">
										{err('code')}
									</p>{/if}
							</div>
						{/if}
					{:else}
						{#if registering}
							<div class="grid gap-2">
								<label class="text-sm font-semibold" for="name">Nama lengkap</label>
								<input
									class={inputClass}
									id="name"
									name="name"
									value={form?.name ?? ''}
									autocomplete="name"
									maxlength="255"
									required
									aria-invalid={!!err('name')}
									aria-describedby={err('name') ? 'name-error' : undefined}
								/>
								{#if err('name')}<p id="name-error" class="text-sm text-red-800">
										{err('name')}
									</p>{/if}
							</div>
						{/if}

						<div class="grid gap-2">
							<label class="text-sm font-semibold" for="email">Email</label>
							<input
								class={inputClass}
								id="email"
								name="email"
								type="email"
								value={form?.email ?? ''}
								autocomplete={registering ? 'email' : 'username'}
								maxlength="254"
								required
								aria-invalid={!!err('email')}
								aria-describedby={err('email') ? 'email-error' : undefined}
							/>
							{#if err('email')}<p id="email-error" class="text-sm text-red-800">
									{err('email')}
								</p>{/if}
						</div>

						<div class="grid gap-2">
							<label class="text-sm font-semibold" for="password">Kata sandi</label>
							<div class="relative">
								<input
									class="{inputClass} pr-13"
									id="password"
									name="password"
									type={passwordVisible ? 'text' : 'password'}
									autocomplete={registering ? 'new-password' : 'current-password'}
									minlength={registering ? 8 : undefined}
									required
									aria-invalid={!!err('password')}
									aria-describedby={err('password')
										? 'password-error'
										: registering
											? 'password-hint'
											: undefined}
								/>
								<button
									type="button"
									class="absolute inset-y-1 right-1 grid w-10 place-items-center rounded-md text-ink-600 hover:bg-alabaster-100 focus-visible:outline-forest-700"
									aria-controls="password"
									aria-label={passwordVisible ? 'Sembunyikan kata sandi' : 'Tampilkan kata sandi'}
									onclick={() => (passwordVisible = !passwordVisible)}
								>
									{#if passwordVisible}<EyeOff size={19} aria-hidden="true" />{:else}<Eye
											size={19}
											aria-hidden="true"
										/>{/if}
								</button>
							</div>
							{#if err('password')}
								<p id="password-error" class="text-sm text-red-800">{err('password')}</p>
							{:else if registering}
								<p id="password-hint" class="text-sm text-ink-600">Minimal 8 karakter.</p>
							{/if}
						</div>
					{/if}

					<button
						type="submit"
						name="operation"
						value={challenge ? (challenge.sent ? 'verify' : 'resend') : ''}
						disabled={submitting}
						class="flex min-h-12 items-center justify-center gap-2 rounded-lg bg-ink-950 px-4 py-3 font-semibold text-white hover:bg-forest-700 focus-visible:outline-forest-700 disabled:opacity-60"
					>
						{submitting
							? 'Memproses…'
							: challenge
								? challenge.sent
									? 'Verifikasi kode'
									: 'Kirim kode'
								: registering
									? 'Daftar dan kirim kode'
									: 'Lanjutkan'}
						<ArrowRight size={18} aria-hidden="true" />
					</button>

					{#if challenge}
						<div class="flex flex-wrap justify-between gap-x-4 gap-y-2 text-sm">
							<button
								type="submit"
								name="operation"
								value="cancel"
								formnovalidate
								disabled={submitting}
								class="min-h-10 {linkClass}"
							>
								{registering ? 'Lanjutkan lewat halaman masuk' : 'Kembali ke halaman masuk'}
							</button>
							{#if challenge.sent}
								<button
									type="submit"
									name="operation"
									value="resend"
									formnovalidate
									disabled={submitting}
									class="min-h-10 {linkClass}"
								>
									Kirim ulang kode
								</button>
							{/if}
						</div>
					{/if}
				</form>

				{#if !challenge}
					<p class="mt-6 border-t border-forest-500/20 pt-5 text-center text-sm text-ink-700">
						{#if registering}
							Sudah punya akun? <a class={linkClass} href={resolve('/login')}>Masuk</a>
						{:else}
							Belum punya akun? <a class={linkClass} href={resolve('/register')}>Daftar</a>
						{/if}
					</p>
				{/if}
			</section>

			{#if !registering && !challenge}
				<p class="mt-5 flex items-center justify-center gap-2 text-center text-sm text-ink-600">
					<ShieldCheck size={17} aria-hidden="true" />
					Masuk dengan kata sandi dan kode email.
				</p>
			{/if}
		</main>
	</div>
</div>

<style>
	.auth-brand {
		background-image:
			radial-gradient(ellipse at 52% 44%, #526b59 0%, transparent 58%),
			linear-gradient(155deg, #253b33, #15221f 73%);
	}

	.auth-orbits {
		border: 1px solid rgb(213 228 198 / 22%);
		box-shadow:
			0 0 0 2rem rgb(213 228 198 / 7%),
			0 0 0 4rem rgb(213 228 198 / 4%);
		background-image:
			linear-gradient(
				90deg,
				transparent calc(50% - 0.5px),
				rgb(213 228 198 / 15%) 50%,
				transparent calc(50% + 0.5px)
			),
			linear-gradient(
				transparent calc(50% - 0.5px),
				rgb(213 228 198 / 15%) 50%,
				transparent calc(50% + 0.5px)
			);
	}
</style>
