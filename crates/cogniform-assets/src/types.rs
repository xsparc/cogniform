use core::num::{NonZeroU32, NonZeroU64};
use std::sync::Arc;

use cogniform_protocol::{ContentHash, FiniteF32, NonNegativeF32, UnitF32};

/// Fixed admission and decoded-output limits for one asset store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetLimits {
    /// Maximum exact GLB source bytes accepted for one asset.
    pub max_source_bytes: NonZeroU64,
    /// Maximum aggregate queued source bytes.
    pub max_pending_source_bytes: NonZeroU64,
    /// Maximum JSON chunk bytes in one GLB.
    pub max_json_bytes: NonZeroU64,
    /// Maximum BIN chunk bytes in one GLB.
    pub max_bin_bytes: NonZeroU64,
    /// Maximum retained records, including rejected assets.
    pub max_assets: NonZeroU32,
    /// Maximum unprocessed imports.
    pub max_pending_imports: NonZeroU32,
    /// Maximum meshes decoded from one GLB.
    pub max_meshes: NonZeroU32,
    /// Maximum buffer-view records parsed from one GLB.
    pub max_buffer_views: NonZeroU32,
    /// Maximum accessor records parsed from one GLB.
    pub max_accessors: NonZeroU32,
    /// Maximum material records parsed from one GLB.
    pub max_materials: NonZeroU32,
    /// Maximum scene records in one source, including unselected scenes.
    pub max_scenes: NonZeroU32,
    /// Maximum source node records, including unreachable nodes.
    pub max_scene_nodes: NonZeroU32,
    /// Maximum root-to-leaf node count in the complete source forest.
    pub max_scene_depth: NonZeroU32,
    /// Maximum UTF-8 bytes in a discarded scene or node name.
    pub max_scene_name_bytes: NonZeroU32,
    /// Maximum width or height accepted for one embedded texture image.
    pub max_texture_dimension_2d: NonZeroU32,
    /// Maximum pixel count accepted for one embedded texture image.
    pub max_texture_pixels: NonZeroU64,
    /// Maximum decoded RGBA8 bytes retained for one embedded texture.
    pub max_texture_decoded_bytes: NonZeroU64,
    /// Maximum temporary bytes the PNG decoder may allocate internally.
    pub max_texture_decoder_bytes: NonZeroU64,
    /// Maximum primitives accepted in one mesh.
    pub max_primitives_per_mesh: NonZeroU32,
    /// Maximum expanded triangle vertices in one mesh.
    pub max_vertices_per_mesh: NonZeroU32,
    /// Maximum source indices read for one mesh.
    pub max_indices_per_mesh: NonZeroU32,
    /// Maximum decoded upload bytes retained for one asset.
    pub max_asset_decoded_bytes: NonZeroU64,
    /// Maximum aggregate decoded CPU mesh bytes retained by the store.
    pub max_resident_cpu_bytes: NonZeroU64,
}

impl Default for AssetLimits {
    fn default() -> Self {
        Self {
            max_source_bytes: NonZeroU64::new(16 * 1_024 * 1_024).expect("constant is non-zero"),
            max_pending_source_bytes: NonZeroU64::new(32 * 1_024 * 1_024)
                .expect("constant is non-zero"),
            max_json_bytes: NonZeroU64::new(1_024 * 1_024).expect("constant is non-zero"),
            max_bin_bytes: NonZeroU64::new(16 * 1_024 * 1_024).expect("constant is non-zero"),
            max_assets: NonZeroU32::new(256).expect("constant is non-zero"),
            max_pending_imports: NonZeroU32::new(64).expect("constant is non-zero"),
            max_meshes: NonZeroU32::new(64).expect("constant is non-zero"),
            max_buffer_views: NonZeroU32::new(256).expect("constant is non-zero"),
            max_accessors: NonZeroU32::new(256).expect("constant is non-zero"),
            max_materials: NonZeroU32::new(256).expect("constant is non-zero"),
            max_scenes: NonZeroU32::new(16).expect("constant is non-zero"),
            max_scene_nodes: NonZeroU32::new(256).expect("constant is non-zero"),
            max_scene_depth: NonZeroU32::new(64).expect("constant is non-zero"),
            max_scene_name_bytes: NonZeroU32::new(256).expect("constant is non-zero"),
            max_texture_dimension_2d: NonZeroU32::new(2_048).expect("constant is non-zero"),
            max_texture_pixels: NonZeroU64::new(4_194_304).expect("constant is non-zero"),
            max_texture_decoded_bytes: NonZeroU64::new(16 * 1_024 * 1_024)
                .expect("constant is non-zero"),
            max_texture_decoder_bytes: NonZeroU64::new(4 * 1_024 * 1_024)
                .expect("constant is non-zero"),
            max_primitives_per_mesh: NonZeroU32::new(1).expect("constant is non-zero"),
            max_vertices_per_mesh: NonZeroU32::new(262_144).expect("constant is non-zero"),
            max_indices_per_mesh: NonZeroU32::new(786_432).expect("constant is non-zero"),
            max_asset_decoded_bytes: NonZeroU64::new(16 * 1_024 * 1_024)
                .expect("constant is non-zero"),
            max_resident_cpu_bytes: NonZeroU64::new(64 * 1_024 * 1_024)
                .expect("constant is non-zero"),
        }
    }
}

/// Policy used only for syntactically valid but unsupported GLB features.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UnsupportedAssetPolicy {
    /// Retain a rejected record and its structured diagnostic.
    #[default]
    Reject,
    /// Retain a conspicuous unit-cube proxy and the original diagnostic.
    ProxyCuboid,
}

/// Configuration for one bounded caller-driven asset store.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AssetStoreConfig {
    /// All source, collection, and retained-memory limits.
    pub limits: AssetLimits,
    /// Explicit behavior for supported fallback classifications.
    pub unsupported_policy: UnsupportedAssetPolicy,
}

/// Stable asset lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetState {
    /// Verified source bytes await caller-driven decoding.
    Queued,
    /// The strict GLB subset decoded successfully.
    Ready,
    /// An unsupported GLB produced the configured deterministic proxy.
    ProxyReady,
    /// Import failed and no decoded mesh is available.
    Rejected,
}

