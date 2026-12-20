# Tier Langganan Nuradata 360

Tier = role PocketBase. Pembayaran **manual lewat Telegram @drwww01** (tanpa payment gateway);
superadmin mengaktifkan paket dari menu **Admin → Langganan**.

Definisi tier di kode: `apps/web/src/lib/tiers.ts` (nama, harga, menu). Menu awal tiap role di-seed
oleh `apps/web/scripts/pocketbase/setup-rbac.mjs` (`TIER_MENUS`), lalu bisa diubah superadmin di
**Role & akses**.

## 1. Tier dan menu

| Menu (key)                              | Free (`user`) | Standard | Elite | Ultimate |
| --------------------------------------- | ------------- | -------- | ----- | -------- |
| Ringkasan (`dashboard`)                 | ✅            | ✅       | ✅    | ✅       |
| Berita (`dashboard.news`)               | 🔒            | ✅       | ✅    | ✅       |
| Media sosial (`dashboard.social`)       | 🔒            | ✅       | ✅    | ✅       |
| Keuangan (`dashboard.finance`)          | 🔒            | 🔒       | ✅    | ✅       |
| Detail emiten (`dashboard.emiten`)      | 🔒            | 🔒       | ✅    | ✅       |
| Entitas & emiten (`dashboard.entities`) | 🔒            | 🔒       | 🔒    | ✅       |
| Geospasial (`dashboard.geospatial`)     | 🔒            | 🔒       | 🔒    | ✅       |
| Asisten AI (`dashboard.chat`)           | 🔒            | 🔒       | 🔒    | ✅       |

Harga (masih usulan, ubah di `tiers.ts`): Standard Rp149.000, Elite Rp349.000, Ultimate
Rp799.000 per bulan.

- Menu terkunci tetap tampil di sidebar dengan gembok dan label tier minimum.
- Membuka menu terkunci → redirect ke `/app/upgrade?menu=<key>`. Endpoint data (`+server`) dan API
  Rust tetap menolak dengan 403.
- Role `superadmin` dan `admin` bukan tier: tidak kedaluwarsa dan tidak melihat menu terkunci.

## 2. Alur berlangganan (manual)

1. Pengguna daftar → otomatis **Free**.
2. Klik menu terkunci atau tombol **Upgrade** di topbar → `/app/upgrade`.
3. Klik **Pilih <paket> via Telegram** → chat ke @drwww01 dengan pesan berisi paket + email akun.
4. Admin mengirim instruksi pembayaran; pengguna mengirim bukti bayar di chat.
5. Superadmin membuka **Admin → Langganan**, isi email, tier, durasi (1/3/6/12 bulan) atau
   tanggal berakhir, nominal, catatan → **Aktifkan**.
   - Tier sama yang masih aktif → diperpanjang dari tanggal berakhirnya.
   - Tier berbeda → mulai hari ini.
   - Setiap aktivasi dicatat di collection `subscriptions` (riwayat pembayaran).
6. Saat `plan_until` lewat, akses otomatis turun ke Free (dicek di web **dan** API Rust).
   **Hentikan** di halaman Langganan menurunkan ke Free seketika.

## 3. Blokir akun

- **Admin → Pengguna → Blokir** (dengan alasan opsional). Bisa dilakukan superadmin dan pemegang
  menu `admin.users`, tidak bisa terhadap superadmin atau diri sendiri.
- Akun diblokir tidak bisa login maupun refresh token (`authRule: blocked = false` di PocketBase,
  berlaku juga untuk API Rust). Sesi yang sedang berjalan langsung diputus.

## 4. 1 akun = 1 perangkat + 1 IP (kecuali superadmin)

- Saat login, server membuat id sesi acak → cookie httpOnly `nd_sid`; record user menyimpan
  hash-nya + IP + user agent + waktu (`session_*`).
- Setiap request dibandingkan. Login di perangkat lain menimpa sesi → perangkat lama keluar dengan
  pesan. IP berubah → harus login ulang.
- **Admin → Pengguna** menampilkan perangkat & IP aktif, dan tombol **Paksa keluar**.
- Di belakang reverse proxy, set `ADDRESS_HEADER` (mis. `X-Forwarded-For`) dan `XFF_DEPTH` di
  server Node agar IP yang terbaca adalah IP pengguna, bukan IP proxy.

## 5. Hak akses admin

| Aksi                                  | Superadmin | Admin (`admin.users`) |
| ------------------------------------- | ---------- | --------------------- |
| Ubah role / tier                      | ✅         | ❌                    |
| Atur langganan                        | ✅         | ❌                    |
| Blokir / buka blokir, paksa keluar    | ✅         | ✅ (bukan superadmin) |
| Buat akun                             | ✅ (pilih role) | ✅ (hanya Free)  |
| Reset password                        | ✅         | ❌                    |

Dikunci juga di rule PocketBase: pengguna tidak bisa mengubah `role`, `plan_until`, `blocked`
miliknya sendiri; admin tidak bisa mengubah `role`/`plan_until` orang lain.

## 6. Menjalankan migrasi

```bash
cd apps/web
npm run pb:setup                                   # field, rule, role tier, menu Langganan
node scripts/pocketbase/setup-rbac.mjs --trial-existing=ultimate:30   # opsional, akun lama
```

⚠️ Role `user` lama (semua menu) diubah sekali menjadi **Free** (hanya Ringkasan). Tanpa
`--trial-existing`, akun lama langsung terkunci.
