//! Komposisi sementara untuk bagian yang masih TBD (Blueprint par. 06): tidak ada provider video,
//! tidak ada isi AI Agent. Stub ini jujur: selalu gagal dengan pesan TBD, tidak memalsukan hasil.
use naraya_core::{
    AgentOrchestrator, AssetInput, AssetRef, Brief, JobSpec, NarayaError, VideoProvider,
    VideoResult,
};
use naraya_translator::{AttentionBackend, CompiledWanGpJob, GenerationPath, WorkflowPlanner};

/// Memeriksa bahwa jalur berkas bahan ada di disk. Penyimpanan aset final = TBD.
pub struct FsAssets;

impl AssetInput for FsAssets {
    fn resolve(&self, asset: &AssetRef) -> Result<(), NarayaError> {
        match std::fs::metadata(&asset.id) {
            Ok(m) if m.is_file() => Ok(()),
            _ => Err(NarayaError::MissingAsset(asset.id.clone())),
        }
    }
}

pub struct MarketingAgentOrchestrator {
    pub spec: JobSpec,
    pub path: GenerationPath,
    pub attention: AttentionBackend,
}

impl AgentOrchestrator for MarketingAgentOrchestrator {
    type Plan = CompiledWanGpJob;
    fn prepare(&self, _brief: &Brief) -> Result<CompiledWanGpJob, NarayaError> {
        WorkflowPlanner::translate(&self.spec, self.path, self.attention)
    }
}

pub struct UnconfiguredAgent;

impl AgentOrchestrator for UnconfiguredAgent {
    type Plan = ();
    fn prepare(&self, _brief: &Brief) -> Result<(), NarayaError> {
        Err(NarayaError::Agent(
            "isi AI Agent belum ditentukan (TBD, Blueprint par. 04 dan 06)".into(),
        ))
    }
}

pub struct UnconfiguredProvider;

impl VideoProvider<()> for UnconfiguredProvider {
    fn generate(&self, _plan: &()) -> Result<VideoResult, NarayaError> {
        Err(NarayaError::Provider(
            "provider video belum dipilih (TBD, Blueprint par. 06)".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use naraya_core::ReferenceKind;

    #[test]
    fn fs_assets_accepts_existing_file_and_rejects_missing_or_dir() {
        let f = std::env::temp_dir().join("naraya_ui_test_asset.png");
        std::fs::write(&f, b"x").unwrap();
        let ok = AssetRef {
            id: f.to_string_lossy().into(),
            kind: ReferenceKind::ProductImage,
        };
        assert!(FsAssets.resolve(&ok).is_ok());
        let dir = AssetRef {
            id: std::env::temp_dir().to_string_lossy().into(),
            kind: ReferenceKind::ProductImage,
        };
        assert!(FsAssets.resolve(&dir).is_err());
        let missing = AssetRef {
            id: "/tidak/ada.png".into(),
            kind: ReferenceKind::ProductImage,
        };
        assert!(FsAssets.resolve(&missing).is_err());
        std::fs::remove_file(f).ok();
    }
}
