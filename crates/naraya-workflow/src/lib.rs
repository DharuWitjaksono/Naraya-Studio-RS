//! naraya-workflow: mengalirkan satu tugas video melalui empat tahap Blueprint par. 04.
//! Hanya bergantung pada kontrak di `naraya-core`; tidak mengenal UI, vendor, maupun penyimpanan.

use naraya_core::{
    AgentOrchestrator, AssetInput, Brief, CancelToken, JobId, JobProgress, JobStatus, NarayaError,
    NeverCancel, NoopProgressSink, PipelineSubStage, ProgressSink, Stage, VideoProvider,
    VideoResult,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;

pub struct Workflow<'a, S, A, V>
where
    S: AssetInput,
    A: AgentOrchestrator,
    V: VideoProvider<A::Plan>,
{
    assets: &'a S,
    agent: &'a A,
    provider: &'a V,
    stage: Stage,
}

impl<'a, S, A, V> Workflow<'a, S, A, V>
where
    S: AssetInput,
    A: AgentOrchestrator,
    V: VideoProvider<A::Plan>,
{
    pub fn new(assets: &'a S, agent: &'a A, provider: &'a V) -> Self {
        Workflow {
            assets,
            agent,
            provider,
            stage: Stage::BriefAndReferences,
        }
    }

    /// Tahap yang sedang/terakhir dicapai. Bila gagal, tetap di tahap yang gagal
    /// (kebijakan ulang/revisi = TBD, Blueprint par. 04).
    pub fn stage(&self) -> Stage {
        self.stage
    }

    pub fn run(&mut self, brief: &Brief) -> Result<VideoResult, NarayaError> {
        self.run_with_controls(JobId(0), brief, &NoopProgressSink, &NeverCancel)
    }

    /// Menjalankan alur 4 tahap dengan pelaporan progres per tahap dan titik cek pembatalan.
    pub fn run_with_controls<P: ProgressSink, C: CancelToken>(
        &mut self,
        job_id: JobId,
        brief: &Brief,
        progress: &P,
        cancel: &C,
    ) -> Result<VideoResult, NarayaError> {
        self.stage = Stage::BriefAndReferences;
        progress.on_stage(job_id, self.stage);
        progress.on_progress(
            job_id,
            JobProgress {
                stage: self.stage,
                substage: None,
                percent: 5,
                message: "Memvalidasi brief & referensi aset...".into(),
            },
        );
        if cancel.is_cancelled() {
            return Err(NarayaError::Cancelled(self.stage));
        }
        brief.validate()?;
        let total_refs = brief.references.len().max(1);
        for (idx, r) in brief.references.iter().enumerate() {
            if cancel.is_cancelled() {
                return Err(NarayaError::Cancelled(self.stage));
            }
            self.assets.resolve(r)?;
            let pct = 5 + (((idx + 1) * 10) / total_refs) as u8;
            progress.on_progress(
                job_id,
                JobProgress {
                    stage: self.stage,
                    substage: None,
                    percent: pct,
                    message: format!("Memeriksa referensi {}/{}...", idx + 1, brief.references.len()),
                },
            );
        }

        self.stage = Stage::AiAgent;
        progress.on_stage(job_id, self.stage);
        progress.on_progress(
            job_id,
            JobProgress {
                stage: self.stage,
                substage: None,
                percent: 20,
                message: "AI Agent menyusun prompt & parameter WanGP...".into(),
            },
        );
        if cancel.is_cancelled() {
            return Err(NarayaError::Cancelled(self.stage));
        }
        let plan = self.agent.prepare(brief)?;
        progress.on_progress(
            job_id,
            JobProgress {
                stage: self.stage,
                substage: None,
                percent: 30,
                message: "Rencana produksi siap".into(),
            },
        );

        self.stage = Stage::VideoGeneration;
        progress.on_stage(job_id, self.stage);
        progress.on_progress(
            job_id,
            JobProgress {
                stage: self.stage,
                substage: Some(PipelineSubStage::RenderVideo),
                percent: 32,
                message: "Menyiapkan WanGP...".into(),
            },
        );
        if cancel.is_cancelled() {
            return Err(NarayaError::Cancelled(self.stage));
        }
        let result = self
            .provider
            .generate_with_progress(&plan, job_id, progress, cancel)?;
        result.validate()?;

        self.stage = Stage::VideoResult;
        progress.on_stage(job_id, self.stage);
        progress.on_progress(
            job_id,
            JobProgress {
                stage: self.stage,
                substage: Some(PipelineSubStage::MuxMp4),
                percent: 100,
                message: "Video selesai!".into(),
            },
        );
        Ok(result)
    }

    /// Menjalankan workflow dan memetakan hasilnya ke `JobStatus` (untuk integrasi UI non-blocking).
    pub fn run_job<P: ProgressSink, C: CancelToken>(
        &mut self,
        job_id: JobId,
        brief: &Brief,
        progress: &P,
        cancel: &C,
    ) -> JobStatus {
        match self.run_with_controls(job_id, brief, progress, cancel) {
            Ok(result) => JobStatus::Succeeded(result),
            Err(NarayaError::Cancelled(stage)) => JobStatus::Cancelled { stage },
            Err(error) => JobStatus::Failed {
                stage: self.stage,
                error,
            },
        }
    }
}

/// Token pembatalan thread-safe untuk `GenerationQueue`.
#[derive(Clone, Default)]
pub struct AtomicCancelToken {
    flag: Arc<AtomicBool>,
}

impl AtomicCancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }
}

