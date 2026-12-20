<script lang="ts">
	import { enhance } from '$app/forms';
	import { resolve } from '$app/paths';
	import Flash from '#lib/components/admin/Flash.svelte';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();
	let showCreate = $state(false);
	let busy = $state<string | null>(null);

	const assignable = $derived(
		data.roles.filter((r) => data.isSuperadmin || r.slug !== 'superadmin')
	);
	const dateFmt = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium' });
	const formatCreated = (value: string | undefined) => {
		const timestamp = Date.parse((value ?? '').replace(' ', 'T'));
		return Number.isFinite(timestamp) ? dateFmt.format(timestamp) : '—';
	};
	const input = 'nd-control h-10 w-full px-3 text-[14px]';
	const select = 'nd-control h-9 px-2.5 text-[13px] disabled:opacity-50';

	const submitting =
		(key: string, confirmText?: string) =>
		({ cancel }: { cancel: () => void }) => {
			if (confirmText && !confirm(confirmText)) return cancel();
			busy = key;
			return async ({ update }: { update: (o?: { reset?: boolean }) => Promise<void> }) => {
				await update({ reset: false });
				busy = null;
			};
		};

	const pageQuery = (p: number) => {
		const parts = [data.q ? `q=${encodeURIComponent(data.q)}` : '', p > 1 ? `page=${p}` : ''];
		const qs = parts.filter(Boolean).join('&');
		return qs ? `?${qs}` : '';
	};
</script>

<svelte:head><title>Pengguna — Nuradata 360</title></svelte:head>

<div class="flex flex-wrap items-end justify-between gap-4">
	<div>
		<p class="text-[12px] font-semibold tracking-[0.08em] text-muted uppercase">Administrasi</p>
		<h1 class="mt-1 text-[26px] font-bold tracking-[-0.01em] sm:text-[30px]">Pengguna</h1>
		<p class="mt-1 text-[14px] text-muted">{data.totalItems} akun terdaftar.</p>
	</div>
	<button class="nd-btn nd-btn-primary" type="button" onclick={() => (showCreate = !showCreate)}>
		{showCreate ? 'Tutup' : 'Tambah pengguna'}
	</button>
</div>

<div class="mt-8">
	<Flash result={form} />
</div>

