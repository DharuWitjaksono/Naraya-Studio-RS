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

pub fn translate_prompt_to_english(prompt: &str) -> Result<String, NarayaError> {
    let mut translated = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    for (source, target) in [
        ("baju yang di pakainya", "the outfit she is wearing"),
        ("baju yang dipakainya", "the outfit she is wearing"),
        ("yang di pakainya", "that she is wearing"),
        ("yang dipakainya", "that she is wearing"),
        ("berputar untuk menampilkan", "turns to reveal"),
        ("berputar untuk menunjukkan", "turns to show"),
        ("kamera orbit halus mengelilingi", "the camera smoothly orbits around"),
        ("memperlihatkan", "showcases"),
        ("menampilkan", "showcases"),
        ("menunjukkan", "shows"),
        ("kamera mengorbit", "the camera orbits"),
        ("kamera bergerak", "the camera moves"),
        ("secara perlahan", "slowly"),
        ("sambil tersenyum", "while smiling"),
        ("di studio", "in a studio"),
        ("berputar", "turns around"),
        ("memegang", "holds"),
        ("mengenakan", "wears"),
        ("memakai", "wears"),
        ("berjalan", "walks"),
        ("berbicara", "speaks"),
        ("tersenyum", "smiles"),
        ("membuka", "opens"),
        ("menutup", "closes"),
        ("mengangkat", "lifts"),
        ("baju", "outfit"),
        ("dengan", "with"),
        ("untuk", "to"),
        ("sambil", "while"),
    ] {
        translated = replace_phrase_case_insensitive(&translated, source, target);
    }
    translated = translated.split_whitespace().collect::<Vec<_>>().join(" ");
    const INDONESIAN_MARKERS: &[&str] = &[
        "agar", "atau", "bahwa", "bukan", "dan", "dari", "dengan", "di", "ia", "ini", "itu",
        "juga", "ke", "karena", "kamera", "lalu", "mereka", "oleh", "pada", "sambil", "sangat",
        "secara", "sedang", "sehingga", "serta", "tanpa", "untuk", "yang", "berlari", "berjalan",
        "berputar", "berbicara", "mengangkat", "menghadap", "mengelilingi", "membuka", "memegang",
        "memakai", "menutup", "menunjukkan", "menampilkan", "mengenakan", "memperlihatkan",
        "tersenyum", "baju", "halus", "perlahan",
    ];
    if translated
        .split(|character: char| !character.is_alphanumeric())
        .any(|word| INDONESIAN_MARKERS.contains(&word.to_ascii_lowercase().as_str()))
    {
        return Err(NarayaError::InvalidInput(
            "Prompt contains Indonesian wording outside the built-in translation map; rewrite it in English before generating.".into(),
        ));
    }
    if let Some(first) = translated.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    Ok(translated)
}

fn replace_phrase_case_insensitive(input: &str, phrase: &str, replacement: &str) -> String {
    let mut remaining = input;
    let mut output = String::with_capacity(input.len());
    loop {
        let lower = remaining.to_ascii_lowercase();
        let Some(index) = lower.find(phrase) else {
            output.push_str(remaining);
            break;
        };
        let end = index + phrase.len();
        let before_is_boundary = index == 0
            || !remaining[..index]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
        let after_is_boundary = end == remaining.len()
            || !remaining[end..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        if before_is_boundary && after_is_boundary {
            output.push_str(&remaining[..index]);
            output.push_str(replacement);
            remaining = &remaining[end..];
        } else {
            let skip = index + remaining[index..].chars().next().unwrap().len_utf8();
            output.push_str(&remaining[..skip]);
            remaining = &remaining[skip..];
        }
    }
    output
}

/// Profil generasi WanGP yang dipilih untuk pekerjaan video.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationPath {
    /// Jalur A: Kualitas penuh (50 steps, UniPC, CFG 5, Flow Shift 5).
    Quality,
    /// Jalur B: Kecepatan via preset `ti2v_2_2_fastwan.json` (3 steps, CFG 1, Flow Shift 3).
    FastWan,
    /// Reference-conditioned WanGP Phantom 1.3B; lower-memory profile for subject + product refs.
    Phantom13B,
}

