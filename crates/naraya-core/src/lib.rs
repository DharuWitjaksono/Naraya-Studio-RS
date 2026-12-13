//! naraya-core: tipe domain dan kontrak antarmodul NARAYA STUDIO.
//!
//! Crate ini tidak punya dependensi eksternal.

use std::fmt;

/// Jenis bahan masukan (hanya INPUT referensi; tidak ada tipe output gambar).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceKind {
    ProductImage,
    AvatarImage,
    ReferenceVideo,
}

/// Rujukan ke satu bahan masukan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRef {
    pub id: String,
    pub kind: ReferenceKind,
}

/// Aset produk dengan dukungan banyak sudut foto dan metadata terstruktur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductAsset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub image_paths: Vec<String>,
}

impl ProductAsset {
    pub fn validate(&self) -> Result<(), NarayaError> {
        if self.id.trim().is_empty() {
            return Err(NarayaError::InvalidInput(
                "id produk tidak boleh kosong".into(),
            ));
        }
        if self.name.trim().is_empty() {
            return Err(NarayaError::InvalidInput(
                "nama produk tidak boleh kosong".into(),
            ));
        }
        if self.image_paths.is_empty() {
            return Err(NarayaError::InvalidInput(
                "produk minimal memiliki satu foto referensi".into(),
            ));
        }
        if self.image_paths.iter().any(|p| p.trim().is_empty()) {
            return Err(NarayaError::InvalidInput(
                "path gambar produk tidak boleh kosong".into(),
            ));
        }
        Ok(())
    }
}

/// Referensi host/model utama **Naraya** dengan penguncian identitas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NarayaAvatarRef {
    pub identity_locked: bool,
    pub face_ref: String,
    pub body_outfit_ref: Option<String>,
    pub pose_expression_note: Option<String>,
}

impl NarayaAvatarRef {
    pub fn validate(&self) -> Result<(), NarayaError> {
        if !self.identity_locked {
            return Err(NarayaError::InvalidInput(
                "identitas Naraya wajib terkunci (identity_locked = true)".into(),
            ));
        }
        if self.face_ref.trim().is_empty() {
            return Err(NarayaError::InvalidInput(
                "referensi wajah Naraya tidak boleh kosong".into(),
            ));
        }
        Ok(())
    }
}

/// Gaya visual iklan terstruktur (P1, diaktifkan bertahap sesuai persetujuan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StylePreset {
    Ugc,
    Commercial,
    Luxury,
    Cinematic,
    Unboxing,
    ProductShowcase,
    Asmr,
}

/// Pemisahan bahasa prompt, dialog, dan subtitle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageSpec {
    pub prompt_lang: String,
    pub dialogue_lang: String,
    pub subtitle_lang: Option<String>,
}

impl Default for LanguageSpec {
    fn default() -> Self {
        Self {
            prompt_lang: "Indonesian".into(),
            dialogue_lang: "Indonesian".into(),
            subtitle_lang: None,
        }
    }
}

/// Konfigurasi audio sekuensial: Voice-Over Naraya (identity_locked) + Efek Suara Latar (MMAudio).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioSpec {
    pub vo_enabled: bool,
    pub vo_script: String,
    pub sfx_enabled: bool,
    pub sfx_prompt: String,
    pub sfx_balance_pct: u8,
}

impl Default for AudioSpec {
    fn default() -> Self {
        Self {
            vo_enabled: true,
            vo_script: String::new(),
            sfx_enabled: true,
            sfx_prompt: String::new(),
            sfx_balance_pct: 20,
        }
    }
}

impl AudioSpec {
    /// Estimasi durasi baca Voice-Over Naraya (~2.5 kata/detik untuk ritme affiliate natural).
    pub fn estimated_vo_secs(&self) -> f32 {
        let words = self.vo_script.split_whitespace().count();
        if words == 0 {
            0.0
        } else {
            (words as f32) / 2.5
        }
    }

