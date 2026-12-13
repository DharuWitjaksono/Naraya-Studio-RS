//! naraya-provider: HardwareMonitor (`nvidia-smi`), LocalModelRegistry, dan adapter WanGP headless CLI (`wgp.py --process`).

use naraya_core::{
    AudioSpec, CancelToken, HardwareCapabilities, HardwareMonitor, JobId, JobProgress, ModelInfo,
    ModelRegistry, NarayaError, NeverCancel, NoopProgressSink, PipelineSubStage, ProgressSink,
    Stage, VideoProvider, VideoResult,
};
use naraya_translator::{CompiledWanGpJob, ResolvedKeyframe};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Membaca informasi GPU NVIDIA secara langsung melalui `nvidia-smi`.
pub struct NvidiaHardwareMonitor;

impl HardwareMonitor for NvidiaHardwareMonitor {
    fn probe(&self) -> Result<HardwareCapabilities, NarayaError> {
        let out = Command::new("nvidia-smi")
            .args([
                "--query-gpu=name,memory.total,memory.free",
                "--format=csv,noheader,nounits",
            ])
            .output()
            .map_err(|e| {
                NarayaError::InsufficientHardware(format!("gagal menjalankan nvidia-smi: {e}"))
            })?;

        if !out.status.success() {
            return Err(NarayaError::InsufficientHardware(
                "nvidia-smi mengembalikan status gagal".into(),
            ));
        }

        let stdout = String::from_utf8_lossy(&out.stdout);
        parse_nvidia_smi_csv(&stdout)
    }
}

pub fn parse_nvidia_smi_csv(raw: &str) -> Result<HardwareCapabilities, NarayaError> {
    let line = raw
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .ok_or_else(|| NarayaError::InsufficientHardware("output nvidia-smi kosong".into()))?;
    let parts: Vec<&str> = line.split(',').map(str::trim).collect();
    if parts.len() < 3 {
        return Err(NarayaError::InsufficientHardware(format!(
            "format output nvidia-smi tidak dikenali: {line}"
        )));
    }
    let gpu_name = parts[0].to_string();
    let total_vram_mb = parts[1]
        .parse::<u32>()
        .map_err(|_| NarayaError::InsufficientHardware("gagal parse total VRAM".into()))?;
    let _free_vram_mb = parts[2].parse::<u32>().unwrap_or(total_vram_mb);

    Ok(HardwareCapabilities {
        gpu_name,
        available_vram_mb: total_vram_mb,
        available_ram_mb: 16384,
    })
}

/// Memindai direktori model lokal. Mengembalikan daftar kosong secara jujur bila belum ada weights terpasang.
pub struct LocalModelRegistry {
    pub models_dir: PathBuf,
}

impl LocalModelRegistry {
    pub fn new(models_dir: impl Into<PathBuf>) -> Self {
        Self {
            models_dir: models_dir.into(),
        }
    }
}

impl ModelRegistry for LocalModelRegistry {
    fn installed_models(&self) -> Vec<ModelInfo> {
        let Ok(entries) = std::fs::read_dir(&self.models_dir) else {
            return Vec::new();
        };
        let mut models = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if matches!(ext.as_str(), "safetensors" | "gguf" | "ckpt" | "pt") {
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("unknown")
                        .to_string();
                    models.push(ModelInfo {
                        id: name.clone(),
                        display_name: name,
                        required_vram_mb: 8192,
                        supported_resolutions: vec!["480P".into(), "720P".into()],
                        max_duration_secs: 15,
                    });
                }
            }
        }
        models
    }
}

/// Adapter WanGP headless CLI (`env_uv\Scripts\python.exe wgp.py --process <settings.json>`).
#[derive(Debug, Clone)]
pub struct WanGpProvider {
    pub wangp_dir: Option<PathBuf>,
    pub output_dir: PathBuf,
    pub dry_run: bool,
    pub ffmpeg_bin: PathBuf,
    pub audio: Option<AudioSpec>,
}

impl Default for WanGpProvider {
    fn default() -> Self {
        Self::detect_default()
    }
}

