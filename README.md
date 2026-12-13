# NARAYA STUDIO (Rust) v0.1: fondasi modular dari nol

Mengikuti Blueprint v1.0 (21 Nov 2026). Basis kode lama (Python/HTML) bukan fondasi dan tidak dimigrasi (D-01).

```
cargo test      # 7 tes, tanpa dependensi eksternal
```

| Crate (nama = usulan, belum dikunci) | Isi |
|---|---|
| `naraya-core` | Tipe domain (Brief, AssetRef, Stage, VideoResult) + kontrak antarmodul (AssetInput, AgentOrchestrator, VideoProvider) |
| `naraya-workflow` | Alur 4 tahap par. 04: Brief & Referensi, AI Agent, AI Video Generation, Video Result |

Lihat `docs/BLUEPRINT_COMPLIANCE.md` untuk pemisahan keputusan owner, usulan, TBD, dan bagian yang menunggu.