impl CancelToken for AtomicCancelToken {
    fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

/// Event status antrean yang dikirim dari worker ke UI thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEvent {
    pub job_id: JobId,
    pub status: JobStatus,
    pub progress: Option<JobProgress>,
}

struct ChannelProgressSink {
    tx: mpsc::Sender<QueueEvent>,
}

impl ProgressSink for ChannelProgressSink {
    fn on_stage(&self, job_id: JobId, stage: Stage) {
        let _ = self.tx.send(QueueEvent {
            job_id,
            status: JobStatus::Running(stage),
            progress: None,
        });
    }

    fn on_progress(&self, job_id: JobId, progress: JobProgress) {
        let _ = self.tx.send(QueueEvent {
            job_id,
            status: JobStatus::Running(progress.stage),
            progress: Some(progress),
        });
    }
}

/// Antrean non-blocking berbasis worker thread agar UI tetap responsif saat generasi berjalan.
pub struct GenerationQueue {
    events_rx: mpsc::Receiver<QueueEvent>,
    events_tx: mpsc::Sender<QueueEvent>,
}

impl Default for GenerationQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl GenerationQueue {
    pub fn new() -> Self {
        let (events_tx, events_rx) = mpsc::channel();
        Self {
            events_rx,
            events_tx,
        }
    }

    /// Menjalankan satu job pada thread terpisah dan mengirim `QueueEvent` real-time.
    pub fn spawn_job<S, A, V>(
        &self,
        job_id: JobId,
        brief: Brief,
        assets: S,
        agent: A,
        provider: V,
        cancel: AtomicCancelToken,
    ) -> thread::JoinHandle<()>
    where
        S: AssetInput + Send + 'static,
        A: AgentOrchestrator + Send + 'static,
        V: VideoProvider<A::Plan> + Send + 'static,
    {
        let tx = self.events_tx.clone();
        let _ = tx.send(QueueEvent {
            job_id,
            status: JobStatus::Queued,
            progress: Some(JobProgress {
                stage: Stage::BriefAndReferences,
                substage: None,
                percent: 0,
                message: "Menunggu antrean...".into(),
            }),
        });
        thread::spawn(move || {
            let sink = ChannelProgressSink { tx: tx.clone() };
            let mut wf = Workflow::new(&assets, &agent, &provider);
            let final_status = wf.run_job(job_id, &brief, &sink, &cancel);
            let _ = tx.send(QueueEvent {
                job_id,
                status: final_status,
                progress: None,
            });
        })
    }