impl WanGpProvider {
    pub fn detect_default() -> Self {
        let default_root = PathBuf::from(r"E:\WanGP\Wan2GP");
        let wangp_dir = if default_root.exists() {
            Some(default_root)
        } else {
            None
        };
        let ffmpeg_bin = wangp_dir
            .as_ref()
            .map(|d| d.join("ffmpeg_bins").join("ffmpeg.exe"))
            .filter(|p| p.exists())
            .unwrap_or_else(|| PathBuf::from("ffmpeg"));
        Self {
            wangp_dir,
            output_dir: std::env::temp_dir().join("naraya-studio-outputs"),
            dry_run: false,
            ffmpeg_bin,
            audio: None,
        }
    }

    pub fn with_audio(mut self, audio: AudioSpec) -> Self {
        self.audio = Some(audio);
        self
    }

    pub fn python_exe(&self) -> Option<PathBuf> {
        let root = self.wangp_dir.as_ref()?;
        let env_uv_win = root.join("env_uv").join("Scripts").join("python.exe");
        if env_uv_win.exists() {
            return Some(env_uv_win);
        }
        let env_uv_unix = root.join("env_uv").join("bin").join("python");
        if env_uv_unix.exists() {
            return Some(env_uv_unix);
        }
        Some(PathBuf::from("python"))
    }

    pub fn wgp_script(&self) -> Option<PathBuf> {
        self.wangp_dir.as_ref().map(|d| d.join("wgp.py"))
    }

    /// Membangun perintah `wgp.py --process <settings.json> --output-dir <output_dir>`.
    pub fn build_process_command(&self, settings_path: &Path) -> Result<Command, NarayaError> {
        let root = self.wangp_dir.as_ref().ok_or_else(|| {
            NarayaError::Provider("direktori WanGP belum dikonfigurasi".into())
        })?;
        if !root.exists() {
            return Err(NarayaError::Provider(format!(
                "direktori WanGP tidak ditemukan: {}",
                root.display()
            )));
        }
        let py = self
            .python_exe()
            .ok_or_else(|| NarayaError::Provider("python WanGP tidak ditemukan".into()))?;
        let wgp = root.join("wgp.py");
        if !wgp.exists() {
            return Err(NarayaError::Provider(format!(
                "wgp.py tidak ditemukan di {}",
                root.display()
            )));
        }

        let mut cmd = Command::new(py);
        cmd.current_dir(root)
            .arg("wgp.py")
            .arg("--process")
            .arg(settings_path)
            .arg("--output-dir")
            .arg(&self.output_dir);
        if self.dry_run {
            cmd.arg("--dry-run");
        }
        Ok(cmd)
    }

    fn validate_preflight(&self, job: &CompiledWanGpJob) -> Result<(), NarayaError> {
        let root = self
            .wangp_dir
            .as_ref()
            .ok_or_else(|| NarayaError::Provider("direktori WanGP belum dikonfigurasi".into()))?;
        if !root.exists() {
            return Err(NarayaError::Provider(format!(
                "direktori WanGP tidak ditemukan: {}",
                root.display()
            )));
        }

        let ckpts = root.join("ckpts");
        validate_required_weights(&ckpts, self.audio.as_ref().is_some_and(|a| a.sfx_enabled))?;

        if let ResolvedKeyframe::ComposedProductAndNaraya {
            naraya_face_ref, ..
        } = &job.keyframe
        {
            let path = resolve_input_path(naraya_face_ref);
            if !path.is_file() {
                return Err(NarayaError::Provider(format!(
                    "video referensi Naraya tidak ditemukan: {}. Pastikan assets/naraya/naraya-reference.mp4 tersedia di folder aplikasi.",
                    path.display()
                )));
            }
        }
        Ok(())
    }