    pub fn validate(&self) -> Result<(), NarayaError> {
        if self.vo_enabled && self.vo_script.trim().is_empty() {
            return Err(NarayaError::InvalidInput(
                "naskah Voice-Over Naraya tidak boleh kosong saat VO aktif".into(),
            ));
        }
        if self.sfx_balance_pct > 50 {
            return Err(NarayaError::InvalidInput(
                "SFX Balance maksimal 50% agar Voice-Over Naraya tetap dominan".into(),
            ));
        }
        Ok(())
    }
}

/// Sub-tahap eksekusi sekuensial di GPU 8 GB VRAM (Video -> VO -> SFX -> Mux).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineSubStage {
    RenderVideo = 1,
    VoiceOverNaraya = 2,
    SfxMmaudio = 3,
    MuxMp4 = 4,
}

impl PipelineSubStage {
    pub fn step_number(self) -> u8 {
        self as u8
    }

    pub fn label(self) -> &'static str {
        match self {
            PipelineSubStage::RenderVideo => "Render Video",
            PipelineSubStage::VoiceOverNaraya => "Suara Naraya",
            PipelineSubStage::SfxMmaudio => "Efek Suara",
            PipelineSubStage::MuxMp4 => "Gabung MP4",
        }
    }
}

/// Parameter output video yang dibatasi kemampuan model & hardware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputSpec {
    pub aspect_ratio: String,
    pub resolution: String,
    pub duration_secs: u16,
    pub num_videos: u8,
}

impl OutputSpec {
    pub fn validate(&self) -> Result<(), NarayaError> {
        if !matches!(
            self.aspect_ratio.as_str(),
            "21:9" | "16:9" | "4:3" | "1:1" | "3:4" | "9:16" | "4:5"
        ) {
            return Err(NarayaError::InvalidInput(format!(
                "rasio tidak didukung: {}",
                self.aspect_ratio
            )));
        }
        let res_upper = self.resolution.to_ascii_uppercase();
        if !matches!(res_upper.as_str(), "480P" | "720P" | "1080P") {
            return Err(NarayaError::InvalidInput(format!(
                "resolusi tidak didukung: {}",
                self.resolution
            )));
        }
        if self.duration_secs == 0 {
            return Err(NarayaError::InvalidInput(
                "durasi video harus lebih dari 0 detik".into(),
            ));
        }
        if !matches!(self.num_videos, 1 | 2 | 4) {
            return Err(NarayaError::InvalidInput(
                "jumlah variasi video harus 1, 2, atau 4".into(),
            ));
        }
        Ok(())
    }
}

/// Brief video marketing (tahap 01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brief {
    pub instruction: String,
    pub references: Vec<AssetRef>,
}

impl Brief {
    pub fn new(instruction: impl Into<String>) -> Self {
        Brief {
            instruction: instruction.into(),
            references: Vec::new(),
        }
    }

    pub fn with_reference(mut self, id: impl Into<String>, kind: ReferenceKind) -> Self {
        self.references.push(AssetRef {
            id: id.into(),
            kind,
        });
        self
    }

    pub fn references_of(&self, kind: ReferenceKind) -> impl Iterator<Item = &AssetRef> {
        self.references.iter().filter(move |r| r.kind == kind)
    }

