<script lang="ts">
	import { resolve } from '$app/paths';
	import Check from '@lucide/svelte/icons/check';
	import Send from '@lucide/svelte/icons/send';
	import { TELEGRAM_ADMIN, TIERS } from '#lib/tiers.js';

	/** Sudah login → langsung ke halaman paket di aplikasi; belum → daftar dulu (akun Free). */
	let { loggedIn = false }: { loggedIn?: boolean } = $props();

	const POPULAR = 'elite';
	const split = (price: string) => {
		const [value, per] = price.split(' / ');
		return { value, per: per ? `/ ${per}` : '' };
	};
</script>

<ul class="pricing">
	{#each TIERS as t (t.slug)}
		{@const p = split(t.price)}
		{@const popular = t.slug === POPULAR}
		<li class="plan" class:popular>
			<div class="plan-head">
				<h3>{t.name}</h3>
				{#if popular}<span class="badge">Terpopuler</span>{/if}
			</div>
			<p class="tagline">{t.tagline}</p>
			<p class="price">
				<span class="value">{p.value}</span>
				{#if p.per}<span class="per">{p.per}</span>{/if}
			</p>
			<ul class="features">
				{#each t.features as f (f)}
					<li>
						<Check
							size={16}
							strokeWidth={2.2}
							class="mt-0.5 shrink-0 text-primary"
							aria-hidden="true"
						/>
						{f}
					</li>
				{/each}
			</ul>
			<a
				class="nd-btn {popular ? 'nd-btn-primary' : 'nd-btn-secondary'} plan-cta"
				href={loggedIn ? resolve('/app/upgrade') : resolve('/register')}
			>
				{t.slug === 'user'
					? 'Mulai gratis'
					: loggedIn
						? `Pilih ${t.name}`
						: `Daftar & pilih ${t.name}`}
			</a>
		</li>
	{/each}
</ul>

<p class="note">
	<Send size={16} strokeWidth={1.75} aria-hidden="true" />
	Daftar akun, lalu pilih paket di aplikasi atau hubungi
	<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- tautan eksternal -->
	<a href="https://t.me/{TELEGRAM_ADMIN}" target="_blank" rel="noopener noreferrer">
		@{TELEGRAM_ADMIN}
	</a> di Telegram dengan menyebutkan email akun Anda. Harga belum termasuk pajak.
</p>

<style>
	.pricing {
		display: grid;
		gap: 0.8rem;
		margin-top: clamp(1.5rem, 4vw, 3.5rem);
	}
	.plan {
		display: flex;
		flex-direction: column;
		min-width: 0;
		padding: 1.35rem;
		border: 1px solid var(--nd-line);
		border-radius: 0.95rem;
		background: var(--nd-surface);
	}
	.plan.popular {
		border-color: var(--nd-primary);
		box-shadow: 0 0 0 1px var(--nd-primary);
	}
	.plan-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
	}
	.plan h3 {
		font-size: 1.15rem;
		font-weight: 700;
	}
	.badge {
		border-radius: 0.45rem;
		background: var(--nd-primary);
		color: var(--nd-on-primary);
		padding: 0.15rem 0.5rem;
		font-size: 0.7rem;
		font-weight: 700;
	}
	.tagline {
		margin-top: 0.25rem;
		color: var(--nd-muted);
		font-size: 0.88rem;
	}
	.price {
		display: flex;
		align-items: baseline;
		gap: 0.35rem;
		margin-top: 1.1rem;
	}
	.value {
		font-size: 1.6rem;
		font-weight: 700;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
	}
	.per {
		color: var(--nd-muted);
		font-size: 0.85rem;
	}
	.features {
		flex: 1;
		display: grid;
		align-content: start;
		gap: 0.55rem;
		margin-top: 1.1rem;
		font-size: 0.9rem;
	}
	.features li {
		display: flex;
		gap: 0.5rem;
	}
	.plan-cta {
		margin-top: 1.4rem;
		width: 100%;
	}
	.note {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.4rem;
		margin-top: 1.25rem;
		color: var(--nd-muted);
		font-size: 0.88rem;
	}
	.note a {
		color: var(--nd-primary);
		font-weight: 650;
	}
	@media (min-width: 40rem) {
		.pricing {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (min-width: 64rem) {
		.pricing {
			grid-template-columns: repeat(4, minmax(0, 1fr));
		}
	}
</style>