    /// Membangun perintah FFmpeg Tahap 4/4 untuk mencampur Voice-Over Naraya (100%) + MMAudio SFX (`sfx_balance_pct`%).
    pub fn build_ffmpeg_mix_command(
        &self,
        video_path: &Path,
        vo_wav: Option<&Path>,
        sfx_wav: Option<&Path>,
        sfx_balance_pct: u8,
        out_mp4: &Path,
    ) -> Command {
        let mut cmd = Command::new(&self.ffmpeg_bin);
        cmd.arg("-y").arg("-i").arg(video_path);

        match (vo_wav, sfx_wav) {
            (Some(vo), Some(sfx)) => {
                let sfx_vol = (sfx_balance_pct.min(50) as f32) / 100.0;
                let filter = format!(
                    "[1:a]volume=1.0[vo];[2:a]volume={sfx_vol:.2}[sfx];[vo][sfx]amix=inputs=2:duration=first:dropout_transition=2[aout]"
                );
                cmd.arg("-i")
                    .arg(vo)
                    .arg("-i")
                    .arg(sfx)
                    .arg("-filter_complex")
                    .arg(filter)
                    .args(["-map", "0:v:0", "-map", "[aout]", "-c:v", "copy", "-c:a", "aac", "-shortest"]);
            }
            (Some(vo), None) => {
                cmd.arg("-i")
                    .arg(vo)
                    .args(["-map", "0:v:0", "-map", "1:a:0", "-c:v", "copy", "-c:a", "aac", "-shortest"]);
            }
            (None, Some(sfx)) => {
                let sfx_vol = (sfx_balance_pct.min(50) as f32) / 100.0;
                cmd.arg("-i")
                    .arg(sfx)
                    .args(["-filter:a", &format!("volume={sfx_vol:.2}")])
                    .args(["-map", "0:v:0", "-map", "1:a:0", "-c:v", "copy", "-c:a", "aac", "-shortest"]);
            }
            (None, None) => {
                cmd.args(["-c", "copy"]);
            }
        }

        cmd.arg(out_mp4);
        cmd
    }
}

/// Menghasilkan konten JSON settings kompatibel dengan `wgp.py --process <file.json>`.
pub fn build_settings_json(job: &CompiledWanGpJob, audio: Option<&AudioSpec>) -> String {
    let model_type = match job.path {
        naraya_translator::GenerationPath::Quality => "ti2v_2_2",
        naraya_translator::GenerationPath::FastWan => "ti2v_2_2_fastwan",
    };
    let (image_start, reference_video, image_prompt_type) = match &job.keyframe {
        ResolvedKeyframe::ProductOnly { product_image_path } => {
            (product_image_path.as_str(), None, "S")
        }
        ResolvedKeyframe::ComposedProductAndNaraya {
            product_image_path,
            naraya_face_ref,
            ..
        } => (
            product_image_path.as_str(),
            Some(naraya_face_ref.as_str()),
            "SV",
        ),
    };
    let negative_prompt = "face drift, deformed face, distorted eyes, blurry face, watermark";
    let resolution = format!("{}x{}", job.width, job.height);
    let image_start = resolve_input_path(image_start);

    let mut fields = vec![
        format!("  \"model_type\": \"{}\"", json_escape(model_type)),
        format!("  \"prompt\": \"{}\"", json_escape(&job.compiled_prompt)),
        format!(
            "  \"negative_prompt\": \"{}\"",
            json_escape(negative_prompt)
        ),
        format!(
            "  \"image_prompt_type\": \"{}\"",
            json_escape(image_prompt_type)
        ),
        format!(
            "  \"image_start\": \"{}\"",
            json_escape(&image_start.to_string_lossy())
        ),
        format!("  \"resolution\": \"{}\"", json_escape(&resolution)),
        format!("  \"video_length\": {}", job.video_length_frames),
        format!("  \"force_fps\": \"{}\"", job.fps),
        format!("  \"num_inference_steps\": {}", job.inference_steps),
        format!("  \"guidance_scale\": {:.1}", job.guidance_scale),
        format!("  \"flow_shift\": {:.1}", job.flow_shift),
        format!("  \"batch_size\": {}", job.batch_size),
    ];

    if let Some(video) = reference_video {
        let video = resolve_input_path(video);
        fields.push(format!(
            "  \"video_source\": \"{}\"",
            json_escape(&video.to_string_lossy())
        ));
    }

    if let Some(a) = audio {
        if a.sfx_enabled {
            fields.push("  \"postprocess_audio\": \"mmaudio\"".into());
            if !a.sfx_prompt.trim().is_empty() {
                fields.push(format!(
                    "  \"postprocess_audio_prompt\": \"{}\"",
                    json_escape(a.sfx_prompt.trim())
                ));
            }
        }
    }

    format!("{{\n{}\n}}\n", fields.join(",\n"))
}

