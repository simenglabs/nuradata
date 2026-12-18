<script lang="ts">
	import { enhance } from '$app/forms';
	import Flash from '#lib/components/admin/Flash.svelte';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();
	let showCreate = $state(false);
	let editing = $state<string | null>(null);
	let busy = $state<string | null>(null);
	let dirty = $state(false);

	const groups = $derived(
		Object.entries(
			data.menus.reduce<Record<string, typeof data.menus>>((acc, m) => {
				(acc[m.group || 'Menu'] ??= []).push(m);
				return acc;
			}, {})
		)
	);
	const canEditRole = (slug: string) => slug !== 'superadmin' || data.isSuperadmin;

	const input = 'nd-control h-10 w-full px-3 text-[14px]';

	const submitting =
		(key: string, confirmText?: string, after?: () => void) =>
		({ cancel }: { cancel: () => void }) => {
			if (confirmText && !confirm(confirmText)) return cancel();
			busy = key;
			return async ({
				result,
				update
			}: {
				result: { type: string };
				update: (o?: { reset?: boolean }) => Promise<void>;
			}) => {
				await update({ reset: false });
				busy = null;
				if (result.type === 'success') after?.();
			};
		};
</script>

<svelte:head><title>Role & akses — Nuradata 360</title></svelte:head>

<div class="flex flex-wrap items-end justify-between gap-4">
	<div>
		<p class="text-[12px] font-semibold tracking-[0.08em] text-muted uppercase">Administrasi</p>
		<h1 class="mt-1 text-[26px] font-bold tracking-[-0.01em] sm:text-[30px]">Role & akses</h1>
		<p class="mt-1 max-w-xl text-[14px] text-muted">
			Tentukan menu yang bisa dibuka setiap role. Perubahan berlaku pada permintaan berikutnya
			pengguna, dan juga dijaga di server data.
		</p>
	</div>
	<button class="nd-btn nd-btn-primary" type="button" onclick={() => (showCreate = !showCreate)}>
		{showCreate ? 'Tutup' : 'Tambah role'}
	</button>
</div>

<div class="mt-8">
	<Flash result={form} />
</div>

