# Baseline UI Dreamina Marketing Studio: observasi dari screenshot owner

Sumber: 9 screenshot dari owner (21 Nov 2026): 6 jalur **AI Video** (01-06) dan 3 jalur **AI Agent** (07-09), folder `docs/baseline/dreamina-marketing-studio/`.
Semua 828 x 1792 px (layar iPhone, Safari, tab 9-10), jam 03.27-03.35.
Konfirmasi owner: halaman dibuka dengan mode Desktop Website, jadi yang terlihat adalah tata letak desktop Dreamina, bukan tampilan smartphone.
Lebar viewport CSS dan skala tampilan TIDAK diketahui, sehingga ukuran piksel elemen belum bisa diukur akurat.
Dicatat hanya yang terlihat. Ukuran, jarak, warna kode, dan font belum diukur.

## State yang tertangkap
| # | File | State |
|---|---|---|
| 1 | 01-ai-video-awal | Kondisi awal tab AI Video |
| 2 | 02-dropdown-model | Dropdown model terbuka |
| 3 | 03-rasio-resolusi | Popover rasio dan resolusi |
| 4 | 04-durasi | Popover durasi |
| 5 | 05-picker-product | Picker Product |
| 6 | 06-picker-avatar | Picker Avatar |

## Elemen yang terlihat
- **Judul:** "Make a hit with *Marketing Studio*" (kata Marketing Studio miring); di atasnya carousel gambar/video contoh.
- **Tab mode:** AI Video (aktif), AI Image, AI Agent.
- **Panel input (satu baris):** tile Style (thumbnail berlabel "General Video"), tile Product, tile Avatar, kolom teks "Describe your video. Example: Unbox the product and show it off in a 15-second video.", tombol Generate (tampil nonaktif, dengan angka kredit di bawah labelnya).
- **Baris opsi:** "+ Reference"; pemilih model; rasio dan resolusi; durasi.
- **Dropdown model** (judul kecil "Generate with: Dreamina Seedance 2.5 by Seed"): Dreamina Seedance 2.5 (TOP, 4s-30s, 480P~1080P, tercentang); Seedance 2.0 Mini (Credit saver, 4s-15s, 720P~4K); Seedance 2.0 Fast (4s-15s, 720P~4K); Seedance 2.0 (4s-15s, 720P~4K); HappyHorse 1.1 (4s-15s, 720P~1080P); ada item lain di bawah yang terpotong.
- **Rasio:** 21:9, 16:9 (terpilih), 4:3, 1:1, 3:4, 9:16. **Resolusi:** 480P, 720P (terpilih), 1080P.
- **Durasi:** slider dengan tanda 0, 5, 10, 15, 20, 25, 30; nilai 15 s di kotak angka.
- **Picker Product:** tab "From Dreamina" / "My products"; tile "Add product"; contoh produk berlabel Portable Blender, Energy Drink, Over-Ear Headphones, Hydrating Serum, Snack Sticks, Red Striped Shirt, Citrus Perfume; tombol tutup.
- **Picker Avatar:** tab Avatars / Influencers / Elements; subtab From Dreamina / My avatars / Favorites; filter Gender, Style, Body, Ethnicity; tile "Create avatar"; galeri avatar berlabel nama; tombol tutup.
- **Di bawah panel:** kartu "My generations", kartu tool (Video recreator, Product swap, Product shoot, dst.), chip kategori (All, Social Media, Product Showcases, Creative Ads, Marketplace, Posters), galeri contoh bergaya masonry.
- **Rangka halaman:** sidebar ikon vertikal di kiri (beberapa ikon berlabel New/Beta); bar atas dengan Buy credits, Upgrade, ikon, angka kredit, avatar akun; banner promosi di atas.

## Tab AI Agent (screenshot 07-09)
| # | File | State |
|---|---|---|
| 7 | 07-ai-agent-awal | Kondisi awal tab AI Agent |
| 8 | 08-ai-agent-popover-auto | Popover "Auto" terbuka |
| 9 | 09-ai-agent-skills | Popover "Skills" terbuka |

- Tab AI Agent aktif (beda dengan AI Video: **tidak ada tile Style, Product, Avatar**). Kolom teks lebih besar: "Describe your goal. Example: Promote my product with a set of posters and short videos." Tombol Generate (nonaktif).
- Baris opsi: "+ Reference", "Auto" (dengan ikon), "Skills" (ikon kunci pas); di kanan pemilih model agent bertuliskan "GPT 5.6 Luna" dengan panah dropdown.
- Baris chip skill: "/ Batch ad creator", "/ Video localization", "/ Object swap", "/ Ad recreator", "/ Viral video ad", "More skills >".
- **Popover Auto:** tab Video | Image. Kiri: "Model · Auto" (tercentang), Dreamina Seedance 2.5 Flash, 2.5, 2.0 Mini, 2.0 Fast, 2.0. Kanan: Aspect ratio (Auto terpilih, 21:9, 16:9, 4:3, 1:1, 3:4, 9:16) dan Resolution (Auto terpilih, 480P, 720P, 1080P).
- **Popover Skills:** kolom "Search skills", tautan "More skills >"; item berlabel "Dreamina": Viral video ad ("Create a viral ad from your product and idea."), Ad recreator ("Rework a reference ad for your brand."), Object swap ("Rebuild a video shot for shot, changing only select..." terpotong), Product to video ("Turn a product link into a ready-to-post marketing..." terpotong), Video localization ("Adapt an ad video for a new market."), Batch ad creator (terpotong).
- Yang tidak terlihat: apa yang terjadi saat Generate, bagaimana agent menampilkan rencana/langkah, hasil, dan isi tab Image di popover.

## Tidak tertangkap (belum bisa dibandingkan)
Panel Style terbuka; panel "+ Reference"; state mengisi/Generate/proses/hasil (AI Video maupun AI Agent); tab AI Image (di luar scope); **viewport PC dengan resolusi yang diketahui** (screenshot ini mode desktop di layar iPhone; tata letak pada lebar PC yang lebih besar bisa berbeda); state hover/fokus/error; bagian dropdown model yang terpotong.

## Tidak boleh dibawa ke NARAYA STUDIO (Blueprint par. 02, par. 03)
Tab AI Image dan kartu tool gambar; branding/logo Dreamina; daftar skill/preset Dreamina (Blueprint melarang preset dan tool yang belum disetujui); nama model agent "GPT 5.6 Luna"; daftar model dan nama model Dreamina (model/provider TBD); skema kredit (angka kredit, Buy credits, Upgrade: kredit TBD); banner promosi; navigasi situs lain di luar jalur video.

## Perlu keputusan owner sebelum UI dibuat (tetap TBD)
- Framework Rust untuk UI aplikasi PC/laptop belum dipilih.
- Isi panel Style dan panel Reference (belum ada screenshot).
- Cara AI Agent bekerja (Auto, Skills, pemilih model agent) = internals Agent masih TBD.

## Keputusan owner terkait baseline (21 Nov 2026)
- Platform: aplikasi desktop di PC/laptop. Screenshot saat ini = tata letak desktop: sah untuk struktur, urutan elemen, isi panel, dan alur; belum sah untuk perbandingan ukuran, jarak, dan warna pada piksel.
- Avatar: hanya Naraya. Galeri avatar Dreamina, filter Gender/Style/Body/Ethnicity, tab Influencers/Elements, dan "Create avatar" tidak dibawa.
