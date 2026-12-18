# NuraData360 — Spatial Intelligence Design System

> Enterprise media intelligence with spatial glass-inspired interfaces.

| Atribut | Nilai |
|---|---|
| Versi dokumen | 1.0 — proposal design system |
| Tanggal | 18 Desember 2026 |
| Produk | NuraData360 |
| Target | Web desktop-first, tablet, mobile, command center |
| Tema | Obsidian Glass (dark), Frosted Crystal (light), System |
| Audience | Product designer, frontend engineer, data visualization engineer, QA |
| Status | Design proposal; belum terhubung dengan production |

## 1. Ringkasan desain

NuraData360 adalah platform media intelligence yang menggabungkan berita daring, media sosial, data entitas, tren, dan pemantauan wilayah. Desain baru menggabungkan struktur Intelligence Command Center dengan pendekatan material kaca dan depth yang terinspirasi Apple visionOS dan Liquid Glass, tanpa menyalin interface atau aset Apple.

**Design principles:**

1. Data first: angka, grafik, dan informasi sumber menjadi fokus utama.
2. Glass is functional: material transparan menandai layer navigasi, kontrol, dan overlay.
3. Professional density: informasi cukup padat, tetapi tidak berdesakan.
4. Meaningful motion: animasi membantu orientasi, bukan dekorasi.
5. Dual theme parity: light/dark memiliki fungsi, konten, informasi, dan interaksi yang sama.
6. Evidence-first intelligence: data dan kesimpulan bisa ditelusuri sampai dokumen sumber.
7. Accessible by default: kontrol dapat digunakan dengan keyboard dan pembaca layar, dengan opsi pengurangan transparansi dan gerakan.

### 1.1 Masalah desain lama

| Temuan berdasarkan dua screenshot awal | Arah perbaikan |
|---|---|
| Seluruh panel hampir satu warna | Layer background, surface, dan glass yang berbeda |
| Judul terlalu besar dan font sangat tipis | Tipografi tegas; KPI lebih dominan daripada judul |
| Sidebar lebar dan navigasi hanya teks | Sidebar compact, ikon, collapse, focus state |
| Grafik berita/sosial kurang menonjol | Chart dengan label unit, legend, tooltip, dan drill-down |
| Grafik horizontal entitas tidak memiliki konteks | Ranking table, periode, sumber, volume relatif, detail entitas |
| Pencarian dan filter terpisah dari flow analisis | Global search dan filter bar yang konsisten |
| Identitas visual kurang khas | Spatial glass, aksen biru, dan palet semantik terkontrol |

### 1.2 Ruang kerja

| Workspace | Target pengguna | Fokus |
|---|---|---|
| Analytics | Analis, PR, komunikasi, manajemen | Overview, berita, sosial, entitas, tren |
| Intelligence | Researcher, analyst | Query, detail entitas, hubungan topik, bukti |
| Command Center | Operator, war room, manajemen | Situational awareness, map, peringatan, timeline |
| Administration | Admin | Pengguna, roles, settings, audit |

Command Center bukan pengganti dashboard utama. Pengguna memilih mode berdasarkan tugas. Tema dapat diubah pada seluruh workspace, termasuk command center.

## 2. Visual mockups

Aset PNG orisinal di folder `assets/`. Resolusi tiap gambar 1440 × 1000. Mockup menggambarkan arah visual, bukan screenshot aplikasi production atau prototipe interaktif. KPI dan beberapa entitas berasal dari screenshot pengguna; grafik historis merupakan ilustrasi, bukan dataset yang diukur. Peta command center adalah skema lokasi pulau, bukan batas geografis resmi atau heatmap aktual. Logo sementara mempertahankan arah merek NuraData360, bukan perubahan brand yang sudah disetujui.

### 2.1 Overview — Obsidian Glass / Dark

![Ringkasan NuraData360 dark mode](assets/overview-dark.png)

- Floating navigation dan global search bermaterial kaca.
- Surface kartu KPI dan grafik lebih solid untuk keterbacaan.
- Background obsidian dengan bias biru yang halus.
- Angka penting dapat dibaca tanpa efek glow.
- Grafik membedakan berita dan sosial. Contoh overlay memakai dua sumbu yang ditandai; implementasi default sebaiknya memakai small multiples atau toggle jika perbedaan skala membingungkan.

### 2.2 Overview — Frosted Crystal / Light

![Ringkasan NuraData360 light mode](assets/overview-light.png)

- Latar belakang biru-abu terang dengan glass putih.
- Aksen biru lebih gelap agar tetap terbaca.
- Konten dan data identik dengan dark mode.
- Border halus membedakan panel tanpa shadow berat.

### 2.3 Entity Intelligence — Dark

![Entitas dan emiten dark mode](assets/entities-dark.png)

### 2.4 Entity Intelligence — Light

![Entitas dan emiten light mode](assets/entities-light.png)

- Ranking berupa tabel, bukan dekorasi statistik berulang.
- Jumlah dokumen di sebelah kanan; bar relatif terhadap nilai maksimum di tabel.
- Detail entitas menyimpan konteks analisis. Data yang belum ada ditampilkan sebagai em dash dan alasan, bukan nol palsu.
- Detail panel dapat berkembang menjadi inspector drawer yang tetap mempertahankan konteks query.

### 2.5 Command Center — Dark

![Command center dark mode dengan peta skematik](assets/command-dark.png)

### 2.6 Command Center — Light

![Command center light mode dengan peta skematik](assets/command-light.png)

- Peta menjadi canvas utama; inspector berada di sebelah kanan.
- Floating tools, selection, timeline, dan zoom.
- Gunakan MapLibre/Mapbox dengan data geospasial berlisensi pada implementasi nyata. Jangan menggunakan peta skematik mockup sebagai aset production.
- Marker ilustratif pada gambar tidak merepresentasikan lokasi atau intensitas pemberitaan aktual.
- Situational overview saat mockup menggunakan angka global; saat seleksi wilayah, judul dan angka wajib berubah sesuai scope atau jelas ditandai global.

