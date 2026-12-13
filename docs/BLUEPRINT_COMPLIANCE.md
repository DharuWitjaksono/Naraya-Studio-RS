# Kepatuhan terhadap Blueprint v1.0

## 1. Keputusan owner yang diikuti
| ID | Keputusan | Pelaksanaan |
|---|---|---|
| D-01 | Rust dari nol, tanpa migrasi kode lama | Workspace Rust baru; kode Python/HTML lama tidak dipakai |
| D-03 | Modular, kontrak eksplisit, tanpa circular dependency | `naraya-workflow` hanya bergantung pada `naraya-core` (trait); `cargo tree` memverifikasi |
| D-04 | Hanya video marketing | Satu-satunya tipe hasil adalah `VideoResult`; tidak ada tipe hasil gambar |
| D-05 | AI Agent inti, bukan chatbot | Tidak ada kode percakapan/chat. Agent hanya kontrak `AgentOrchestrator` |
| D-06 | Naraya host/model | Naraya masuk sebagai referensi `AvatarImage` di `Brief` |
| Par. 02 | Gambar hanya input referensi; tanpa image generator | `ReferenceKind` hanya ProductImage, AvatarImage, ReferenceVideo |
| Pilihan A (owner, 21 Nov) | Ikuti PDF penuh | Dokumen ini |
| Par. 06 Platform | Owner (21 Nov): aplikasi desktop di PC/laptop (bukan web) | Framework Rust belum diputuskan |
| Par. 03 Aset Naraya | Owner mengunggah video referensi (20 Nov): `assets/naraya/naraya-reference.mp4`, 1280x720, 5,1 dtk. Tile Naraya di UI memakai satu bingkai dari video itu (crop persegi 256x256, `crates/naraya-ui/assets/naraya-tile.png`). Belum ikut ke `Brief` | Wajah/karakter tidak diubah |
| Par. 03 Avatar | Owner (21 Nov): hanya Naraya | Tidak ada galeri/filter avatar di rancangan UI; kontrak `Brief` tidak diubah |

## 2. Fakta terverifikasi
- `cargo test`: 7 lulus, 0 gagal, 0 peringatan kompilasi; tanpa dependensi eksternal (`cargo tree`).
- Diuji hanya dengan Rust 1.75 di lingkungan Linux ini.

## 3. Usulan (belum dikunci, Blueprint par. 05)
- Nama crate dan bentuk trait (`AssetInput::resolve`, `AgentOrchestrator::prepare`, `VideoProvider::generate`).
- Gagal pada suatu tahap = tetap di tahap itu; kebijakan ulang/revisi = TBD.

## 4. TBD (tidak diisi, par. 06)
Platform aplikasi; framework Rust (UI, server, packaging); provider/model video; isi dan otonomi AI Agent; spesifikasi output (durasi, rasio, resolusi, format, jumlah, batas ukuran); penyimpanan; biaya dan kredit; akun, API key, keamanan; detail UI pixel-level; pilihan Style.

## 5. Status modul par. 05
| Modul | Status | Alasan |
|---|---|---|
| UI / Presentation | Belum dibuat | Butuh screenshot Dreamina Marketing Studio (viewport dan state sama) sebagai baseline; platform dan framework TBD |
| Video Workflow | Dibuat (`naraya-workflow`) | Alur par. 04 |
| Agent Orchestration | Hanya kontrak | Internals TBD |
| Asset Input | Hanya kontrak | Penyimpanan TBD |
| Video Provider Adapter | Hanya kontrak | Provider belum dipilih |
| App Data / Config | Belum dibuat | Penyimpanan, akun, keamanan TBD |

## 6. Menunggu dari owner
1. Framework Rust untuk UI aplikasi desktop.
2. Untuk perbandingan piksel (D-07): screenshot dari browser PC/laptop dengan resolusi/viewport yang dicatat, tab AI Video dan AI Agent, termasuk panel Style, panel Reference, dan state setelah Generate. 9 screenshot mode Desktop Website di iPhone yang sudah ada di `docs/baseline/` cukup untuk struktur dan alur (lihat `DREAMINA_BASELINE_OBSERVASI.md`).
3. Keputusan provider/model video. Pilihan sebelumnya di chat (OpenAI, Gemini, Seedance) belum saya anggap berlaku di bawah Pilihan A.
