//! naraya-agent: kontrak rencana terstruktur AI Agent dan allowlist tool (bukan chatbot).
//! Kandidat PoC: Qwen3.5-4B lokal. Tidak diizinkan menjalankan shell atau akses filesystem bebas.

use naraya_core::{AgentOrchestrator, Brief, NarayaError};

/// Daftar fungsi yang diizinkan untuk dipanggil oleh AI Agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllowedTool {
    ResolveProductReference,
    LockNarayaIdentity,
    BuildVideoPrompt,
    SubmitVideoGeneration,
}

impl AllowedTool {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "resolve_product_reference" => Some(Self::ResolveProductReference),
            "lock_naraya_identity" => Some(Self::LockNarayaIdentity),
            "build_video_prompt" => Some(Self::BuildVideoPrompt),
            "submit_video_generation" => Some(Self::SubmitVideoGeneration),
            _ => None,
        }
    }
}

/// Rencana terstruktur hasil AI Agent yang wajib divalidasi oleh Rust sebelum ke VideoProvider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentPlan {
    pub brief_summary: String,
    pub video_goal: String,
    pub video_prompt: String,
    pub approved_steps: Vec<AllowedTool>,
}

impl AgentPlan {
    pub fn validate(&self) -> Result<(), NarayaError> {
        if self.brief_summary.trim().is_empty() {
            return Err(NarayaError::Agent(
                "ringkasan brief dari AI Agent kosong".into(),
            ));
        }
        if self.video_prompt.trim().is_empty() {
            return Err(NarayaError::Agent(
                "video_prompt dari AI Agent tidak boleh kosong".into(),
            ));
        }
        if self.approved_steps.is_empty() {
            return Err(NarayaError::Agent(
                "rencana AI Agent tidak memiliki langkah yang diizinkan".into(),
            ));
        }
        Ok(())
    }
}

/// Memvalidasi nama tool dari keluaran LLM mentah agar hanya allowlist yang lolos.
pub fn validate_tool_names(raw_tools: &[&str]) -> Result<Vec<AllowedTool>, NarayaError> {
    let mut out = Vec::with_capacity(raw_tools.len());
    for t in raw_tools {
        let tool = AllowedTool::from_name(t).ok_or_else(|| {
            NarayaError::Agent(format!("tool tidak diizinkan oleh allowlist: {t}"))
        })?;
        out.push(tool);
    }
    Ok(out)
}

/// Adapter lokal untuk PoC Qwen3.5-4B (127.0.0.1 only). Mengembalikan error jujur bila server lokal belum aktif.
pub struct QwenLocalAgent {
    pub host_port: String,
    pub model_name: String,
}

impl Default for QwenLocalAgent {
    fn default() -> Self {
        Self {
            host_port: "127.0.0.1:11434".into(),
            model_name: "qwen3.5:4b".into(),
        }
    }
}

impl AgentOrchestrator for QwenLocalAgent {
    type Plan = AgentPlan;

    fn prepare(&self, brief: &Brief) -> Result<Self::Plan, NarayaError> {
        brief.validate()?;
        if std::net::TcpStream::connect(&self.host_port).is_err() {
            return Err(NarayaError::Agent(format!(
                "endpoint AI Agent lokal ({} / {}) belum aktif; jalankan PoC Qwen3.5-4B terlebih dahulu",
                self.model_name, self.host_port
            )));
        }
        // TODO (Fase B1 PoC): kirim structured JSON prompt ke endpoint lokal dan parse ke AgentPlan.
        Err(NarayaError::Agent(format!(
            "endpoint {} terdeteksi, tetapi integrasi inferensi {} belum diaktifkan (Fase B1)",
            self.host_port, self.model_name
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_rejects_shell_or_arbitrary_fs_tools() {
        assert!(validate_tool_names(&["resolve_product_reference", "build_video_prompt"]).is_ok());
        assert!(matches!(
            validate_tool_names(&["run_shell_command"]),
            Err(NarayaError::Agent(_))
        ));
        assert!(matches!(
            validate_tool_names(&["delete_all_files"]),
            Err(NarayaError::Agent(_))
        ));
    }

    #[test]
    fn agent_plan_rejects_empty_prompt_or_empty_steps() {
        let bad = AgentPlan {
            brief_summary: "promo parfum".into(),
            video_goal: "jualan".into(),
            video_prompt: "  ".into(),
            approved_steps: vec![AllowedTool::BuildVideoPrompt],
        };
        assert!(matches!(bad.validate(), Err(NarayaError::Agent(_))));

        let ok = AgentPlan {
            brief_summary: "promo parfum".into(),
            video_goal: "jualan".into(),
            video_prompt: "Naraya memegang botol parfum di studio terang".into(),
            approved_steps: vec![
                AllowedTool::LockNarayaIdentity,
                AllowedTool::BuildVideoPrompt,
            ],
        };
        assert!(ok.validate().is_ok());
    }
}
