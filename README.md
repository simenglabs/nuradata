# ulas-360

Monorepo Turborepo:

| Path        | Stack                              | Port |
| ----------- | ---------------------------------- | ---- |
| `apps/web`  | SvelteKit + TypeScript + Tailwind  | 5173 |
| `apps/api`  | Rust (Axum + Tokio)                | 8080 |

## Prasyarat
- Node 24+, pnpm 11
- Rust stable (cargo)

## Perintah
```bash
pnpm install
pnpm dev        # jalankan web + api bersamaan
pnpm build      # vite build + cargo build --release
pnpm check      # svelte-check + cargo check
pnpm lint       # prettier/eslint + clippy/rustfmt
pnpm test       # cargo test
pnpm format
```

Jalankan satu app saja: `pnpm dev --filter @ulas-360/web` atau `--filter @ulas-360/api`.

## Autentikasi email

Pendaftaran dan login memakai kata sandi serta kode email sekali pakai dari PocketBase.
Kode berlaku hingga 10 menit. Akun baru ditandai terverifikasi setelah kode diterima dan dimasukkan.

1. Atur pengirim dan SMTP di PocketBase melalui **Settings → Mail settings**, lalu uji pengiriman email.
2. Jalankan `pnpm --filter @ulas-360/web pb:setup` untuk mengaktifkan OTP dan MFA di koleksi `users`. Perintah ini memakai `POCKETBASE_URL`, `POCKETBASE_EMAIL`, dan `POCKETBASE_PASSWORD` dari `.env` root.
3. Rilis web bersamaan dengan perubahan koleksi. Login versi sebelumnya belum menangani langkah MFA.

## Catatan
- Saat dev, request `/api/*` dari web di-proxy oleh Vite ke `http://localhost:8080` (bisa diubah lewat env `API_URL`).
- API membaca `PORT` (default 8080) dan `RUST_LOG`.
- Crate Rust dikelola lewat Cargo workspace di root (`Cargo.toml`), output build ada di `target/`.
- Crate baru: buat di `apps/` atau `packages/`, tambahkan ke `members` di `Cargo.toml`, dan beri `package.json` berisi script yang memanggil `cargo` supaya terdeteksi Turborepo.
