//! naraya-translator: Model Translation Layer antara UI Marketing Studio dan WanGP (Wan 2.2 TI2V 5B Quanto).

use naraya_core::{JobSpec, NarayaError, StylePreset};

/// Tingkat dukungan fitur oleh model target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportLevel {
    Supported,
    PartiallySupported,
    NotSupported,
    NotVerified,
}

/// Jalur generasi Wan 2.2 TI2V 5B pada RTX 2060 Super 8 GB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationPath {
    /// Jalur A: Kualitas penuh (50 steps, UniPC, CFG 5, Flow Shift 5).
    Quality,
    /// Jalur B: Kecepatan via preset `ti2v_2_2_fastwan.json` (3 steps, CFG 1, Flow Shift 3).
    FastWan,
}

/// Backend attention aman untuk arsitektur Turing (RTX 20XX).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttentionBackend {
    SageAttention1,
    Sdpa,
}

/// Profil kemampuan model target yang teraudit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCapabilities {
    pub model_id: String,
    pub architecture: String,
    pub max_text_tokens: usize,
    pub max_image_inputs: u8,
    pub image_to_video: SupportLevel,
    pub style_preset_native: SupportLevel,
    pub product_plus_naraya_native: SupportLevel,
    pub native_audio: SupportLevel,
    pub teacache_supported: bool,
    pub recommended_memory_profile: u8,
}

pub struct ModelCapabilityRegistry;

impl ModelCapabilityRegistry {
    /// Profil resmi Wan 2.2 TI2V 5B Quanto (`ti2v2_2`, `in_dim=48`, `text_len=512`).
    pub fn wan22_ti2v_5b_quanto() -> ModelCapabilities {
        ModelCapabilities {
            model_id: "wan2.2_text2video_5B_quanto_mbf16_int8".into(),
            architecture: "ti2v2_2".into(),
            max_text_tokens: 512,
            max_image_inputs: 1,
            image_to_video: SupportLevel::Supported,
            style_preset_native: SupportLevel::PartiallySupported,
            product_plus_naraya_native: SupportLevel::PartiallySupported,
            native_audio: SupportLevel::NotSupported,
            teacache_supported: false,
            recommended_memory_profile: 4,
        }
    }
}

/// Rencana input gambar setelah diselesaikan oleh `InputAssetResolver`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedKeyframe {
    ProductOnly { product_image_path: String },
    ComposedProductAndNaraya {
        product_image_path: String,
        naraya_face_ref: String,
        requires_composite: bool,
    },
}

/// Paket perintah 1x terjemahan dari UI NARAYA STUDIO menuju runtime WanGP.
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledWanGpJob {
    pub model_id: String,
    pub path: GenerationPath,
    pub compiled_prompt: String,
    pub keyframe: ResolvedKeyframe,
    pub width: u32,
    pub height: u32,
    pub video_length_frames: u32,
    pub fps: u8,
    pub inference_steps: u16,
    pub sampler: String,
    pub guidance_scale: f32,
    pub flow_shift: f32,
    pub batch_size: u8,
    pub memory_profile: u8,
    pub attention_backend: AttentionBackend,
    pub teacache: bool,
    pub unload_enhancer_first: bool,
    pub warnings: Vec<String>,
}

pub struct WorkflowPlanner;