{#if showCreate}
	<form
		method="post"
		action="?/create"
		class="nd-panel mb-6 grid gap-4 p-5 sm:grid-cols-[1fr_1fr_auto] sm:items-end"
		use:enhance={submitting('create', undefined, () => (showCreate = false))}
	>
		<label class="grid gap-2">
			<span class="nd-label">Nama role</span>
			<input
				class={input}
				name="name"
				required
				maxlength="100"
				placeholder="mis. Analis"
				value={form && 'action' in form && form.action === 'create' ? (form.name ?? '') : ''}
			/>
		</label>
		<label class="grid gap-2">
			<span class="nd-label">Deskripsi</span>
			<input
				class={input}
				name="description"
				maxlength="300"
				placeholder="Opsional"
				value={form && 'action' in form && form.action === 'create' ? (form.description ?? '') : ''}
			/>
		</label>
		<button class="nd-btn nd-btn-primary" type="submit" disabled={busy === 'create'}>
			{busy === 'create' ? 'Membuat…' : 'Buat'}
		</button>
	</form>
{/if}

<!-- Daftar role -->
<div class="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
	{#each data.roles as r (r.id)}
		<div class="nd-panel p-5">
			{#if editing === r.id}
				<form
					method="post"
					action="?/update"
					class="grid gap-3"
					use:enhance={submitting('upd-' + r.id, undefined, () => (editing = null))}
				>
					<input type="hidden" name="id" value={r.id} />
					<input
						class={input}
						name="name"
						value={r.name}
						required
						maxlength="100"
						aria-label="Nama role"
					/>
					<input
						class={input}
						name="description"
						value={r.description}
						maxlength="300"
						placeholder="Deskripsi"
						aria-label="Deskripsi role"
					/>
					<div class="flex gap-1">
						<button class="nd-btn nd-btn-primary" disabled={busy === 'upd-' + r.id}>
							Simpan
						</button>
						<button type="button" class="nd-btn nd-btn-quiet" onclick={() => (editing = null)}>
							Batal
						</button>
					</div>
				</form>
			{:else}
				<div class="flex items-start justify-between gap-3">
					<div>
						<p class="text-[16px] font-semibold">{r.name}</p>
						<p class="font-mono text-[11.5px] text-muted">{r.slug}</p>
					</div>
					{#if r.system}
						<span
							class="rounded-full border border-line bg-raised px-2 py-0.5 text-[11px] font-medium text-muted"
						>
							Sistem
						</span>
					{/if}
				</div>
				<p class="mt-3 min-h-10 text-[13px] text-muted">{r.description || '—'}</p>
				<div class="mt-4 flex items-center justify-between text-[13px]">
					<span class="text-muted">
						{r.users === null ? '' : `${r.users} pengguna`}
						{#if r.slug === 'user'}<span class="text-muted"> · + akun tanpa role</span>{/if}
					</span>
					{#if canEditRole(r.slug)}
						<div class="flex gap-1">
							<button
								type="button"
								class="nd-btn nd-btn-quiet h-8 min-h-8 px-2.5"
								onclick={() => (editing = r.id)}
							>
								Ubah
							</button>
							{#if !r.system}
								<form
									method="post"
									action="?/delete"
									use:enhance={submitting(
										'del-' + r.id,
										`Hapus role ${r.name}?${r.users ? ` ${r.users} pengguna akan kembali ke role bawaan.` : ''}`
									)}
								>
									<input type="hidden" name="id" value={r.id} />
									<button
										class="nd-btn nd-btn-danger h-8 min-h-8 px-2.5"
										disabled={busy === 'del-' + r.id}
									>
										Hapus
									</button>
								</form>
							{/if}
						</div>
					{/if}
				</div>
			{/if}
		</div>
	{/each}
</div>

<!-- Matriks akses -->
<form
	method="post"
	action="?/savePermissions"
	class="mt-10"
	onchange={() => (dirty = true)}
	use:enhance={submitting('perms', undefined, () => (dirty = false))}
>
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<h2 class="text-[18px] font-semibold">Akses menu</h2>
			<p class="mt-1 text-[13px] text-muted">Super Admin selalu memiliki semua akses.</p>
		</div>
		<button class="nd-btn nd-btn-primary" type="submit" disabled={!dirty || busy === 'perms'}>
			{busy === 'perms' ? 'Menyimpan…' : 'Simpan akses'}
		</button>
	</div>

	<div class="nd-panel mt-4 overflow-x-auto">
		<table class="w-full min-w-[560px] text-[13.5px]">
			<thead class="border-b border-line bg-raised text-left text-[12px] font-medium text-muted">
				<tr>
					<th class="px-4 py-3 text-left">Menu</th>
					{#each data.roles as r (r.id)}
						<th class="px-4 py-3 text-center">{r.name}</th>
					{/each}
				</tr>
			</thead>
			<tbody>
				{#each groups as [group, items] (group)}
					<tr class="bg-surface">
						<th
							colspan={data.roles.length + 1}
							class="border-t border-line px-4 pt-4 pb-2 text-left text-[11px] font-semibold tracking-[0.08em] text-muted uppercase"
						>
							{group}
						</th>
					</tr>
					{#each items as m (m.id)}
						<tr class="border-t border-line">
							<td class="px-4 py-3">
								<p class="font-medium text-fg">{m.label}</p>
								<p class="font-mono text-[11.5px] text-muted">{m.key}</p>
							</td>
							{#each data.roles as r (r.id)}
								{@const sa = r.slug === 'superadmin'}
								<td class="px-4 py-3 text-center">
									<input
										type="checkbox"
										name="perm"
										value="{r.id}:{m.id}"
										checked={sa || r.menus.includes(m.id)}
										disabled={sa || !canEditRole(r.slug)}
										aria-label="{r.name}: {m.label}"
										class="size-4 accent-[var(--nd-primary)] disabled:opacity-60"
									/>
								</td>
							{/each}
						</tr>
					{/each}
				{/each}
			</tbody>
		</table>
	</div>
	{#if dirty}
		<p class="mt-3 text-[13px] text-warn">Ada perubahan yang belum disimpan.</p>
	{/if}
</form>