## 3. Design foundations

### 3.1 Material dan layering

Material kaca bukan dekorasi semua kartu. Prinsip Apple membedakan material interaktif yang mengambang dari lapisan konten. NuraData360 menerapkan prinsip serupa dengan komponen web yang berbeda secara visual dan teknis.

| Layer | Material | Elemen | Z-index usulan |
|---|---|---|---:|
| 0 | Canvas | Latar belakang, map basemap | 0 |
| 1 | Solid content | Chart, table, ArticleCard, KPI | 10 |
| 2 | Regular glass | Sidebar, filter bar, topbar | 30 |
| 3 | Clear / regular glass | Map control, popover, tooltip | 40 |
| 4 | Frosted inspector | Entity detail, filter drawer | 50 |
| 5 | Modal | Command palette, dialog | 60 |
| 6 | Notification | Toast dan status aksesibilitas | 70 |

Jangan menumpuk backdrop blur bersarang. Jangan memblur teks/charts dengan CSS filter pada parent. Blur hanya diterapkan pada background layer dengan `backdrop-filter`.

| Material | Dark | Light | Blur | Contoh |
|---|---|---|---|---|
| Solid surface | #121C2C | #FCFDFF | 0 | Data tables, charts |
| Elevated surface | #1B2A40 | #E9F0F9 | 0 | Hover, nested card, selected row |
| Regular glass | rgba(22,34,51,.73) | rgba(255,255,255,.75) | 20–24 px | Navigation dan filters |
| Clear glass | rgba(22,34,51,.30) | rgba(255,255,255,.40) | 8–14 px | Map controls bila kontras aman |
| Scrim | rgba(0,0,0,.48) | rgba(20,34,54,.28) | 0 | Modal backdrop |

Regular glass mempunyai fallback solid. Clear glass harus otomatis berganti ke regular/solid jika background tinggi kontras atau pengguna meminta reduced transparency. Jangan mengandalkan blur untuk kontras warna saja.

### 3.2 Color tokens

Gunakan **semantic tokens**, bukan nilai warna hard-coded pada komponen. Warna brand dan kategori data berbeda fungsi.

| Token | Dark | Light | Fungsi |
|---|---|---|---|
| canvas | #080F1B | #E9EFF7 | Background |
| surface | #121C2C | #FCFDFF | Data panel |
| surface-raised | #1B2A40 | #E9F0F9 | Control, hover |
| foreground | #F1F5FC | #15263F | Teks utama |
| muted | #A9B9CF | #50647D | Teks sekunder |
| border | #2D3C52 | #CBD8E7 | Pemisah dekoratif |
| control-border | #71839D | #71839D | Batas kontrol penting |
| primary | #83B8FF | #245DCB | Action, link, news series |
| on-primary | #080F1B | #FFFFFF | Label tombol primary |
| secondary | #BCA8FF | #7853C8 | Social series |
| positive | #46D1A0 | #087D59 | Sentimen positif |
| negative | #FF8C9C | #BD3249 | Sentimen negatif |
| neutral | #8898AE | #65778E | Sentimen netral |
| warning | #F8C66C | #965510 | Peringatan |
| focus | #A4CCFF | #245DCB | Ring focus |
| map-ocean | #080F1B | #E9EFF7 | Latar map |
| map-land | #1B2A40 | #D8E5F1 | Area daratan |
| chart-grid | #27384D | #D5DFEB | Grid chart |
| no-data | #6D7E93 | #71849A | Missing / unknown |

Warna yang digunakan di mockup merupakan usulan, bukan hasil audit WCAG akhir. Komposisi transparan harus diuji terhadap latar terburuk. Positif/negatif bukan satu-satunya isyarat visual: tambahkan label, simbol, atau pola.

### 3.3 Semantic chart colors

| Series | Dark | Light |
|---|---|---|
| Berita daring | #83B8FF | #245DCB |
| Media sosial | #BCA8FF | #7853C8 |
| Positive | #46D1A0 | #087D59 |
| Neutral | #8898AE | #65778E |
| Negative | #FF8C9C | #BD3249 |
| Unknown | #6D7E93 | #71849A |

- Gunakan warna series yang sama di seluruh chart dan filter.
- Social dapat memakai garis dashed selain warna; news solid.
- Jangan mengartikan biru sebagai positif atau merah sebagai seluruh social media.
- Map sequential scale 5 kelas (rendah–tinggi), missing data abu-abu/pattern, bukan kelas nol. Untuk perbandingan periode, gunakan domain skala tetap jika relevan.

### 3.4 Typography

Gunakan Inter (utama); Geist dapat menjadi alternatif satu keluarga yang konsisten. Font sistem sebagai fallback. Harga lisensi/font dan ketersediaan perlu diverifikasi jika memakai font lain.

| Role | Desktop | Mobile | Weight | Line height |
|---|---|---|---:|---:|
| Page title | 28–32 px | 24 px | 600–700 | 1.25 |
| Section title | 18–20 px | 18 px | 600 | 1.35 |
| Card title | 15–16 px | 15 px | 600 | 1.4 |
| KPI | 32–36 px | 28–32 px | 650–700 | 1.15 |
| Body | 14 px | 14 px | 400 | 1.5 |
| Table | 13–14 px | 13 px | 400–500 | 1.5 |
| Caption | 12 px | 12 px | 400–500 | 1.5 |
| Small metadata | 11–12 px | 12 px | 400 | 1.4 |