/// Stable classification for one asset import diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AssetDiagnosticCode {
    /// GLB framing, version, or chunk order is invalid.
    InvalidGlb,
    /// The declared GLB or chunk length does not match available bytes.
    InvalidLength,
    /// JSON is malformed or outside the strict schema subset.
    InvalidJson,
    /// One or more glTF extensions were declared.
    UnsupportedExtension,
    /// A valid glTF feature is outside the approved subset.
    UnsupportedFeature,
    /// A buffer, view, accessor, or index references bytes outside its bounds.
    InvalidBufferRange,
    /// An accessor encoding is outside the approved vertex/index subset.
    UnsupportedAccessor,
    /// A mesh primitive is not triangle-list geometry.
    UnsupportedPrimitiveMode,
    /// A decoded position is non-finite.
    NonFiniteVertex,
    /// A decoded normal is non-finite, zero-length, or inconsistent with its positions.
    InvalidNormal,
    /// A decoded or generated tangent is non-finite, zero-length, has invalid handedness, or is inconsistent.
    InvalidTangent,
    /// A decoded texture coordinate is non-finite, malformed, missing, or inconsistent with its positions.
    InvalidTexcoord,
    /// A decoded vertex color has an invalid accessor, value, set sequence, or source count.
    InvalidColor,
    /// Embedded image bytes are malformed, truncated, or inconsistent with their PNG header.
    InvalidImage,
    /// A decoded index is outside its position accessor.
    InvalidIndex,
    /// A configured collection or fixed importer-work limit was exceeded.
    CollectionLimitExceeded,
    /// A configured source, chunk, decoded-asset, or CPU-residency byte limit was exceeded.
    ByteLimitExceeded,
}

impl AssetDiagnosticCode {
    pub(crate) const fn permits_proxy(self) -> bool {
        matches!(
            self,
            Self::UnsupportedExtension
                | Self::UnsupportedFeature
                | Self::UnsupportedAccessor
                | Self::UnsupportedPrimitiveMode
        )
    }
}

/// Bounded diagnostic that never retains parser input or an unbounded error string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetDiagnostic {
    /// Stable diagnostic classification.
    pub code: AssetDiagnosticCode,
    /// Static schema/import location.
    pub location: &'static str,
    /// Optional zero-based collection index.
    pub index: Option<u32>,
}

impl AssetDiagnostic {
    pub(crate) const fn new(
        code: AssetDiagnosticCode,
        location: &'static str,
        index: Option<u32>,
    ) -> Self {
        Self {
            code,
            location,
            index,
        }
    }
}

/// Exact decoded and GPU bytes in one interleaved asset vertex.
pub const ASSET_VERTEX_BYTES: u64 = 72;

/// One decoded position, unit normal, tangent, two texture-coordinate sets, and color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssetVertex {
    /// XYZ position in mesh-local units.
    pub position: [FiniteF32; 3],
    /// Normalized XYZ normal in mesh-local units.
    pub normal: [FiniteF32; 3],
    /// Normalized source or generated tangent XYZ and exact handedness in `w`.
    pub tangent: [FiniteF32; 4],
    /// Primary glTF texture coordinates retained without unit clamping.
    pub texcoord_0: [FiniteF32; 2],
    /// Linear primary glTF vertex color, clamped to the unit interval.
    pub color_0: [UnitF32; 4],
    /// Secondary glTF texture coordinates retained without unit clamping.
    ///
    /// This field is appended after the accepted 64-byte vertex prefix. It is
    /// zero when `TEXCOORD_1` is omitted or for built-in and proxy geometry.
    pub texcoord_1: [FiniteF32; 2],
}

/// Stable key for one mesh inside immutable source bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetMeshKey {
    /// Source content identity.
    pub content_hash: ContentHash,
    /// Zero-based mesh selection.
    pub mesh_index: u32,
}

/// Deterministic alpha coverage retained from one imported glTF material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AssetAlphaMode {
    /// Ignore imported factor and texture alpha for coverage.
    Opaque,
    /// Discard fragments whose multiplied imported alpha is below the cutoff.
    Mask,
}

/// Bounded shading model retained from one imported glTF material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AssetShadingModel {
    /// Use the supported metallic-roughness material and direct-light response.
    MetallicRoughness,
    /// Use only the material's base color and base-color texture.
    Unlit,
}

/// Effective nearest-or-linear filtering retained for one imported sampler axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AssetSamplerFilter {
    /// Select the nearest texel.
    Nearest,
    /// Linearly interpolate adjacent texels.
    Linear,
}

/// Exact core glTF minification mode retained from one imported sampler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AssetSamplerMinFilter {
    /// Select the nearest texel from the source image.
    Nearest,
    /// Linearly interpolate adjacent source-image texels.
    Linear,
    /// Authored nearest-mipmap-nearest, using the specified one-mip nearest fallback.
    NearestMipmapNearest,
    /// Authored linear-mipmap-nearest, using the specified one-mip linear fallback.
    LinearMipmapNearest,
    /// Authored nearest-mipmap-linear, using the specified one-mip nearest fallback.
    NearestMipmapLinear,
    /// Authored linear-mipmap-linear, using the specified one-mip linear fallback.
    LinearMipmapLinear,
}

impl AssetSamplerMinFilter {
    /// Returns the deterministic filter applied to Cogniform's one retained mip.
    #[must_use]
    pub const fn effective_filter(self) -> AssetSamplerFilter {
        match self {
            Self::Nearest | Self::NearestMipmapNearest | Self::NearestMipmapLinear => {
                AssetSamplerFilter::Nearest
            }
            Self::Linear | Self::LinearMipmapNearest | Self::LinearMipmapLinear => {
                AssetSamplerFilter::Linear
            }
        }
    }
}

/// Core glTF wrapping retained for one imported sampler axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AssetSamplerWrap {
    /// Clamp coordinates to the closest edge texel.
    ClampToEdge,
    /// Repeat while reversing every odd coordinate interval.
    MirroredRepeat,
    /// Repeat the texture for every integer coordinate interval.
    Repeat,
}

/// Immutable bounded core glTF sampling policy for one texture role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetSampler {
    mag_filter: AssetSamplerFilter,
    min_filter: AssetSamplerMinFilter,
    wrap_s: AssetSamplerWrap,
    wrap_t: AssetSamplerWrap,
}

impl AssetSampler {
    /// Compatibility policy for an omitted glTF sampler: linear filtering and repeat wrapping.
    pub const LINEAR_REPEAT: Self = Self {
        mag_filter: AssetSamplerFilter::Linear,
        min_filter: AssetSamplerMinFilter::Linear,
        wrap_s: AssetSamplerWrap::Repeat,
        wrap_t: AssetSamplerWrap::Repeat,
    };

    pub(crate) const fn new(
        mag_filter: AssetSamplerFilter,
        min_filter: AssetSamplerMinFilter,
        wrap_s: AssetSamplerWrap,
        wrap_t: AssetSamplerWrap,
    ) -> Self {
        Self {
            mag_filter,
            min_filter,
            wrap_s,
            wrap_t,
        }
    }