pub const PHANTOM_1_3B_MODEL_ID: &str = "phantom_1.3B";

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

    pub fn wan21_phantom_1_3b() -> ModelCapabilities {
        ModelCapabilities {
            model_id: PHANTOM_1_3B_MODEL_ID.into(),
            architecture: "phantom_1.3B".into(),
            max_text_tokens: 512,
            max_image_inputs: 2,
            image_to_video: SupportLevel::Supported,
            style_preset_native: SupportLevel::PartiallySupported,
            product_plus_naraya_native: SupportLevel::Supported,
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
    ProductAndNarayaReferences {
        product_image_path: String,
        naraya_identity_path: String,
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
        let caps = match path {
            GenerationPath::Phantom13B => ModelCapabilityRegistry::wan21_phantom_1_3b(),
            GenerationPath::Quality | GenerationPath::FastWan => {
                ModelCapabilityRegistry::wan22_ti2v_5b_quanto()
            }
        };
        let mut warnings = Vec::new();

        let product = spec.product.as_ref().ok_or_else(|| {
            NarayaError::InvalidInput("Product image (*) wajib ada untuk Image-to-Video".into())
        })?;
        product.validate()?;
        spec.naraya.validate()?;
        spec.output.validate()?;
        spec.brief.validate()?;

        // 1. Resolve the product and locked subject references independently.
        let prod_img = product.image_paths[0].clone();
        let include_naraya = spec.naraya.identity_locked;
        let keyframe = if include_naraya {
            if path != GenerationPath::Phantom13B {
                warnings.push(
                    "Referensi Naraya dan produk memerlukan profil Phantom 1.3B; TI2V 5B tidak menerima keduanya sebagai referensi subjek."
                        .into(),
                );
            }
            ResolvedKeyframe::ProductAndNarayaReferences {
                product_image_path: prod_img,
                naraya_identity_path: spec.naraya.face_ref.clone(),
            }
        } else {
            ResolvedKeyframe::ProductOnly {
                product_image_path: prod_img,
            }
        };

        // 2. PromptCompiler: gabungkan produk, gaya, bahasa, dan instruksi gerak.
        let compiled_prompt = compile_prompt(spec, caps.max_text_tokens)?;

        // 3. ParameterMapper: petakan resolusi & frame count (4n+1) aman untuk 8 GB VRAM.
        let (width, height) = map_resolution(&spec.output.aspect_ratio, &spec.output.resolution, &mut warnings);
        let video_length_frames = map_frames_4n_plus_1(spec.output.duration_secs);

        if spec.output.num_videos > 1 {
            warnings.push("Batch Size dikunci ke 1 demi stabilitas RAM 16 GB; variasi dijalankan berurutan.".into());
        }

        let (inference_steps, sampler, guidance_scale, flow_shift) = match path {
            GenerationPath::Quality => (50, "UniPC".to_string(), 5.0, 5.0),
            GenerationPath::FastWan => (3, "UniPC".to_string(), 1.0, 3.0),
            GenerationPath::Phantom13B => (30, "UniPC".to_string(), 5.0, 5.0),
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

fn compile_prompt(spec: &JobSpec, max_tokens: usize) -> Result<String, NarayaError> {
    let translated_instruction = translate_prompt_to_english(&spec.brief.instruction)?;
    let prod_ctx = match &spec.product {
        Some(p) if !p.description.trim().is_empty() => format!("{}: {}", p.name.trim(), p.description.trim()),
        Some(p) => p.name.trim().to_string(),
        None => String::new(),
    };
    let raw = format!(
        "{}. {}. Product: {}. Reference image 1 is Naraya and must preserve her locked identity; Reference image 2 is @Product_01 and defines the product or outfit. One continuous shot, stable product proportions, no cuts.",
        translated_instruction,
        style_phrase(spec.style),
        prod_ctx
    );
    // Batasi panjang karakter aman agar tetap di bawah 512 token UMT5-XXL.
    let max_chars = max_tokens.saturating_mul(3);
    if raw.chars().count() > max_chars {
        Ok(raw.chars().take(max_chars).collect())
    } else {
        Ok(raw)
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

        assert!(compiled
            .compiled_prompt
            .contains("The camera smoothly orbits around @Product_01"));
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
        assert!(matches!(
            compiled.keyframe,
            ResolvedKeyframe::ProductAndNarayaReferences { .. }
        ));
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
            ResolvedKeyframe::ProductAndNarayaReferences {
                ref naraya_identity_path,
                ..
            } if naraya_identity_path == "naraya-tile.png"
        ));
    }

    #[test]
    fn indonesia_prompt_is_normalized_to_english_and_preserves_product_mention() {
        assert_eq!(
            translate_prompt_to_english(
                "Naraya berputar untuk menampilkan baju yang di pakainya"
            )
            .unwrap(),
            "Naraya turns to reveal the outfit she is wearing"
        );
        assert_eq!(
            translate_prompt_to_english("Naraya memegang @Product_01 sambil tersenyum").unwrap(),
            "Naraya holds @Product_01 while smiling"
        );
    }

    #[test]
    fn unsupported_indonesian_prompt_is_rejected_instead_of_sent_raw() {
        let error = translate_prompt_to_english("Naraya berlari di taman").unwrap_err();
        assert!(error.to_string().contains("rewrite it in English"));

        let spec = sample_job(2, "480P", "Naraya berlari di taman");
        let error = WorkflowPlanner::translate(&spec, GenerationPath::Phantom13B, AttentionBackend::Sdpa)
            .unwrap_err();
        assert!(error.to_string().contains("rewrite it in English"));
    }

    #[test]
    fn phantom_profile_compiles_two_reference_inputs() {
        let compiled = WorkflowPlanner::translate(
            &sample_job(5, "480P", "Naraya berputar untuk menampilkan baju yang di pakainya"),
            GenerationPath::Phantom13B,
            AttentionBackend::Sdpa,
        )
        .expect("Phantom reference profile should translate");

        assert_eq!(compiled.model_id, PHANTOM_1_3B_MODEL_ID);
        assert!(compiled.compiled_prompt.contains(
            "Naraya turns to reveal the outfit she is wearing"
        ));
        assert!(compiled
            .compiled_prompt
            .contains("Reference image 1 is Naraya"));
        assert!(compiled
            .compiled_prompt
            .contains("Reference image 2 is @Product_01"));
        assert_eq!(compiled.inference_steps, 30);
    }
}
