//! Pelaksana sementara untuk bagian yang masih TBD di blueprint (par. 06). Tidak ada hasil palsu:
//! tiap pelaksana mengembalikan galat yang menyebut apa yang belum ditentukan.
use naraya_core::{
    AgentOrchestrator, AssetInput, AssetRef, Brief, NarayaError, VideoProvider, VideoResult,
};

/// Penyimpanan aset = TBD, jadi tidak ada referensi yang dapat di-resolve.
pub struct AssetStorageTbd;
impl AssetInput for AssetStorageTbd {
    fn resolve(&self, asset: &AssetRef) -> Result<(), NarayaError> {
        Err(NarayaError::MissingAsset(format!(
            "{} (penyimpanan aset belum ditentukan, TBD)",
            asset.id
        )))
    }
}

/// Isi dan otonomi AI Agent = TBD.
pub struct AgentTbd;
impl AgentOrchestrator for AgentTbd {
    type Plan = ();
    fn prepare(&self, _brief: &Brief) -> Result<(), NarayaError> {
        Err(NarayaError::Agent(
            "AI Agent belum diimplementasikan (isi dan otonomi masih TBD)".into(),
        ))
    }
}

/// Provider/model video = TBD.
pub struct ProviderTbd;
impl VideoProvider<()> for ProviderTbd {
    fn generate(&self, _plan: &()) -> Result<VideoResult, NarayaError> {
        Err(NarayaError::Provider(
            "provider video belum dipilih (TBD)".into(),
        ))
    }
}