    /// Returns the authored magnification filter, or Cogniform's linear default.
    #[must_use]
    pub const fn mag_filter(self) -> AssetSamplerFilter {
        self.mag_filter
    }

    /// Returns the exact authored minification mode, or Cogniform's linear default.
    #[must_use]
    pub const fn min_filter(self) -> AssetSamplerMinFilter {
        self.min_filter
    }

    /// Returns the effective one-mip minification filter.
    #[must_use]
    pub const fn effective_min_filter(self) -> AssetSamplerFilter {
        self.min_filter.effective_filter()
    }

    /// Returns wrapping along the glTF S (texture U) axis.
    #[must_use]
    pub const fn wrap_s(self) -> AssetSamplerWrap {
        self.wrap_s
    }

    /// Returns wrapping along the glTF T (texture V) axis.
    #[must_use]
    pub const fn wrap_t(self) -> AssetSamplerWrap {
        self.wrap_t
    }
}

impl Default for AssetSampler {
    fn default() -> Self {
        Self::LINEAR_REPEAT
    }
}

/// Immutable affine UV transform retained for one imported texture role.
///
/// The two rows encode the Khronos `translation * rotation * scale` transform
/// as `[u, v, 1, padding]` dot products. Keeping the rows precomputed avoids
/// per-frame trigonometry while preserving one fixed renderer uniform layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssetTextureTransform {
    affine_rows: [[f32; 4]; 2],
}

impl AssetTextureTransform {
    /// Identity transform used by omitted extensions and inactive texture roles.
    pub const IDENTITY: Self = Self {
        affine_rows: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]],
    };

    pub(crate) fn new(offset: [FiniteF32; 2], rotation: FiniteF32, scale: [FiniteF32; 2]) -> Self {
        let (sin, cos) = rotation.get().sin_cos();
        let scale = scale.map(FiniteF32::get);
        let offset = offset.map(FiniteF32::get);
        Self {
            affine_rows: [
                [cos * scale[0], -sin * scale[1], offset[0], 0.0],
                [sin * scale[0], cos * scale[1], offset[1], 0.0],
            ],
        }
    }

    /// Returns the two padded affine rows consumed by the renderer.
    #[must_use]
    pub const fn affine_rows(self) -> [[f32; 4]; 2] {
        self.affine_rows
    }

    pub(crate) fn transform(self, coordinate: [f32; 2]) -> Option<[f32; 2]> {
        let transform_row = |row: [f32; 4]| {
            let u = row[0] * coordinate[0];
            let v = row[1] * coordinate[1];
            let value = (u + v) + row[2];
            (u.is_finite() && v.is_finite() && value.is_finite()).then_some(value)
        };
        Some([
            transform_row(self.affine_rows[0])?,
            transform_row(self.affine_rows[1])?,
        ])
    }
}

impl Default for AssetTextureTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// Immutable bounded material values imported with one mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssetMaterial {
    base_color: [UnitF32; 4],
    metallic: UnitF32,
    roughness: UnitF32,
    emissive: [f32; 3],
    emissive_strength: f32,
    ior: f32,
    dielectric_f0: f32,
    specular_factor: f32,
    specular_color_factor: [f32; 3],
    clearcoat_factor: f32,
    clearcoat_roughness_factor: f32,
    sheen_color_factor: [f32; 3],
    sheen_roughness_factor: f32,
    anisotropy_present: bool,
    anisotropy_strength: f32,
    anisotropy_rotation: f32,
    anisotropy_rotation_cos_sin: [f32; 2],
    texture_roles: u16,
    texture_coordinate_sets: u16,
    texture_samplers: [AssetSampler; 12],
    texture_transforms: [AssetTextureTransform; 12],
    normal_scale: f32,
    clearcoat_normal_scale: f32,
    alpha_mode: AssetAlphaMode,
    alpha_cutoff: f32,
    double_sided: bool,
    shading_model: AssetShadingModel,
}

impl AssetMaterial {
    const BASE_COLOR_TEXTURE: u16 = 1 << 0;
    const EMISSIVE_TEXTURE: u16 = 1 << 1;
    const METALLIC_ROUGHNESS_TEXTURE: u16 = 1 << 2;
    const NORMAL_TEXTURE: u16 = 1 << 3;
    const SPECULAR_TEXTURE: u16 = 1 << 4;
    const SPECULAR_COLOR_TEXTURE: u16 = 1 << 5;
    const CLEARCOAT_TEXTURE: u16 = 1 << 6;
    const CLEARCOAT_ROUGHNESS_TEXTURE: u16 = 1 << 7;
    const CLEARCOAT_NORMAL_TEXTURE: u16 = 1 << 8;
    const SHEEN_COLOR_TEXTURE: u16 = 1 << 9;
    const SHEEN_ROUGHNESS_TEXTURE: u16 = 1 << 10;
    const ANISOTROPY_TEXTURE: u16 = 1 << 11;
    const BASE_COLOR_SAMPLER: usize = 0;
    const EMISSIVE_SAMPLER: usize = 1;
    const METALLIC_ROUGHNESS_SAMPLER: usize = 2;
    const NORMAL_SAMPLER: usize = 3;
    const SPECULAR_SAMPLER: usize = 4;
    const SPECULAR_COLOR_SAMPLER: usize = 5;
    const CLEARCOAT_SAMPLER: usize = 6;
    const CLEARCOAT_ROUGHNESS_SAMPLER: usize = 7;
    const CLEARCOAT_NORMAL_SAMPLER: usize = 8;
    const SHEEN_COLOR_SAMPLER: usize = 9;
    const SHEEN_ROUGHNESS_SAMPLER: usize = 10;
    const ANISOTROPY_SAMPLER: usize = 11;

    /// Creates one validated linear metallic-roughness material with zero emission.
    #[must_use]
    pub const fn new(base_color: [UnitF32; 4], metallic: UnitF32, roughness: UnitF32) -> Self {
        Self {
            base_color,
            metallic,
            roughness,
            emissive: [0.0; 3],
            emissive_strength: 1.0,
            ior: 1.5,
            dielectric_f0: 0.04,
            specular_factor: 1.0,
            specular_color_factor: [1.0; 3],
            clearcoat_factor: 0.0,
            clearcoat_roughness_factor: 0.0,
            sheen_color_factor: [0.0; 3],
            sheen_roughness_factor: 0.0,
            anisotropy_present: false,
            anisotropy_strength: 0.0,
            anisotropy_rotation: 0.0,
            anisotropy_rotation_cos_sin: [1.0, 0.0],
            texture_roles: 0,
            texture_coordinate_sets: 0,
            texture_samplers: [AssetSampler::LINEAR_REPEAT; 12],
            texture_transforms: [AssetTextureTransform::IDENTITY; 12],
            normal_scale: 1.0,
            clearcoat_normal_scale: 1.0,
            alpha_mode: AssetAlphaMode::Opaque,
            alpha_cutoff: 0.5,
            double_sided: false,
            shading_model: AssetShadingModel::MetallicRoughness,
        }
    }