impl WorkflowPlanner {
    pub fn translate(
        spec: &JobSpec,
        path: GenerationPath,
        attention: AttentionBackend,
    ) -> Result<CompiledWanGpJob, NarayaError> {
        let caps = ModelCapabilityRegistry::wan22_ti2v_5b_quanto();
        let mut warnings = Vec::new();

        let product = spec.product.as_ref().ok_or_else(|| {
            NarayaError::InvalidInput("Product image (*) wajib ada untuk Image-to-Video".into())
        })?;
        product.validate()?;
        spec.naraya.validate()?;
        spec.output.validate()?;
        spec.brief.validate()?;

        // 1. InputAssetResolver: TI2V 5B menerima 1 slot gambar awal.
        let prod_img = product.image_paths[0].clone();
        let include_naraya = spec.naraya.identity_locked;
        let keyframe = if include_naraya {
            warnings.push(
                "TI2V 5B mendukung 1 gambar awal: Product + Naraya perlu dikomposisikan menjadi 1 keyframe."
                    .into(),
            );
            ResolvedKeyframe::ComposedProductAndNaraya {
                product_image_path: prod_img,
                naraya_face_ref: spec.naraya.face_ref.clone(),
                requires_composite: true,
            }
        } else {
            ResolvedKeyframe::ProductOnly {
                product_image_path: prod_img,
            }
        };

        // 2. PromptCompiler: gabungkan produk, gaya, bahasa, dan instruksi gerak.
        let compiled_prompt = compile_prompt(spec, caps.max_text_tokens);

        // 3. ParameterMapper: petakan resolusi & frame count (4n+1) aman untuk 8 GB VRAM.
        let (width, height) = map_resolution(&spec.output.aspect_ratio, &spec.output.resolution, &mut warnings);
        let video_length_frames = map_frames_4n_plus_1(spec.output.duration_secs);

        if spec.output.num_videos > 1 {
            warnings.push("Batch Size dikunci ke 1 demi stabilitas RAM 16 GB; variasi dijalankan berurutan.".into());
        }

        let (inference_steps, sampler, guidance_scale, flow_shift) = match path {
            GenerationPath::Quality => (50, "UniPC".to_string(), 5.0, 5.0),
            GenerationPath::FastWan => (3, "UniPC".to_string(), 1.0, 3.0),
        };

        Ok(CompiledWanGpJob {
            model_id: caps.model_id,
            path,
            compiled_prompt,
            keyframe,
            width,
            height,
            video_length_frames,
            fps: 24,
            inference_steps,
            sampler,
            guidance_scale,
            flow_shift,
            batch_size: 1,
            memory_profile: caps.recommended_memory_profile,
            attention_backend: attention,
            teacache: caps.teacache_supported,
            unload_enhancer_first: true,
            warnings,
        })
    }
}

fn style_phrase(style: Option<StylePreset>) -> &'static str {
    match style {
        Some(StylePreset::Commercial) => "studio commercial lighting, crisp product framing, smooth tracking shot",
        Some(StylePreset::Ugc) => "natural handheld creator framing, warm indoor lighting, authentic motion",
        Some(StylePreset::Luxury) => "elegant slow cinematic dolly, dramatic rim lighting, premium texture focus",
        Some(StylePreset::Cinematic) => "35mm cinematic lens, controlled camera pan, natural motion blur",
        Some(StylePreset::Unboxing) => "clear tabletop unboxing motion, steady focus on packaging reveal",
        Some(StylePreset::ProductShowcase) => "clean hero product reveal, subtle orbit camera, sharp surface detail",
        Some(StylePreset::Asmr) => "macro close-up, slow deliberate tactile motion, crisp visual texture",
        None => "clean commercial product motion, steady camera, one continuous shot",
    }
}

fn compile_prompt(spec: &JobSpec, max_tokens: usize) -> String {
    let prod_ctx = match &spec.product {
        Some(p) if !p.description.trim().is_empty() => format!("{}: {}", p.name.trim(), p.description.trim()),
        Some(p) => p.name.trim().to_string(),
        None => String::new(),
    };
    let raw = format!(
        "{}. {}. Product: {}. Language context: {}. One continuous shot, stable product proportions, no cuts.",
        spec.brief.instruction.trim(),
        style_phrase(spec.style),
        prod_ctx,
        spec.language.prompt_lang
    );
    // Batasi panjang karakter aman agar tetap di bawah 512 token UMT5-XXL.
    let max_chars = max_tokens.saturating_mul(3);
    if raw.chars().count() > max_chars {
        raw.chars().take(max_chars).collect()
    } else {
        raw
    }
}

