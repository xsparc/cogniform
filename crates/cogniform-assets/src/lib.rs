#![doc = "Bounded content-addressed asset ingestion and upload-ready mesh values."]
#![forbid(unsafe_code)]

mod error;
mod glb;
mod scene;
mod store;
mod types;

pub use error::AssetError;
pub use scene::{AssetSceneBlueprint, AssetSceneNode};
pub use store::AssetStore;
pub use types::{
    ASSET_VERTEX_BYTES, AssetAdmission, AssetAlphaMode, AssetDiagnostic, AssetDiagnosticCode,
    AssetLimits, AssetMaterial, AssetMeshKey, AssetProcessOutcome, AssetRecord, AssetSampler,
    AssetSamplerFilter, AssetSamplerMinFilter, AssetSamplerWrap, AssetShadingModel, AssetState,
    AssetStoreConfig, AssetStoreEviction, AssetStoreStats, AssetTexture, AssetTextureTransform,
    AssetUploadJob, AssetVertex, UnsupportedAssetPolicy,
};

use cogniform_protocol::ContentHash;
use sha2::{Digest, Sha256};

/// Computes the canonical SHA-256 identity of exact source bytes.
#[must_use]
pub fn content_hash(bytes: &[u8]) -> ContentHash {
    ContentHash::from_bytes(Sha256::digest(bytes).into())
}