fn resolve_input_path(path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn validate_required_weights(ckpts: &Path, require_mmaudio: bool) -> Result<(), NarayaError> {
    let requirements = [
        ("Wan 2.2 TI2V", &["ti2v", "wan2.2", "wan2_2"][..]),
        ("UMT5 text encoder", &["umt5"][..]),
        ("Wan VAE", &["vae"][..]),
    ];
    let mut complete = vec![false; requirements.len() + usize::from(require_mmaudio)];
    let mut incomplete = vec![false; complete.len()];
    let mut pending = vec![ckpts.to_path_buf()];

    while let Some(dir) = pending.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|error| {
            NarayaError::Provider(format!(
                "tidak dapat memeriksa folder model WanGP {}: {error}",
                dir.display()
            ))
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                NarayaError::Provider(format!(
                    "gagal membaca daftar model WanGP {}: {error}",
                    dir.display()
                ))
            })?;
            let path = entry.path();
            let file_type = entry.file_type().map_err(|error| {
                NarayaError::Provider(format!(
                    "gagal memeriksa file model WanGP {}: {error}",
                    path.display()
                ))
            })?;
            if file_type.is_dir() {
                pending.push(path);
                continue;
            }
            if !file_type.is_file() {
                continue;
            }

            let lower = path.to_string_lossy().to_ascii_lowercase();
            let is_incomplete = lower.ends_with(".incomplete");
            let is_weight = is_weight_file(&lower);
            for (index, (_, markers)) in requirements.iter().enumerate() {
                if markers.iter().any(|marker| lower.contains(marker)) {
                    if is_incomplete {
                        incomplete[index] = true;
                    } else if is_weight {
                        let metadata = std::fs::metadata(&path).map_err(|error| {
                            NarayaError::Provider(format!(
                                "gagal memeriksa ukuran file model {}: {error}",
                                path.display()
                            ))
                        })?;
                        if metadata.len() > 0 {
                            complete[index] = true;
                        }
                    }
                }
            }
            if require_mmaudio && lower.contains("mmaudio") {
                let index = requirements.len();
                if is_incomplete {
                    incomplete[index] = true;
                } else if is_weight {
                    let metadata = std::fs::metadata(&path).map_err(|error| {
                        NarayaError::Provider(format!(
                            "gagal memeriksa ukuran file model {}: {error}",
                            path.display()
                        ))
                    })?;
                    if metadata.len() > 0 {
                        complete[index] = true;
                    }
                }
            }
        }
    }

    let mut missing = Vec::new();
    for (index, (label, _)) in requirements.iter().enumerate() {
        if !complete[index] {
            missing.push(format!(
                "{label}{}",
                if incomplete[index] {
                    " (unduhan .incomplete)"
                } else {
                    " (belum terpasang)"
                }
            ));
        }
    }
    if require_mmaudio {
        let index = requirements.len();
        if !complete[index] {
            missing.push(format!(
                "MMAudio{}",
                if incomplete[index] {
                    " (unduhan .incomplete)"
                } else {
                    " (belum terpasang)"
                }
            ));
        }
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(NarayaError::Provider(format!(
            "Model WanGP belum siap di {}: {}. Lengkapi atau ulangi unduhan melalui Model Manager WanGP, lalu coba Generate lagi.",
            ckpts.display(),
            missing.join(", ")
        )))
    }
}