fn map_resolution(aspect_ratio: &str, resolution: &str, warnings: &mut Vec<String>) -> (u32, u32) {
    let res = resolution.to_ascii_uppercase();
    if res == "1080P" {
        warnings.push("1080P diturunkan ke 720P/480P aman untuk RTX 2060 Super 8 GB.".into());
    }
    match (aspect_ratio, res.as_str()) {
        ("9:16" | "3:4" | "4:5", "480P") => (480, 832),
        ("9:16" | "3:4" | "4:5", _) => (704, 1280),
        ("1:1", "480P") => (640, 640),
        ("1:1", _) => (720, 720),
        (_, "480P") => (832, 480),
        (_, _) => (1280, 704),
    }
}

/// Aturan WanGP untuk Wan 5B: minimal 5 frame, kelipatan tambah 4 (`4n + 1`), max awal 121 frames (~5s @ 24fps).
pub fn map_frames_4n_plus_1(duration_secs: u16) -> u32 {
    if duration_secs <= 2 {
        49
    } else if duration_secs <= 4 {
        81
    } else {
        121
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use naraya_core::{Brief, JobId, LanguageSpec, NarayaAvatarRef, OutputSpec, ProductAsset};

    fn sample_job(duration_secs: u16, resolution: &str, instruction: &str) -> JobSpec {
        JobSpec {
            job_id: JobId(1),
            project_id: "proj-1".into(),
            model_id: "wan2.2_text2video_5B_quanto_mbf16_int8".into(),
            brief: Brief::new(instruction),
            product: Some(ProductAsset {
                id: "Product_01".into(),
                name: "Kopi Arabika".into(),
                description: "Kemasan pouch hitam matte".into(),
                image_paths: vec!["product.png".into()],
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
                aspect_ratio: "16:9".into(),
                resolution: resolution.into(),
                duration_secs,
                num_videos: 1,
            },
            estimated_vram_mb: 7500,
        }
    }

    #[test]
    fn quality_path_maps_to_baseline_8gb_settings() {
        let spec = sample_job(2, "480P", "Kamera orbit halus mengelilingi @Product_01");
        let compiled = WorkflowPlanner::translate(&spec, GenerationPath::Quality, AttentionBackend::SageAttention1)
            .expect("harus berhasil diterjemahkan");

        assert_eq!(compiled.width, 832);
        assert_eq!(compiled.height, 480);
        assert_eq!(compiled.video_length_frames, 49);
        assert_eq!(compiled.inference_steps, 50);
        assert_eq!(compiled.memory_profile, 4);
        assert!(!compiled.teacache);
        assert!(compiled.unload_enhancer_first);
        assert_eq!(compiled.batch_size, 1);
    }

    #[test]
    fn fastwan_path_uses_three_steps_and_clamps_1080p() {
        let spec = sample_job(5, "1080P", "Naraya memegang @Product_01 sambil tersenyum");
        let compiled = WorkflowPlanner::translate(&spec, GenerationPath::FastWan, AttentionBackend::Sdpa)
            .expect("harus berhasil diterjemahkan");

        assert_eq!(compiled.inference_steps, 3);
        assert_eq!(compiled.video_length_frames, 121);
        assert_eq!(compiled.width, 1280);
        assert_eq!(compiled.height, 704);
        assert!(matches!(compiled.keyframe, ResolvedKeyframe::ComposedProductAndNaraya { .. }));
        assert!(compiled.warnings.len() >= 2);
    }

    #[test]
    fn locked_naraya_reference_is_included_even_when_prompt_omits_her_name() {
        let spec = sample_job(2, "480P", "Close-up product showcase");
        let compiled =
            WorkflowPlanner::translate(&spec, GenerationPath::Quality, AttentionBackend::Sdpa)
                .expect("locked identity reference should be included");

        assert!(matches!(
            compiled.keyframe,
            ResolvedKeyframe::ComposedProductAndNaraya {
                ref naraya_face_ref,
                requires_composite: true,
                ..
            } if naraya_face_ref == "naraya-tile.png"
        ));
    }
}