    pub fn validate(&self) -> Result<(), NarayaError> {
        if self.instruction.trim().is_empty() {
            return Err(NarayaError::InvalidInput(
                "instruksi brief tidak boleh kosong".into(),
            ));
        }
        for r in &self.references {
            if r.id.trim().is_empty() {
                return Err(NarayaError::InvalidInput(
                    "id referensi aset tidak boleh kosong".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Spesifikasi lengkap satu pekerjaan produksi video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobSpec {
    pub job_id: JobId,
    pub project_id: String,
    pub model_id: String,
    pub brief: Brief,
    pub product: Option<ProductAsset>,
    pub naraya: NarayaAvatarRef,
    pub style: Option<StylePreset>,
    pub language: LanguageSpec,
    pub output: OutputSpec,
    pub estimated_vram_mb: u32,
}

impl JobSpec {
    pub fn validate(&self, hw: &HardwareCapabilities) -> Result<(), NarayaError> {
        self.brief.validate()?;
        self.naraya.validate()?;
        if let Some(p) = &self.product {
            p.validate()?;
        }
        self.output.validate()?;
        if self.model_id.trim().is_empty() {
            return Err(NarayaError::InvalidInput(
                "model video belum dipilih".into(),
            ));
        }
        if self.estimated_vram_mb > hw.available_vram_mb {
            return Err(NarayaError::InsufficientHardware(format!(
                "butuh {} MB VRAM, tersedia {} MB",
                self.estimated_vram_mb, hw.available_vram_mb
            )));
        }
        Ok(())
    }
}

/// Informasi model video lokal yang benar-benar terpasang.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: String,
    pub display_name: String,
    pub required_vram_mb: u32,
    pub supported_resolutions: Vec<String>,
    pub max_duration_secs: u16,
}

/// Kapasitas hardware PC lokal saat pengecekan sebelum generasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareCapabilities {
    pub gpu_name: String,
    pub available_vram_mb: u32,
    pub available_ram_mb: u32,
}

/// Empat tahap alur konseptual (Blueprint par. 04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    BriefAndReferences = 1,
    AiAgent = 2,
    VideoGeneration = 3,
    VideoResult = 4,
}

impl Stage {
    pub fn number(self) -> u8 {
        self as u8
    }

    pub fn next(self) -> Option<Stage> {
        match self {
            Stage::BriefAndReferences => Some(Stage::AiAgent),
            Stage::AiAgent => Some(Stage::VideoGeneration),
            Stage::VideoGeneration => Some(Stage::VideoResult),
            Stage::VideoResult => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Stage::BriefAndReferences => "Brief & References",
            Stage::AiAgent => "AI Agent",
            Stage::VideoGeneration => "AI Video Generation",
            Stage::VideoResult => "Video Result",
        }
    }
}

/// Hasil akhir produk = video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoResult {
    pub locator: String,
}

impl VideoResult {
    pub fn validate(&self) -> Result<(), NarayaError> {
        if self.locator.trim().is_empty() {
            return Err(NarayaError::InvalidOutput(
                "locator hasil video tidak boleh kosong".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NarayaError {
    InvalidInput(String),
    MissingAsset(String),
    InsufficientHardware(String),
    Agent(String),
    Provider(String),
    InvalidOutput(String),
    Cancelled(Stage),
}

impl fmt::Display for NarayaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NarayaError::InvalidInput(m) => write!(f, "input tidak valid: {m}"),
            NarayaError::MissingAsset(id) => write!(f, "bahan tidak ditemukan: {id}"),
            NarayaError::InsufficientHardware(m) => write!(f, "hardware tidak mencukupi: {m}"),
            NarayaError::Agent(m) => write!(f, "kegagalan AI Agent: {m}"),
            NarayaError::Provider(m) => write!(f, "kegagalan provider video: {m}"),
            NarayaError::InvalidOutput(m) => write!(f, "hasil video tidak valid: {m}"),
            NarayaError::Cancelled(stage) => {
                write!(f, "pekerjaan dibatalkan pada tahap {}", stage.label())
            }
        }
    }
}

impl std::error::Error for NarayaError {}

/// Identitas job produksi video.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobId(pub u64);

/// Status siklus hidup satu job produksi video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobStatus {
    Queued,
    Running(Stage),
    Succeeded(VideoResult),
    Failed { stage: Stage, error: NarayaError },
    Cancelled { stage: Stage },
}

/// Progres detail per tahap dan sub-tahap untuk ditampilkan di UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobProgress {
    pub stage: Stage,
    pub substage: Option<PipelineSubStage>,
    pub percent: u8,
    pub message: String,
}

pub trait ProgressSink {
    fn on_stage(&self, job_id: JobId, stage: Stage);
    fn on_progress(&self, _job_id: JobId, _progress: JobProgress) {}
}

pub struct NoopProgressSink;

impl ProgressSink for NoopProgressSink {
    fn on_stage(&self, _job_id: JobId, _stage: Stage) {}
}

pub trait CancelToken {
    fn is_cancelled(&self) -> bool;
}

pub struct NeverCancel;

impl CancelToken for NeverCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
}

// ---- Kontrak antarmodul ----

pub trait AssetInput {
    fn resolve(&self, asset: &AssetRef) -> Result<(), NarayaError>;
}

pub trait AgentOrchestrator {
    type Plan;
    fn prepare(&self, brief: &Brief) -> Result<Self::Plan, NarayaError>;
}

pub trait VideoProvider<Plan> {
    fn generate(&self, plan: &Plan) -> Result<VideoResult, NarayaError>;
    fn generate_with_progress(
        &self,
        plan: &Plan,
        job_id: JobId,
        progress: &dyn ProgressSink,
        cancel: &dyn CancelToken,
    ) -> Result<VideoResult, NarayaError> {
        if cancel.is_cancelled() {
            return Err(NarayaError::Cancelled(Stage::VideoGeneration));
        }
        let _ = (job_id, progress);
        self.generate(plan)
    }
}

pub trait ModelRegistry {
    fn installed_models(&self) -> Vec<ModelInfo>;
}

pub trait HardwareMonitor {
    fn probe(&self) -> Result<HardwareCapabilities, NarayaError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_hw(vram_mb: u32) -> HardwareCapabilities {
        HardwareCapabilities {
            gpu_name: "RTX 2060 SUPER".into(),
            available_vram_mb: vram_mb,
            available_ram_mb: 16384,
        }
    }