    pub fn drain_events(&self) -> Vec<QueueEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.events_rx.try_recv() {
            out.push(ev);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use naraya_core::{AssetRef, ReferenceKind};
    use std::cell::{Cell, RefCell};

    struct Assets(Vec<&'static str>);
    impl AssetInput for Assets {
        fn resolve(&self, a: &AssetRef) -> Result<(), NarayaError> {
            if self.0.contains(&a.id.as_str()) {
                Ok(())
            } else {
                Err(NarayaError::MissingAsset(a.id.clone()))
            }
        }
    }

    struct Agent {
        fail: bool,
        calls: Cell<u32>,
    }
    impl AgentOrchestrator for Agent {
        type Plan = String;
        fn prepare(&self, b: &Brief) -> Result<String, NarayaError> {
            self.calls.set(self.calls.get() + 1);
            if self.fail {
                Err(NarayaError::Agent("gagal".into()))
            } else {
                Ok(format!("plan:{}", b.instruction))
            }
        }
    }

    struct Provider {
        fail: bool,
        empty_locator: bool,
        calls: Cell<u32>,
    }
    impl VideoProvider<String> for Provider {
        fn generate(&self, plan: &String) -> Result<VideoResult, NarayaError> {
            self.calls.set(self.calls.get() + 1);
            if self.fail {
                Err(NarayaError::Provider("gagal".into()))
            } else if self.empty_locator {
                Ok(VideoResult {
                    locator: "   ".into(),
                })
            } else {
                Ok(VideoResult {
                    locator: plan.clone(),
                })
            }
        }
    }

    struct RecordingProgress {
        events: RefCell<Vec<(JobId, Stage)>>,
    }
    impl RecordingProgress {
        fn new() -> Self {
            Self {
                events: RefCell::new(Vec::new()),
            }
        }
    }
    impl ProgressSink for RecordingProgress {
        fn on_stage(&self, job_id: JobId, stage: Stage) {
            self.events.borrow_mut().push((job_id, stage));
        }
    }

    struct CancelAfterStage {
        cancel_at: Cell<u32>,
        calls: Cell<u32>,
    }
    impl CancelToken for CancelAfterStage {
        fn is_cancelled(&self) -> bool {
            let n = self.calls.get() + 1;
            self.calls.set(n);
            n >= self.cancel_at.get()
        }
    }

    fn brief() -> Brief {
        Brief::new("video produk")
            .with_reference("produk-1", ReferenceKind::ProductImage)
            .with_reference("naraya-1", ReferenceKind::AvatarImage)
    }

    fn fixtures(a_fail: bool, p_fail: bool) -> (Assets, Agent, Provider) {
        (
            Assets(vec!["produk-1", "naraya-1"]),
            Agent {
                fail: a_fail,
                calls: Cell::new(0),
            },
            Provider {
                fail: p_fail,
                empty_locator: false,
                calls: Cell::new(0),
            },
        )
    }

    #[test]
    fn happy_path_reaches_video_result() {
        let (s, a, p) = fixtures(false, false);
        let mut w = Workflow::new(&s, &a, &p);
        assert_eq!(w.stage(), Stage::BriefAndReferences);
        assert_eq!(
            w.run(&brief()).unwrap(),
            VideoResult {
                locator: "plan:video produk".into()
            }
        );
        assert_eq!(w.stage(), Stage::VideoResult);
        assert_eq!((a.calls.get(), p.calls.get()), (1, 1));
    }

    #[test]
    fn missing_asset_stops_at_stage_1_without_calling_agent_or_provider() {
        let (_, a, p) = fixtures(false, false);
        let s = Assets(vec!["produk-1"]);
        let mut w = Workflow::new(&s, &a, &p);
        assert_eq!(
            w.run(&brief()),
            Err(NarayaError::MissingAsset("naraya-1".into()))
        );
        assert_eq!(w.stage(), Stage::BriefAndReferences);
        assert_eq!((a.calls.get(), p.calls.get()), (0, 0));
    }

    #[test]
    fn empty_brief_stops_at_stage_1_before_asset_resolution() {
        let (s, a, p) = fixtures(false, false);
        let mut w = Workflow::new(&s, &a, &p);
        assert!(matches!(
            w.run(&Brief::new("   ")),
            Err(NarayaError::InvalidInput(_))
        ));
        assert_eq!(w.stage(), Stage::BriefAndReferences);
        assert_eq!((a.calls.get(), p.calls.get()), (0, 0));
    }

    #[test]
    fn agent_failure_stops_at_stage_2() {
        let (s, a, p) = fixtures(true, false);
        let mut w = Workflow::new(&s, &a, &p);
        assert!(matches!(w.run(&brief()), Err(NarayaError::Agent(_))));
        assert_eq!(w.stage(), Stage::AiAgent);
        assert_eq!(p.calls.get(), 0);
    }

    #[test]
    fn provider_failure_stops_at_stage_3() {
        let (s, a, p) = fixtures(false, true);
        let mut w = Workflow::new(&s, &a, &p);
        assert!(matches!(w.run(&brief()), Err(NarayaError::Provider(_))));
        assert_eq!(w.stage(), Stage::VideoGeneration);
    }

    #[test]
    fn provider_empty_locator_is_rejected_at_stage_3() {
        let (s, a, mut p) = fixtures(false, false);
        p.empty_locator = true;
        let mut w = Workflow::new(&s, &a, &p);
        assert!(matches!(
            w.run(&brief()),
            Err(NarayaError::InvalidOutput(_))
        ));
        assert_eq!(w.stage(), Stage::VideoGeneration);
    }

    #[test]
    fn brief_without_references_still_runs() {
        let (s, a, p) = fixtures(false, false);
        let mut w = Workflow::new(&s, &a, &p);
        assert!(w.run(&Brief::new("hanya instruksi")).is_ok());
    }

    #[test]
    fn stage_order_is_01_to_04() {
        let mut s = Stage::BriefAndReferences;
        let mut seen = vec![s.number()];
        while let Some(n) = s.next() {
            s = n;
            seen.push(s.number());
        }
        assert_eq!(seen, vec![1, 2, 3, 4]);
    }

    #[test]
    fn references_are_filtered_by_kind() {
        let b = brief();
        assert_eq!(b.references_of(ReferenceKind::AvatarImage).count(), 1);
        assert_eq!(b.references_of(ReferenceKind::ReferenceVideo).count(), 0);
    }

    #[test]
    fn progress_sink_records_all_four_stages_for_job() {
        let (s, a, p) = fixtures(false, false);
        let mut w = Workflow::new(&s, &a, &p);
        let sink = RecordingProgress::new();
        let status = w.run_job(JobId(42), &brief(), &sink, &NeverCancel);
        assert_eq!(
            status,
            JobStatus::Succeeded(VideoResult {
                locator: "plan:video produk".into()
            })
        );
        assert_eq!(
            *sink.events.borrow(),
            vec![
                (JobId(42), Stage::BriefAndReferences),
                (JobId(42), Stage::AiAgent),
                (JobId(42), Stage::VideoGeneration),
                (JobId(42), Stage::VideoResult),
            ]
        );
    }

    #[test]
    fn cancel_token_stops_job_cleanly_at_checked_stage() {
        let (s, a, p) = fixtures(false, false);
        let mut w = Workflow::new(&s, &a, &p);
        let sink = RecordingProgress::new();
        let cancel = CancelAfterStage {
            cancel_at: Cell::new(4),
            calls: Cell::new(0),
        };
        let status = w.run_job(JobId(7), &brief(), &sink, &cancel);
        assert_eq!(
            status,
            JobStatus::Cancelled {
                stage: Stage::AiAgent
            }
        );
        assert_eq!((a.calls.get(), p.calls.get()), (0, 0));
    }

    #[test]
    fn generation_queue_runs_non_blocking_and_emits_lifecycle_events() {
        struct SendAssets;
        impl AssetInput for SendAssets {
            fn resolve(&self, _asset: &AssetRef) -> Result<(), NarayaError> {
                Ok(())
            }
        }
        struct SendAgent;
        impl AgentOrchestrator for SendAgent {
            type Plan = String;
            fn prepare(&self, b: &Brief) -> Result<String, NarayaError> {
                Ok(b.instruction.clone())
            }
        }
        struct SendProvider;
        impl VideoProvider<String> for SendProvider {
            fn generate(&self, plan: &String) -> Result<VideoResult, NarayaError> {
                Ok(VideoResult {
                    locator: format!("out/{plan}.mp4"),
                })
            }
        }

        let queue = GenerationQueue::new();
        let handle = queue.spawn_job(
            JobId(99),
            Brief::new("demo"),
            SendAssets,
            SendAgent,
            SendProvider,
            AtomicCancelToken::new(),
        );
        handle.join().unwrap();

        let events = queue.drain_events();
        assert_eq!(events.first().unwrap().status, JobStatus::Queued);
        assert_eq!(
            events.last().unwrap().status,
            JobStatus::Succeeded(VideoResult {
                locator: "out/demo.mp4".into()
            })
        );
    }
}