- Tabular numerals untuk angka KPI, persentase, ranking, tabel, tanggal.
- Bahasa Indonesia sebagai default, locale `id-ID`; angka 245.752 dan 18,9%.
- Waktu dan periode tampil dengan timezone yang dipilih (default Asia/Jakarta), selalu jelaskan unit.

### 3.5 Layout, spacing, radii, shadows

Base unit 4 px; spacing: 4, 8, 12, 16, 20, 24, 32, 40, 48 px.

| Elemen | Nilai |
|---|---|
| Desktop outer gutter | 16–24 px |
| Sidebar expanded | 224–248 px |
| Sidebar collapsed | 64–72 px |
| Topbar | 60–64 px |
| Content grid | 12 columns, 16 px gap |
| Card padding | 16–24 px |
| Card radius | 16 px |
| Floating panel radius | 20 px |
| Button radius | 9–12 px, pill untuk controls tertentu |
| Menu/dialog radius | 16–24 px |
| Table row | 40–48 px; compact 36–40 px |
| Standard button min | 36–40 px desktop; 44 px touch |
| Focus ring | 2 px + 2 px offset |
| Glass shadow dark | 0 12px 36px rgba(0,0,0,.24) |
| Glass shadow light | 0 12px 36px rgba(31,56,90,.12) |

### 3.6 Iconography

Lucide icons 18–20 px, stroke 1.75 px. Logo mengikuti brand guideline perusahaan ketika tersedia. Ikon aksi tanpa teks mempunyai accessible name dan tooltip. Gunakan satu keluarga ikon.

## 4. Theme switching

Pilihan user: **System / Light / Dark**. Tema mengubah tokens, map style, chart palette, browser color scheme, logo variant, kode QR/indikator yang perlu kontras, dan OS chrome. Tidak boleh reset filter, query, selected entity, scroll position, atau settings kepadatan. Status theme dipersistensikan per perangkat, opsional disinkronkan dengan profil pengguna.

### Behavior

1. Default `system`: ikuti preferensi OS.
2. Pengguna memilih light atau dark dari menu profile/topbar.
3. Update `html[data-theme]` atau class yang konsisten tanpa remount app.
4. Persistensi preferensi dan reaksi terhadap OS hanya saat mode system.
5. Hindari flash tema salah dengan inisialisasi sebelum paint atau server cookie; layout tetap hydration-safe.
6. Theme switch tidak mengulang fetching data; chart update theme dan map style tanpa kehilangan viewport.

Next.js dapat menggunakan `next-themes` dengan `attribute="data-theme"`, `defaultTheme="system"`, `enableSystem`, dan `disableTransitionOnChange`. Untuk SSR, ikuti guidance package yang dipakai dan uji hydration. Theme-specific rendering baru dilakukan setelah preferensi tersedia.

## 5. Frontend tokens dan CSS

Simpan tokens di `src/styles/tokens.css`. Mockup menerapkan efek kaca sebagai komposisi visual statis; snippet berikut merupakan spesifikasi CSS untuk implementasi produksi.

```css
:root,
html[data-theme="light"] {
  color-scheme: light;
  --canvas: #e9eff7;
  --surface: #fcfdff;
  --surface-raised: #e9f0f9;
  --foreground: #15263f;
  --muted: #50647d;
  --border: #cbd8e7;
  --control-border: #71839d;
  --primary: #245dcb;
  --on-primary: #ffffff;
  --secondary: #7853c8;
  --positive: #087d59;
  --negative: #bd3249;
  --neutral: #65778e;
  --warning: #965510;
  --focus: #245dcb;
  --chart-grid: #d5dfeb;
  --glass: rgb(255 255 255 / 75%);
  --glass-clear: rgb(255 255 255 / 40%);
  --glass-edge: rgb(255 255 255 / 70%);
  --glass-shadow: 0 12px 36px rgb(31 56 90 / 12%);
  --ambient: rgb(93 145 211 / 18%);
}
html[data-theme="dark"] {
  color-scheme: dark;
  --canvas: #080f1b;
  --surface: #121c2c;
  --surface-raised: #1b2a40;
  --foreground: #f1f5fc;
  --muted: #a9b9cf;
  --border: #2d3c52;
  --control-border: #71839d;
  --primary: #83b8ff;
  --on-primary: #080f1b;
  --secondary: #bca8ff;
  --positive: #46d1a0;
  --negative: #ff8c9c;
  --neutral: #8898ae;
  --warning: #f8c66c;
  --focus: #a4ccff;
  --chart-grid: #27384d;
  --glass: rgb(22 34 51 / 73%);
  --glass-clear: rgb(22 34 51 / 30%);
  --glass-edge: rgb(255 255 255 / 13%);
  --glass-shadow: 0 12px 36px rgb(0 0 0 / 24%);
  --ambient: rgb(67 125 194 / 19%);
}
:root {
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 20px;
  --space-6: 24px;
  --radius-control: 10px;
  --radius-card: 16px;
  --radius-glass: 20px;
  --blur-regular: 24px;
  --blur-clear: 12px;
  --motion-fast: 150ms;
  --motion-normal: 220ms;
  --motion-ease: cubic-bezier(.2,.8,.2,1);
}
body {
  color: var(--foreground);
  background: radial-gradient(ellipse at 85% 0%,var(--ambient),transparent 55%),var(--canvas);
  font-family: Inter, ui-sans-serif, system-ui, sans-serif;
}
.data-panel {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-card);
  padding: var(--space-5);
}
.glass-panel {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-glass);
  box-shadow: inset 0 1px 0 var(--glass-edge),var(--glass-shadow);
}
@supports ((backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px))) {
  .glass-panel {
    background: var(--glass);
    backdrop-filter: blur(var(--blur-regular)) saturate(140%);
    -webkit-backdrop-filter: blur(var(--blur-regular)) saturate(140%);
  }
  .glass-panel[data-material="clear"] {
    background: var(--glass-clear);
    backdrop-filter: blur(var(--blur-clear)) saturate(140%);
    -webkit-backdrop-filter: blur(var(--blur-clear)) saturate(140%);
  }
}
.control { border: 1px solid var(--control-border); border-radius: var(--radius-control); }
.primary-action { background: var(--primary); color: var(--on-primary); }
.numeric { font-variant-numeric: tabular-nums; }
:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
html[data-transparency="reduced"] .glass-panel,
html[data-transparency="reduced"] .glass-panel[data-material="clear"] {
  background: var(--surface);
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
}
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }
}
@media (prefers-reduced-transparency: reduce) {
  .glass-panel, .glass-panel[data-material="clear"] {
    background: var(--surface);
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
  }
}
```

