//! naraya-assets: pengelola aset lokal untuk Product multi-angle, Naraya Identity Lock,
//! dan validasi berkas referensi di disk.

use naraya_core::{
    AssetInput, AssetRef, NarayaAvatarRef, NarayaError, ProductAsset, ReferenceKind,
};
use std::collections::HashMap;
use std::path::Path;

const ALLOWED_IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp"];
const ALLOWED_VIDEO_EXTS: &[&str] = &["mp4", "mov", "webm"];

/// Pengelola aset lokal di memori/disk (implementasi `AssetInput`).
#[derive(Debug, Default)]
pub struct LocalAssetManager {
    products: HashMap<String, ProductAsset>,
    naraya: Option<NarayaAvatarRef>,
}

impl LocalAssetManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_naraya(&mut self, naraya: NarayaAvatarRef) -> Result<(), NarayaError> {
        naraya.validate()?;
        verify_file_with_exts(&naraya.face_ref, ALLOWED_IMAGE_EXTS)?;
        if let Some(body) = &naraya.body_outfit_ref {
            verify_file_with_exts(body, ALLOWED_IMAGE_EXTS)?;
        }
        self.naraya = Some(naraya);
        Ok(())
    }

    pub fn naraya(&self) -> Option<&NarayaAvatarRef> {
        self.naraya.as_ref()
    }

    pub fn upsert_product(&mut self, product: ProductAsset) -> Result<(), NarayaError> {
        product.validate()?;
        for p in &product.image_paths {
            verify_file_with_exts(p, ALLOWED_IMAGE_EXTS)?;
        }
        self.products.insert(product.id.clone(), product);
        Ok(())
    }

    pub fn remove_product(&mut self, id: &str) -> Option<ProductAsset> {
        self.products.remove(id)
    }

    pub fn get_product(&self, id: &str) -> Option<&ProductAsset> {
        self.products.get(id)
    }

    /// Mengekstrak mention `@Product_xx` dari instruksi dan memastikan aset produk ada.
    pub fn resolve_mentions(&self, instruction: &str) -> Result<Vec<&ProductAsset>, NarayaError> {
        let mut found = Vec::new();
        for token in instruction.split_whitespace() {
            let cleaned = token
                .trim_matches(|c: char| !c.is_alphanumeric() && c != '@' && c != '_' && c != '-');
            if let Some(id) = cleaned.strip_prefix('@') {
                if !id.is_empty() {
                    let prod = self
                        .products
                        .get(id)
                        .ok_or_else(|| NarayaError::MissingAsset(format!("@{id}")))?;
                    if !found.iter().any(|p: &&ProductAsset| p.id == prod.id) {
                        found.push(prod);
                    }
                }
            }
        }
        Ok(found)
    }
}

impl AssetInput for LocalAssetManager {
    fn resolve(&self, asset: &AssetRef) -> Result<(), NarayaError> {
        match asset.kind {
            ReferenceKind::ProductImage => {
                if let Some(prod) = self.products.get(&asset.id) {
                    for p in &prod.image_paths {
                        verify_file_with_exts(p, ALLOWED_IMAGE_EXTS)?;
                    }
                    Ok(())
                } else {
                    verify_file_with_exts(&asset.id, ALLOWED_IMAGE_EXTS)
                }
            }
            ReferenceKind::AvatarImage => {
                if let Some(n) = &self.naraya {
                    if n.identity_locked && n.face_ref == asset.id {
                        return verify_file_with_exts(&n.face_ref, ALLOWED_IMAGE_EXTS);
                    }
                }
                verify_file_with_exts(&asset.id, ALLOWED_IMAGE_EXTS)
            }
            ReferenceKind::ReferenceVideo => verify_file_with_exts(&asset.id, ALLOWED_VIDEO_EXTS),
        }
    }
}

pub fn verify_file_with_exts(path: &str, allowed_exts: &[&str]) -> Result<(), NarayaError> {
    let p = Path::new(path);
    let meta = std::fs::metadata(p).map_err(|_| NarayaError::MissingAsset(path.to_string()))?;
    if !meta.is_file() {
        return Err(NarayaError::MissingAsset(path.to_string()));
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if !allowed_exts.contains(&ext.as_str()) {
        return Err(NarayaError::InvalidInput(format!(
            "format file tidak didukung untuk {path}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_file(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(name);
        std::fs::write(&p, b"test-bytes").unwrap();
        p
    }

    #[test]
    fn product_multi_angle_upsert_replace_remove_and_mention_work() {
        let f1 = temp_file("naraya_prod_front.png");
        let f2 = temp_file("naraya_prod_side.jpg");

        let mut mgr = LocalAssetManager::new();
        let prod = ProductAsset {
            id: "Product_01".into(),
            name: "Botol Parfum".into(),
            description: "Parfum elegan".into(),
            image_paths: vec![f1.to_string_lossy().into(), f2.to_string_lossy().into()],
        };
        mgr.upsert_product(prod).unwrap();

        let mentioned = mgr
            .resolve_mentions("Naraya memperkenalkan @Product_01. Fokus pada kemasan.")
            .unwrap();
        assert_eq!(mentioned.len(), 1);
        assert_eq!(mentioned[0].id, "Product_01");
        assert!(mgr
            .resolve(&AssetRef {
                id: "Product_01".into(),
                kind: ReferenceKind::ProductImage,
            })
            .is_ok());

        assert!(mgr.remove_product("Product_01").is_some());
        assert!(matches!(
            mgr.resolve_mentions("Tampilkan @Product_01"),
            Err(NarayaError::MissingAsset(_))
        ));

        std::fs::remove_file(f1).ok();
        std::fs::remove_file(f2).ok();
    }

    #[test]
    fn naraya_requires_identity_lock_and_valid_file() {
        let face = temp_file("naraya_face_ref.png");
        let mut mgr = LocalAssetManager::new();

        let unlocked = NarayaAvatarRef {
            identity_locked: false,
            face_ref: face.to_string_lossy().into(),
            body_outfit_ref: None,
            pose_expression_note: None,
        };
        assert!(matches!(
            mgr.set_naraya(unlocked),
            Err(NarayaError::InvalidInput(_))
        ));

        let locked = NarayaAvatarRef {
            identity_locked: true,
            face_ref: face.to_string_lossy().into(),
            body_outfit_ref: None,
            pose_expression_note: Some("senyum natural".into()),
        };
        assert!(mgr.set_naraya(locked).is_ok());
        assert!(mgr.naraya().unwrap().identity_locked);

        std::fs::remove_file(face).ok();
    }
}