fn is_weight_file(path: &str) -> bool {
    [".safetensors", ".ckpt", ".pt", ".pth", ".bin", ".gguf"]
        .iter()
        .any(|ext| path.ends_with(ext) || path.ends_with(&format!("{ext}.incomplete")))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

impl VideoProvider<CompiledWanGpJob> for WanGpProvider {
    fn generate(&self, plan: &CompiledWanGpJob) -> Result<VideoResult, NarayaError> {
        self.generate_with_progress(plan, JobId(0), &NoopProgressSink, &NeverCancel)
    }

    fn generate_with_progress(
        &self,
        plan: &CompiledWanGpJob,
        job_id: JobId,
        progress: &dyn ProgressSink,
        cancel: &dyn CancelToken,
    ) -> Result<VideoResult, NarayaError> {
        self.validate_preflight(plan)?;
        std::fs::create_dir_all(&self.output_dir).map_err(|e| {
            NarayaError::Provider(format!("gagal membuat folder output: {e}"))
        })?;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let settings_path = self.output_dir.join(format!("wangp_job_{ts}.json"));
        let json = build_settings_json(plan, self.audio.as_ref());
        std::fs::write(&settings_path, json).map_err(|e| {
            NarayaError::Provider(format!("gagal menulis settings WanGP: {e}"))
        })?;

        progress.on_progress(
            job_id,
            JobProgress {
                stage: Stage::VideoGeneration,
                substage: Some(PipelineSubStage::RenderVideo),
                percent: 34,
                message: "Menjalankan WanGP...".into(),
            },
        );

        let mut cmd = self.build_process_command(&settings_path)?;
        cmd.env("PYTHONUNBUFFERED", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| {
            NarayaError::Provider(format!("gagal menjalankan WanGP CLI: {e}"))
        })?;

        let (tx, rx) = mpsc::channel::<(bool, String)>();
        if let Some(stdout) = child.stdout.take() {
            let tx_out = tx.clone();
            std::thread::spawn(move || read_cr_lf_lines(stdout, false, tx_out));
        }
        if let Some(stderr) = child.stderr.take() {
            let tx_err = tx.clone();
            std::thread::spawn(move || read_cr_lf_lines(stderr, true, tx_err));
        }
        drop(tx);

        let mut stderr_tail: Vec<String> = Vec::new();
        let has_sfx = self.audio.as_ref().is_some_and(|a| a.sfx_enabled);
        let mut last_pct: u8 = 34;

        loop {
            if cancel.is_cancelled() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(NarayaError::Cancelled(Stage::VideoGeneration));
            }

            match rx.recv_timeout(Duration::from_millis(200)) {
                Ok((is_err, line)) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if is_err {
                        stderr_tail.push(trimmed.to_string());
                        if stderr_tail.len() > 12 {
                            stderr_tail.remove(0);
                        }
                    }

                    let lower = trimmed.to_ascii_lowercase();
                    let is_audio_line = lower.contains("mmaudio") || lower.contains("audio");
                    let substage = if is_audio_line && has_sfx {
                        PipelineSubStage::SfxMmaudio
                    } else {
                        PipelineSubStage::RenderVideo
                    };

                    if let Some(raw_pct) = parse_percent_from_line(trimmed) {
                        let mapped = match substage {
                            PipelineSubStage::SfxMmaudio => 78 + ((raw_pct as u16 * 15) / 100) as u8,
                            _ if has_sfx => 35 + ((raw_pct as u16 * 43) / 100) as u8,
                            _ => 35 + ((raw_pct as u16 * 58) / 100) as u8,
                        };
                        last_pct = last_pct.max(mapped).min(95);
                        progress.on_progress(
                            job_id,
                            JobProgress {
                                stage: Stage::VideoGeneration,
                                substage: Some(substage),
                                percent: last_pct,
                                message: truncate_msg(trimmed, 96),
                            },
                        );
                    } else if lower.contains("loading")
                        || lower.contains("downloading")
                        || lower.contains("fetching")
                        || lower.contains("saving")
                        || lower.contains("mmaudio")
                    {
                        progress.on_progress(
                            job_id,
                            JobProgress {
                                stage: Stage::VideoGeneration,
                                substage: Some(substage),
                                percent: last_pct,
                                message: truncate_msg(trimmed, 96),
                            },
                        );
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if let Ok(Some(_)) = child.try_wait() {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }

        let status = child.wait().map_err(|e| {
            NarayaError::Provider(format!("gagal menunggu WanGP CLI: {e}"))
        })?;

        if !status.success() {
            return Err(NarayaError::Provider(format!(
                "WanGP CLI gagal (exit {:?}): {}",
                status.code(),
                stderr_tail.join(" | ")
            )));
        }

        if self.dry_run {
            progress.on_progress(
                job_id,
                JobProgress {
                    stage: Stage::VideoGeneration,
                    substage: Some(PipelineSubStage::RenderVideo),
                    percent: 96,
                    message: "Dry-run validasi selesai".into(),
                },
            );
            return Ok(VideoResult {
                locator: settings_path.to_string_lossy().into(),
            });
        }

        let latest_mp4 = find_newest_mp4(&self.output_dir).unwrap_or_else(|| {
            self.output_dir.join("naraya_output.mp4")
        });

        if let Some(audio) = &self.audio {
            let vo_candidate = [
                self.output_dir.join("vo_naraya.wav"),
                PathBuf::from("assets/naraya/naraya-voice.wav"),
            ]
            .into_iter()
            .find(|p| audio.vo_enabled && p.exists());

            let sfx_candidate = audio
                .sfx_enabled
                .then_some(self.output_dir.join("sfx_mmaudio.wav"))
                .filter(|p| p.exists());

            if vo_candidate.is_some() || sfx_candidate.is_some() {
                progress.on_progress(
                    job_id,
                    JobProgress {
                        stage: Stage::VideoGeneration,
                        substage: Some(PipelineSubStage::MuxMp4),
                        percent: 95,
                        message: "Menggabungkan video + audio (FFmpeg)...".into(),
                    },
                );
                let mixed_mp4 = self.output_dir.join(format!("naraya_final_{ts}.mp4"));
                let mut mix_cmd = self.build_ffmpeg_mix_command(
                    &latest_mp4,
                    vo_candidate.as_deref(),
                    sfx_candidate.as_deref(),
                    audio.sfx_balance_pct,
                    &mixed_mp4,
                );
                let mix_out = mix_cmd.output().map_err(|e| {
                    NarayaError::Provider(format!("gagal menjalankan FFmpeg mix: {e}"))
                })?;
                if !mix_out.status.success() {
                    let stderr = String::from_utf8_lossy(&mix_out.stderr);
                    return Err(NarayaError::Provider(format!(
                        "FFmpeg mix gagal (exit {:?}): {}",
                        mix_out.status.code(),
                        stderr.trim()
                    )));
                }
                return Ok(VideoResult {
                    locator: mixed_mp4.to_string_lossy().into(),
                });
            }
        }

        progress.on_progress(
            job_id,
            JobProgress {
                stage: Stage::VideoGeneration,
                substage: Some(PipelineSubStage::MuxMp4),
                percent: 98,
                message: "Menyimpan hasil MP4...".into(),
            },
        );

        Ok(VideoResult {
            locator: latest_mp4.to_string_lossy().into(),
        })
    }
}

fn read_cr_lf_lines<R: Read>(mut reader: R, is_err: bool, tx: mpsc::Sender<(bool, String)>) {
    let mut buf = [0u8; 512];
    let mut acc: Vec<u8> = Vec::new();
    while let Ok(n) = reader.read(&mut buf) {
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            if b == b'\n' || b == b'\r' {
                if !acc.is_empty() {
                    let s = String::from_utf8_lossy(&acc).into_owned();
                    acc.clear();
                    if tx.send((is_err, s)).is_err() {
                        return;
                    }
                }
            } else {
                acc.push(b);
            }
        }
    }
    if !acc.is_empty() {
        let s = String::from_utf8_lossy(&acc).into_owned();
        let _ = tx.send((is_err, s));
    }
}

pub fn parse_percent_from_line(line: &str) -> Option<u8> {
    let pct_idx = line.find('%')?;
    let prefix = line[..pct_idx].trim_end();
    let token_start = prefix
        .rfind(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|i| i + 1)
        .unwrap_or(0);
    let num_str = &prefix[token_start..];
    let int_part = num_str.split('.').next()?;
    let val = int_part.parse::<u16>().ok()?;
    Some(val.min(100) as u8)
}

fn truncate_msg(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max_chars.saturating_sub(3)).collect();
        format!("{cut}...")
    }
}