`prefers-reduced-transparency` tidak diasumsikan tersedia di semua browser; sediakan toggle manual. Gunakan CSS support detection dan test platform target. Jangan animasikan blur di atas live map.

## 6. Responsive shell dan navigation

| Viewport | Layout |
|---|---|
| >= 1536 px | Sidebar expanded; 4 KPI; chart 8/4; inspector opsional kanan |
| 1280–1535 | 4 KPI, chart 7/5; sidebar expanded/collapse |
| 1024–1279 | Sidebar compact, 2–4 KPI; layout chart sesuai ruang |
| 768–1023 | Drawer/collapsed sidebar, 2 KPI, charts stack |
| < 768 | Header compact, menu drawer, 1–2 KPI, chart/inspector full-width |
| Command display | Fullscreen canvas, kontrol presentasi, scalable labels |

Pada ponsel, tabel panjang harus mendukung scroll horizontal dengan label kolom tetap, atau tampilan list card dengan data penting. Hindari menyembunyikan fitur tanpa alternatif. Modal detail berubah menjadi full-screen sheet pada mobile.

### Navigation structure (usulan route)

| Route | Judul | Prioritas |
|---|---|---|
| /overview | Ringkasan | P0 |
| /news | Berita daring | P0 |
| /social | Media sosial | P0 |
| /entities | Entitas & emiten | P0 |
| /topics | Tren & topik | P1 |
| /geo | Geospatial Intelligence | P1 |
| /command | Command Center | P1 |
| /alerts | Peringatan | P1 |
| /reports | Laporan | P1 |
| /settings | Pengaturan | P0 |
| /admin/users | Pengguna | P0 |
| /admin/roles | Role & akses | P0 |

Route merupakan proposal, sesuaikan route yang sudah ada. Sembunyikan navigasi yang tidak authorized berdasarkan RBAC; backend wajib tetap mengotorisasi setiap akses. Menu yang belum dikembangkan jangan menjadi tombol mati; gunakan status disabled yang jelas atau sembunyikan.

## 7. Screen specification

### 7.1 Ringkasan

1. Topbar: global search, theme menu, notifications, profile.
2. Header: judul, periode, export.
3. Filter: range 7/30/90 hari dan custom date, source, sentiment, keyword. Tampilkan chips filter aktif + reset.
4. KPI: artikel, sosial, persentase negatif berita/sosial; masing-masing definisi, denominators, timestamp, delta bila tersedia.
5. Volume chart: time series dengan data gap yang benar; nilai exact pada tooltip. Default small multiples dengan unit jelas, overlay dua sumbu opsional.
6. Sentiment breakdown: donut atau stacked bar + persentase dan counts. Unknown harus terpisah bila tersedia.
7. Top entities: rank, count, share/relative bar, klik ke inspector.
8. Insight: jika NLP/alert service tersedia, tampilkan sinyal dan evidence link; jangan menghasilkan klaim tanpa sumber.
9. Empty and partial state: jika tidak ada data media sosial, jangan menyembunyikan chart berita.

### 7.2 Berita daring

- Header dengan total dokumen hasil filter.
- Search/advanced query, source, kategori, rentang waktu, sentimen, bahasa, wilayah.
- Histogram harian dan sentiment strip.
- List/table view: judul, sumber, waktu publikasi, sentimen, relevansi, bahasa.
- ArticleDrawer: headline, metadata, ringkasan, entitas, topik, link asli, confidence bila tersedia.
- Pagination/cursor yang stabil; gunakan URL filter. Jika query berubah reset cursor.
- Klik chart bucket untuk menambahkan rentang filter yang terlihat.
- Artikel duplikat dapat digabung berdasarkan kebijakan dedup yang terdokumentasi; state jumlah artikel asli vs unik harus jelas.

### 7.3 Media sosial

- Kanal yang tersedia (X, TikTok, Instagram, YouTube, Threads sesuai ingestion sebenarnya).
- KPI: post count, author count, engagement bila terukur; jangan menganggap reach sama dengan jumlah followers.
- Channel breakdown, sentiment over time, top hashtags, top authors.
- Feed: post excerpt, platform, published at, engagement metric, link sumber.
- Privacy: batasi PII, gunakan role-based controls dan redaction sesuai kebijakan organisasi.
- Klik channel menyaring panel lain; reset dengan filter chip.

### 7.4 Entitas dan emiten

- Tabs: Tokoh, Organisasi, Wilayah, Emiten; tambahkan tipe lain bila reliable.
- Kartu jumlah dokumen/entitas unik dan coverage periode.
- Ranking table: rank, canonical entity, alias jika perlu, jumlah dokumen unik, change, sentimen entity-level (bila tersedia), share of mentions.
- Sort/filter/query; tampilkan denominator dan cakupan setiap KPI.
- Detail inspector: canonical name, tipe, aliases, timeline, related entities, evidence article, source breakdown.
- Sentimen artikel tidak otomatis berarti sentimen terhadap entitas. Simpan dan label kedua metrik secara terpisah.
- Emiten: ticker, bursa, issuer legal name; hindari bucket ticker generik tanpa disambiguasi.

