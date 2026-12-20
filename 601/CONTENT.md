# DiabFoot Guard — Bab 7 Personal C601 (Implementasi & Verifikasi Perangkat Lunak) — Slide Content Ledger (v2 · Claim-Bounded)

> **Author:** Reza Hanif Firmansyah  
> **Active Visual Baseline:** `H1-R1 / H1-R2 (Calm Academic Backbone)`  
> **Content Revision Status:** **v2 — Claim-Bounded & Penguji-Audited** (edit content here first; sync back to `src/slides/s01.rs` … `s11.rs` after content approval)  
> **Traceability:** Each `[shape_id]` maps 1:1 to its Rust slide module (`src/slides/s01.rs` … `s11.rs`).  
> **Open Measurement Slots (R7 Honest):** Runtime Android RAM (`[PERLU DIUKUR: Android Studio Profiler / dumpsys meminfo]`). Measured footprints: Debug APK **`18,32 MB`** (`19.205.119 bytes`); Docker 3-container stack on homeserver **`54,52 MiB` idle → `59,97 MiB` @ C=200** (`diabfoot-api` `+5,26 MiB` ≈ `+27 KiB/conn` on stateless `/v1/me`).

## Slide Index

| # | Slide Title | Source | Key v2 Content & Boundary Upgrades |
|---:|---|---|---|
| 01 | [Cover — Bab 7 Personal C601](#slide-01) | `s01.rs` | Hapus intro diabetes redundan di naskah; perbaiki *Kedaulatan* → *Kemandirian*; pisahkan BLE 5 Hz vs IMU internal 50/20 Hz; tambah ukuran APK `18,32 MB` + slot RAM |
| 02 | [Lapisan Pengintegrasi & Pergeseran Arsitektur](#slide-02) | `s02.rs` | Justifikasi jujur C-501 (Supabase/MQTT/Redis = semi-matang untuk *multi-concurrency*) vs purwarupa 3 kontainer Docker (hindari BaaS data kesehatan, namun akui batas SPOF) |
| 03 | [Partisi Komputasi Tiga Lapis & Batas Platform](#slide-03) | `s03.rs` | Tambah justifikasi batas **Mobile App (Pasien: 88–90% waktu mobile)** vs **Responsive Web App (Dokter: desktop kantor + darurat ponsel)**; perbaiki `< MTU BLE 5.0 (DLE 251 B)` |
| 04 | [Firmware Edge & Evaluasi Jujur Baterai 300 mAh](#slide-04) | `s04.rs` | Akui terbuka **300 mAh adalah kekeliruan desain** (celah teori–realitas & opsi biaya termurah, bukan batas fisik mutlak); batasi Nyquist 5 Hz ke langkah 1–2 Hz & suhu lambat |
| 05 | [Alur Pemrosesan Reaktif & Gerbang Validasi Klinis](#slide-05) | `s05.rs` | Ganti *"Pipa Reaktif"* → *"Alur Pemrosesan Reaktif"*, *"ketekunan"* → *"persistensi"*; batasi `1,27 ms` (internal SharedFlow), `950 kPa` (statis, `TD-11` pending), + slot APK/RAM |
| 06 | [Dua Bahasa Antarmuka & Batas Platform Pengguna](#slide-06) | `s06.rs` | Justifikasi aktivitas pengguna (Pasien mobile *on-the-go* vs Dokter desktop/darurat web); bingkai UX sebagai prinsip HCI *non-alarmist* (validasi SUS pasca-IRB); tonjolkan derivasi klien Vue 3 |
| 07 | [Arsitektur Cloud: Purwarupa Mandiri vs Target Produksi](#slide-07) | `s07.rs` | Petakan **volume target hilirisasi** (`20,4 jt` DM → `5% = 1,02 jt` pengguna; `5%` neuropati = `510 rb`); akui batas *single-node* SPOF & tampilkan **target desain produksi (multi-region, CDN, Zero-SPOF)** |
| 08 | [Verifikasi & Bukti Deterministik (Dengan Batas Uji)](#slide-08) | `s08.rs` | Cantumkan batas eksplisit tiap uji (`UJI-06..UJI-10` *bench*/1 perangkat, `UJI-12` SiL sintetis); tambah kredit `WalkingFSM` pada `UJI-04/05` + ukuran APK & slot RAM |
| 09 | [Akselerator Kolaborasi Tim & Transparansi Teknis](#slide-09) | `s09.rs` | Ganti *"Pengali"* → *"Akselerator"*; hapus kalimat canggung `TD-1` *"menunggu uji lapangan"*; tampilkan transparansi utuh (`TD-1` pasca-UJI-04, `TD-11`, `TD-13`) |
| 10 | [Fondasi Ilmiah: Dari Teori Kuliah ke Purwarupa Terverifikasi](#slide-10) | `s10.rs` | Ganti seluruh *"Kode Produksi"* → **"Purwarupa Terverifikasi (TRL 4–5)"** / **"Implementasi Sistem"**; selaraskan batas Nyquist 5 Hz |
| 11 | [Penutup — Kemandirian & Prasyarat Menuju Pra-IRB](#slide-11) | `s11.rs` | Ganti *"siap uji klinis IRB"* → **"fondasi perangkat lunak siap menuju persiapan protokol pra-IRB"** setelah prasyarat baterai/FPC/kalibrasi/keamanan ditutup; perbaiki spasi `•` |

---

<a id="slide-01"></a>
## Slide 01 — Cover — Bab 7 Personal C601

- **Source:** `src/slides/s01.rs` · **Background:** Dark (`#12306B`) · **Footer:** www.ugm.ac.id | A. Identitas & Ruang Lingkup | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 01 / 11

### On-Slide Content
- `[cover_badge]` **SIDANG INDIVIDU C-601 · CAPSTONE DIABFOOT GUARD**
- `[cover_title]`
  - **Kemandirian Arsitektur**
  - **& Lingkup Kontribusi**
- `[cover_subtitle]` Alokasi Komputasi Edge–Mobile–Cloud dan Antarmuka Pasien–Dokter
- `[cover_thesis_text]` Membagi komputasi secara proporsional di antara perangkat edge, ponsel pasien, dan server mandiri—dengan batas desain yang terukur.
- `[cover_pillar_badge_1]` **01**
- `[cover_pillar_tag_1]` **PILAR 01**
- `[cover_pillar_title_1]` **Edge Firmware**
- `[cover_pillar_body_1]`
  - • ESP32-C3 (.ino) single-core
  - • Transmisi BLE 5 Hz (IMU internal 50/20 Hz)
  - • Heap stabil 180.032 B (UJI-10)
- `[cover_pillar_badge_2]` **02**
- `[cover_pillar_tag_2]` **PILAR 02**
- `[cover_pillar_title_2]` **Android & UX**
- `[cover_pillar_body_2]`
  - • Kotlin MVVM & SharedFlow (APK 18,32 MB)
  - • Room DB offline-first 60 dtk
  - • UX non-alarmist: Care, Not Panic
- `[cover_pillar_badge_3]` **03**
- `[cover_pillar_tag_3]` **PILAR 03**
- `[cover_pillar_title_3]` **Go & Postgres**
- `[cover_pillar_body_3]`
  - • 3 kontainer Docker (purwarupa mandiri)
  - • Unified JWT & Dumb Store
  - • DATA_CONTRACT v1.0 + roadmap produksi
- `[cover_pillar_badge_4]` **04**
- `[cover_pillar_tag_4]` **PILAR 04**
- `[cover_pillar_title_4]` **Doctor Console**
- `[cover_pillar_body_4]`
  - • Vue 3 + TypeScript (Responsive Web)
  - • Triase klinis kuantitatif di sisi klien
  - • 5 zona anatomis & tren 3 hari
- `[cover_meta_group_header_badge]` **C-601**
- `[cover_meta_group_header_title]` **IDENTITAS PENYAJI & TIM**
- `[cover_meta_presenter]`
  - **PENYAJI**
  - **Reza Hanif Firmansyah**
  - **23/522571/TK/57700**
- `[cover_meta_advisor]`
  - **DOSEN PEMBIMBING**
  - Prof. Dr.Eng. Ir. F. Danang Wijaya, S.T., M.T., IPM.
- `[cover_meta_scope]`
  - **PROGRAM STUDI & FOKUS**
  - **Teknologi Informasi · DTETI FT UGM**
  - Bab 7 — Pertanggungjawaban Individual
- `[cover_meta_team]`
  - **KOLABORASI TIM (4 ANGGOTA)**
  - • Hanan Z. — Hardware & Sensor
  - • Putu Elka — Klinis IWGDF & Sol
  - • M. Daffa — 3D EVA & Filter Sinyal
  - **• Reza H. — Firmware, Android, Cloud, Web**

### Embedded Images
- `cover_ugm_horiz` -> `ugm_logo_horiz.png` (411×87 px)

### Boundary Note (Penguji Check)
- Intro latar belakang diabetes dihapus dari naskah karena sudah dipaparkan anggota tim sebelumnya.
- Klaim "hemat daya" dibatasi sebagai efisiensi laju radio relatif 5 Hz vs 20–50 Hz; "aman secara psikologis" dibingkai sebagai prinsip desain UX *non-alarmist* (belum uji psikometrik klinis).

---

<a id="slide-02"></a>
## Slide 02 — Lapisan Pengintegrasi & Pergeseran Arsitektur

- **Source:** `src/slides/s02.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | B. Peran & Pergeseran Arsitektur | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 02 / 11

### Header
- `[header_eyebrow]` **BAGIAN B · PERAN & PERGESERAN ARSITEKTUR**
- `[header_title]` **Lapisan Pengintegrasi & Pergeseran Arsitektur**
- `[header_subtitle]` Menyatukan subsistem tim lewat kontrak data, dengan trade-off infrastruktur yang jujur antara purwarupa dan skala produksi.

### On-Slide Content
- `[s02_kpi_1_badge]` **01**
- `[s02_kpi_1_value]` **4 Lapisan**
- `[s02_kpi_1_caption]`
  - **Lingkup Penuh Reza**
  - C++ · Kotlin · Go · TypeScript + UJI-01..12
- `[s02_kpi_2_badge]` **02**
- `[s02_kpi_2_value]` **3 Kontainer**
- `[s02_kpi_2_caption]`
  - **Docker Purwarupa**
  - Go API · PostgreSQL · Vue 3
- `[s02_kpi_3_badge]` **03**
- `[s02_kpi_3_value]` **Bebas BaaS**
- `[s02_kpi_3_caption]`
  - **Data Kesehatan Mandiri**
  - Tanpa Supabase di tahap purwarupa
- `[s02_kpi_4_badge]` **04**
- `[s02_kpi_4_value]` **Offline-First**
- `[s02_kpi_4_caption]`
  - **Evaluasi Lokal**
  - Android Room DB + Sync REST Batch
- `[s02_team_panel_header_badge]` **TIM**
- `[s02_team_panel_header_title]` **PETA PERAN TIM (4 ANGGOTA) & ENABLING LAYER**
- `[s02_team_table_h_0]` **Anggota Tim**
- `[s02_team_table_h_1]` **Peran Fokus**
- `[s02_team_table_h_2]` **Cakupan & Luaran Subsistem**
- `[s02_team_table_r0_c0]` **Hanan Zhafirah**
- `[s02_team_table_r0_c1]` Hardware & Sensor
- `[s02_team_table_r0_c2]` ESP32-C3, FSR, NTC+ADS1115, IMU, LiPo
- `[s02_team_table_r1_c0]` **Putu Elka**
- `[s02_team_table_r1_c1]` Clinical & Assembly
- `[s02_team_table_r1_c2]` IWGDF, konversi fisik, model risiko, sol
- `[s02_team_table_r2_c0]` **Muhammad Daffa**
- `[s02_team_table_r2_c1]` Physical & Filtering
- `[s02_team_table_r2_c2]` Struktur 3D, EVA foam, filter derau
- `[s02_team_table_r3_c0]` **Reza Hanif (Saya)**
- `[s02_team_table_r3_c1]` **Enabling Layer**
- `[s02_team_table_r3_c2]` **Kontrak Data · Firmware · Android · Cloud · Web · Otomasi Uji**
- `[s02_enabling_text]`
  - **Enabling Layer — Bahasa Tunggal Antar Subsistem**
  - Menyatukan hardware Hanan, model klinis Elka, dan filter fisik Daffa lewat kontrak data deterministik serta otomasi grafik verifikasi UJI-01..UJI-12.
- `[s02_shift_panel_header_badge]` **V2**
- `[s02_shift_panel_header_title]` **PERGESERAN ARSITEKTUR: C-501 → PURWARUPA MANDIRI**
- `[s02_c501_pill]` **C-501 · RENCANA SEMI-MATANG**
- `[s02_c501_title]` **Supabase · MQTT · Redis**
- `[s02_c501_body]`
  - • Dirancang untuk konkurensi tinggi cepat & biaya awal rendah
  - • Namun data medis bergantung BaaS & beban kerja bukan pub/sub real-time
- `[s02_pivot_pill]` **ARSITEKTUR LEBIH RINGKAS (SKALA PURWARUPA)**
- `[s02_aktual_pill]` **IMPLEMENTASI PURWARUPA**
- `[s02_aktual_title]` **3 Kontainer · Go + Postgres**
- `[s02_aktual_body]`
  - • Evaluasi risiko pindah ke Android Room DB Offline-First
  - • Sinkronisasi batch harian idempoten via REST JSON (tanpa MQTT/Redis)
  - • Batas jujur: single-node Docker masih SPOF & Google OAuth opsional
- `[s02_bottom_strip_pill]` **BATAS TRADE-OFF**
- `[s02_bottom_strip_body]` **Purwarupa bebas BaaS & ringkas untuk pilot kecil  •  Skala nasional/konkurensi tinggi butuh arsitektur klaster (Slide 07)**

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)

---

<a id="slide-03"></a>
## Slide 03 — Partisi Komputasi Tiga Lapis & Batas Platform

- **Source:** `src/slides/s03.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | C. Arsitektur Tiga Lapis | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 03 / 11

### Header
- `[header_eyebrow]` **BAGIAN C · ARSITEKTUR TIGA LAPIS & BATAS PLATFORM**
- `[header_title]` **Partisi Komputasi Tiga Lapis & Pemisahan Platform**
- `[header_subtitle]` Setiap perangkat menjalankan komputasi sesuai batas daya, kebutuhan aktivitas pengguna, dan ketahanan jaringan.

### On-Slide Content
- `[s03_layer1_tab]` **LAYER 1 · EDGE ESP32-C3**
- `[s03_layer1_badge]` **L1**
- `[s03_l1_sec_1]`
  - **1. Batas Perangkat Purwarupa**
  - • RISC-V Single-Core · 520 KB SRAM
  - • LiPo 300 mAh (batas biaya awal, lihat Slide 04)
- `[s03_l1_sec_2]`
  - **2. Akuisisi & Transmisi**
  - • 5 FSR (LUT 11-titik), NTC+ADS1115, IMU 50/20 Hz
  - • BLE Notify 5 Hz (setiap 200 ms)
- `[s03_l1_sec_3]`
  - **3. Batasan Komputasi**
  - • 0 analisis tren multi-hari di sepatu
  - • Hindari beban Wi-Fi/cloud langsung di edge
- `[s03_link_1]`
  - **BLE CSV**
  - < MTU BLE 5.0 (251 B)
- `[s03_layer2_tab]` **LAYER 2 · ANDROID NATIVE (PASIEN)**
- `[s03_layer2_badge]` **L2**
- `[s03_l2_sec_1]`
  - **1. Alur Reaktif & Pemakaian Mobile**
  - • Pasien bergerak (*on-the-go*): ~88–90% waktu mobile di aplikasi native (vs 10–12% web)
  - • Kotlin SharedFlow 5 Hz (non-blocking UI) + BLE latar belakang stabil
- `[s03_l2_sec_2]`
  - **2. Otoritas Evaluasi Luring**
  - • WearGating & WalkingFSM (fusi IMU–FSR)
  - • Skor risiko lokal + cooldown notifikasi
- `[s03_l2_sec_3]`
  - **3. Persistensi & Footprint**
  - • Agregasi 60 dtk ke Room DB (luring penuh)
  - • APK debug: **18,32 MB** · RAM: **[ukur via Profiler]**
- `[s03_link_2]`
  - **REST JSON**
  - v1.0 + JWT
- `[s03_layer3_tab]` **LAYER 3 · CLOUD + WEB DOKTER**
- `[s03_layer3_badge]` **L3**
- `[s03_l3_sec_1]`
  - **1. Cloud Dumb Store (Purwarupa)**
  - • Go API & PostgreSQL JSONB (`DATA_CONTRACT v1.0`)
  - • Unified JWT + sinkronisasi batch harian idempoten
- `[s03_l3_sec_2]`
  - **2. Mengapa Dokter Memakai Web App?**
  - • Aktivitas utama: pantau di PC desktop kantor/klinik
  - • Kondisi darurat: tetap bisa diakses cepat via browser ponsel
- `[s03_l3_sec_3]`
  - **3. Prinsip Pemisahan Tugas**
  - • 0 logika klinis di server (derivasi di klien Vue 3)
  - • Restart server tidak hentikan pemantauan lokal pasien
- `[s03_principles_pill]` **BATAS KONDISI OPERASIONAL**
- `[s03_prin_1]`
  - **Edge Jaga Beban**
  - Fokus akuisisi terkalibrasi tanpa analitik berat di mikrokontroler.
- `[s03_prin_2]`
  - **Mobile Ikuti Aktivitas**
  - Pantau & beri peringatan luring (selama BLE tersambung & baterai aktif).
- `[s03_prin_3]`
  - **Web Lintas Perangkat**
  - Satu antarmuka dokter untuk desktop harian & akses darurat di ponsel.

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)

---

<a id="slide-04"></a>
## Slide 04 — Firmware Edge & Evaluasi Jujur Baterai 300 mAh

- **Source:** `src/slides/s04.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | D. Edge Firmware ESP32-C3 | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 04 / 11

### Header
- `[header_eyebrow]` **BAGIAN D · EDGE FIRMWARE ESP32-C3**
- `[header_title]` **Firmware Edge & Evaluasi Jujur Baterai 300 mAh**
- `[header_subtitle]` Disiplin penjadwalan deterministik di atas single-core RISC-V—sambil mengakui kekeliruan desain baterai purwarupa.

### On-Slide Content
- `[s04_radio_panel_header_badge]` **01**
- `[s04_radio_panel_header_title]` **KEPUTUSAN 1 · LAJU RADIO BLE 5 Hz & EVALUASI 300 mAh**
- `[s04_radio_table_h_0]` **Opsi Transmisi**
- `[s04_radio_table_h_1]` **Analisis Daya & Batas Sinyal**
- `[s04_radio_table_h_2]` **Status**
- `[s04_radio_table_r0_c0]` **BLE 20–50 Hz**
- `[s04_radio_table_r0_c1]` Radio 2,4 GHz menyala lebih rapat; boros arus pada sel kecil
- `[s04_radio_table_r0_c2]` **DITOLAK**
- `[s04_radio_table_r1_c0]` **Flash Burst**
- `[s04_radio_table_r1_c1]` Rawan hilang data saat daya putus mendadak
- `[s04_radio_table_r1_c2]` **DITOLAK**
- `[s04_radio_table_r2_c0]` **BLE 5 Hz (200 ms)**
- `[s04_radio_table_r2_c1]` Memadai untuk langkah 1–2 Hz & tren suhu (IMU internal tetap 50/20 Hz)
- `[s04_radio_table_r2_c2]` **DIPILIH**
- `[s04_radio_note]` **Pengakuan Jujur (300 mAh) & Batas Nyquist:** Pemilihan LiPo 300 mAh adalah **kekeliruan desain purwarupa** (celah teori–realitas & opsi biaya paling minimal, bukan batas ruang fisik mutlak; UJI-11 bertahan **2,97 jam @ 101,5 mA** tanpa sleep). Batas Nyquist 5 Hz sah untuk irama langkah 1–2 Hz & suhu lambat; sub-fase transien <50 ms (*Heel-Strike*, UJI-05) tetap terbatasi resolusi 200 ms.
- `[s04_sched_panel_header_badge]` **02**
- `[s04_sched_panel_header_title]` **KEPUTUSAN 2 · PENJADWALAN NON-BLOCKING**
- `[s04_sched_text]`
  - **millis() Deterministik vs FreeRTOS / delay()**
  - • Baca 5 FSR (LUT 11-titik), NTC ADS1115 16-bit, IMU I2C & BLE tanpa delay()
  - • Hindari overhead RAM multi-task FreeRTOS & alokasi String dinamis di loop
- `[s04_kpi_wdt_badge]` **OK**
- `[s04_kpi_wdt_value]` **0 Reset**
- `[s04_kpi_wdt_caption]`
  - **Watchdog Reset (UJI-10)**
  - Uji kontinu 31.202 pkt (~1,78 jam)
- `[s04_kpi_heap_badge]` **KB**
- `[s04_kpi_heap_value]` **180.032 B**
- `[s04_kpi_heap_caption]`
  - **Heap Internal Stabil**
  - Bebas kebocoran memori (UJI-10)
- `[s04_pkt_group_header_badge]` **v2**
- `[s04_pkt_group_header_title]` **KONTRAK PAKET CSV · 1 PDU BLE 5.0**
- `[s04_pkt_seg_1]`
  - **Timestamp**
  - ms
- `[s04_pkt_seg_2]`
  - **IMU 6-Sumbu**
  - I2C (50/20 Hz)
- `[s04_pkt_seg_3]`
  - **5 FSR**
  - LUT 11-Titik
- `[s04_pkt_seg_4]`
  - **NTC 16-bit**
  - ADS1115
- `[s04_pkt_note]` **1 PDU BLE 5.0 utuh per 200 ms tanpa fragmentasi (roadmap daya: baterai >300 mAh + adaptive duty-cycling)**
- `[s04_github_img_caption]`
  - **Artefak 7.1: Riwayat Commit Firmware & Sistem**
  - @rezahanif · github.com/rezahanif/capstonediabfoot

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)
- `s04_github_img_img` -> `artefak_7_1_github.png` (1582×880 px)

---

<a id="slide-05"></a>
## Slide 05 — Alur Pemrosesan Reaktif & Gerbang Validasi Klinis

- **Source:** `src/slides/s05.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | E. Alur Pemrosesan Mobile | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 05 / 11

### Header
- `[header_eyebrow]` **BAGIAN E · ALUR PEMROSESAN MOBILE & VALIDASI**
- `[header_title]` **Alur Pemrosesan Reaktif & Gerbang Validasi Klinis**
- `[header_subtitle]` Menyaring derau sensor di ponsel pasien sebelum satu pun peringatan muncul di layar.

### On-Slide Content
- `[s05_gate_1_tab]` **01 · SHAREDFLOW**
- `[s05_gate_1_badge]` **01**
- `[s05_g1_title]` **SensorPacketParser**
- `[s05_g1_body]`
  - • Pisahkan penerimaan BLE dari UI thread
  - • Validasi kelengkapan paket kedua kaki (5 Hz)
  - • **Latensi internal SharedFlow:** **1,27 ms** (UJI-07; interval BLE ~225,5 ms)
- `[s05_gate_2_tab]` **02 · WEARGATING**
- `[s05_gate_2_badge]` **02**
- `[s05_g2_title]` **WearGating.kt**
- `[s05_g2_body]`
  - • Suhu kulit fisiologis 27,0–38,5 °C
  - • **Tolak nilai sentinel -999**
  - • Beban kontak ≥ 3 zona FSR > 5 kPa
- `[s05_gate_3_tab]` **03 · WALKINGFSM**
- `[s05_gate_3_badge]` **03**
- `[s05_g3_title]` **WalkingFSM.kt**
- `[s05_g3_body]`
  - • Fusi akselerometer IMU & tekanan FSR
  - • Swing < 40 kPa → Touchdown ≥ 60 kPa
  - • Getaran ringan saat duduk diredam (transisi berdiri dicatat di TD-1)
- `[s05_gate_4_tab]` **04 · THRESHOLDS**
- `[s05_gate_4_badge]` **04**
- `[s05_g4_title]` **ThresholdsConfig.kt**
- `[s05_g4_body]`
  - • Asimetri ΔT ≥ 2,2 °C (2 hari berturut)
  - • Ambang tekanan nominal statis 950 kPa (skala bobot: TD-11)
  - • Gerbang persistensi N=3 siklus & cooldown
- `[s05_guardrails_header_badge]` **SAFE**
- `[s05_guardrails_header_title]` **PROTEKSI GUARDRAIL · MEREDAM FALSE ALARM**
- `[s05_guard_table_h_0]` **Skenario Derau**
- `[s05_guard_table_h_1]` **Risiko Sinyal Mentah**
- `[s05_guard_table_h_2]` **Aksi Guardrail Aktif**
- `[s05_guard_table_r0_c0]` **Sepatu dilepas**
- `[s05_guard_table_r0_c1]` Suhu ruang terlihat asimetris
- `[s05_guard_table_r0_c2]` **WearGating blokir**
- `[s05_guard_table_r1_c0]` **Paket BLE putus**
- `[s05_guard_table_r1_c1]` Sentinel -999 / data parsial
- `[s05_guard_table_r1_c2]` **Parser tolak paket**
- `[s05_guard_table_r2_c0]` **Lonjakan sesaat**
- `[s05_guard_table_r2_c1]` Pasien panik & matikan notif
- `[s05_guard_table_r2_c2]` **N=3 + Cooldown**
- `[s05_room_group_header_badge]` **60s**
- `[s05_room_group_header_title]` **PERSISTENSI LURING & JEJAK APLIKASI ANDROID**
- `[s05_room_agg]`
  - **BleSensorDataSource.kt — Agregasi 60 Detik**
  - Menyimpan ringkasan metrik tervalidasi ke Room DB lokal. APK debug: **18,32 MB** · RAM runtime: **[PERLU DIUKUR via Android Studio Profiler]**.
- `[s05_room_sync]`
  - **SyncCloudDataUseCase.kt — Sync Idempoten**
  - Mengunggah batch harian ke Go API secara idempoten saat koneksi tersedia tanpa duplikasi atau kehilangan riwayat.
- `[s05_takeaway_strip_pill]` **PRINSIP INTI**
- `[s05_takeaway_strip_body]` **4 Gerbang Validasi Deterministik  •  Tolak Sentinel -999 & Derau Duduk  •  Evaluasi Aturan & Peringatan 100% Offline-First**

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)

---

<a id="slide-06"></a>
## Slide 06 — Dua Bahasa Antarmuka & Batas Platform Pengguna

- **Source:** `src/slides/s06.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | F. Dual-Paradigm HCI | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 06 / 11

### Header
- `[header_eyebrow]` **BAGIAN F · DUAL-PARADIGM HCI & PEMILIHAN PLATFORM**
- `[header_title]` **Dua Bahasa Antarmuka, Satu Kebenaran Data**
- `[header_subtitle]` Bentuk perangkat lunak mengikuti aktivitas pengguna: aplikasi mobile suportif untuk pasien, web lintas perangkat untuk dokter.

### On-Slide Content
- `[s06_figma_img_caption]`
  - **Artefak 7.2: Evolusi Desain Figma**
  - A: Angka Mentah (Ditolak untuk Pasien)  •  B: Mobile Pasien Suportif  •  C: Web Triase Dokter
- `[s06_hci_rules_header_title]` **PEMISAHAN PARADIGMA HCI & BATAS PLATFORM**
- `[s06_hci_blk_1]`
  - **Tolak A: 145 kPa / HIGH**
  - Berisiko memicu kecemasan & alert fatigue (prinsip HCI)
- `[s06_hci_blk_2]`
  - **Pilih B: Android Mobile**
  - Dipakai *on-the-go* (~88–90% waktu mobile di app native)
- `[s06_hci_blk_3]`
  - **Pilih C: Web Responsif**
  - Utama di PC kantor dokter + akses darurat via ponsel
- `[s06_patient_panel_header_badge]` **UX**
- `[s06_patient_panel_header_title]` **B · PATIENT MOBILE (ANDROID): CARE, NOT PANIC**
- `[s06_st_clear]` **ALL CLEAR**
- `[s06_st_attn]` **ATTENTION**
- `[s06_st_nodata]` **NO DATA**
- `[s06_pat_body]`
  - **PromptRuleEngine.kt — Bahasa Suportif (Non-Alarmist)**
  - • Terjemahkan metrik sensor menjadi saran konkret (istirahat / cek kaki), bukan jargon kPa
  - • Status 'No Data' jujur ditampilkan kosong — tidak pernah disamarkan 'All Clear'
  - • **Batas validasi:** berbasis prinsip desain HCI (`BAB 6`); uji usability (SUS) pasien lansia dijadwalkan pasca-IRB
- `[s06_doctor_panel_header_badge]` **MD**
- `[s06_doctor_panel_header_title]` **C · DOCTOR WEB (VUE 3 + TS): OBJECTIVE TRIAGE**
- `[s06_triage_table_h_0]` **Metrik Kuantitatif**
- `[s06_triage_table_h_1]` **Derivasi Klien Vue 3 di Atas DATA_CONTRACT v1.0**
- `[s06_triage_table_r0_c0]` **Asimetri Suhu (ΔT)**
- `[s06_triage_table_r0_c1]` Selisih bilateral (mis. -2,6 °C) vs ambang ≥ 2,2 °C
- `[s06_triage_table_r1_c0]` **Persistensi**
- `[s06_triage_table_r1_c1]` Durasi di atas ambang (mis. 55 menit terus-menerus)
- `[s06_triage_table_r2_c0]` **Tren 3 Hari**
- `[s06_triage_table_r2_c1]` Kurva eskalasi multi-hari dihitung di klien (server tetap Dumb Store)
- `[s06_zones_text]` **5 Zona Anatomis:** **HALLUX  ·  MTH1  ·  MTH2  ·  MTH4  ·  HEEL**

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)
- `s06_figma_img_img` -> `artefak_7_2_figma.png` (2130×1344 px)

---

<a id="slide-07"></a>
## Slide 07 — Arsitektur Cloud: Purwarupa Mandiri vs Target Produksi

- **Source:** `src/slides/s07.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | G. Cloud & Skalabilitas | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 07 / 11

### Header
- `[header_eyebrow]` **BAGIAN G · KEDAULATAN DATA & SKALABILITAS CLOUD**
- `[header_title]` **Arsitektur Cloud: Purwarupa Mandiri & Peta Skala Produksi**
- `[header_subtitle]` Ringkas dan bebas BaaS untuk purwarupa data kesehatan—dengan pengakuan jujur atas batas konkurensi menuju skala hilirisasi.

### On-Slide Content
- `[s07_kpi_containers_badge]` **01**
- `[s07_kpi_containers_value]` **3 Kontainer**
- `[s07_kpi_containers_caption]`
  - **Purwarupa Self-Hosted**
  - Go API · Vue Web · PG 16
- `[s07_kpi_tables_badge]` **02**
- `[s07_kpi_tables_value]` **8 Tabel**
- `[s07_kpi_tables_caption]`
  - **Skema Relasional**
  - JSONB + audit_log
- `[s07_kpi_auth_badge]` **03**
- `[s07_kpi_auth_value]` **5% ≈ 1,02 Jt**
- `[s07_kpi_auth_caption]`
  - **Skala Target Hilirisasi**
  - 5% dari 20,4 jt DM RI (510 rb neuropati)
- `[s07_docker_stack_tab]` **01 · PURWARUPA SAAT INI (SINGLE-NODE DOCKER)**
- `[s07_docker_stack_badge]` **01**
- `[s07_p1_left]`
  - **BEBAS BaaS · JEJAK RAM TERUKUR**
  - diabfoot-api (`18,3 MiB`) · diabfoot-web (`14,5 MiB`) · postgres:16 (`21,8 MiB`) = **`54,5 MiB` idle** → **`60,0 MiB` @ C=200** (`+27 KiB/conn` pada jalur stateless `/v1/me`).
- `[s07_p1_right]`
  - **BATAS JUJUR PURWARUPA (SPOF)**
  - Uji C=200 di atas menguji jalur *stateless* (tanpa tulis DB). Single-node homeserver **belum** tahan konkurensi tulis JSONB tinggi, belum punya HA/backup otomatis, maupun audit UU PDP/RME.
- `[s07_jwt_rbac_tab]` **02 · UNIFIED STATELESS JWT RBAC & DUMB STORE**
- `[s07_jwt_rbac_badge]` **02**
- `[s07_p2_left]`
  - **AUTENTIKASI & KONTRAK DATA**
  - Email/Password + Google ID-Token opsional; `/v1/me` non-token membalas **HTTP 401**; 8 tabel (`data_uploads` JSONB + `audit_log`).
- `[s07_p2_right]`
  - **MENGAPA GO & DUMB STORE?**
  - Binary statis ringan untuk REST batch idempoten (`DATA_CONTRACT v1.0`); 0 logika klinis di server.
- `[s07_idempotent_sync_tab]` **03 · TARGET DESAIN PRODUKSI (SKALA HILIRISASI)**
- `[s07_idempotent_sync_badge]` **03**
- `[s07_p3_left]`
  - **VOLUME PENGGUNA (SLIDE 14 TIM)**
  - 20,4 jt DM (IDF 2024) → 5% saja = **1,02 jt** pengguna (5% neuropati = **510 rb**; 1% DFU = **30,6 rb**) + ekspansi ASEAN Fase 3.
- `[s07_p3_right]`
  - **ARSITEKTUR ZERO-SPOF MASA DEPAN**
  - Klaster multi-region/multi-negara · Load Balancer + Auto-Scaling Go · Postgres HA/Replikasi + Queue/Cache · **CDN** Web Dokter · Enkripsi & Kepatuhan UU PDP.
- `[s07_synth_strip_pill]` **BATAS JUJUR**
- `[s07_synth_strip_body]` Setup 3-kontainer tepat untuk validasi purwarupa bebas BaaS; skala hilirisasi wajib bermigrasi ke klaster multi-region Zero-SPOF + CDN.
- `[s07_docker_group_header_badge]` **LIVE**
- `[s07_docker_group_header_title]` **ARTEFAK 7.5 · LIVE DOCKER & POSTGRESQL**
- `[s07_right_cap]` **Verifikasi Eksekusi Purwarupa Mandiri**
- `[s07_pill_1]` **3 Healthy**
- `[s07_pill_2]` **8 Tabel PG 16**
- `[s07_pill_3]` **401 / 200 OK**

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)
- `s07_docker_img_img` -> `artefak_7_5_docker_postgres.png` (1200×1504 px)

---

<a id="slide-08"></a>
## Slide 08 — Verifikasi & Bukti Deterministik (Dengan Batas Uji)

- **Source:** `src/slides/s08.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | H. Verifikasi & Bukti Uji | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 08 / 11

### Header
- `[header_eyebrow]` **BAGIAN H · VERIFIKASI & BUKTI EMPIRIS (UJI-06 s.d. UJI-12)**
- `[header_title]` **Bukti Empiris & Verifikasi Deterministik**
- `[header_subtitle]` Diukur pada perangkat purwarupa dan diuji secara deterministik—dengan batas skala pengujian yang dinyatakan eksplisit.

### On-Slide Content
- `[s08_kpi_loss_badge]` **U6**
- `[s08_kpi_loss_value]` **0,00%**
- `[s08_kpi_loss_caption]`
  - **Packet Loss BLE (UJI-06)**
  - 223/223 pkt @ -66 dBm (~45 dtk, 1 dev)
- `[s08_kpi_lat_badge]` **U7/9**
- `[s08_kpi_lat_value]` **1,27 ms**
- `[s08_kpi_lat_caption]`
  - **Latensi SharedFlow (UJI-07)**
  - P95 1,61 ms · UJI-09: 99,63% (267/268)
- `[s08_kpi_endurance_badge]` **U10**
- `[s08_kpi_endurance_value]` **31.202**
- `[s08_kpi_endurance_caption]`
  - **Ketahanan Bench (UJI-10)**
  - 0 crash · boot=1 · heap 180.032 B (~1,78j)
- `[s08_kpi_sil_badge]` **U12**
- `[s08_kpi_sil_value]` **21 / 140**
- `[s08_kpi_sil_caption]`
  - **Android SiL Suite (UJI-12)**
  - 4 skenario sintetis · 0 fail · 0 skipped
- `[s08_matrix_group_header_badge]` **5/5 LULUS**
- `[s08_matrix_group_header_title]` **MATRIKS VERIFIKASI & BATAS KONDISI PENGUJIAN**
- `[s08_uji_table_h_0]` **Kode**
- `[s08_uji_table_h_1]` **Fokus & Batas Uji**
- `[s08_uji_table_h_2]` **Hasil Terukur**
- `[s08_uji_table_h_3]` **Status**
- `[s08_uji_table_r0_c0]` **UJI-06**
- `[s08_uji_table_r0_c1]` BLE Link Layer (1 perangkat, ~45 dtk)
- `[s08_uji_table_r0_c2]` 223/223 pkt @ -66 dBm · 0,00% loss · 0 CRC
- `[s08_uji_table_r0_c3]` **LULUS**
- `[s08_uji_table_r1_c0]` **UJI-07**
- `[s08_uji_table_r1_c1]` Latensi internal SharedFlow (1 Android)
- `[s08_uji_table_r1_c2]` Mean 1,27 ms · P95 1,61 ms (target < 5 ms)
- `[s08_uji_table_r1_c3]` **LULUS**
- `[s08_uji_table_r2_c0]` **UJI-09**
- `[s08_uji_table_r2_c1]` Sukses GATT → FSM (~1 mnt, 1 Android)
- `[s08_uji_table_r2_c2]` 267/268 paket sukses diproses (99,63%)
- `[s08_uji_table_r2_c3]` **LULUS**
- `[s08_uji_table_r3_c0]` **UJI-10**
- `[s08_uji_table_r3_c1]` Bench endurance (~1,78 jam, non-lapangan)
- `[s08_uji_table_r3_c2]` 31.202 pkt · 0 crash · boot=1 · heap 180.032 B
- `[s08_uji_table_r3_c3]` **LULUS**
- `[s08_uji_table_r4_c0]` **UJI-12**
- `[s08_uji_table_r4_c1]` Determinisme aturan DFU (SiL sintetis)
- `[s08_uji_table_r4_c2]` 4 skenario · 21 suite / 140 tests (0 fail)
- `[s08_uji_table_r4_c3]` **LULUS**
- `[s08_bioethics_note]` **Batas Cakupan & Jejak App:** Otomasi grafik seluruh UJI-01..12 + kontribusi `WalkingFSM` pada UJI-04 (99,0%) & UJI-05 (96,3%). UJI-12 membuktikan determinisme kode terhadap aturan (bukan akurasi diagnostik pasien riil). APK debug: **18,32 MB** · RAM runtime: **[perlu diukur di perangkat fisik]**.
- `[s08_android_group_header_badge]` **0 FAIL**
- `[s08_android_group_header_title]` **ARTEFAK 7.4 · BUKTI EKSEKUSI ANDROID STUDIO**
- `[s08_test_summary]`
  - **./gradlew testDebugUnitTest**
  - 21 Suites · 140 Tests · 0 Failures · 0 Errors · 0 Skipped — verifikasi Software-in-the-Loop logika klinis & parser.

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)
- `s08_android_test_img_img` -> `artefak_7_4_android_test.png` (1343×802 px)

---

<a id="slide-09"></a>
## Slide 09 — Akselerator Kolaborasi Tim & Transparansi Teknis

- **Source:** `src/slides/s09.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | I. Kolaborasi & Kejujuran Teknis | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 09 / 11

### Header
- `[header_eyebrow]` **BAGIAN I · KOLABORASI LINTAS TIM & TRANSPARANSI**
- `[header_title]` **Akselerator Kolaborasi & Kejujuran Rekayasa**
- `[header_subtitle]` Perangkat lunak mempercepat kerja disiplin lain—dan mencatat seluruh batas terbuka secara transparan.

### On-Slide Content
- `[s09_collab_group_header_badge]` **3×**
- `[s09_collab_group_header_title]` **3 AKSELERATOR KOLABORASI LINTAS DISIPLIN TIM**
- `[s09_mult_1_badge]` **01**
- `[s09_mult_1_pill]` **PCB & KABEL**
- `[s09_mult_1_title]` **Kontrak CSV Adaptif PCB & Kabel**
- `[s09_mult_1_body]`
  - **Hambatan:** Jalur pin PCB Hanan & kabel Elka di sol tipis tidak berurutan secara indeks fisik.
  - **Solusi Tim:** **Parser CSV memetakan ulang indeks kanal agar hardware, klinis & Android berjalan paralel.**
- `[s09_mult_2_badge]` **02**
- `[s09_mult_2_pill]` **SEEDER SiL**
- `[s09_mult_2_title]` **Seeder Multi-Hari Tanpa Tunggu Fisik**
- `[s09_mult_2_body]`
  - **Hambatan:** Menguji aturan asimetri suhu dua hari berturut-turut secara fisik sangat lambat.
  - **Solusi Tim:** **ClinicalScenarioSeeder.kt + Docker DB memvalidasi logika multi-hari dalam hitungan detik.**
- `[s09_mult_3_badge]` **03**
- `[s09_mult_3_pill]` **UJI JALAN**
- `[s09_mult_3_title]` **Validasi Real-Time Purwarupa**
- `[s09_mult_3_body]`
  - **Hambatan:** Tim butuh visibilitas langsung sinyal sensor saat pengujian lapangan.
  - **Solusi Tim:** **App Android & Konsol Dokter langsung menjadi alat pantau real-time saat uji jalan bersama Daffa.**
- `[s09_changelog_group_header_badge]` **AUDIT**
- `[s09_changelog_group_header_title]` **ARTEFAK 7.3 · CHANGELOG & KEPUTUSAN TEKNIS**
- `[s09_tech_debt_tab]` **TRANSPARANSI TECH_DEBT.md · BATAS TERBUKA**
- `[s09_tech_debt_badge]` **DEBT**
- `[s09_td_head]` **Catatan Jujur Batas Purwarupa (Tanpa Cherry-Picking)**
- `[s09_td_body]` • **TD-1 (WalkingFSM):** Uji jalan 100 langkah (UJI-04) mencapai akurasi 99,0% (+1 langkah transisi di Percobaan 2); menyisakan uji khusus *sit-to-stand*. / • **TD-11:** Kalibrasi alometrik berat badan FSR masih *pending* (saat ini statis 950 kPa). / • **TD-13:** Belum ada IC *fuel gauge* baterai di hardware (nilai baterai UI belum riil).
- `[s09_synth_strip_pill]` **TATA KELOLA REKAYASA**
- `[s09_synth_strip_body]` Catatan terbuka di docs/CONTRIBUTION_SUMMARY.md & TECH_DEBT.md memastikan setiap batas teknis teraudit lintas tim.

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)
- `s09_changelog_img_img` -> `artefak_7_3_changelog.png` (1200×828 px)

---

<a id="slide-10"></a>
## Slide 10 — Fondasi Ilmiah: Dari Teori Kuliah ke Purwarupa Terverifikasi

- **Source:** `src/slides/s10.rs` · **Background:** Light (`#FFFFFF`) · **Footer:** www.ugm.ac.id | J. Fondasi Ilmiah | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 10 / 11

### Header
- `[header_eyebrow]` **BAGIAN J · LANDASAN KEILMUAN & IMPLEMENTASI**
- `[header_title]` **Dari Fondasi Akademik ke Purwarupa Terverifikasi**
- `[header_subtitle]` Setiap keputusan arsitektur berdiri di atas prinsip keilmuan—dengan kesadaran penuh pada batas TRL 4–5.

### On-Slide Content
- `[s10_q1_nyquist_tab]` **01 · NYQUIST & SISTEM TERTANAM**
- `[s10_q1_nyquist_badge]` **01**
- `[s10_q1_nyquist_courses]`
  - **MATA KULIAH FONDASI**
  - **Isyarat & Sistem · Sistem Berbasis Mikroprosesor**
- `[s10_q1_nyquist_impl_txt]`
  - **IMPLEMENTASI SISTEM**
  - **BLE 5 Hz (langkah 1–2 Hz & suhu lambat; IMU internal 50/20 Hz) + loop millis()**
  - Penjadwalan non-blocking tanpa kebocoran heap pada ESP32-C3 single-core.
- `[s10_q2_fsm_tab]` **02 · FSM & PENGUJIAN PERANGKAT LUNAK**
- `[s10_q2_fsm_badge]` **02**
- `[s10_q2_fsm_courses]`
  - **MATA KULIAH FONDASI**
  - **Algoritma & Struktur Data · Pengujian Perangkat Lunak**
- `[s10_q2_fsm_impl_txt]`
  - **IMPLEMENTASI SISTEM**
  - **WalkingFSM (<40 / ≥60 kPa), ClinicalScoringVariables & 140 unit test SiL**
  - Menjamin transisi status langkah dan skor aturan deterministik pada skenario uji.
- `[s10_q3_cloud_tab]` **03 · REAKTIF, OFFLINE-FIRST & STATELESS JWT**
- `[s10_q3_cloud_badge]` **03**
- `[s10_q3_cloud_courses]`
  - **MATA KULIAH FONDASI**
  - **Arsitektur PL · Basis Data · Cloud · Keamanan Komputer**
- `[s10_q3_cloud_impl_txt]`
  - **IMPLEMENTASI SISTEM**
  - **SharedFlow, Room DB (60 dtk), Go API, PostgreSQL & JWT RBAC**
  - Pemisahan thread non-blocking, persistensi luring, dan kendali data purwarupa.
- `[s10_q4_hci_tab]` **04 · PARADIGMA GANDA HCI & PLATFORM**
- `[s10_q4_hci_badge]` **04**
- `[s10_q4_hci_courses]`
  - **MATA KULIAH FONDASI**
  - **Interaksi Manusia & Komputer · Pengembangan Aplikasi Web**
- `[s10_q4_hci_impl_txt]`
  - **IMPLEMENTASI SISTEM**
  - **Mobile suportif (Android) & Konsol Triase Dokter responsif (Vue 3)**
  - Menyesuaikan bahasa antarmuka dan platform dengan konteks aktivitas tiap pengguna.
- `[s10_synth_strip_pill]` **KESIMPULAN KEILMUAN**
- `[s10_synth_strip_body]` Teknologi terus berevolusi; prinsip Nyquist, FSM, sistem terdistribusi, dan HCI menjaga arsitektur DiabFoot Guard tetap kokoh dan teraudit.

### Embedded Images
- `header_ugm_logo` -> `ugm_logo_horiz.png` (411×87 px)

---

<a id="slide-11"></a>
## Slide 11 — Penutup — Kemandirian & Prasyarat Menuju Pra-IRB

- **Source:** `src/slides/s11.rs` · **Background:** Dark (`#12306B`) · **Footer:** www.ugm.ac.id | K. Penutup & Prasyarat Pra-IRB | Locally Rooted, Globally Respected · DiabFoot C-601 | Reza · 11 / 11

### On-Slide Content
- `[closing_badge]` **VERIFIKASI PURWARUPA TRL 4–5  •  TAHAP BERIKUTNYA: PERSIAPAN PRA-IRB**
- `[closing_hero_thesis]`
  - **Teknologi kesehatan terbaik bekerja dalam senyap—**
  - **mandiri di sisi pasien, jujur kepada dokter.**
- `[closing_subtitle]` Fondasi perangkat lunak fungsional DiabFoot Guard telah terverifikasi deterministik; siap menuju persiapan protokol pra-IRB setelah prasyarat hardware & keamanan ditutup.
- `[closing_anchor_1_badge]` **01**
- `[closing_anchor_1_value]` **4 Lapisan**
- `[closing_anchor_1_caption]`
  - **Arsitektur Terintegrasi**
  - ESP32-C3 · Android Kotlin · Go/Docker · Vue 3 Web
- `[closing_anchor_2_badge]` **02**
- `[closing_anchor_2_value]` **140 Tests**
- `[closing_anchor_2_caption]`
  - **Verifikasi Deterministik**
  - 21 Suite SiL · 31.202 Paket Bench 0 Crash
- `[closing_anchor_3_badge]` **03**
- `[closing_anchor_3_value]` **Self-Hosted**
- `[closing_anchor_3_caption]`
  - **Kendali Data Purwarupa**
  - Offline-First · Roadmap Klaster Zero-SPOF
- `[closing_attribution]`
  - **Reza Hanif Firmansyah (23/522571/TK/57700)  •  Terima Kasih**
  - Departemen Teknik Elektro dan Teknologi Informasi · FT UGM · Capstone C-601
- `[closing_right_head]` **PRASYARAT SEBELUM UJI KLINIS IRB**
- `[closing_chk_1_badge]` **01**
- `[closing_chk_1_txt]`
  - **Upgrade Daya & Fuel Gauge (TD-13)**
  - Baterai >300 mAh + adaptive BLE duty-cycling
- `[closing_chk_2_badge]` **02**
- `[closing_chk_2_txt]`
  - **Ketahanan Mekanik & Kalibrasi (TD-11)**
  - Jalur FPC silikon + kalibrasi bobot & ukur RAM app
- `[closing_chk_3_badge]` **03**
- `[closing_chk_3_txt]`
  - **Hardening Cloud & Regulasi**
  - Migrasi dari single-node SPOF ke klaster HA + UU PDP
- `[closing_chk_4_badge]` **04**
- `[closing_chk_4_txt]`
  - **Validasi Klinis & Usability**
  - Uji sensitivitas/spesifisitas & SUS pasien lansia (IRB)
- `[closing_qa_pill]` **SIAP SESI TANYA JAWAB**

### Embedded Images
- `closing_ugm_horiz` -> `ugm_logo_horiz.png` (411×87 px)