{#if showCreate}
	<form
		method="post"
		action="?/create"
		class="nd-panel mb-6 grid gap-4 p-5 sm:grid-cols-2 sm:items-end xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_minmax(0,200px)_auto]"
		use:enhance={submitting('create')}
	>
		<label class="grid min-w-0 gap-2">
			<span class="nd-label">Nama</span>
			<input
				class={input}
				name="name"
				autocomplete="off"
				value={form?.action === 'create' ? (form.name ?? '') : ''}
			/>
		</label>
		<label class="grid min-w-0 gap-2">
			<span class="nd-label">Email</span>
			<input
				class={input}
				name="email"
				type="email"
				required
				autocomplete="off"
				value={form?.action === 'create' && !form.ok ? (form.email ?? '') : ''}
			/>
		</label>
		<label class="grid min-w-0 gap-2">
			<span class="nd-label">Role</span>
			<select class="{select} h-10 w-full" name="role">
				<option value="">Pengguna (bawaan)</option>
				{#each assignable as r (r.id)}
					{#if r.slug !== 'user'}<option value={r.id}>{r.name}</option>{/if}
				{/each}
			</select>
		</label>
		<button class="nd-btn nd-btn-primary" type="submit" disabled={busy === 'create'}>
			{busy === 'create' ? 'Membuat…' : 'Buat'}
		</button>
		<p class="text-[13px] text-muted sm:col-span-4">
			Password sementara dibuat otomatis dan ditampilkan sekali setelah akun dibuat.
		</p>
	</form>
{/if}

<form method="get" class="mb-4 flex gap-3" data-sveltekit-reset="false">
	<input
		class="{input} max-w-sm"
		type="search"
		name="q"
		value={data.q}
		placeholder="Cari nama atau email…"
		aria-label="Cari pengguna"
	/>
	<button class="nd-btn nd-btn-secondary h-10" type="submit">Cari</button>
</form>

<div class="nd-panel overflow-x-auto">
	<table class="w-full min-w-[720px] text-left text-[13.5px]">
		<thead class="border-b border-line bg-raised text-left text-[12px] font-medium text-muted">
			<tr>
				<th class="px-4 py-3">Pengguna</th>
				<th class="px-4 py-3">Role</th>
				<th class="px-4 py-3">Status</th>
				<th class="px-4 py-3">Bergabung</th>
				<th class="px-4 py-3 text-right">Aksi</th>
			</tr>
		</thead>
		<tbody class="divide-y divide-line">
			{#each data.users as u (u.id)}
				{@const isMe = u.id === data.meId}
				{@const locked = isMe || (!data.isSuperadmin && u.roleSlug === 'superadmin')}
				<tr class="align-middle">
					<td class="px-4 py-3">
						<p class="font-medium text-fg">
							{u.name || '—'}
							{#if isMe}<span class="text-muted">(Anda)</span>{/if}
						</p>
						<p class="text-muted">{u.email}</p>
					</td>
					<td class="px-4 py-3">
						<form
							method="post"
							action="?/setRole"
							class="flex items-center gap-2"
							use:enhance={submitting('role-' + u.id)}
						>
							<input type="hidden" name="id" value={u.id} />
							<select
								class={select}
								name="role"
								aria-label="Role {u.email}"
								disabled={locked || busy === 'role-' + u.id}
								onchange={(e) => e.currentTarget.form?.requestSubmit()}
							>
								<option value="" selected={!u.roleId}>Pengguna (bawaan)</option>
								{#each data.roles as r (r.id)}
									{#if r.slug !== 'user' && (data.isSuperadmin || r.slug !== 'superadmin' || u.roleId === r.id)}
										<option value={r.id} selected={u.roleId === r.id}>{r.name}</option>
									{/if}
								{/each}
							</select>
							{#if busy === 'role-' + u.id}<span class="text-muted">…</span>{/if}
						</form>
					</td>
					<td class="px-4 py-3">
						<span class="inline-flex items-center gap-2">
							<span class="size-2 rounded-full {u.verified ? 'bg-pos' : 'bg-warn'}"></span>
							{u.verified ? 'Terverifikasi' : 'Belum verifikasi'}
						</span>
					</td>
					<td class="px-4 py-3 text-muted">{formatCreated(u.created)}</td>
					<td class="px-4 py-3">
						<div class="flex justify-end gap-1">
							{#if data.isSuperadmin && !isMe}
								<form
									method="post"
									action="?/resetPassword"
									use:enhance={submitting('reset-' + u.id, `Reset password ${u.email}?`)}
								>
									<input type="hidden" name="id" value={u.id} />
									<input type="hidden" name="email" value={u.email} />
									<button
										class="nd-btn nd-btn-quiet h-8 min-h-8 px-2.5"
										disabled={busy === 'reset-' + u.id}
									>
										Reset password
									</button>
								</form>
							{/if}
							{#if !locked}
								<form
									method="post"
									action="?/delete"
									use:enhance={submitting(
										'del-' + u.id,
										`Hapus akun ${u.email}? Tindakan ini tidak bisa dibatalkan.`
									)}
								>
									<input type="hidden" name="id" value={u.id} />
									<button
										class="nd-btn nd-btn-danger h-8 min-h-8 px-2.5"
										disabled={busy === 'del-' + u.id}
									>
										Hapus
									</button>
								</form>
							{/if}
						</div>
					</td>
				</tr>
			{:else}
				<tr>
					<td colspan="5" class="px-4 py-10 text-center text-muted">
						Tidak ada pengguna{data.q ? ` untuk “${data.q}”` : ''}.
					</td>
				</tr>
			{/each}
		</tbody>
	</table>
</div>

{#if data.totalPages > 1}
	<nav class="mt-6 flex items-center justify-between text-[13px]" aria-label="Halaman">
		<span class="text-muted">Halaman {data.page} dari {data.totalPages}</span>
		<div class="flex gap-1">
			<!-- eslint-disable svelte/no-navigation-without-resolve -- resolve() + query string -->
			{#if data.page > 1}<a
					class="nd-btn nd-btn-secondary"
					href={resolve('/app/admin/users') + pageQuery(data.page - 1)}
				>
					Sebelumnya
				</a>{/if}
			{#if data.page < data.totalPages}<a
					class="nd-btn nd-btn-secondary"
					href={resolve('/app/admin/users') + pageQuery(data.page + 1)}
				>
					Berikutnya
				</a>{/if}
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		</div>
	</nav>
{/if}