**Perbaikan data yang teramati pada screenshot:** Donald Trump/Trump, Gibran/Gibran Rakabuming Raka, Polri/Polisi/kepolisian berpotensi alias atau konteks semantik yang berbeda. Konsumen dan penyidik terlihat sebagai istilah umum. Lakukan NER type filtering dan entity resolution dengan ID kanonis, review ambiguity dan dedup per dokumen sebelum menghitung ulang. Dilarang menjumlahkan mention alias tanpa mengetahui overlap dokumen.

### 7.5 Tren dan topik

- Top rising topics: absolute volume + perubahan terhadap baseline yang jelas.
- Topic timeline; sentiment mix; keywords terkait; sumber.
- Grouped topic cards, topic rank, active period; drilling sampai dokumen.
- Jangan memberi label trending jika baseline tidak cukup. Jelaskan anomaly threshold dan sample size.
- Word cloud hanya secondary exploration, bukan pengganti ranking yang presisi.

### 7.6 Geospatial Intelligence

- Canvas map dengan style light/dark yang matching.
- Layer selector (volume, sentiment, trend, source) dan legenda.
- Gunakan MapLibre GL JS atau Mapbox GL sesuai kebutuhan/lisensi.
- Data polygon provinsi/kabupaten dan titik hanya dari dataset berlisensi dan tervalidasi; gunakan ID wilayah konsisten dan versioning batas geografis.
- Tooltips: wilayah, time window, value, sample count, missing-data state.
- Jangan menyamakan lokasi sumber media, lokasi penulis, dan lokasi kejadian yang diekstrak dari teks. Bedakan field geo type.
- Zoom, fit bounds, layer toggle, filter by region, spatial search.
- Map keyboard controls dan alternatif tabel wilayah untuk aksesibilitas.
- Jangan menampilkan lokasi sensitif di level individu tanpa kebijakan privasi yang memadai.

### 7.7 Command Center

Mode penuh untuk pemantauan dan presentasi. Map adalah canvas utama dalam desktop; data tables dan chart tetap solid.

- Top-left: identitas workspace + status data.
- Floating toolbar: time range, layer, keyword, map presets, theme.
- Main map: heatmap/choropleth ketika data ada, legend dan geo source.
- Right inspector: KPI wilayah atau global, latest alerts, selected event, evidence.
- Bottom timeline: scrubber / time range dan playback jika didukung.
- Interaksi: pause, resume, clear selection, exit fullscreen; autoplay tidak mengganggu keyboard focus atau mengubah filter tanpa pemberitahuan.
- Alert color digunakan hanya jika rule terpicu. Severity informative, warning, critical harus disertai teks dan alasan.
- Tampilkan status koneksi: live (hanya jika subscription aktif), last updated, delayed, offline, paused, error. Gunakan waktu data aktual, bukan waktu render.
- Di layar besar, opsional rotate views untuk overview/geo/alerts; tidak wajib dan dapat dihentikan.
- Saat data wilayah belum tersedia, map menunjukkan no-data, tidak mengarang hotspot.

### 7.8 Alerts

- List peringatan + status open/acknowledged/resolved.
- Detail: rule, waktu kejadian, baseline, threshold, evidence, source.
- Operator dapat acknowledge dan membuka analisis dengan permission yang benar.
- Notification toast tidak boleh menggantikan daftar alert.

### 7.9 Reports dan Administration

- Report builder: time range, scope, chart selection, preview, export sesuai role.
- Export PDF/CSV/XLSX hanya fitur yang didukung. Output membawa timestamp, timezone, filter, sumber dan data freshness; pastikan readable saat dicetak.
- Admin: user table, role permission matrix, status, create/edit dialog, audit event, confirm destructive action.
- Admin tidak membutuhkan dekorasi glass berlebihan; prioritaskan density, form validation, dan clarity.

## 8. Component inventory dan behavior

| Komponen | Material | State dan aturan |
|---|---|---|
| AppShell | Canvas | Responsive; preserve workspace |
| GlassSidebar | Regular | Expanded, collapsed, active, focus; RBAC |
| GlassTopbar | Regular | Sticky; search, theme, profile |
| CommandPalette | Regular | Cmd/Ctrl+K, Esc, keyboard navigation, results/no results |
| ThemeSelector | Regular | System/light/dark, accessible labels |
| FilterBar | Regular | Draft/applied, active chips, reset, apply jika query mahal |
| FilterChip | Solid | Removable, accessible label |
| PrimaryButton | Solid | Default, hover, pressed, focus, loading, disabled |
| IconButton | Solid/clear | Tooltip, name, touch target |
| KPICard | Solid | Value, unit, period, delta when valid, loading, error |
| ChartPanel | Solid | Legend, tooltip, drill-down, table alternative |
| SentimentBar | Solid | Counts, percentage, denominator, unknown |
| RankingTable | Solid | Sort, pagination, row focus, stable keys |
| StatusBadge | Solid | Text + color/icon; not color alone |
| ArticleCard | Solid | Snippet, source, date, tags, original link |
| EntityInspector | Regular outer / solid inner | Open, pinned, close, drill-down |
| GeoCanvas | Canvas | Loading/no-data/error, layer, viewport, legend |
| MapControls | Clear / regular | Zoom, fit bounds, layer toggles |
| AlertItem | Solid | Severity, time, evidence, status |
| TimelineScrubber | Regular | Keyboard step, range labels, pause |
| Modal/Dialog | Regular/solid | Focus trap & restore, scrim, Esc |
| Toast | Regular/solid | Polite notification, dismiss, no blocking |
| DataSkeleton | Solid | Fixed height; reduce-motion support |
| EmptyState | Solid | Explain no results and reset actions |
| ErrorState | Solid | Retry, partial-data indication, no fabricated zeros |

