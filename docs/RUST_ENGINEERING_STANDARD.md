# Standar Reimplementasi Rust & Governance — NARAYA STUDIO

Dokumen ini menerapkan metodologi **Blueprint Homogeneous & Heterogeneous Rust Reimplementation v1.0** (Model A — *Homogeneous Behavior-Preserving* dengan disiplin *Rust-first, not Rust-at-any-cost* dan *Evidence before claims*) ke repository `Naraya-Studio-RS`.

---

## 1. Klasifikasi Model & Aturan Inti

- **Model Arsitektur:** **Model A (Homogeneous Ecosystem Reimplementation)** dengan alur kerja dan struktur UX mengacu pada baseline Marketing Studio dalam batas ruang lingkup terkunci (`docs/BLUEPRINT_COMPLIANCE.md`).
- **Scope Terkunci:** `AI Video`, `AI Agent`, `Product` (`@Product_01`), host terkunci `Naraya` (`identity_locked = true`), `Style` presets, `OutputSpec`, sequential `AudioSpec` (VO Naraya + SFX MMAudio + FFmpeg muxing), dan `Model Manager`.
- **Non-Goals (Dilarang Masuk):** `AI Image`, `Dreamina`, `Upgrade`, `Buy credits`, `Skills`, `GPT`, `Seedance`, dan kontrol pemilih bahasa (`Language` selector).
- **4 Prinsip Wajib:**
  1. **Preserve the contract:** Jangan mengubah kontrak perilaku, identitas Naraya, dan batasan scope yang sudah dikunci.
  2. **Rebuild the internals:** Implementasi internal dibangun dalam Rust modular (`8` crate workspace tanpa circular dependency).
  3. **Rust-first, not Rust-at-any-cost:** Setiap komponen non-Rust wajib dicatat dalam *Exception Register* beserta boundary, mitigasi, dan *exit criterion*.
  4. **Evidence before claims:** Jangan pernah mengklaim fitur/jalur `VALIDATED` hanya karena kompilasi (`BUILT`) atau unit test (`TESTED`) lulus tanpa bukti eksekusi nyata di hardware target.

---

## 2. Klasifikasi Komponen & Exception Register

| Kelas | Komponen | Status | Batasan / Keputusan |
|---|---|---|---|
| **R0 — Rust-owned source** | `naraya-core`, `naraya-agent`, `naraya-assets`, `naraya-provider`, `naraya-storage`, `naraya-translator`, `naraya-ui`, `naraya-workflow` | Aktif | Wajib 100% Rust (`edition = "2021"`). |
| **R2 — Third-party dependency** | `eframe 0.30` / `egui`, `image`, `serde`, `serde_json`, `tokio`, dll. | Aktif | Versi dikunci melalui `Cargo.lock`. |
| **R1/R3 — Exception `EXC-INF-001`** | **WanGP (`wgp.py` + `env_uv\Scripts\python.exe` + checkpoints `.safetensors`)** | Terisolasi | **Alasan:** Inference video Wan 2.1 / Wan 2.2 / Phantom / MMAudio berbasis PyTorch/CUDA/`mmgp` belum memiliki pengganti Rust-native yang berjalan di RTX 2060 Super 8 GB VRAM. **Boundary:** Hanya diakses via proses terisolasi oleh `WanGpProvider` dengan settings JSON & `CancelToken`. **Mitigasi:** Pre-flight check `.incomplete`/`.lock` & kill proses saat batal. **Exit criterion:** Inference video lokal Rust-native mencapai paritas kualitas dan batas VRAM 8 GB. |
| **R1/R3 — Exception `EXC-MUX-002`** | **FFmpeg (`ffmpeg.exe`)** | Terisolasi | **Alasan:** Muxing audio WAV + video MP4 yang stabil. **Boundary:** Hanya dipanggil oleh `WanGpProvider` setelah render selesai. **Exit criterion:** Muxer MP4/audio Rust-native tervalidasi. |

---

## 3. Matriks Status Verifikasi Aktual (Evidence Before Claims)

Gunakan kosakata status baku: `NOT STARTED` → `IMPLEMENTED` → `BUILT` → `TESTED` → `VALIDATED` → `RELEASED`.

| Jalur / Subsistem | Status Saat Ini | Bukti & Catatan Jujur |
|---|---|---|
| **Workspace Rust & Static Checks** | `TESTED` | `cargo test --workspace` (52 tests) & `cargo clippy --workspace -- -D warnings` lulus. Formatting `rustfmt` lama masih memiliki drift. |
| **Jalur `Wan 2.2 TI2V 5B`** | `TESTED` (Kontrak Gagal) | Uji GPU nyata di RTX 2060 Super menghasilkan `.mp4` 5 dtk, namun gagal memenuhi kontrak identitas wajah Naraya & akurasi pakaian produk. |
| **Jalur `Phantom 1.3B` (`image_refs`)** | `IMPLEMENTED` / `TESTED` (Unit Test) | Mapping `image_refs` & pre-flight guard sudah diimplementasikan (PR #2). **Belum `VALIDATED`**: bobot `wan2_1_phantom_1.3B_mbf16.safetensors` dan `Wan2.1_VAE.safetensors` belum terpasang dan belum ada uji render `.mp4` nyata. |
| **Jalur `Audio: SFX` (`MMAudio` + `FFmpeg`)** | `IMPLEMENTED` | **Belum `VALIDATED`**: bobot `v1-44.pth` belum lengkap dan belum diuji muxing end-to-end pada render nyata. |
| **Translator (`naraya-translator`)** | `TESTED` (Terbatas) | Berbasis kamus frasa deterministik dan menolak kata Indonesia di luar daftar dengan aman; belum menjadi penerjemah umum penuh. |
| **Mode `AI Agent`** | `NOT STARTED` / Placeholder | Masih mengembalikan error placeholder `TBD` saat dieksekusi. |

---

## 4. Stop Rule & Gerbang Milestone

1. **Stop Rule:** Jangan menaikkan status subsistem apa pun menjadi `VALIDATED` sebelum ada bukti output nyata pada hardware target (`RTX 2060 Super 8 GB VRAM + 16 GB RAM`) yang memenuhi kontrak identitas wajah Naraya dan akurasi produk.
2. **Gerbang `P3 — Vertical Slice`:** Minimal 1 jalur end-to-end (`Brief` → `Translator` → `Phantom 1.3B` / `WanGP` → `.mp4`) harus terbukti konsisten secara visual sebelum menambah fitur sekunder atau UI tambahan.