    fn sample_job() -> JobSpec {
        JobSpec {
            job_id: JobId(1),
            project_id: "proj-1".into(),
            model_id: "h3-ref2va-q4".into(),
            brief: Brief::new("Naraya memperkenalkan @Product_01"),
            product: Some(ProductAsset {
                id: "Product_01".into(),
                name: "Coffee Maker".into(),
                description: "Mesin kopi otomatis".into(),
                image_paths: vec!["front.png".into()],
            }),
            naraya: NarayaAvatarRef {
                identity_locked: true,
                face_ref: "naraya-tile.png".into(),
                body_outfit_ref: None,
                pose_expression_note: None,
            },
            style: Some(StylePreset::Commercial),
            language: LanguageSpec::default(),
            output: OutputSpec {
                aspect_ratio: "9:16".into(),
                resolution: "720p".into(),
                duration_secs: 5,
                num_videos: 1,
            },
            estimated_vram_mb: 6500,
        }
    }

    #[test]
    fn brief_validation_rejects_empty_instruction_and_empty_asset_id() {
        assert!(matches!(
            Brief::new("   ").validate(),
            Err(NarayaError::InvalidInput(_))
        ));
        let bad_ref = Brief::new("buat video").with_reference("  ", ReferenceKind::ProductImage);
        assert!(matches!(
            bad_ref.validate(),
            Err(NarayaError::InvalidInput(_))
        ));
        let ok = Brief::new("buat video").with_reference("produk-1", ReferenceKind::ProductImage);
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn video_result_validation_rejects_empty_locator() {
        assert!(matches!(
            VideoResult {
                locator: " ".into()
            }
            .validate(),
            Err(NarayaError::InvalidOutput(_))
        ));
        assert!(VideoResult {
            locator: "out/naraya-001.mp4".into()
        }
        .validate()
        .is_ok());
    }

    #[test]
    fn job_spec_enforces_naraya_identity_lock_and_vram_guard() {
        let mut job = sample_job();
        assert!(job.validate(&sample_hw(8192)).is_ok());
        assert!(matches!(
            job.validate(&sample_hw(4096)),
            Err(NarayaError::InsufficientHardware(_))
        ));
        job.naraya.identity_locked = false;
        assert!(matches!(
            job.validate(&sample_hw(8192)),
            Err(NarayaError::InvalidInput(_))
        ));
    }

    #[test]
    fn audio_spec_validation_and_duration_estimate() {
        let mut audio = AudioSpec::default();
        assert!(matches!(audio.validate(), Err(NarayaError::InvalidInput(_))));
        audio.vo_script = "Hai guys ini Serum Glow C+ favorit aku".into();
        assert!(audio.validate().is_ok());
        assert!((audio.estimated_vo_secs() - 3.2).abs() < 0.01);
        audio.sfx_balance_pct = 60;
        assert!(matches!(audio.validate(), Err(NarayaError::InvalidInput(_))));
        assert_eq!(PipelineSubStage::MuxMp4.step_number(), 4);
    }
}