### 8.1 Interaction details

- Hover: slight surface change; avoid shifting layout.
- Focus: 2 px visible ring with contrast.
- Pressed: subtle scale 0.98 only for small buttons and with reduced-motion alternative.
- Loading: skeletons match content size, use aria-busy and text status.
- Empty: explain scope and whether filters cause no data.
- Error: show retry and last successful load if available; stale label is visible.
- Destructive action: explicit label, confirmation, permission check, undo where practical.
- Filter changes: preserve scroll and previous data during refresh where possible; mark stale/updating and avoid mixing different filter scopes.
- Drill-down: propagate date range/source/sentiment and selected entity via URL, preserve back navigation.
- Tooltips: keyboard-accessible, not exclusive source for essential information.

## 9. Data visualization specification

| Data task | Default chart | Alternatives |
|---|---|---|
| Daily volume | Line / area | Small multiples |
| Sentiment mix | 100% stacked bar | Donut with counts |
| Entities ranking | Horizontal bar in table | Bar chart |
| Topics | Ranked list / bar | Treemap, clustering |
| Source comparison | Grouped bar | Table |
| Sentiment over time | Stacked bar/line | Small multiples |
| Regional distribution | Choropleth | Region table |
| Geo event density | Heatmap where valid | Aggregated cluster |
| Entity co-occurrence | Network | Matrix/table |
| Alerts over time | Timeline | Histogram |

Rules:

- No decorative 3D charts. No chart with missing labels or units.
- Zero baseline untuk bar chart; line chart dapat memakai domain layak dan dilabeli.
- Avoid double-axis by default; jika overlay dipakai, label dua sumbu, styles dan unit dengan jelas.
- Gap atau missing value tidak boleh dihubungkan seolah angka valid. Zero adalah angka aktual, null adalah data tidak tersedia.
- Sentiment denominator = classified population, tampilkan unknown/coverage jika relevant; definisi konsisten.
- Percent, count, rank, growth diberi format berbeda. Perubahan persen vs titik persentase tidak boleh tertukar.
- Hover/click membawa pengguna ke subset sumber; implementasi keyboard diberi alternatif accessible table.
- For multi-series, legend dapat toggle dengan accessible labels dan state.
- Chart besar gunakan downsampling/aggregation yang terdokumentasi, bukan angka acak.
- Date/time bucket ditentukan timezone yang dipilih, termasuk start/end inclusive/exclusive.
- Chart theme dibuat dari semantic tokens dan update tanpa refetch.

### 9.1 Model agregasi contoh

```ts
export type Sentiment = 'positive' | 'neutral' | 'negative' | 'unknown';
export interface OverviewQuery {
  from: string; // ISO time
  to: string;   // exclusive upper bound
  timezone: string;
  sources?: string[];
  sentiments?: Sentiment[];
  keyword?: string;
  entityIds?: string[];
  regionIds?: string[];
}
export interface DataMeta {
  queryId: string;
  updatedAt: string;
  partial: boolean;
  sourceCoverage: string[];
  notes?: string[];
}
export interface Metric {
  value: number | null;
  unit: 'count' | 'percent';
  denominator?: number;
  previousValue?: number | null;
}
```

Contoh kontrak untuk pemetaan UI; bukan kontrak API existing. API harus mengembalikan metadata freshness, scope, unit, denominator, dan null jika tidak tersedia.

### 9.2 Catatan data awal dari screenshot

| Field | Snapshot ringkasan |
|---|---:|
| Artikel berita | 245.752 |
| Percakapan sosial | 8.929 |
| Berita negatif | 18,9% |
| Sosial negatif | 13,2% |
| News sentiment | Pos 17,5%; netral 63,6%; neg 18,9% |
| Social sentiment | Pos 6,8%; netral 80%; neg 13,2% |
| Dokumen halaman entitas | 254.685 |

Ringkasan artikel + percakapan = 254.681; halaman entitas tercatat 254.685. Selisih 4 tidak direkonsiliasi tanpa data API, dan mungkin berasal dari perbedaan query/cohort/freshness. Jangan memaksa angka cocok. Jumlah sentimen berita pada screenshot (42.982 + 156.343 + 46.420 = 245.745) juga tidak persis sama dengan total 245.752. UI harus memaparkan coverage/missing data, bukan diam-diam menyajikan hasil penjumlahan rekaan. Semua angka pada mockup dicatat sesuai sumber snapshot.

## 10. Motion, feedback, dan performance

| Interaksi | Durasi |
|---|---|
| Hover/focus feedback | 100–150 ms |
| Theme swap | Instan atau max 150 ms, hindari flash |
| Drawer open/close | 180–260 ms |
| Modal enter/exit | 180–240 ms |
| Chart transition | 180–300 ms; disable saat update cepat |
| Sidebar collapse | 180–240 ms |
| Timeline playback | Bergantung data; pause tersedia |

- Prioritaskan transform/opacity; jangan animasikan blur, box-shadow besar, atau layout kompleks.
- Backdrop blur terbatas pada panel yang benar-benar dibutuhkan.
- Lazy import chart/map; pause animasi jika tab hidden/offscreen.
- Gunakan virtualized table/feed untuk data panjang.
- Debounce text query sekitar 250–400 ms; gunakan cancellation, query keys, dan stale handling.
- Untuk Elasticsearch existing, pagination besar menggunakan cursor/API sesuai implementasi backend; jangan fetch seluruh dokumen ke client.
- Cache query berdasarkan filter dan tenant; perubahan theme tidak memicu fetch.
- Live updates di-batch agar tidak menyebabkan layout shift dan chart re-render setiap event.
- Perf budget awal: LCP <= 2,5 s, INP <= 200 ms, CLS <= 0,1 pada p75 pengguna dengan pengukuran real; tetapkan baseline internal dan uji perangkat target, bukan klaim hasil tercapai.
- Uji minimal Safari macOS, Chrome, Edge, Firefox; gunakan solid fallback saat blur tak tersedia atau perangkat lambat.

