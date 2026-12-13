//! Model tampilan (tanpa egui): mudah diuji terpisah dari rendering.
use crate::pending::{AgentTbd, AssetStorageTbd, ProviderTbd};
use crate::wiring::{FsAssets, MarketingAgentOrchestrator};
use naraya_assets::LocalAssetManager;
use naraya_core::{
    AudioSpec, Brief, HardwareCapabilities, HardwareMonitor, JobId, JobSpec, JobStatus,
    LanguageSpec, ModelInfo, ModelRegistry, NarayaAvatarRef, NeverCancel, NoopProgressSink,
    OutputSpec, PipelineSubStage, ProductAsset, ReferenceKind, Stage, StylePreset,
};
use naraya_provider::{LocalModelRegistry, NvidiaHardwareMonitor, WanGpProvider};
use naraya_storage::{AppSettings, GenerationRecord, LocalStore};
use naraya_translator::{
    AttentionBackend, GenerationPath, PHANTOM_1_3B_MODEL_ID,
};
use naraya_workflow::{AtomicCancelToken, GenerationQueue, Workflow};
use std::path::PathBuf;

/// Dua mode yang masuk scope (AI Image dikecualikan, Blueprint par. 02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    AiVideo,
    AiAgent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenLayout {
    Home,
    Workspace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarSection {
    Create,
    AiVideo,
    AiAgent,
    Projects,
    History,
    AssetLibrary,
    ModelManager,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultTab {
    VideoResults,
    Product,
    Naraya,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryFilter {
    All,
    Favorites,
    AiVideo,
    AiAgent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub stage: Stage,
    pub text: String,
}

pub struct UiState {
    pub layout: ScreenLayout,
    pub section: SidebarSection,
    pub mode: Mode,
    pub result_tab: ResultTab,
    pub prompt_video: String,
    pub prompt_agent: String,
    pub product_name: String,
    pub product_desc: String,
    pub product_images: Vec<String>,
    pub asset_error: Option<String>,
    pub style: Option<StylePreset>,
    pub show_style_modal: bool,
    pub show_ratio_res_popover: bool,
    pub show_duration_popover: bool,
    pub show_auto_popover: bool,
    pub show_product_modal: bool,
    pub show_naraya_modal: bool,
    pub show_audio_popover: bool,
    pub show_model_modal: bool,
    pub agent_auto_mode: bool,
    pub history_filter: HistoryFilter,
    pub history_search: String,
    pub language: LanguageSpec,
    pub output: OutputSpec,
    pub audio: AudioSpec,
    pub audio_expanded: bool,
    pub active_substage: Option<PipelineSubStage>,
    pub progress_pct: u8,
    pub progress_msg: String,
    pub installed_models: Vec<ModelInfo>,
    pub selected_model: Option<String>,
    pub hardware: Option<HardwareCapabilities>,
    pub next_job_id: u64,
    pub job_status: Option<JobStatus>,
    pub notice: Option<Notice>,
    pub history: Vec<GenerationRecord>,
    pub settings: AppSettings,
    pub assets: LocalAssetManager,
    queue: GenerationQueue,
    active_cancel: Option<AtomicCancelToken>,
    store: Option<LocalStore>,
}

impl Default for UiState {
    fn default() -> Self {
        let data_dir = default_data_dir();
        let store = LocalStore::new(data_dir).ok();
        let settings = store
            .as_ref()
            .map(|s| s.load_settings())
            .unwrap_or_default();
        let history = store.as_ref().map(|s| s.load_history()).unwrap_or_default();
        let next_job_id = history.iter().map(|r| r.job_id.0).max().unwrap_or(0) + 1;

        let hardware = NvidiaHardwareMonitor.probe().ok();
        let mut installed_models =
            LocalModelRegistry::new(default_data_dir().join("models")).installed_models();
        if installed_models.is_empty() {
            installed_models =
                LocalModelRegistry::new(r"E:\WanGP\Wan2GP\ckpts").installed_models();
        }
        let selected_model = installed_models
            .iter()
            .find(|m| m.id.to_ascii_lowercase().contains("phantom"))
            .map(|m| m.id.clone())
            .or_else(|| Some(PHANTOM_1_3B_MODEL_ID.into()));

        UiState {
            layout: ScreenLayout::Workspace,
            section: SidebarSection::AiVideo,
            mode: Mode::AiVideo,
            result_tab: ResultTab::VideoResults,
            prompt_video: String::new(),
            prompt_agent: String::new(),
            product_name: String::new(),
            product_desc: String::new(),
            product_images: Vec::new(),
            asset_error: None,
            style: None,
            show_style_modal: false,
            show_ratio_res_popover: false,
            show_duration_popover: false,
            show_auto_popover: false,
            show_product_modal: false,
            show_naraya_modal: false,
            show_audio_popover: false,
            show_model_modal: false,
            agent_auto_mode: true,
            history_filter: HistoryFilter::All,
            history_search: String::new(),
            language: LanguageSpec {
                prompt_lang: settings.default_language.clone(),
                dialogue_lang: settings.default_language.clone(),
                subtitle_lang: None,
            },
            output: OutputSpec {
                aspect_ratio: "16:9".into(),
                resolution: "720P".into(),
                duration_secs: 15,
                num_videos: 1,
            },
            audio: AudioSpec {
                vo_enabled: false,
                sfx_enabled: false,
                ..AudioSpec::default()
            },
            audio_expanded: false,
            active_substage: None,
            progress_pct: 0,
            progress_msg: String::new(),
            installed_models,
            selected_model,
            hardware,
            next_job_id,
            job_status: None,
            notice: None,
            history,
            settings,
            assets: LocalAssetManager::new(),
            queue: GenerationQueue::new(),
            active_cancel: None,
            store,
        }
    }
}

fn default_data_dir() -> PathBuf {
    std::env::temp_dir().join("naraya-studio-data")
}

impl UiState {
    pub fn prompt(&self) -> &str {
        match self.mode {
            Mode::AiVideo => &self.prompt_video,
            Mode::AiAgent => &self.prompt_agent,
        }
    }

    pub fn prompt_mut(&mut self) -> &mut String {
        match self.mode {
            Mode::AiVideo => &mut self.prompt_video,
            Mode::AiAgent => &mut self.prompt_agent,
        }
    }

    pub fn style_label(&self) -> &'static str {
        match self.style {
            None => "General Video",
            Some(StylePreset::Ugc) => "UGC",
            Some(StylePreset::Commercial) => "Commercial",
            Some(StylePreset::Luxury) => "Luxury",
            Some(StylePreset::Cinematic) => "Cinematic",
            Some(StylePreset::Unboxing) => "Unboxing",
            Some(StylePreset::ProductShowcase) => "Product Showcase",
            Some(StylePreset::Asmr) => "ASMR",
        }
    }

    /// Di screenshot Dreamina, Generate nonaktif saat kolom instruksi kosong.
    pub fn can_generate(&self) -> bool {
        !self.prompt().trim().is_empty()
    }

    pub fn add_product_image(&mut self, path: String) {
        if path.trim().is_empty() {
            return;
        }
        let mut candidate = self.product_images.clone();
        candidate.push(path);
        let prod = ProductAsset {
            id: "Product_01".into(),
            name: if self.product_name.trim().is_empty() {
                "Product_01".into()
            } else {
                self.product_name.clone()
            },
            description: self.product_desc.clone(),
            image_paths: candidate.clone(),
        };
        match self.assets.upsert_product(prod) {
            Ok(()) => {
                self.product_images = candidate;
                self.asset_error = None;
            }
            Err(e) => {
                self.asset_error = Some(e.to_string());
            }
        }
    }

    pub fn remove_product_image(&mut self, idx: usize) {
        if idx < self.product_images.len() {
            self.product_images.remove(idx);
            if self.product_images.is_empty() {
                self.assets.remove_product("Product_01");
            } else {
                let prod = ProductAsset {
                    id: "Product_01".into(),
                    name: if self.product_name.trim().is_empty() {
                        "Product_01".into()
                    } else {
                        self.product_name.clone()
                    },
                    description: self.product_desc.clone(),
                    image_paths: self.product_images.clone(),
                };
                let _ = self.assets.upsert_product(prod);
            }
        }
    }

    pub fn insert_product_mention(&mut self) {
        let p = self.prompt_mut();
        if !p.is_empty() && !p.ends_with(' ') {
            p.push(' ');
        }
        p.push_str("@Product_01");
    }

    /// Menjalankan alur `naraya-workflow` dengan pelaksana TBD: hasilnya galat jujur pada tahap yang gagal.
    pub fn generate(&mut self) {
        if !self.can_generate() {
            return;
        }
        let job_id = JobId(self.next_job_id);
        self.next_job_id += 1;

        let brief = Brief::new(self.prompt().trim());
        let (assets, agent, provider) = (AssetStorageTbd, AgentTbd, ProviderTbd);
        let mut wf = Workflow::new(&assets, &agent, &provider);
        let status = wf.run_job(job_id, &brief, &NoopProgressSink, &NeverCancel);

        self.apply_job_status(job_id, &brief.instruction, status);
    }

    /// Menjalankan job secara non-blocking melalui `GenerationQueue` menuju `WanGpProvider` lokal.
    pub fn generate_async(&mut self) {
        if !self.can_generate() {
            return;
        }
        let job_id = JobId(self.next_job_id);
        self.next_job_id += 1;

        let mut brief = Brief::new(self.prompt().trim());
        for p in &self.product_images {
            brief = brief.with_reference(p.clone(), ReferenceKind::ProductImage);
        }

        let product = if self.product_images.is_empty() {
            None
        } else {
            Some(ProductAsset {
                id: "Product_01".into(),
                name: if self.product_name.trim().is_empty() {
                    "Product_01".into()
                } else {
                    self.product_name.clone()
                },
                description: self.product_desc.clone(),
                image_paths: self.product_images.clone(),
            })
        };

        let spec = JobSpec {
            job_id,
            project_id: "naraya-studio".into(),
            model_id: self
                .selected_model
                .clone()
                .unwrap_or_else(|| "wan2.2_text2video_5B_quanto_mbf16_int8".into()),
            brief: brief.clone(),
            product,
            naraya: NarayaAvatarRef {
                identity_locked: true,
                face_ref: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("assets")
                    .join("naraya-tile.png")
                    .to_string_lossy()
                    .into_owned(),
                body_outfit_ref: None,
                pose_expression_note: None,
            },
            style: self.style,
            language: self.language.clone(),
            output: self.output.clone(),
            estimated_vram_mb: 7500,
        };

        let selected = self
            .selected_model
            .as_deref()
            .unwrap_or(PHANTOM_1_3B_MODEL_ID)
            .to_ascii_lowercase();
        let path = if selected.contains("phantom") {
            GenerationPath::Phantom13B
        } else if selected.contains("fastwan") {
            GenerationPath::FastWan
        } else {
            GenerationPath::Quality
        };

        let agent = MarketingAgentOrchestrator {
            spec,
            path,
            attention: AttentionBackend::Sdpa,
        };
        let provider = WanGpProvider::detect_default().with_audio(self.audio.clone());

        let cancel = AtomicCancelToken::new();
        self.active_cancel = Some(cancel.clone());
        self.result_tab = ResultTab::VideoResults;
        self.progress_pct = 0;
        self.progress_msg = "Menyiapkan antrean...".into();
        let _ = self
            .queue
            .spawn_job(job_id, brief, FsAssets, agent, provider, cancel);
    }

    pub fn is_running(&self) -> bool {
        matches!(
            self.job_status,
            Some(JobStatus::Queued) | Some(JobStatus::Running(_))
        )
    }

    pub fn cancel_active(&self) {
        if let Some(c) = &self.active_cancel {
            c.cancel();
        }
    }

    pub fn poll_queue(&mut self) {
        let events = self.queue.drain_events();
        for ev in events {
            if let Some(p) = ev.progress {
                self.progress_pct = p.percent;
                self.progress_msg = p.message;
                if let Some(sub) = p.substage {
                    self.active_substage = Some(sub);
                }
            }
            let prompt_text = self.prompt().trim().to_string();
            self.apply_job_status(ev.job_id, &prompt_text, ev.status);
        }
    }

    fn apply_job_status(&mut self, job_id: JobId, prompt: &str, status: JobStatus) {
        let (stage, text, locator, finished) = match &status {
            JobStatus::Succeeded(r) => (
                Stage::VideoResult,
                format!("Selesai: {}", r.locator),
                Some(r.locator.clone()),
                true,
            ),
            JobStatus::Failed { stage, error } => (*stage, error.to_string(), None, true),
            JobStatus::Cancelled { stage } => (*stage, "Dibatalkan".into(), None, true),
            JobStatus::Queued => (
                Stage::BriefAndReferences,
                "Menunggu antrean".into(),
                None,
                false,
            ),
            JobStatus::Running(stage) => (*stage, "Sedang diproses".into(), None, false),
        };

        let notice_text = if !finished && !self.progress_msg.is_empty() {
            format!("{} ({}%): {}", stage.label(), self.progress_pct, self.progress_msg)
        } else {
            text.clone()
        };

        self.notice = Some(Notice {
            stage,
            text: notice_text,
        });
        if finished {
            self.active_substage = None;
            if matches!(status, JobStatus::Succeeded(_)) {
                self.progress_pct = 100;
            }
            self.progress_msg.clear();
        } else if self.active_substage.is_none() {
            self.active_substage = Some(PipelineSubStage::RenderVideo);
        }
        self.job_status = Some(status);

        if finished {
            self.active_cancel = None;
            let mode_label = match self.mode {
                Mode::AiVideo => "AI Video",
                Mode::AiAgent => "AI Agent",
            };
            self.history.insert(
                0,
                GenerationRecord {
                    job_id,
                    mode: mode_label.into(),
                    prompt: prompt.into(),
                    status: text,
                    locator,
                    favorite: false,
                },
            );
            self.persist_history();
        }
    }

    pub fn toggle_favorite(&mut self, idx: usize) {
        if let Some(item) = self.history.get_mut(idx) {
            item.favorite = !item.favorite;
            self.persist_history();
        }
    }

    pub fn delete_history(&mut self, idx: usize) {
        if idx < self.history.len() {
            self.history.remove(idx);
            self.persist_history();
        }
    }

    pub fn save_settings(&self) {
        if let Some(store) = &self.store {
            let _ = store.save_settings(&self.settings);
        }
    }

    fn persist_history(&self) {
        if let Some(store) = &self.store {
            let _ = store.save_history(&self.history);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_disabled_until_instruction_present() {
        let mut s = UiState::default();
        assert!(!s.can_generate());
        s.prompt_mut().push_str("   ");
        assert!(!s.can_generate());
        s.prompt_mut().push_str("video produk");
        assert!(s.can_generate());
    }

    #[test]
    fn prompts_are_kept_per_mode() {
        let mut s = UiState::default();
        s.prompt_mut().push('a');
        s.mode = Mode::AiAgent;
        assert_eq!(s.prompt(), "");
        s.prompt_mut().push('b');
        s.mode = Mode::AiVideo;
        assert_eq!(s.prompt(), "a");
    }

    #[test]
    fn generate_without_instruction_does_nothing() {
        let mut s = UiState::default();
        s.generate();
        assert!(s.notice.is_none());
        assert!(s.job_status.is_none());
    }

    #[test]
    fn locked_subject_defaults_to_reference_capable_model_profile() {
        let state = UiState::default();
        assert!(state
            .selected_model
            .as_deref()
            .is_some_and(|model| model.to_ascii_lowercase().contains("phantom")));
    }

    #[test]
    fn generate_stops_honestly_at_agent_stage_while_tbd() {
        let mut s = UiState::default();
        let before_id = s.next_job_id;
        s.prompt_mut().push_str("video produk");
        s.generate();
        let n = s.notice.unwrap();
        assert_eq!(n.stage, Stage::AiAgent);
        assert!(n.text.contains("TBD"));
        assert!(matches!(
            s.job_status,
            Some(JobStatus::Failed {
                stage: Stage::AiAgent,
                ..
            })
        ));
        assert_eq!(s.next_job_id, before_id + 1);
    }

    #[test]
    fn product_mention_inserts_cleanly() {
        let mut s = UiState::default();
        s.prompt_mut().push_str("Naraya pegang");
        s.insert_product_mention();
        assert_eq!(s.prompt(), "Naraya pegang @Product_01");
    }
}