fn find_newest_mp4(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("mp4") {
            if let Ok(meta) = entry.metadata() {
                let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                if best.as_ref().is_none_or(|(t, _)| mtime > *t) {
                    best = Some((mtime, p));
                }
            }
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use naraya_translator::{AttentionBackend, GenerationPath};

    fn sample_compiled_job() -> CompiledWanGpJob {
        CompiledWanGpJob {
            model_id: "wan2.2_text2video_5B_quanto_mbf16_int8".into(),
            path: GenerationPath::Quality,
            compiled_prompt: "Naraya holds \"Serum\" bottle".into(),
            keyframe: ResolvedKeyframe::ProductOnly {
                product_image_path: r"C:\assets\serum.png".into(),
            },
            width: 720,
            height: 1280,
            video_length_frames: 81,
            fps: 24,
            inference_steps: 50,
            sampler: "UniPC".into(),
            guidance_scale: 5.0,
            flow_shift: 5.0,
            batch_size: 1,
            memory_profile: 4,
            attention_backend: AttentionBackend::Sdpa,
            teacache: false,
            unload_enhancer_first: true,
            warnings: Vec::new(),
        }
    }

    #[test]
    fn parses_nvidia_smi_csv_accurately() {
        let hw = parse_nvidia_smi_csv("NVIDIA GeForce RTX 2060 SUPER, 8192, 7450\n").unwrap();
        assert_eq!(hw.gpu_name, "NVIDIA GeForce RTX 2060 SUPER");
        assert_eq!(hw.available_vram_mb, 8192);
    }

    #[test]
    fn local_model_registry_returns_empty_when_dir_missing() {
        let reg = LocalModelRegistry::new(std::env::temp_dir().join("naraya_missing_models_dir"));
        assert!(reg.installed_models().is_empty());
    }

    #[test]
    fn builds_valid_wangp_settings_json_with_mmaudio_and_escaped_paths() {
        let job = sample_compiled_job();
        let audio = AudioSpec {
            vo_enabled: true,
            vo_script: "Halo semuanya!".into(),
            sfx_enabled: true,
            sfx_prompt: "botol dibuka pelan".into(),
            sfx_balance_pct: 20,
        };
        let json = build_settings_json(&job, Some(&audio));
        assert!(json.contains("\"model_type\": \"ti2v_2_2\""));
        assert!(json.contains("\"image_prompt_type\": \"S\""));
        assert!(json.contains("\"force_fps\": \"24\""));
        assert!(json.contains("C:\\\\assets\\\\serum.png"));
        assert!(json.contains("\\\"Serum\\\""));
        assert!(json.contains("\"postprocess_audio\": \"mmaudio\""));
        assert!(json.contains("\"postprocess_audio_prompt\": \"botol dibuka pelan\""));
    }

    #[test]
    fn settings_pass_locked_naraya_video_and_product_as_supported_inputs() {
        let mut job = sample_compiled_job();
        job.keyframe = ResolvedKeyframe::ComposedProductAndNaraya {
            product_image_path: r"C:\assets\serum.png".into(),
            naraya_face_ref: r"assets\naraya\naraya-reference.mp4".into(),
            requires_composite: true,
        };
        let json = build_settings_json(&job, None);

        assert!(json.contains("\"image_prompt_type\": \"SV\""));
        assert!(json.contains("\"image_start\": \"C:\\\\assets\\\\serum.png\""));
        assert!(json.contains("\"video_source\": \""));
        assert!(json.contains("assets\\\\naraya\\\\naraya-reference.mp4"));
    }

    #[test]
    fn preflight_reports_missing_and_incomplete_model_weights() {
        let root = std::env::temp_dir().join(format!(
            "naraya_provider_ckpts_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let ckpts = root.join("ckpts");
        std::fs::create_dir_all(&ckpts).unwrap();
        std::fs::write(ckpts.join("wan2.2-ti2v-5b.safetensors"), b"weight").unwrap();
        std::fs::write(ckpts.join("wan_2.1_vae.safetensors"), b"weight").unwrap();
        std::fs::write(ckpts.join("mmaudio_large.safetensors"), b"weight").unwrap();
        std::fs::write(
            ckpts.join("umt5-xxl-enc-bf16.safetensors.incomplete"),
            b"partial",
        )
        .unwrap();

        let error = validate_required_weights(&ckpts, true)
            .unwrap_err()
            .to_string();
        assert!(error.contains("UMT5 text encoder (unduhan .incomplete)"));
        assert!(!error.contains("MMAudio"));

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn preflight_does_not_require_mmaudio_when_sfx_is_disabled() {
        let root = std::env::temp_dir().join(format!(
            "naraya_provider_ckpts_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let ckpts = root.join("ckpts");
        std::fs::create_dir_all(&ckpts).unwrap();
        std::fs::write(ckpts.join("wan2.2-ti2v-5b.safetensors"), b"weight").unwrap();
        std::fs::write(ckpts.join("umt5-xxl-enc-bf16.safetensors"), b"weight").unwrap();
        std::fs::write(ckpts.join("wan_2.1_vae.safetensors"), b"weight").unwrap();

        assert!(validate_required_weights(&ckpts, false).is_ok());
        assert!(validate_required_weights(&ckpts, true)
            .unwrap_err()
            .to_string()
            .contains("MMAudio (belum terpasang)"));

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn generate_stops_at_preflight_before_creating_settings_or_spawning_wangp() {
        let root = std::env::temp_dir().join(format!(
            "naraya_provider_preflight_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let output_dir = root.join("output");
        std::fs::create_dir_all(root.join("ckpts")).unwrap();
        let provider = WanGpProvider {
            wangp_dir: Some(root.clone()),
            output_dir: output_dir.clone(),
            dry_run: false,
            ffmpeg_bin: PathBuf::from("ffmpeg"),
            audio: None,
        };

        let error = provider
            .generate_with_progress(
                &sample_compiled_job(),
                JobId(1),
                &NoopProgressSink,
                &NeverCancel,
            )
            .unwrap_err()
            .to_string();

        assert!(error.contains("UMT5 text encoder"));
        assert!(!output_dir.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn builds_ffmpeg_mix_command_for_vo_plus_sfx() {
        let prov = WanGpProvider::detect_default();
        let cmd = prov.build_ffmpeg_mix_command(
            Path::new("video_bisu.mp4"),
            Some(Path::new("voice_naraya.wav")),
            Some(Path::new("sfx_latar.wav")),
            20,
            Path::new("naraya_final.mp4"),
        );
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(args.iter().any(|a| a.contains("volume=0.20")));
        assert!(args.iter().any(|a| a.contains("amix=inputs=2")));
    }

    #[test]
    fn missing_wangp_dir_returns_honest_provider_error() {
        let prov = WanGpProvider {
            wangp_dir: Some(std::env::temp_dir().join("naraya_missing_wangp_dir")),
            output_dir: std::env::temp_dir().join("naraya_test_out"),
            dry_run: true,
            ffmpeg_bin: PathBuf::from("ffmpeg"),
            audio: None,
        };
        let err = prov.build_process_command(Path::new("job.json")).unwrap_err();
        assert!(matches!(err, NarayaError::Provider(_)));
    }

    #[test]
    fn with_audio_populates_audio_spec() {
        let audio = AudioSpec {
            vo_enabled: true,
            vo_script: "Coba serum ini sekarang!".into(),
            sfx_enabled: true,
            sfx_prompt: "tetesan air lembut".into(),
            sfx_balance_pct: 25,
        };
        let prov = WanGpProvider::detect_default().with_audio(audio.clone());
        assert_eq!(prov.audio, Some(audio));
    }

    #[test]
    fn parses_tqdm_and_download_percentages() {
        assert_eq!(
            parse_percent_from_line(" 24%|██▍       | 12/50 [00:30<01:35, 2.50s/it]"),
            Some(24)
        );
        assert_eq!(
            parse_percent_from_line("Fetching 4 files:  50%|█████     | 2/4"),
            Some(50)
        );
        assert_eq!(parse_percent_from_line("100%|██████████| 50/50"), Some(100));
        assert_eq!(parse_percent_from_line("Loading model weights..."), None);
    }
}