## 11. Accessibility requirements

Target WCAG 2.2 AA. Belum ada hasil audit desain atau UI production.

- Teks biasa minimal 4,5:1; teks besar minimal 3:1; visual kontrol yang diperlukan dan state minimal 3:1 terhadap warna bersebelahan.
- Ukur warna final setelah alpha compositing. Uji overlay di atas area peta/gradient paling terang dan gelap.
- Semua operasi utama keyboard-accessible, focus terlihat, dan focus tidak tertutup sticky header.
- Link dan status bukan hanya warna. Aria label untuk icon buttons, role/status untuk loading, notification dan error.
- Charts memiliki descriptive title, summary dan data-table alternative.
- Map dengan bantuan keyboard dan alternatif tabel.
- Zoom 200%, text reflow, responsive mobile, screen reader test.
- Modal: fokus dikelola dan dikembalikan saat ditutup.
- Manual toggle reduce transparency dan system preference bila didukung; mode high contrast bila diperlukan.
- Respect prefers-reduced-motion; efek hover tidak esensial.
- Touch target usulan 44 × 44 CSS px dan spacing aman.
- Gunakan toast nonblocking, tidak menghilangkan informasi penting satu-satunya hanya melalui toast.

## 12. Frontend architecture usulan

| Concern | Pilihan |
|---|---|
| App shell | Next.js (App Router) |
| Language | TypeScript |
| Styling | Tailwind CSS + semantic CSS variables |
| UI primitives | shadcn/ui + Radix patterns |
| Theme | next-themes atau provider internal |
| Icon | Lucide |
| Query/cache | TanStack Query |
| Tables | TanStack Table + virtualization bila perlu |
| Charts | Apache ECharts (primary) |
| Map | MapLibre GL JS atau Mapbox GL |
| Relationship network | Sigma.js (opsional) |
| Motion | CSS transitions; Framer Motion hanya saat perlu |
| Component review | Storybook opsional |
| Automated QA | Playwright + axe-core |

Jaga existing API dan auth. Tidak mewajibkan migrasi stack jika proyek sudah berbeda. Pilih map provider berdasarkan lisensi, attribution, cost, tile hosting, dan privacy. Tidak ada integrasi provider pada mockup.

```text
src/
  app/
    (workspace)/
      overview/
      news/
      social/
      entities/
      topics/
      geo/
      command/
      alerts/
      reports/
    (admin)/
      users/
      roles/
  components/
    shell/
    glass/
    ui/
    filters/
    charts/
    tables/
    maps/
    intelligence/
    feedback/
  lib/
    api/
    chart-theme/
    query-keys/
    formatting/
    permissions/
  providers/
    theme-provider.tsx
    query-provider.tsx
  styles/
    tokens.css
    globals.css
  types/
    analytics.ts
  tests/
    e2e/
    a11y/
```

### Chart theme integration

Buat adapter yang membaca palette dari computed styles, lalu mapping color, text, grid, axis, tooltip background, dan series. ECharts instance harus update options/theme safely saat tema berubah; jika perlu dispose/init, preserve chart interaction state. Map style perubahan tema harus preserve camera dan source/layer custom, dengan reattachment setelah style ready.

## 13. QA checklist dan acceptance criteria

### P0 — Design foundation

- [ ] Tema System/Light/Dark berlaku di semua route yang sudah ada.
- [ ] Pilihan tema persist setelah refresh; fallback OS benar.
- [ ] Tidak ada hydration mismatch atau theme flash terlihat pada initial load.
- [ ] Sidebar/topbar/filter menggunakan material glass; kartu data solid dan kontras.
- [ ] Reduced transparency dan reduced motion berjalan.
- [ ] Layout 1440/1280/1024/768/390 px tanpa clipping atau accidental overflow.
- [ ] Typographic scale, spacing, icon, radius, warna menggunakan shared tokens.
- [ ] Toolbar, menu, filter, dan dialog bisa dioperasikan keyboard.

### P0 — Existing screens

- [ ] Ringkasan: KPI, volume, sentiment, dan entitas memakai query scope sama.
- [ ] Berita/sosial: article list, filters, detail, export sesuai izin.
- [ ] Entitas: ranking, tipe/alias, canonical resolution, drill-down sumber.
- [ ] Numeric format id-ID, timezone, units, denominator benar.
- [ ] Loading, empty, error, stale, partial dan missing data diuji.
- [ ] Tidak ada synthetic metrics yang tampil sebagai fakta.
- [ ] Selected filters tetap ada saat theme switch dan back navigation.

### P1 — Command Center

- [ ] Peta basemap asli dengan attribution dan lisensi.
- [ ] Batas wilayah, geo type, legends, source, data freshness terverifikasi.
- [ ] Mode fullscreen, pause, exit, zoom, layer filter, inspector.
- [ ] Heatmap/choropleth dan tabel wilayah konsisten; missing data beda dengan nol.
- [ ] Style switch mempertahankan map viewport dan selection.
- [ ] Alerts menyertakan threshold, baseline dan bukti.
- [ ] Live status hanya muncul ketika transport benar-benar aktif.

### Cross-cutting

