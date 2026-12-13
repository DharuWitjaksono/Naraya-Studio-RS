//! naraya-storage: penyimpanan lokal untuk Projects, Generation History, dan Settings.
//! Menggunakan berkas teks terstruktur lokal (tanpa ketergantungan eksternal).

use naraya_core::{JobId, NarayaError};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSettings {
    pub output_dir: String,
    pub default_language: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            output_dir: "output".into(),
            default_language: "Indonesian".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationRecord {
    pub job_id: JobId,
    pub mode: String,
    pub prompt: String,
    pub status: String,
    pub locator: Option<String>,
    pub favorite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRecord {
    pub id: String,
    pub name: String,
    pub product_name: String,
}

/// Penyimpanan lokal berbasis direktori aplikasi.
pub struct LocalStore {
    root: PathBuf,
}

impl LocalStore {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, NarayaError> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(|e| {
            NarayaError::InvalidInput(format!("gagal membuat folder penyimpanan: {e}"))
        })?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn save_settings(&self, s: &AppSettings) -> Result<(), NarayaError> {
        let body = format!(
            "output_dir={}\ndefault_language={}\n",
            escape(&s.output_dir),
            escape(&s.default_language)
        );
        fs::write(self.root.join("settings.conf"), body)
            .map_err(|e| NarayaError::InvalidInput(format!("gagal menyimpan settings: {e}")))
    }

    pub fn load_settings(&self) -> AppSettings {
        let path = self.root.join("settings.conf");
        let Ok(raw) = fs::read_to_string(path) else {
            return AppSettings::default();
        };
        let mut s = AppSettings::default();
        for line in raw.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k {
                    "output_dir" => s.output_dir = unescape(v),
                    "default_language" => s.default_language = unescape(v),
                    _ => {}
                }
            }
        }
        s
    }

    pub fn save_history(&self, records: &[GenerationRecord]) -> Result<(), NarayaError> {
        let mut out = String::new();
        for r in records {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\n",
                r.job_id.0,
                escape(&r.mode),
                escape(&r.prompt),
                escape(&r.status),
                escape(r.locator.as_deref().unwrap_or("")),
                if r.favorite { "1" } else { "0" }
            ));
        }
        fs::write(self.root.join("history.tsv"), out)
            .map_err(|e| NarayaError::InvalidInput(format!("gagal menyimpan riwayat: {e}")))
    }

    pub fn load_history(&self) -> Vec<GenerationRecord> {
        let path = self.root.join("history.tsv");
        let Ok(raw) = fs::read_to_string(path) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for line in raw.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() == 6 {
                if let Ok(id) = cols[0].parse::<u64>() {
                    let loc = unescape(cols[4]);
                    out.push(GenerationRecord {
                        job_id: JobId(id),
                        mode: unescape(cols[1]),
                        prompt: unescape(cols[2]),
                        status: unescape(cols[3]),
                        locator: if loc.is_empty() { None } else { Some(loc) },
                        favorite: cols[5] == "1",
                    });
                }
            }
        }
        out
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_and_history_roundtrip() {
        let dir = std::env::temp_dir().join("naraya_storage_test");
        fs::remove_dir_all(&dir).ok();
        let store = LocalStore::new(&dir).unwrap();

        let settings = AppSettings {
            output_dir: "D:\\NarayaOut".into(),
            default_language: "Indonesian".into(),
        };
        store.save_settings(&settings).unwrap();
        assert_eq!(store.load_settings(), settings);

        let records = vec![GenerationRecord {
            job_id: JobId(1),
            mode: "AI Video".into(),
            prompt: "Naraya unboxing @Product_01".into(),
            status: "Failed(AiAgent)".into(),
            locator: None,
            favorite: true,
        }];
        store.save_history(&records).unwrap();
        assert_eq!(store.load_history(), records);

        fs::remove_dir_all(&dir).ok();
    }
}