    pub(crate) const fn with_base_color_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::BASE_COLOR_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::BASE_COLOR_TEXTURE;
        self.texture_samplers[Self::BASE_COLOR_SAMPLER] = sampler;
        self.texture_transforms[Self::BASE_COLOR_SAMPLER] = transform;
        self
    }

    pub(crate) const fn with_metallic_roughness_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::METALLIC_ROUGHNESS_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::METALLIC_ROUGHNESS_TEXTURE;
        self.texture_samplers[Self::METALLIC_ROUGHNESS_SAMPLER] = sampler;
        self.texture_transforms[Self::METALLIC_ROUGHNESS_SAMPLER] = transform;
        self
    }

    pub(crate) const fn with_emissive_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::EMISSIVE_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::EMISSIVE_TEXTURE;
        self.texture_samplers[Self::EMISSIVE_SAMPLER] = sampler;
        self.texture_transforms[Self::EMISSIVE_SAMPLER] = transform;
        self
    }

    pub(crate) fn with_emissive(mut self, emissive: [UnitF32; 3]) -> Self {
        self.emissive = emissive.map(UnitF32::get);
        self
    }

    pub(crate) const fn with_emissive_strength(mut self, strength: NonNegativeF32) -> Self {
        self.emissive_strength = strength.get();
        self
    }

    pub(crate) const fn with_ior(mut self, ior: FiniteF32, dielectric_f0: UnitF32) -> Self {
        self.ior = ior.get();
        self.dielectric_f0 = dielectric_f0.get();
        self
    }

    pub(crate) const fn with_specular(
        mut self,
        factor: UnitF32,
        color_factor: [NonNegativeF32; 3],
    ) -> Self {
        self.specular_factor = factor.get();
        self.specular_color_factor = [
            color_factor[0].get(),
            color_factor[1].get(),
            color_factor[2].get(),
        ];
        self
    }

    pub(crate) const fn with_clearcoat(
        mut self,
        factor: UnitF32,
        roughness_factor: UnitF32,
    ) -> Self {
        self.clearcoat_factor = factor.get();
        self.clearcoat_roughness_factor = roughness_factor.get();
        self
    }

    pub(crate) const fn with_sheen(
        mut self,
        color_factor: [UnitF32; 3],
        roughness_factor: UnitF32,
    ) -> Self {
        self.sheen_color_factor = [
            color_factor[0].get(),
            color_factor[1].get(),
            color_factor[2].get(),
        ];
        self.sheen_roughness_factor = roughness_factor.get();
        self
    }

    pub(crate) fn with_anisotropy(
        mut self,
        present: bool,
        strength: UnitF32,
        rotation: FiniteF32,
    ) -> Self {
        let (sin, cos) = rotation.get().sin_cos();
        debug_assert!(sin.is_finite() && cos.is_finite());
        self.anisotropy_present = present;
        self.anisotropy_strength = strength.get();
        self.anisotropy_rotation = rotation.get();
        self.anisotropy_rotation_cos_sin = [cos, sin];
        self
    }

    pub(crate) const fn with_specular_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::SPECULAR_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::SPECULAR_TEXTURE;
        self.texture_samplers[Self::SPECULAR_SAMPLER] = sampler;
        self.texture_transforms[Self::SPECULAR_SAMPLER] = transform;
        self
    }

    pub(crate) const fn with_specular_color_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::SPECULAR_COLOR_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::SPECULAR_COLOR_TEXTURE;
        self.texture_samplers[Self::SPECULAR_COLOR_SAMPLER] = sampler;
        self.texture_transforms[Self::SPECULAR_COLOR_SAMPLER] = transform;
        self
    }

    pub(crate) fn with_normal_texture(
        mut self,
        scale: FiniteF32,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::NORMAL_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::NORMAL_TEXTURE;
        self.texture_samplers[Self::NORMAL_SAMPLER] = sampler;
        self.texture_transforms[Self::NORMAL_SAMPLER] = transform;
        self.normal_scale = scale.get();
        self
    }

    pub(crate) const fn with_clearcoat_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::CLEARCOAT_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::CLEARCOAT_TEXTURE;
        self.texture_samplers[Self::CLEARCOAT_SAMPLER] = sampler;
        self.texture_transforms[Self::CLEARCOAT_SAMPLER] = transform;
        self
    }

    pub(crate) const fn with_clearcoat_roughness_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::CLEARCOAT_ROUGHNESS_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::CLEARCOAT_ROUGHNESS_TEXTURE;
        self.texture_samplers[Self::CLEARCOAT_ROUGHNESS_SAMPLER] = sampler;
        self.texture_transforms[Self::CLEARCOAT_ROUGHNESS_SAMPLER] = transform;
        self
    }

    pub(crate) const fn with_clearcoat_normal_texture(
        mut self,
        scale: FiniteF32,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::CLEARCOAT_NORMAL_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::CLEARCOAT_NORMAL_TEXTURE;
        self.texture_samplers[Self::CLEARCOAT_NORMAL_SAMPLER] = sampler;
        self.texture_transforms[Self::CLEARCOAT_NORMAL_SAMPLER] = transform;
        self.clearcoat_normal_scale = scale.get();
        self
    }

    pub(crate) const fn with_sheen_color_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::SHEEN_COLOR_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::SHEEN_COLOR_TEXTURE;
        self.texture_samplers[Self::SHEEN_COLOR_SAMPLER] = sampler;
        self.texture_transforms[Self::SHEEN_COLOR_SAMPLER] = transform;
        self
    }

    pub(crate) const fn with_sheen_roughness_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::SHEEN_ROUGHNESS_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::SHEEN_ROUGHNESS_TEXTURE;
        self.texture_samplers[Self::SHEEN_ROUGHNESS_SAMPLER] = sampler;
        self.texture_transforms[Self::SHEEN_ROUGHNESS_SAMPLER] = transform;
        self
    }

    pub(crate) const fn with_anisotropy_texture(
        mut self,
        sampler: AssetSampler,
        transform: AssetTextureTransform,
        texture_coordinate_set: u8,
    ) -> Self {
        debug_assert!(texture_coordinate_set <= 1);
        self.texture_roles |= Self::ANISOTROPY_TEXTURE;
        self.texture_coordinate_sets |=
            u16::from_le_bytes([texture_coordinate_set, 0]) * Self::ANISOTROPY_TEXTURE;
        self.texture_samplers[Self::ANISOTROPY_SAMPLER] = sampler;
        self.texture_transforms[Self::ANISOTROPY_SAMPLER] = transform;
        self
    }

    pub(crate) fn with_alpha_mask(mut self, cutoff: FiniteF32) -> Self {
        self.alpha_mode = AssetAlphaMode::Mask;
        self.alpha_cutoff = cutoff.get();
        self
    }

    pub(crate) const fn with_double_sided(mut self) -> Self {
        self.double_sided = true;
        self
    }

    pub(crate) const fn with_unlit(mut self) -> Self {
        self.shading_model = AssetShadingModel::Unlit;
        self
    }

    /// Returns the imported linear base color.
    #[must_use]
    pub const fn base_color(self) -> [UnitF32; 4] {
        self.base_color
    }

    /// Returns the imported metallic factor.
    #[must_use]
    pub const fn metallic(self) -> UnitF32 {
        self.metallic
    }

    /// Returns the imported perceptual roughness factor.
    #[must_use]
    pub const fn roughness(self) -> UnitF32 {
        self.roughness
    }

    /// Returns the imported linear emissive RGB multiplier.
    #[must_use]
    pub const fn emissive(self) -> [f32; 3] {
        self.emissive
    }

    /// Returns the finite non-negative multiplier for imported emission.
    #[must_use]
    pub const fn emissive_strength(self) -> f32 {
        self.emissive_strength
    }

    /// Returns the finite authored index of refraction, or the glTF default.
    #[must_use]
    pub const fn ior(self) -> f32 {
        self.ior
    }

    /// Returns the finite unit dielectric reflectance derived from the IOR.
    #[must_use]
    pub const fn dielectric_f0(self) -> f32 {
        self.dielectric_f0
    }

    /// Returns the finite unit dielectric specular-strength multiplier.
    #[must_use]
    pub const fn specular_factor(self) -> f32 {
        self.specular_factor
    }

    /// Returns the finite non-negative dielectric specular-color multiplier.
    #[must_use]
    pub const fn specular_color_factor(self) -> [f32; 3] {
        self.specular_color_factor
    }

    /// Returns the finite unit clearcoat-layer intensity.
    #[must_use]
    pub const fn clearcoat_factor(self) -> f32 {
        self.clearcoat_factor
    }

    /// Returns the finite unit clearcoat-layer roughness.
    #[must_use]
    pub const fn clearcoat_roughness_factor(self) -> f32 {
        self.clearcoat_roughness_factor
    }

    /// Returns the finite unit linear sheen color multiplier.
    #[must_use]
    pub const fn sheen_color_factor(self) -> [f32; 3] {
        self.sheen_color_factor
    }

    /// Returns the finite unit sheen perceptual roughness.
    #[must_use]
    pub const fn sheen_roughness_factor(self) -> f32 {
        self.sheen_roughness_factor
    }

    /// Returns whether the ratified anisotropy extension is selected.
    #[must_use]
    pub const fn has_anisotropy(self) -> bool {
        self.anisotropy_present
    }

    /// Returns the finite unit anisotropy strength.
    #[must_use]
    pub const fn anisotropy_strength(self) -> f32 {
        self.anisotropy_strength
    }

    /// Returns the finite authored anisotropy rotation in radians.
    #[must_use]
    pub const fn anisotropy_rotation(self) -> f32 {
        self.anisotropy_rotation
    }

    /// Returns the precomputed cosine and sine of the anisotropy rotation.
    #[must_use]
    pub const fn anisotropy_rotation_cos_sin(self) -> [f32; 2] {
        self.anisotropy_rotation_cos_sin
    }

    /// Returns whether this material samples the asset's shared base-color texture.
    #[must_use]
    pub const fn has_base_color_texture(self) -> bool {
        self.texture_roles & Self::BASE_COLOR_TEXTURE != 0
    }

    /// Returns whether this material samples the asset's shared emissive texture.
    #[must_use]
    pub const fn has_emissive_texture(self) -> bool {
        self.texture_roles & Self::EMISSIVE_TEXTURE != 0
    }

    /// Returns whether this material samples the asset's shared linear
    /// metallic-roughness texture.
    #[must_use]
    pub const fn has_metallic_roughness_texture(self) -> bool {
        self.texture_roles & Self::METALLIC_ROUGHNESS_TEXTURE != 0
    }

    /// Returns whether this material samples the asset's shared tangent-space normal texture.
    #[must_use]
    pub const fn has_normal_texture(self) -> bool {
        self.texture_roles & Self::NORMAL_TEXTURE != 0
    }

    /// Returns whether this material samples the linear specular-strength texture.
    #[must_use]
    pub const fn has_specular_texture(self) -> bool {
        self.texture_roles & Self::SPECULAR_TEXTURE != 0
    }

    /// Returns whether this material samples the sRGB specular-color texture.
    #[must_use]
    pub const fn has_specular_color_texture(self) -> bool {
        self.texture_roles & Self::SPECULAR_COLOR_TEXTURE != 0
    }

    /// Returns whether this material samples the linear clearcoat-intensity texture.
    #[must_use]
    pub const fn has_clearcoat_texture(self) -> bool {
        self.texture_roles & Self::CLEARCOAT_TEXTURE != 0
    }

    /// Returns whether this material samples the linear clearcoat-roughness texture.
    #[must_use]
    pub const fn has_clearcoat_roughness_texture(self) -> bool {
        self.texture_roles & Self::CLEARCOAT_ROUGHNESS_TEXTURE != 0
    }

    /// Returns whether this material samples the tangent-space clearcoat normal texture.
    #[must_use]
    pub const fn has_clearcoat_normal_texture(self) -> bool {
        self.texture_roles & Self::CLEARCOAT_NORMAL_TEXTURE != 0
    }

    /// Returns whether this material samples the sRGB sheen-color texture.
    #[must_use]
    pub const fn has_sheen_color_texture(self) -> bool {
        self.texture_roles & Self::SHEEN_COLOR_TEXTURE != 0
    }

    /// Returns whether this material samples the linear sheen-roughness texture.
    #[must_use]
    pub const fn has_sheen_roughness_texture(self) -> bool {
        self.texture_roles & Self::SHEEN_ROUGHNESS_TEXTURE != 0
    }

    /// Returns whether this material samples the linear anisotropy texture.
    #[must_use]
    pub const fn has_anisotropy_texture(self) -> bool {
        self.texture_roles & Self::ANISOTROPY_TEXTURE != 0
    }

    const fn texture_coordinate_set(self, role: u16) -> Option<u32> {
        if self.texture_roles & role == 0 {
            None
        } else if self.texture_coordinate_sets & role == 0 {
            Some(0)
        } else {
            Some(1)
        }
    }

    /// Returns the effective base-color texture-coordinate set when that role is present.
    #[must_use]
    pub const fn base_color_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::BASE_COLOR_TEXTURE)
    }

    /// Returns the effective emissive texture-coordinate set when that role is present.
    #[must_use]
    pub const fn emissive_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::EMISSIVE_TEXTURE)
    }

    /// Returns the effective metallic-roughness texture-coordinate set when that role is present.
    #[must_use]
    pub const fn metallic_roughness_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::METALLIC_ROUGHNESS_TEXTURE)
    }

    /// Returns the effective normal-map texture-coordinate set when that role is present.
    #[must_use]
    pub const fn normal_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::NORMAL_TEXTURE)
    }

    /// Returns the effective specular-strength texture-coordinate set when present.
    #[must_use]
    pub const fn specular_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::SPECULAR_TEXTURE)
    }

    /// Returns the effective specular-color texture-coordinate set when present.
    #[must_use]
    pub const fn specular_color_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::SPECULAR_COLOR_TEXTURE)
    }

    /// Returns the effective clearcoat-intensity texture-coordinate set when present.
    #[must_use]
    pub const fn clearcoat_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::CLEARCOAT_TEXTURE)
    }

    /// Returns the effective clearcoat-roughness texture-coordinate set when present.
    #[must_use]
    pub const fn clearcoat_roughness_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::CLEARCOAT_ROUGHNESS_TEXTURE)
    }

    /// Returns the effective clearcoat-normal texture-coordinate set when present.
    #[must_use]
    pub const fn clearcoat_normal_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::CLEARCOAT_NORMAL_TEXTURE)
    }

    /// Returns the effective sheen-color texture-coordinate set when present.
    #[must_use]
    pub const fn sheen_color_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::SHEEN_COLOR_TEXTURE)
    }

    /// Returns the effective sheen-roughness texture-coordinate set when present.
    #[must_use]
    pub const fn sheen_roughness_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::SHEEN_ROUGHNESS_TEXTURE)
    }

    /// Returns the effective anisotropy texture-coordinate set when present.
    #[must_use]
    pub const fn anisotropy_texture_coordinate_set(self) -> Option<u32> {
        self.texture_coordinate_set(Self::ANISOTROPY_TEXTURE)
    }

    /// Returns the retained base-color sampler when that role is present.
    #[must_use]
    pub const fn base_color_sampler(self) -> Option<AssetSampler> {
        if self.has_base_color_texture() {
            Some(self.texture_samplers[Self::BASE_COLOR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained emissive sampler when that role is present.
    #[must_use]
    pub const fn emissive_sampler(self) -> Option<AssetSampler> {
        if self.has_emissive_texture() {
            Some(self.texture_samplers[Self::EMISSIVE_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained metallic-roughness sampler when that role is present.
    #[must_use]
    pub const fn metallic_roughness_sampler(self) -> Option<AssetSampler> {
        if self.has_metallic_roughness_texture() {
            Some(self.texture_samplers[Self::METALLIC_ROUGHNESS_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained normal sampler when that role is present.
    #[must_use]
    pub const fn normal_sampler(self) -> Option<AssetSampler> {
        if self.has_normal_texture() {
            Some(self.texture_samplers[Self::NORMAL_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained specular-strength sampler when that role is present.
    #[must_use]
    pub const fn specular_sampler(self) -> Option<AssetSampler> {
        if self.has_specular_texture() {
            Some(self.texture_samplers[Self::SPECULAR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained specular-color sampler when that role is present.
    #[must_use]
    pub const fn specular_color_sampler(self) -> Option<AssetSampler> {
        if self.has_specular_color_texture() {
            Some(self.texture_samplers[Self::SPECULAR_COLOR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained clearcoat-intensity sampler when present.
    #[must_use]
    pub const fn clearcoat_sampler(self) -> Option<AssetSampler> {
        if self.has_clearcoat_texture() {
            Some(self.texture_samplers[Self::CLEARCOAT_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained clearcoat-roughness sampler when present.
    #[must_use]
    pub const fn clearcoat_roughness_sampler(self) -> Option<AssetSampler> {
        if self.has_clearcoat_roughness_texture() {
            Some(self.texture_samplers[Self::CLEARCOAT_ROUGHNESS_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained clearcoat-normal sampler when present.
    #[must_use]
    pub const fn clearcoat_normal_sampler(self) -> Option<AssetSampler> {
        if self.has_clearcoat_normal_texture() {
            Some(self.texture_samplers[Self::CLEARCOAT_NORMAL_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained sheen-color sampler when present.
    #[must_use]
    pub const fn sheen_color_sampler(self) -> Option<AssetSampler> {
        if self.has_sheen_color_texture() {
            Some(self.texture_samplers[Self::SHEEN_COLOR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained sheen-roughness sampler when present.
    #[must_use]
    pub const fn sheen_roughness_sampler(self) -> Option<AssetSampler> {
        if self.has_sheen_roughness_texture() {
            Some(self.texture_samplers[Self::SHEEN_ROUGHNESS_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained anisotropy sampler when present.
    #[must_use]
    pub const fn anisotropy_sampler(self) -> Option<AssetSampler> {
        if self.has_anisotropy_texture() {
            Some(self.texture_samplers[Self::ANISOTROPY_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained base-color UV transform when that role is present.
    #[must_use]
    pub const fn base_color_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_base_color_texture() {
            Some(self.texture_transforms[Self::BASE_COLOR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained emissive UV transform when that role is present.
    #[must_use]
    pub const fn emissive_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_emissive_texture() {
            Some(self.texture_transforms[Self::EMISSIVE_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained metallic-roughness UV transform when that role is present.
    #[must_use]
    pub const fn metallic_roughness_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_metallic_roughness_texture() {
            Some(self.texture_transforms[Self::METALLIC_ROUGHNESS_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained normal-map UV transform when that role is present.
    #[must_use]
    pub const fn normal_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_normal_texture() {
            Some(self.texture_transforms[Self::NORMAL_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained specular-strength UV transform when present.
    #[must_use]
    pub const fn specular_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_specular_texture() {
            Some(self.texture_transforms[Self::SPECULAR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained specular-color UV transform when present.
    #[must_use]
    pub const fn specular_color_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_specular_color_texture() {
            Some(self.texture_transforms[Self::SPECULAR_COLOR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained clearcoat-intensity UV transform when present.
    #[must_use]
    pub const fn clearcoat_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_clearcoat_texture() {
            Some(self.texture_transforms[Self::CLEARCOAT_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained clearcoat-roughness UV transform when present.
    #[must_use]
    pub const fn clearcoat_roughness_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_clearcoat_roughness_texture() {
            Some(self.texture_transforms[Self::CLEARCOAT_ROUGHNESS_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained clearcoat-normal UV transform when present.
    #[must_use]
    pub const fn clearcoat_normal_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_clearcoat_normal_texture() {
            Some(self.texture_transforms[Self::CLEARCOAT_NORMAL_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained sheen-color UV transform when present.
    #[must_use]
    pub const fn sheen_color_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_sheen_color_texture() {
            Some(self.texture_transforms[Self::SHEEN_COLOR_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained sheen-roughness UV transform when present.
    #[must_use]
    pub const fn sheen_roughness_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_sheen_roughness_texture() {
            Some(self.texture_transforms[Self::SHEEN_ROUGHNESS_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the retained anisotropy UV transform when present.
    #[must_use]
    pub const fn anisotropy_texture_transform(self) -> Option<AssetTextureTransform> {
        if self.has_anisotropy_texture() {
            Some(self.texture_transforms[Self::ANISOTROPY_SAMPLER])
        } else {
            None
        }
    }

    /// Returns the finite glTF normal-texture XY scale.
    #[must_use]
    pub const fn normal_scale(self) -> f32 {
        self.normal_scale
    }

    /// Returns the finite glTF clearcoat-normal XY scale.
    #[must_use]
    pub const fn clearcoat_normal_scale(self) -> f32 {
        self.clearcoat_normal_scale
    }

    /// Returns the imported deterministic alpha-coverage mode.
    #[must_use]
    pub const fn alpha_mode(self) -> AssetAlphaMode {
        self.alpha_mode
    }

    /// Returns the finite non-negative cutoff for imported mask coverage.
    #[must_use]
    pub const fn alpha_cutoff(self) -> Option<f32> {
        match self.alpha_mode {
            AssetAlphaMode::Opaque => None,
            AssetAlphaMode::Mask => Some(self.alpha_cutoff),
        }
    }

    /// Returns whether the imported material renders and lights both faces.
    #[must_use]
    pub const fn double_sided(self) -> bool {
        self.double_sided
    }

    /// Returns the imported bounded shading model.
    #[must_use]
    pub const fn shading_model(self) -> AssetShadingModel {
        self.shading_model
    }
}

/// One immutable decoded image in tightly packed RGBA8 rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetTexture {
    width: NonZeroU32,
    height: NonZeroU32,
    rgba8: Arc<[u8]>,
}

impl AssetTexture {
    pub(crate) fn new(width: NonZeroU32, height: NonZeroU32, rgba8: Arc<[u8]>) -> Self {
        Self {
            width,
            height,
            rgba8,
        }
    }

    /// Returns the image width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width.get()
    }

    /// Returns the image height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height.get()
    }

    /// Returns tightly packed top-to-bottom RGBA8 texels.
    #[must_use]
    pub fn rgba8(&self) -> &[u8] {
        &self.rgba8
    }

    /// Returns the exact retained and upload texel bytes.
    #[must_use]
    pub fn byte_len(&self) -> u64 {
        u64::try_from(self.rgba8.len()).unwrap_or(u64::MAX)
    }
}

/// Immutable upload-ready expanded triangle mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct AssetUploadJob {
    key: AssetMeshKey,
    vertices: Arc<[AssetVertex]>,
    material: AssetMaterial,
    base_color_texture: Option<AssetTexture>,
    emissive_texture: Option<AssetTexture>,
    metallic_roughness_texture: Option<AssetTexture>,
    normal_texture: Option<AssetTexture>,
    specular_texture: Option<AssetTexture>,
    specular_color_texture: Option<AssetTexture>,
    clearcoat_texture: Option<AssetTexture>,
    clearcoat_roughness_texture: Option<AssetTexture>,
    clearcoat_normal_texture: Option<AssetTexture>,
    sheen_color_texture: Option<AssetTexture>,
    sheen_roughness_texture: Option<AssetTexture>,
    anisotropy_texture: Option<AssetTexture>,
}

impl AssetUploadJob {
    pub(crate) fn new(
        key: AssetMeshKey,
        vertices: Arc<[AssetVertex]>,
        material: &AssetMaterial,
        textures: [Option<AssetTexture>; 12],
    ) -> Self {
        let [
            base_color_texture,
            emissive_texture,
            metallic_roughness_texture,
            normal_texture,
            specular_texture,
            specular_color_texture,
            clearcoat_texture,
            clearcoat_roughness_texture,
            clearcoat_normal_texture,
            sheen_color_texture,
            sheen_roughness_texture,
            anisotropy_texture,
        ] = textures;
        Self {
            key,
            vertices,
            material: *material,
            base_color_texture,
            emissive_texture,
            metallic_roughness_texture,
            normal_texture,
            specular_texture,
            specular_color_texture,
            clearcoat_texture,
            clearcoat_roughness_texture,
            clearcoat_normal_texture,
            sheen_color_texture,
            sheen_roughness_texture,
            anisotropy_texture,
        }
    }

    /// Returns the immutable mesh identity.
    #[must_use]
    pub const fn key(&self) -> AssetMeshKey {
        self.key
    }

    /// Returns finite expanded triangle vertices.
    #[must_use]
    pub fn vertices(&self) -> &[AssetVertex] {
        &self.vertices
    }

    /// Returns the imported linear base color.
    #[must_use]
    pub const fn base_color(&self) -> [UnitF32; 4] {
        self.material.base_color()
    }

    /// Returns the complete immutable imported material.
    #[must_use]
    pub const fn material(&self) -> AssetMaterial {
        self.material
    }

    /// Returns the immutable shared texture when this mesh's material references it.
    #[must_use]
    pub const fn base_color_texture(&self) -> Option<&AssetTexture> {
        self.base_color_texture.as_ref()
    }

    /// Returns the immutable shared emissive texture when this mesh's material references it.
    #[must_use]
    pub const fn emissive_texture(&self) -> Option<&AssetTexture> {
        self.emissive_texture.as_ref()
    }

    /// Returns the immutable shared linear metallic-roughness texture when
    /// this mesh's material references it.
    #[must_use]
    pub const fn metallic_roughness_texture(&self) -> Option<&AssetTexture> {
        self.metallic_roughness_texture.as_ref()
    }

    /// Returns the immutable shared normal texture when this mesh's material references it.
    #[must_use]
    pub const fn normal_texture(&self) -> Option<&AssetTexture> {
        self.normal_texture.as_ref()
    }

    /// Returns the immutable shared linear specular-strength texture when referenced.
    #[must_use]
    pub const fn specular_texture(&self) -> Option<&AssetTexture> {
        self.specular_texture.as_ref()
    }

    /// Returns the immutable shared sRGB specular-color texture when referenced.
    #[must_use]
    pub const fn specular_color_texture(&self) -> Option<&AssetTexture> {
        self.specular_color_texture.as_ref()
    }

    /// Returns the immutable shared linear clearcoat-intensity texture when referenced.
    #[must_use]
    pub const fn clearcoat_texture(&self) -> Option<&AssetTexture> {
        self.clearcoat_texture.as_ref()
    }

    /// Returns the immutable shared linear clearcoat-roughness texture when referenced.
    #[must_use]
    pub const fn clearcoat_roughness_texture(&self) -> Option<&AssetTexture> {
        self.clearcoat_roughness_texture.as_ref()
    }

    /// Returns the immutable shared clearcoat-normal texture when referenced.
    #[must_use]
    pub const fn clearcoat_normal_texture(&self) -> Option<&AssetTexture> {
        self.clearcoat_normal_texture.as_ref()
    }

    /// Returns the immutable shared sRGB sheen-color texture when referenced.
    #[must_use]
    pub const fn sheen_color_texture(&self) -> Option<&AssetTexture> {
        self.sheen_color_texture.as_ref()
    }

    /// Returns the immutable shared linear sheen-roughness texture when referenced.
    #[must_use]
    pub const fn sheen_roughness_texture(&self) -> Option<&AssetTexture> {
        self.sheen_roughness_texture.as_ref()
    }

    /// Returns the immutable shared linear anisotropy texture when referenced.
    #[must_use]
    pub const fn anisotropy_texture(&self) -> Option<&AssetTexture> {
        self.anisotropy_texture.as_ref()
    }

    /// Returns exact GPU vertex bytes required by this interleaved mesh.
    #[must_use]
    pub fn byte_len(&self) -> u64 {
        u64::try_from(self.vertices.len())
            .unwrap_or(u64::MAX)
            .saturating_mul(ASSET_VERTEX_BYTES)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DecodedMesh {
    pub(crate) vertices: Arc<[AssetVertex]>,
    pub(crate) material: AssetMaterial,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DecodedAsset {
    pub(crate) scene: Option<crate::AssetSceneBlueprint>,
    pub(crate) meshes: Vec<DecodedMesh>,
    pub(crate) base_color_texture: Option<AssetTexture>,
    pub(crate) emissive_texture: Option<AssetTexture>,
    pub(crate) metallic_roughness_texture: Option<AssetTexture>,
    pub(crate) normal_texture: Option<AssetTexture>,
    pub(crate) specular_texture: Option<AssetTexture>,
    pub(crate) specular_color_texture: Option<AssetTexture>,
    pub(crate) clearcoat_texture: Option<AssetTexture>,
    pub(crate) clearcoat_roughness_texture: Option<AssetTexture>,
    pub(crate) clearcoat_normal_texture: Option<AssetTexture>,
    pub(crate) sheen_color_texture: Option<AssetTexture>,
    pub(crate) sheen_roughness_texture: Option<AssetTexture>,
    pub(crate) anisotropy_texture: Option<AssetTexture>,
    pub(crate) byte_len: u64,
}

impl DecodedAsset {
    pub(crate) fn texture_count(&self) -> u32 {
        u32::from(self.base_color_texture.is_some())
            + u32::from(self.emissive_texture.is_some())
            + u32::from(self.metallic_roughness_texture.is_some())
            + u32::from(self.normal_texture.is_some())
            + u32::from(self.specular_texture.is_some())
            + u32::from(self.specular_color_texture.is_some())
            + u32::from(self.clearcoat_texture.is_some())
            + u32::from(self.clearcoat_roughness_texture.is_some())
            + u32::from(self.clearcoat_normal_texture.is_some())
            + u32::from(self.sheen_color_texture.is_some())
            + u32::from(self.sheen_roughness_texture.is_some())
            + u32::from(self.anisotropy_texture.is_some())
    }
}

/// Immediate result of verified source admission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetAdmission {
    /// New verified source bytes were queued.
    Queued {
        /// Verified immutable content identity.
        content_hash: ContentHash,
    },
    /// This content hash already has a retained immutable record.
    AlreadyKnown {
        /// Existing immutable content identity.
        content_hash: ContentHash,
        /// Current retained lifecycle state.
        state: AssetState,
    },
}

/// Result of processing at most one queued import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetProcessOutcome {
    /// Processed source content identity.
    pub content_hash: ContentHash,
    /// Resulting retained lifecycle state.
    pub state: AssetState,
    /// Available decoded mesh count, or zero on rejection.
    pub mesh_count: u32,
}

/// Read-only retained asset record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRecord {
    /// Immutable source content identity.
    pub content_hash: ContentHash,
    /// Current lifecycle state.
    pub state: AssetState,
    /// Exact admitted source byte count.
    pub source_bytes: u64,
    /// Decoded CPU mesh bytes retained for upload.
    pub decoded_bytes: u64,
    /// Available mesh count.
    pub mesh_count: u32,
    /// Bounded import diagnostics; currently zero or one.
    pub diagnostics: Vec<AssetDiagnostic>,
}

/// Aggregate bounded store occupancy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetStoreStats {
    /// Total retained records.
    pub records: u32,
    /// Imports awaiting explicit processing.
    pub pending_imports: u32,
    /// Monotonic elapsed microseconds for the oldest pending import.
    pub oldest_pending_import_age_micros: Option<u64>,
    /// Exact source bytes retained by pending imports.
    pub pending_source_bytes: u64,
    /// Decoded CPU mesh bytes retained by ready/proxy records.
    pub resident_cpu_bytes: u64,
}

/// Exact asset-store resources released for one content hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetStoreEviction {
    /// Immutable content identity selected for eviction.
    pub content_hash: ContentHash,
    /// Lifecycle state removed from the store, or `None` when already absent.
    pub previous_state: Option<AssetState>,
    /// Queued import records removed; currently zero or one.
    pub removed_pending_imports: u32,
    /// Exact queued source bytes released.
    pub released_pending_source_bytes: u64,
    /// Exact decoded CPU bytes released.
    pub released_resident_cpu_bytes: u64,
    /// Decoded mesh records released.
    pub removed_meshes: u32,
    /// Role-separated decoded textures released; currently zero to nine.
    pub removed_textures: u32,
}

impl AssetStoreEviction {
    /// Returns whether the selected hash had no retained CPU-side state.
    #[must_use]
    pub const fn is_already_absent(self) -> bool {
        self.previous_state.is_none()
    }
}