- [ ] Uji kontras WCAG AA di kedua tema, termasuk overlay pada map.
- [ ] Screenshot regression untuk light/dark per viewport.
- [ ] Keyboard-only, screen reader, zoom 200%, touch target.
- [ ] Lighthouse/real measurement sebagai perf baseline; no unsupported claims.
- [ ] RBAC, tenant isolation, URL query validation dan access control diuji oleh tim.
- [ ] Tidak ada external asset tanpa izin/attribution.
- [ ] Review oleh analis dengan task nyata: cari berita, bandingkan periode, detail entitas dan buka bukti.

## 14. Roadmap implementasi

| Tahap | Deliverable | Prioritas |
|---|---|---|
| 1. Foundation | Token CSS, theme, shell, nav, basic controls | P0 |
| 2. Redesign overview | KPI, filters, chart, sentiment, top entities | P0 |
| 3. Existing analysis | News, social, entities, data states, responsive | P0 |
| 4. Data quality | Denominator, canonical entity, time window, evidence | P0 |
| 5. Advanced intelligence | Trends, detail inspector, map layers | P1 |
| 6. Command Center | Map/fullscreen, timeline, alerts, status connection | P1 |
| 7. Hardening | A11y, performance, theme regressions, UAT | P0/P1 |

Jangan mengalokasikan waktu pengerjaan tanpa meninjau codebase/product backlog. Mockup adalah arah desain; implementasi perlu disesuaikan dengan existing backend dan feature availability.

## 15. Reference library

Referensi eksternal merupakan bahan inspirasi dan dokumentasi, bukan aset yang dimiliki NuraData360. Tidak ada screenshot proprietary yang dikemas ulang dalam ZIP. Enam gambar di folder assets adalah mockup orisinal dari dokumen ini.

| Referensi | Link | Desain yang dipelajari |
|---|---|---|
| Apple — HIG Materials | [developer.apple.com/design/human-interface-guidelines/materials](https://developer.apple.com/design/human-interface-guidelines/materials) | Layer material, kontrol glass, solid data layer |
| Apple — Liquid Glass overview | [developer.apple.com/documentation/TechnologyOverviews/liquid-glass](https://developer.apple.com/documentation/TechnologyOverviews/liquid-glass) | Depth, hierarchy dan adaptasi tema |
| Apple — visionOS | [apple.com/vision-pro](https://www.apple.com/apple-vision-pro/) | Floating windows, spatial organization |
| Apple — Maps | [apple.com/maps](https://www.apple.com/maps/) | Map-first navigation, contextual inspector |
| AppleInsider — visual contoh Maps macOS | [Liquid Glass in macOS Tahoe](https://appleinsider.com/articles/25/06/11/liquid-glass-is-more-than-skin-deep-on-macos-tahoe) | Referensi screenshot sidebar transparan |
| Meltwater | [Media Monitoring](https://www.meltwater.com/en/products/media-monitoring) | Workflow analyst, alerts, drill-down |
| Brandwatch | [Consumer Research](https://www.brandwatch.com/products/consumer-research/features/) | Entity analysis, segmentation, dashboard |
| Talkwalker | [Social Listening](https://www.talkwalker.com/products/social-listening) | Topic cluster, sentimen, peringatan |
| Grafana | [Dashboard gallery](https://grafana.com/grafana/dashboards/) | Density, time-series, operational dashboard |
| Elastic | [Kibana Dashboards](https://www.elastic.co/kibana/kibana-dashboard) | Interactive exploration dan filters |
| Global Eye | [Strategic Intelligence Platform](https://globaleye-llc.com/) | Command center visual reference |
| Base Operations | [Executive Protection visual dashboard](https://www.baseoperations.com/article/6-ways-to-modernize-executive-protection) | Geospatial and map-first layout |
| shadcn UI | [Blocks](https://ui.shadcn.com/blocks) | Component foundation dan layouts |
| Apache ECharts | [Examples](https://echarts.apache.org/examples/en/index.html) | Advanced data visualization |
| MapLibre GL JS | [Examples](https://maplibre.org/maplibre-gl-js/docs/examples/) | Geospatial UI and map interaction |
| W3C WCAG | [Quick Reference WCAG 2.2](https://www.w3.org/WAI/WCAG22/quickref/) | Accessibility requirements |
| W3C | [Contrast Minimum](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum) | Contrast 4,5:1 / 3:1 |
| W3C | [Non-text Contrast](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast) | Control/chart contrast |

Prioritas referensi: Apple untuk material dan depth; Meltwater/Brandwatch untuk job-to-be-done; Grafana/Kibana untuk workflow analitik; MapLibre untuk implementasi peta; shadcn untuk UI primitives. Jangan menggabungkan semua visual secara literal: identitas NuraData360 harus tetap orisinal.

## 16. Keputusan desain dan keterbatasan

- Obsidian Glass + Frosted Crystal ditetapkan sebagai usulan; belum disetujui sebagai brand direction final.
- Mockup desktop-first; mobile dan tablet dijelaskan dalam spesifikasi, belum dibuat screenshot tersendiri.
- Ringkasan dan Entity Intelligence memakai sebagian nilai dari screenshot lama; angka mentah tidak divalidasi dengan backend, dan tidak ada data aktual untuk map, alert, growth, atau entity-level sentiments.
- Gambar Command Center adalah skema UI, bukan peta geografis, dan tidak cocok untuk dipakai sebagai batas wilayah.
- Tidak ada integrasi, test aplikasi atau audit aksesibilitas production; semua acceptance criteria harus diuji ketika implementasi.
- Efek CSS merekonstruksi kesan kaca, bukan native Liquid Glass atau sistem optik yang identik dengan Apple.
- Design mockup bukan pixel-perfect specification. Beberapa label/layout masih dapat disesuaikan; semantic token dan acceptance criteria adalah acuan implementasi.
- Tidak ada perubahan kode repository yang sudah ada.

**Design direction:** premium, spatial, analytical, accessible, data-first.
