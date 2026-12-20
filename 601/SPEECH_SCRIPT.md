# Naskah Presentasi Personal Bab 7 (C-601) — Gaya Pavel Durov (v2 · Claim-Bounded)

> **Pembicara:** Reza Hanif Firmansyah  
> **Gaya Narasi:** *Keynote* Pavel Durov — tenang, *first-principles*, kalimat deklaratif pendek, `[jeda]` terukur, jujur pada batas desain, bahasa Indonesia akademis yang natural, nol *hype*.  
> **Status Revisi:** **v2 — Selaras dengan `601/CONTENT.md` & Audit Penguji C-601** (intro diabetes redundan dihapus; batas platform, cloud, baterai 300 mAh, dan `TECH_DEBT.md` dinyatakan eksplisit).  
> **Slot Pengukuran Terbuka (R7):** RAM runtime Android (`[UKUR DI PERANGKAT FISIK: Android Studio Profiler / dumpsys meminfo]`). Ukuran APK debug terukur: **`18,32 MB`**.

---

## Peta Waktu & Ritme (Pacing)

| # | Slide | Fokus Utama (v2) | Estimasi Durasi |
|---:|---|---|---:|
| 01 | [Cover — Bab 7 Personal C601](#slide-01) | Langsung ke 4 pilar kontribusi (tanpa ulang latar belakang diabetes tim) | ~45 dtk |
| 02 | [Lapisan Pengintegrasi & Pergeseran Arsitektur](#slide-02) | Peran *enabling layer* + trade-off jujur C-501 (Supabase/MQTT/Redis) vs Purwarupa Docker | ~85 dtk |
| 03 | [Partisi Komputasi Tiga Lapis & Batas Platform](#slide-03) | Alokasi Edge–Mobile–Cloud + justifikasi Mobile App (88–90%) vs Web App Dokter | ~85 dtk |
| 04 | [Firmware Edge & Evaluasi Jujur Baterai 300 mAh](#slide-04) | Pengakuan jujur kekeliruan baterai 300 mAh + batas Nyquist 5 Hz + `millis()` | ~85 dtk |
| 05 | [Alur Pemrosesan Reaktif & Gerbang Validasi Klinis](#slide-05) | Alur SharedFlow (`1,27 ms` internal), 4 gerbang validasi, ambang statis 950 kPa, APK/RAM | ~80 dtk |
| 06 | [Dua Bahasa Antarmuka & Batas Platform Pengguna](#slide-06) | Aktivitas pasien vs dokter + prinsip HCI non-alarmist (SUS pasca-IRB) + derivasi klien Vue 3 | ~80 dtk |
| 07 | [Arsitektur Cloud: Purwarupa Mandiri vs Target Produksi](#slide-07) | Volume hilirisasi (`5%` = `1,02 jt` DM / `510 rb` neuropati) + batas SPOF → target klaster CDN Zero-SPOF | ~85 dtk |
| 08 | [Verifikasi & Bukti Deterministik (Dengan Batas Uji)](#slide-08) | Matriks `UJI-06..UJI-12` lengkap dengan batas skala (*bench*, 1 perangkat, SiL sintetis) | ~75 dtk |
| 09 | [Akselerator Kolaborasi Tim & Transparansi Teknis](#slide-09) | 3 akselerator tim + transparansi utuh `TECH_DEBT.md` (`TD-1` pasca-UJI-04, `TD-11`, `TD-13`) | ~75 dtk |
| 10 | [Fondasi Ilmiah: Dari Teori Kuliah ke Purwarupa Terverifikasi](#slide-10) | 4 rumpun keilmuan → purwarupa terverifikasi TRL 4–5 (tanpa klaim "produksi") | ~55 dtk |
| 11 | [Penutup — Kemandirian & Prasyarat Menuju Pra-IRB](#slide-11) | Kesiapan fondasi perangkat lunak + prasyarat jujur sebelum uji klinis IRB | ~55 dtk |

**Estimasi Total:** ~12–13 menit (ritme tenang @ ~130 wpm, termasuk `[jeda]`).

---

<a id="slide-01"></a>
## Slide 01 — Cover — Bab 7 Personal C601
_Source: `src/slides/s01.rs`_

Selamat pagi Bapak dan Ibu dosen penguji. Saya Reza Hanif Firmansyah.

[jeda]

Rekan-rekan saya telah memaparkan latar belakang klinis kaki diabetik, desain perangkat keras, model risiko IWGDF, dan struktur fisik sol. Hari ini saya tidak akan mengulang materi tim. Saya akan memfokuskan pertanggungjawaban saya pada satu hal: bagaimana seluruh perangkat keras itu disatukan menjadi sistem perangkat lunak yang mandiri secara arsitektur, efisien pada laju komunikasinya, dan tenang secara antarmuka bagi pasien.

[jeda]

Tanggung jawab saya mencakup empat lapisan penuh: firmware pada mikrokontroler ESP32-C3, aplikasi pasien Android dengan prinsip desain non-alarmist, server backend mandiri berbasis Go dan PostgreSQL di Docker, serta konsol web dokter berbasis Vue 3. Mari kita bedah keputusan arsitektur dan batas desain di setiap lapisannya.

---

<a id="slide-02"></a>
## Slide 02 — Lapisan Pengintegrasi & Pergeseran Arsitektur
_Source: `src/slides/s02.rs`_

Setiap sistem lintas disiplin biasanya rentan di dua titik: di perbatasan antar subsistem, dan di ketergantungan terhadap infrastruktur pihak ketiga.

[jeda]

Di sisi kiri adalah batas kerja tim kami. Hanan merancang perangkat keras—ESP32-C3, sensor FSR, NTC melalui ADS1115, dan IMU. Elka merumuskan model klinis IWGDF dan persamaan konversi fisiknya. Daffa membangun struktur sol EVA foam dan penyaring derau. Peran saya adalah membangun *enabling layer* di atas ketiganya: kontrak data, firmware, aplikasi, server, hingga otomasi grafik verifikasi UJI-01 sampai UJI-12 agar seluruh subsistem berbicara dalam satu bahasa.

[jeda]

Di sisi kanan adalah pergeseran arsitektur paling penting. Pada rancangan awal C-501, kami sempat memilih Supabase, broker MQTT, dan Redis. Pilihan awal itu sebenarnya dimaksudkan sebagai rancangan semi-matang untuk mendukung konkurensi banyak pengguna dengan implementasi cepat dan biaya awal rendah—meskipun belum sempurna.

[jeda]

Namun saat masuk ke implementasi purwarupa, kami meninjau ulang dua hal. Pertama, data kesehatan pasien sebaiknya tidak bergantung pada layanan BaaS pihak ketiga. Kedua, pola unggah kami ternyata bukan aliran *pub/sub real-time* frekuensi tinggi, melainkan sinkronisasi *batch* harian yang idempoten lewat REST JSON.

[jeda]

Karena itu, untuk tahap purwarupa ini, saya menyederhanakan tumpukannya menjadi tiga kontainer Docker mandiri—Go API, PostgreSQL, dan web dokter—sambil memindahkan evaluasi risiko langsung ke ponsel Android secara luring. Tentu ada *trade-off* yang saya akui secara terbuka: arsitektur satu mesin ini ringkas untuk purwarupa, tetapi masih merupakan *single point of failure* dan belum dirancang untuk konkurensi skala nasional—yang akan saya bahas khusus di Slide 7.

---

<a id="slide-03"></a>
## Slide 03 — Partisi Komputasi Tiga Lapis & Batas Platform
_Source: `src/slides/s03.rs`_

Banyak sistem IoT gagal karena menaruh komputasi dan antarmuka pada platform yang salah. Prinsip kami sederhana: perangkat lunak harus mengikuti batas daya perangkat dan aktivitas nyata penggunanya.

[jeda]

Di lapis pertama, ESP32-C3 hanya memiliki satu inti RISC-V dan SRAM 520 kilobyte. Tugasnya dibuat sangat minimal namun deterministik: membaca sensor terkalibrasi, membungkusnya ke format CSV di bawah batas MTU BLE 5.0 sebesar 251 byte, dan mengirimnya pada laju 5 Hz. Tidak ada analisis tren multi-hari maupun beban Wi-Fi di dalam sepatu.

[jeda]

Di lapis kedua, mengapa aplikasi pasien dibangun sebagai aplikasi native Android, bukan web? Karena pasien membawa dan memakainya sambil beraktivitas. Data industri 2024–2025 dari Sensor Tower dan eMarketer menunjukkan sekitar 88 hingga 90 persen waktu penggunaan ponsel dihabiskan di aplikasi native, dibanding hanya 10 hingga 12 persen di web mobile. Di luar kebiasaan pengguna, hanya aplikasi native yang menjamin layanan BLE latar belakang yang stabil dan persistensi luring penuh di Room DB. Selama koneksi BLE tersambung dan baterai aktif, evaluasi risiko dan peringatan tetap berjalan di ponsel meskipun tanpa sinyal seluler.

[jeda]

Di lapis ketiga, mengapa antarmuka dokter justru dibangun sebagai aplikasi web responsif berbasis Vue 3? Karena pola kerja dokter berbeda: pemantauan rutin dilakukan di PC desktop di kantor atau klinik, tetapi saat kondisi darurat dokter tetap perlu membukanya dari ponsel. Aplikasi web responsif melayani kedua perangkat sekaligus tanpa instalasi ulang. Sementara itu, server Go dan PostgreSQL di belakangnya sengaja dibuat pasif sebagai *dumb store*—sehingga jika server dimuat ulang, pemantauan lokal pasien tidak pernah terhenti.

---

<a id="slide-04"></a>
## Slide 04 — Firmware Edge & Evaluasi Jujur Baterai 300 mAh
_Source: `src/slides/s04.rs`_

Pada sisi firmware, saya ingin memulai dengan satu pengakuan teknis yang jujur.

[jeda]

Penggunaan baterai LiPo 300 mAh pada purwarupa ini adalah kekeliruan desain—sebuah celah antara asumsi teori dan realitas lapangan, bukan semata-mata keterbatasan ruang fisik sepatu yang tidak bisa dinegosiasikan. Di awal, sel 300 mAh dipilih murni karena menjadi opsi biaya paling minimal. Akibatnya terlihat jelas pada UJI-11: saat *streaming* kontinu tanpa mode tidur, arus rata-rata mencapai 101,5 mA sehingga daya tahan hanya 2,97 jam.

[jeda]

Di dalam batasan baterai kecil itulah firmware harus bekerja seefisien mungkin. Kami menolak transmisi BLE 20 hingga 50 Hz karena radio 2,4 GHz yang terlalu rapat mempercepat pengurasan arus, dan kami menolak *buffering* di memori Flash karena rawan kehilangan data saat daya terputus mendadak.

[jeda]

Kami memilih transmisi BLE 5 Hz atau setiap 200 milidetik, sementara IMU internal tetap mencuplik di 50 dan 20 Hz. Secara batas teorema Nyquist, laju 5 Hz memadai untuk menangkap irama langkah berjalan normal 1 hingga 2 Hz serta perubahan suhu inflamasi yang lambat dalam hitungan menit hingga jam—dengan catatan jujur bahwa sub-fase transien sangat cepat di bawah 50 milidetik seperti *heel-strike* pada UJI-05 tetap dibatasi resolusi 200 milidetik.

[jeda]

Untuk menghindari pemblokiran pada ESP32-C3 *single-core* tanpa beban memori *multi-task* FreeRTOS, saya membangun penjadwalan non-blocking berbasis `millis()` tanpa alokasi objek `String` dinamis di dalam *loop*. Pada uji ketahanan UJI-10 sepanjang 31.202 paket atau sekitar 1,78 jam, memori heap internal stabil konstan pada 180.032 byte tanpa satu pun *watchdog reset*.

---

<a id="slide-05"></a>
## Slide 05 — Alur Pemrosesan Reaktif & Gerbang Validasi Klinis
_Source: `src/slides/s05.rs`_

Data mentah dari sensor adalah sinyal yang paling mudah menipu.

[jeda]

Ketika pasien melepas sepatu di teras rumah pada suhu ruang, atau satu paket BLE terputus sesaat, data mentah bisa terbaca seolah-olah terjadi penurunan suhu drastis di salah satu kaki. Jika aplikasi langsung menampilkan peringatan bahaya, pasien akan panik lalu mematikan notifikasi.

[jeda]

Untuk mencegahnya, saya membangun alur pemrosesan reaktif berbasis Kotlin `SharedFlow` yang memisahkan penerimaan BLE dari *UI thread*, lalu memasang empat gerbang validasi berurutan.

[jeda]

Pertama, `SensorPacketParser` memvalidasi kelengkapan paket kedua kaki dengan latensi rata-rata internal `SharedFlow` sebesar 1,27 milidetik pada UJI-07—perlu dibedakan dari interval antar-paket udara BLE yang berada di kisaran 225,5 milidetik. Kedua, `WearGating` memastikan sol benar-benar dipakai: suhu kulit harus berada pada rentang 27,0 hingga 38,5 derajat Celsius, menolak nilai sentinel minus 999, dan mendeteksi kontak minimal pada tiga zona FSR.

[jeda]

Ketiga, `WalkingFSM` memadukan akselerometer dan tekanan—fase *swing* di bawah 40 kPa diikuti *touchdown* minimal 60 kPa—untuk meredam getaran ringan saat duduk, dengan catatan jujur bahwa kasus transisi duduk-ke-berdiri masih dicatat di TD-1. Keempat, `ThresholdsConfig` mengevaluasi ambang tekanan nominal statis 950 kPa—karena penskalaan berat badan masih tertunda di TD-11—serta asimetri suhu 2,2 derajat selama dua hari berturut-turut melalui gerbang persistensi tiga siklus dan *cooldown*.

[jeda]

Seluruh ringkasan tervalidasi disimpan setiap 60 detik di Room DB. Dari sisi jejak aplikasi, ukuran APK debug terukur sebesar 18,32 megabyte, sedangkan profil pemakaian RAM *runtime* masih perlu kami ukur langsung pada perangkat fisik melalui Android Studio Profiler.

---

<a id="slide-06"></a>
## Slide 06 — Dua Bahasa Antarmuka & Batas Platform Pengguna
_Source: `src/slides/s06.rs`_

Para insinyur sering terjebak pada satu asumsi: bahwa pengguna awam ingin melihat semua angka mentah yang kita ukur.

[jeda]

Di sisi kiri adalah tiga iterasi desain Figma yang saya buat. Versi A menampilkan label merah HIGH, 145 kPa, dan Delta +43 langsung kepada pasien. Mengacu pada prinsip interaksi manusia dan komputer untuk mencegah *alert fatigue* di Bab 6, angka mentah tanpa konteks medis berisiko memicu kecemasan yang tidak perlu pada pasien lansia.

[jeda]

Karena itu, kami memisahkan bahasa antarmuka sekaligus platformnya mengikuti aktivitas masing-masing pengguna. Pada aplikasi mobile Android pasien di versi B—yang digunakan saat beraktivitas sehari-hari—`PromptRuleEngine` menerjemahkan data sensor menjadi bahasa suportif yang tenang: status *All Clear*, *Attention*, atau *No Data* yang jujur saat koneksi terputus, disertai langkah konkret seperti beristirahat atau memeriksa kaki. Sebagai batas kejujuran, rancangan ini berdiri di atas prinsip desain HCI dan belum melewati uji *usability* langsung pada pasien lansia; evaluasi tersebut masuk tahap pasca-IRB.

[jeda]

Sebaliknya, pada konsol web responsif dokter berbasis Vue 3 dan TypeScript di panel C—yang dibuka utama di desktop kantor namun tetap siap diakses dari ponsel saat darurat—kami menyajikan ketajaman kuantitatif penuh: selisih suhu bilateral minus 2,6 derajat, durasi persistensi 55 menit, tren kenaikan tiga hari, dan peta lima zona anatomis. Seluruh derivasi klinis ini dihitung di sisi klien Vue 3 di atas `DATA_CONTRACT` versi 1.0, sehingga server Go di belakangnya tetap bersih sebagai *dumb store*.

---

<a id="slide-07"></a>
## Slide 07 — Arsitektur Cloud: Purwarupa Mandiri vs Target Produksi
_Source: `src/slides/s07.rs`_

Data kesehatan pasien tidak seharusnya bergantung sepenuhnya pada layanan cloud pihak ketiga.

[jeda]

Untuk tahap purwarupa ini, saya membangun backend mandiri di atas Docker dengan tiga kontainer: layanan API berbahasa Go, konsol web Vue 3, dan basis data PostgreSQL 16. Pada pengukuran langsung `docker stats` di homeserver, total pemakaian memori *idle* ketiganya hanya 54,5 megabyte—dan saat diuji lonjakan hingga 200 koneksi bersamaan ke endpoint *stateless* `/v1/me`, memori API Go hanya naik 5,3 megabyte atau sekitar 27 kilobyte per koneksi dengan seluruh 1.000 permintaan konsisten membalas HTTP 401. Akses diamankan lewat *stateless* JWT dengan peran pasien dan dokter serta delapan tabel relasional termasuk `data_uploads` JSONB dan `audit_log`.

[jeda]

Namun, saya ingin menetapkan batas arsitektur ini secara jujur terhadap strategi hilirisasi tim di Slide 14.

[jeda]

Populasi penderita diabetes di Indonesia mencapai 20,4 juta jiwa menurut IDF 2024, dengan sekitar 10,2 juta berisiko neuropati dan 3,06 juta berisiko ulkus. Jika kita mengambil irisan sekecil 5 persen saja, itu sudah berarti lebih dari satu juta pengguna aktif—atau 510 ribu pasien neuropati—belum termasuk ekspansi ASEAN pada Fase 3.

[jeda]

Pada skala konkurensi sebesar itu, setup tiga kontainer satu mesin saat ini jelas tidak layak karena merupakan *single point of failure* dan belum memiliki replikasi, *backup* otomatis, maupun audit kepatuhan UU PDP. Karena itu, rancangan target produksi masa depan harus bermigrasi ke klaster multi-region lintas negara: *load balancer* dengan *auto-scaling* layanan Go, replikasi PostgreSQL ditambah antrean pesan dan *cache* untuk konkurensi tinggi, CDN untuk konsol web dokter, tanpa *single point of failure*.

---

<a id="slide-08"></a>
## Slide 08 — Verifikasi & Bukti Deterministik (Dengan Batas Uji)
_Source: `src/slides/s08.rs`_

Dalam rekayasa sistem kesehatan, setiap angka pengujian harus disertai batas kondisinya agar tidak menjadi klaim berlebih.

[jeda]

Selain membangun otomasi grafik untuk seluruh matriks UJI-01 hingga UJI-12 serta berkontribusi lewat `WalkingFSM` pada akurasi langkah 99 persen di UJI-04 dan fase gait 96,3 persen di UJI-05, saya mengeksekusi langsung lima pengujian inti perangkat lunak dan komunikasi.

[jeda]

Pada UJI-06, dalam sesi uji 45 detik satu perangkat pada RSSI minus 66 dBm, seluruh 223 paket berurutan diterima utuh dengan nol persen *packet loss* dan nol galat CRC16 pada lapisan tautan BLE. Pada UJI-07 dan UJI-09 di satu perangkat Android selama sekitar satu menit, 99,63 persen paket sukses diproses dengan latensi internal `SharedFlow` rata-rata 1,27 milidetik—jauh di bawah batas 5 milidetik.

[jeda]

Pada UJI-10, pengujian *bench endurance* selama sekitar 1,78 jam mengalirkan 31.202 paket kontinu tanpa *crash*, *boot count* bertahan di angka 1, dan heap ESP32 stabil di 180.032 byte.

[jeda]

Terakhir, pada UJI-12, karena kami belum memiliki izin etik IRB untuk menguji pasien ulkus aktif, verifikasi dilakukan lewat *Software-in-the-Loop* sintetis: 21 *suite* dan 140 *unit test* di Android Studio seluruhnya lulus tanpa gagal. Batasnya jelas: ini membuktikan determinisme kode terhadap aturan klinis, bukan sensitivitas diagnostik pada pasien sesungguhnya.

---

<a id="slide-09"></a>
## Slide 09 — Akselerator Kolaborasi Tim & Transparansi Teknis
_Source: `src/slides/s09.rs`_

Perangkat lunak yang baik seharusnya menjadi akselerator bagi disiplin lain di dalam tim, sekaligus jujur mencatat batasnya sendiri.

[jeda]

Pertama, saat Hanan merancang PCB dan Elka menata perutean kabel di sol tipis, urutan fisik pin sensor tidak berurutan secara indeks. Alih-alih memaksa perangkat keras dirombak, saya memetakan ulang indeks kanal pada parser CSV agar perangkat keras, model klinis, dan Android bisa berjalan paralel.

[jeda]

Kedua, menguji aturan asimetri suhu dua hari berturut-turut secara fisik sangat lambat untuk setiap revisi parameter. Dengan `ClinicalScenarioSeeder` dan basis data Docker lokal, perubahan logika dapat diuji secara deterministik dalam hitungan detik. Ketiga, saat uji jalan bersama Daffa, aplikasi Android dan konsol dokter langsung kami pakai sebagai alat pantau sinyal *real-time* di lapangan.

[jeda]

Di sisi kanan adalah disiplin pencatatan `TECH_DEBT.md` tanpa *cherry-picking*. Ada tiga batas terbuka utama yang kami catat secara transparan. Pertama, pada TD-1, perilaku penghitungan langkah saat fase transisi pada `WalkingFSM` sudah teruji pada 100 langkah di UJI-04 dengan akurasi 99 persen—menyisakan satu langkah ekstra di percobaan kedua—sehingga yang tersisa adalah uji khusus transisi duduk-ke-berdiri. Kedua, pada TD-11, ambang tekanan saat ini masih statis 950 kPa karena kalibrasi alometrik berat badan belum diaktifkan. Ketiga, pada TD-13, perangkat keras belum memiliki IC *fuel gauge* baterai sehingga angka baterai di antarmuka belum merupakan pembacaan riil.

---

<a id="slide-10"></a>
## Slide 10 — Fondasi Ilmiah: Dari Teori Kuliah ke Purwarupa Terverifikasi
_Source: `src/slides/s10.rs`_

Teknologi dan pustaka perangkat lunak terus berevolusi, tetapi prinsip dasar rekayasa menjadi jangkar agar sistem tetap teraudit.

[jeda]

Seluruh implementasi purwarupa terverifikasi pada tingkat kesiapan TRL 4 hingga 5 ini berakar pada empat rumpun keilmuan. Pertama, Teorema Nyquist dan sistem berbasis mikroprosesor melandasi pemilihan transmisi BLE 5 Hz untuk irama langkah 1 hingga 2 Hz serta tren suhu lambat—didukung cuplikan internal IMU 50 dan 20 Hz—serta penjadwalan non-blocking `millis()`.

[jeda]

Kedua, konsep *Finite State Machine* dan pengujian perangkat lunak terwujud dalam `WalkingFSM` serta 140 kasus uji otomatis berbasis *Software-in-the-Loop*. Ketiga, prinsip arsitektur perangkat lunak, basis data, komputasi awan, dan keamanan mendasari pemisahan *thread* lewat `SharedFlow`, persistensi luring 60 detik di Room DB, serta autentikasi *stateless* JWT pada Go dan PostgreSQL.

[jeda]

Keempat, ilmu Interaksi Manusia dan Komputer serta pengembangan web membimbing kami menyelaraskan bahasa antarmuka dan platform dengan konteks aktivitas: aplikasi mobile yang suportif bagi pasien, dan konsol web responsif yang tajam bagi dokter.

---

<a id="slide-11"></a>
## Slide 11 — Penutup — Kemandirian & Prasyarat Menuju Pra-IRB
_Source: `src/slides/s11.rs`_

Pada akhirnya, ukuran keberhasilan sistem pemantauan kesehatan bukanlah seberapa rumit arsitekturnya, melainkan seberapa tenang ia mendampingi pasien dan seberapa jujur ia menyajikan batasnya kepada dokter serta penguji.

[jeda]

Hari ini, keempat lapisan perangkat lunak DiabFoot Guard—dari ESP32-C3 hingga konsol web dokter—telah terhubung utuh, terverifikasi oleh 140 kasus uji deterministik, dan mengalirkan 31.202 paket uji *bench* tanpa kebocoran memori.

[jeda]

Fondasi perangkat lunak fungsionalnya telah siap untuk masuk ke tahap persiapan protokol pra-IRB. Namun secara jujur, sebelum menyentuh pasien diabetes yang sesungguhnya, empat prasyarat wajib ditutup terlebih dahulu: peningkatan baterai di atas 300 mAh lengkap dengan *fuel gauge* dan *duty-cycling*, penguatan jalur FSR dengan FPC silikon, penyelesaian kalibrasi bobot beserta pengukuran profil RAM aplikasi, serta penguatan infrastruktur cloud menuju arsitektur klaster tanpa *single point of failure* yang patuh regulasi data kesehatan.

[jeda]

Terima kasih. Saya siap menerima pertanyaan dan masukan dari Dewan Penguji.

---

## Cadangan Angka & Referensi Tanya-Jawab Penguji (Terverifikasi BAB 1–8)

### 1. Hasil Pengujian & Batas Kondisi
- **UJI-04 & UJI-05 (WalkingFSM):** Akurasi langkah `99,00%` (100 langkah, 5×20 langkah; +1 langkah transisi di Percobaan 2); kesesuaian fase gait `96,30%` vs Perry & Burnfield (sub-fase *Heel-Strike* `< 50 ms` terkuantisasi pada 5 Hz menjadi `0,9%` vs norma `2–5%`).
- **UJI-06 (Reliabilitas BLE):** `0,00%` *packet loss* (`223/223` paket @ RSSI `-66 dBm`, ~45 detik, 1 perangkat; `0` galat CRC16 Link Layer BLE).
- **UJI-07 & UJI-09 (Latensi & GATT→FSM):** Latensi internal `SharedFlow` rata-rata `1,27 ms` (`P95 = 1,61 ms`, batas `< 5 ms`; interval antar-paket BLE `225,5 ms`); sukses pemrosesan GATT → FSM `99,63%` (`267/268` paket, ~1 menit, 1 perangkat Android).
- **UJI-10 (Bench Endurance):** `31.202` paket kontinu (~1,78 jam) tanpa *crash*/putus, `Boot Count = 1`, *internal heap* konstan `180.032 bytes`.
- **UJI-11 (Baterai — Pengakuan Jujur):** `2,97 jam` @ `101,5 mA` kontinu pada sel `300 mAh` (*no-sleep*). Target sesi `BAB 8`: `≥ 2,0 jam`; target pengembangan harian `BAB 5` Tabel 5.1/5.10: `≥ 8,0 jam` (memerlukan upgrade kapasitas sel >300 mAh + *adaptive BLE duty-cycling* & *deep sleep*).
- **UJI-12 (Determinisme Aturan — SiL):** `100%` deterministik pada `4` skenario sintetis + `21 suite / 140 unit test` lulus (`0 fail, 0 err, 0 skip`). Membuktikan determinisme implementasi aturan, bukan akurasi diagnostik klinis.

### 2. Jejak Aplikasi & Infrastruktur
- **Ukuran APK Android (Debug):** `18,32 MB` (`19.205.119 bytes`, terukur dari `app/build/outputs/apk/debug/app-debug.apk`).
- **RAM Runtime Android:** **`[PERLU DIUKUR DI PERANGKAT FISIK]`** — jalankan di Android Studio Profiler atau `adb shell dumpsys meminfo com.project.insole` saat koneksi BLE 5 Hz aktif.
- **RAM Kontainer Docker (Terukur via `docker stats --no-stream` di `rezaserver`, 8 vCPU / 7,0 GiB RAM):**
  - **Idle (3 kontainer total = `54,52 MiB` / `0,77%` RAM host):** `diabfoot-postgres` `21,77 MiB` (`7` PIDs) · `diabfoot-api` `18,30 MiB` (`5` PIDs) · `diabfoot-web` `14,45 MiB` (`9` PIDs).
  - **Pertumbuhan Konkurensi (`diabfoot-api`, jalur *stateless* `GET /v1/me` HTTP 401, 0 galat):** `C=10` (50 req) → `20,38 MiB` (`+2,08 MiB`); `C=50` (250 req) → `22,00 MiB` (`+3,70 MiB`); `C=100` (500 req) → `22,76 MiB` (`+4,46 MiB`); `C=200` (1.000 req) → `23,56 MiB` (`+5,26 MiB`, total 3 kontainer `59,97 MiB` ≈ **`+27 KiB/koneksi`**).
  - **Batas Pengujian (Jujur untuk Penguji):** Pengujian ini mengukur jalur *stateless* HTTP 401 (tanpa operasi tulis JSONB ke PostgreSQL sehingga RAM Postgres tetap datar `21,0–22,1 MiB`). Pada beban produksi dengan tulis DB serentak skala hilirisasi (`5%` = `1,02 jt` pengguna), *bottleneck* utama adalah *connection pool* PostgreSQL, I/O disk, dan *single-node SPOF*—bukan memori *idle* Go.

### 3. Justifikasi Platform & Skala Hilirisasi
- **Mobile App vs Mobile Web (2024–2025):** ~**88%–90%** waktu penggunaan smartphone dihabiskan di aplikasi native vs **10%–12%** di mobile web (rata-rata ~3,6 jam/hari di aplikasi — Sensor Tower/data.ai, eMarketer/Insider Intelligence, Statista). Mendukung pemilihan Android Native untuk pasien *on-the-go* + Responsive Web App untuk dokter (desktop kantor utama + ponsel saat darurat).
- **Skala Target Pengguna (Slide 14 Hilirisasi & `BAB_01.tex`):**
  - DM Indonesia (IDF 2024): **`20,4 juta`** (proyeksi 2045: `28,6 juta`) → **`5%` = `1,02 juta` pengguna**.
  - Neuropati Perifer (~50% DM, IWGDF): **`~10,2 juta`** → **`5%` = `510.000` pengguna**.
  - Prevalensi DFU (~15% DM, Kemenkes 2022): **`~3,06 juta`** → **`1%` = `30.600` pengguna** (ditambah ekspansi ASEAN pada Fase 3).
  - *Konsekuensi:* Single-node Docker 3 kontainer **tidak layak** untuk skala ini → produksi wajib klaster multi-region/multi-negara, *load balancer* + *auto-scaling*, PostgreSQL HA + *queue/cache*, CDN, Zero-SPOF, dan kepatuhan UU PDP / Permenkes RME.
