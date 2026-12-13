# Copilot Instructions — Naraya-Studio-RS

Before making any architecture, code, or documentation changes in this repository, read and strictly follow:
- `docs/RUST_ENGINEERING_STANDARD.md`
- `docs/BLUEPRINT_COMPLIANCE.md`
- `docs/NARAYA_UI_UX_ARCHITECTURE_SPEC.md`

## Core Engineering Rules (Model A — Homogeneous Rust Standard)
1. **Preserve the Contract & Locked Scope:**
   - Keep all scope boundaries locked: `AI Video`, `AI Agent`, `Product` (`@Product_01`), locked host `Naraya` (`identity_locked = true`), `Style` presets, `OutputSpec`, sequential `AudioSpec`, and `Model Manager`.
   - NEVER add `AI Image`, `Dreamina`, `Upgrade`, `Buy credits`, `Skills`, `GPT`, `Seedance`, or a `Language` selector (`naraya-ui` `view::tests::labels_stay_within_blueprint_scope`).
2. **Rebuild Internals in Rust (`R0`):**
   - Keep all 8 workspace crates (`naraya-core`, `naraya-agent`, `naraya-assets`, `naraya-provider`, `naraya-storage`, `naraya-translator`, `naraya-ui`, `naraya-workflow`) in clean, warning-free Rust (`cargo test --workspace` and `cargo clippy --workspace -- -D warnings`).
3. **Rust-First, Not Rust-at-Any-Cost (`Exception Register`):**
   - Treat external non-Rust runtimes (`EXC-INF-001` WanGP `wgp.py` + checkpoints, `EXC-MUX-002` FFmpeg) strictly as isolated boundaries inside `naraya-provider` with explicit pre-flight checks, process cleanup (`CancelToken`), and no silent hangs.
   - Do not introduce new non-Rust dependencies without recording an explicit exception in `docs/RUST_ENGINEERING_STANDARD.md`.
4. **Evidence Before Claims & Stop Rule:**
   - Strictly follow the status vocabulary: `NOT STARTED`, `IMPLEMENTED`, `BUILT`, `TESTED`, `VALIDATED`, `RELEASED`.
   - NEVER claim a pipeline or feature is `VALIDATED` based only on unit tests or compilation. `VALIDATED` requires actual execution output on target hardware (RTX 2060 Super 8 GB VRAM + 16 GB RAM) verifying consistent Naraya identity and product accuracy.
   - Prioritize stabilizing the `P3 — Vertical Slice` end-to-end video pipeline before adding secondary UI features.