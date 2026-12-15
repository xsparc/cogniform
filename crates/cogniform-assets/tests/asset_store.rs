//! Fail-closed content-addressed GLB store contracts.

use core::num::{NonZeroU32, NonZeroU64};

use cogniform_assets::{
    ASSET_VERTEX_BYTES, AssetAlphaMode, AssetDiagnosticCode, AssetError, AssetMaterial,
    AssetMeshKey, AssetSampler, AssetSamplerFilter, AssetSamplerMinFilter, AssetSamplerWrap,
    AssetShadingModel, AssetState, AssetStore, AssetStoreConfig, AssetTextureTransform,
    AssetUploadJob, UnsupportedAssetPolicy, content_hash,
};
use cogniform_protocol::FiniteF32;

fn fixture() -> Vec<u8> {
    decode_hex(include_str!("../../../tests/assets/triangle.glb.hex"))
}

fn decode_hex(value: &str) -> Vec<u8> {
    let encoded = value.trim().as_bytes();
    assert_eq!(encoded.len() % 2, 0);
    encoded
        .chunks_exact(2)
        .map(|pair| {
            let pair = core::str::from_utf8(pair).expect("fixture is ASCII");
            u8::from_str_radix(pair, 16).expect("fixture is hexadecimal")
        })
        .collect()
}

fn glb_with_json(json: &str, binary: &[u8]) -> Vec<u8> {
    let mut json = json.as_bytes().to_vec();
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut binary = binary.to_vec();
    binary.resize(binary.len().next_multiple_of(4), 0);
    let length = 12 + 8 + json.len() + 8 + binary.len();
    let mut output = Vec::with_capacity(length);
    output.extend_from_slice(b"glTF");
    output.extend_from_slice(&2_u32.to_le_bytes());
    output.extend_from_slice(&u32::try_from(length).unwrap().to_le_bytes());
    output.extend_from_slice(&u32::try_from(json.len()).unwrap().to_le_bytes());
    output.extend_from_slice(&0x4e4f_534a_u32.to_le_bytes());
    output.extend_from_slice(&json);
    output.extend_from_slice(&u32::try_from(binary.len()).unwrap().to_le_bytes());
    output.extend_from_slice(&0x004e_4942_u32.to_le_bytes());
    output.extend_from_slice(&binary);
    output
}

fn triangle_binary() -> Vec<u8> {
    let mut binary = Vec::with_capacity(36);
    for vertex in [
        [-0.75_f32, -0.75, 0.0],
        [0.75, -0.75, 0.0],
        [0.0, 0.75, 0.0],
    ] {
        for value in vertex {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    binary
}

fn triangle_glb_with_material(pbr_fields: &str) -> Vec<u8> {
    triangle_glb_with_material_fields(&format!(r#""pbrMetallicRoughness":{{{pbr_fields}}}"#))
}

fn triangle_glb_with_material_fields(material_fields: &str) -> Vec<u8> {
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":36}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}}],"materials":[{{{material_fields}}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"material":0,"mode":4}}]}}]}}"#
    );
    glb_with_json(&json, &triangle_binary())
}

fn triangle_glb_without_material() -> Vec<u8> {
    let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"mode":4}]}]}"#;
    glb_with_json(json, &triangle_binary())
}

fn triangle_glb_with_extension_materials(
    root_extension_fields: &str,
    materials: &str,
    selected_material: u32,
) -> Vec<u8> {
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},{root_extension_fields}"buffers":[{{"byteLength":36}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}}],"materials":{materials},"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"material":{selected_material},"mode":4}}]}}]}}"#,
    );
    glb_with_json(&json, &triangle_binary())
}

fn tangent_triangle_glb_with_extension_materials(
    root_extension_fields: &str,
    materials: &str,
    selected_material: u32,
    include_normals: bool,
    include_tangents: bool,
) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let mut attributes = vec![r#""POSITION":0"#];
    if include_normals {
        attributes.push(r#""NORMAL":1"#);
    }
    if include_tangents {
        attributes.push(r#""TANGENT":2"#);
    }
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},{root_extension_fields}"buffers":[{{"byteLength":120}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}}],"materials":{materials},"meshes":[{{"primitives":[{{"attributes":{{{attributes}}},"material":{selected_material},"mode":4}}]}}]}}"#,
        attributes = attributes.join(","),
    );
    glb_with_json(&json, &binary)
}

fn anisotropy_textured_triangle_glb(
    png: &[u8],
    anisotropy_fields: &str,
    texture_fields: &str,
    root_fields: &str,
    include_texcoords: bool,
    include_tangents: bool,
) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let image_offset = binary.len();
    binary.extend_from_slice(png);
    let tangent_attribute = if include_tangents {
        r#","TANGENT":2"#
    } else {
        ""
    };
    let texcoord_attribute = if include_texcoords {
        r#","TEXCOORD_0":3"#
    } else {
        ""
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}}{root_fields},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{{"buffer":0,"byteOffset":{image_offset},"byteLength":{image_length}}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"normalTexture":{{"index":0}},"extensions":{{"KHR_materials_anisotropy":{{{anisotropy_fields}}}}}}}],"textures":[{{{texture_fields}}}],"images":[{{"bufferView":4,"mimeType":"image/png"}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1{tangent_attribute}{texcoord_attribute}}},"material":0,"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        image_length = png.len(),
    );
    glb_with_json(&json, &binary)
}

fn dual_anisotropy_textured_triangle_glb(
    normal_png: &[u8],
    anisotropy_png: &[u8],
    shared_image: bool,
) -> Vec<u8> {
    let mut binary = Vec::new();
    for position in [
        [-0.75_f32, -0.75, 0.0],
        [0.75, -0.75, 0.0],
        [0.0, 0.75, 0.0],
    ] {
        for value in position {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.5_f32, 0.5]; 3] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let normal_offset = binary.len();
    binary.extend_from_slice(normal_png);
    let (image_views, images, anisotropy_source) = if shared_image {
        (
            format!(
                r#"{{"buffer":0,"byteOffset":{normal_offset},"byteLength":{}}}"#,
                normal_png.len()
            ),
            r#"{"bufferView":4,"mimeType":"image/png"}"#.to_owned(),
            0,
        )
    } else {
        let anisotropy_offset = binary.len();
        binary.extend_from_slice(anisotropy_png);
        (
            format!(
                r#"{{"buffer":0,"byteOffset":{normal_offset},"byteLength":{}}},{{"buffer":0,"byteOffset":{anisotropy_offset},"byteLength":{}}}"#,
                normal_png.len(),
                anisotropy_png.len()
            ),
            r#"{"bufferView":4,"mimeType":"image/png"},{"bufferView":5,"mimeType":"image/png"}"#
                .to_owned(),
            1,
        )
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"extensionsUsed":["KHR_materials_anisotropy"],"buffers":[{{"byteLength":{}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{image_views}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"normalTexture":{{"index":0}},"extensions":{{"KHR_materials_anisotropy":{{"anisotropyStrength":0.75,"anisotropyTexture":{{"index":1}}}}}}}}],"textures":[{{"source":0}},{{"source":{anisotropy_source}}}],"images":[{images}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TANGENT":2,"TEXCOORD_0":3}},"material":0,"mode":4}}]}}]}}"#,
        binary.len(),
    );
    glb_with_json(&json, &binary)
}

fn encode_png(
    width: u32,
    height: u32,
    color: png::ColorType,
    depth: png::BitDepth,
    pixels: &[u8],
) -> Vec<u8> {
    let mut png_bytes = Vec::new();
    {
        let mut png_encoder = png::Encoder::new(&mut png_bytes, width, height);
        png_encoder.set_color(color);
        png_encoder.set_depth(depth);
        let mut writer = png_encoder.write_header().unwrap();
        writer.write_image_data(pixels).unwrap();
    }
    png_bytes
}

fn textured_triangle_glb(
    png: &[u8],
    pbr_fields: &str,
    texture_items: &str,
    image_items: &str,
    root_fields: &str,
    include_texcoords: bool,
) -> Vec<u8> {
    material_textured_triangle_glb(
        png,
        &format!(r#""pbrMetallicRoughness":{{{pbr_fields}}}"#),
        texture_items,
        image_items,
        root_fields,
        include_texcoords,
    )
}

fn material_textured_triangle_glb(
    png: &[u8],
    material_fields: &str,
    texture_items: &str,
    image_items: &str,
    root_fields: &str,
    include_texcoords: bool,
) -> Vec<u8> {
    material_list_textured_triangle_glb(
        png,
        &format!(r"[{{{material_fields}}}]"),
        0,
        texture_items,
        image_items,
        root_fields,
        include_texcoords,
    )
}

fn material_list_textured_triangle_glb(
    png: &[u8],
    materials: &str,
    selected_material: u32,
    texture_items: &str,
    image_items: &str,
    root_fields: &str,
    include_texcoords: bool,
) -> Vec<u8> {
    let mut binary = triangle_binary();
    for texcoord in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let image_offset = binary.len();
    binary.extend_from_slice(png);
    let attributes = if include_texcoords {
        r#""POSITION":0,"TEXCOORD_0":1"#
    } else {
        r#""POSITION":0"#
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":24}},{{"buffer":0,"byteOffset":{image_offset},"byteLength":{image_length}}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":{materials},"textures":[{texture_items}],"images":[{image_items}]{root_fields},"meshes":[{{"primitives":[{{"attributes":{{{attributes}}},"material":{selected_material},"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        image_length = png.len(),
    );
    glb_with_json(&json, &binary)
}

fn secondary_texcoord_four_role_glb(
    texcoord_0: [[f32; 2]; 3],
    texcoord_1: &[[f32; 2]],
    texcoord_1_count: u32,
    include_primary: bool,
    include_secondary: bool,
    include_tangents: bool,
) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let tangent_offset = binary.len();
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let texcoord_0_offset = binary.len();
    for texcoord in texcoord_0 {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let texcoord_1_offset = binary.len();
    for texcoord in texcoord_1 {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let image_offset = binary.len();
    binary.extend_from_slice(&png);

    let mut views = vec![
        r#"{"buffer":0,"byteOffset":0,"byteLength":36}"#.to_owned(),
        r#"{"buffer":0,"byteOffset":36,"byteLength":36}"#.to_owned(),
    ];
    let mut accessors = vec![
        r#"{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}"#.to_owned(),
        r#"{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}"#.to_owned(),
    ];
    let mut attributes = vec![r#""POSITION":0"#.to_owned(), r#""NORMAL":1"#.to_owned()];
    if include_tangents {
        let index = views.len();
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{tangent_offset},"byteLength":48}}"#
        ));
        accessors.push(format!(
            r#"{{"bufferView":{index},"componentType":5126,"count":3,"type":"VEC4"}}"#
        ));
        attributes.push(format!(r#""TANGENT":{}"#, accessors.len() - 1));
    }
    let primary_view = views.len();
    views.push(format!(
        r#"{{"buffer":0,"byteOffset":{texcoord_0_offset},"byteLength":24}}"#
    ));
    accessors.push(format!(
        r#"{{"bufferView":{primary_view},"componentType":5126,"count":3,"type":"VEC2"}}"#
    ));
    let primary_accessor = accessors.len() - 1;
    let secondary_view = views.len();
    views.push(format!(
        r#"{{"buffer":0,"byteOffset":{texcoord_1_offset},"byteLength":{}}}"#,
        texcoord_1.len() * 8
    ));
    accessors.push(format!(
        r#"{{"bufferView":{secondary_view},"componentType":5126,"count":{texcoord_1_count},"type":"VEC2"}}"#
    ));
    let secondary_accessor = accessors.len() - 1;
    if include_primary {
        attributes.push(format!(r#""TEXCOORD_0":{primary_accessor}"#));
    }
    if include_secondary {
        attributes.push(format!(r#""TEXCOORD_1":{secondary_accessor}"#));
    }
    let image_view = views.len();
    views.push(format!(
        r#"{{"buffer":0,"byteOffset":{image_offset},"byteLength":{}}}"#,
        png.len()
    ));
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"extensionsUsed":["KHR_texture_transform"],"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}],"materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0,"texCoord":1}},"metallicRoughnessTexture":{{"index":1,"texCoord":2,"extensions":{{"KHR_texture_transform":{{"texCoord":1,"offset":[0.25,0.0]}}}}}}}},"normalTexture":{{"index":2,"texCoord":0,"extensions":{{"KHR_texture_transform":{{"texCoord":1,"scale":[2.0,1.0]}}}}}},"emissiveTexture":{{"index":3,"texCoord":1,"extensions":{{"KHR_texture_transform":{{"texCoord":0,"offset":[0.0,0.5]}}}}}}}}],"textures":[{{"source":0}},{{"source":0}},{{"source":0}},{{"source":0}}],"images":[{{"bufferView":{image_view},"mimeType":"image/png"}}],"meshes":[{{"primitives":[{{"attributes":{{{}}},"material":0,"mode":4}}]}}]}}"#,
        binary.len(),
        views.join(","),
        accessors.join(","),
        attributes.join(","),
    );
    glb_with_json(&json, &binary)
}

fn rgba_texture_glb(pixels: &[[u8; 4]], width: u32, height: u32) -> Vec<u8> {
    let rgba = pixels.iter().flatten().copied().collect::<Vec<_>>();
    let png = encode_png(
        width,
        height,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &rgba,
    );
    textured_triangle_glb(
        &png,
        r#""baseColorFactor":[0.5,0.25,1.0,0.75],"baseColorTexture":{"index":0}"#,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        "",
        true,
    )
}

fn emissive_texture_glb(png: &[u8], emissive_texture: &str, include_texcoords: bool) -> Vec<u8> {
    material_textured_triangle_glb(
        png,
        &format!(
            r#""pbrMetallicRoughness":{{"baseColorFactor":[0.2,0.1,0.05,0.4]}},"emissiveFactor":[0.25,0.5,0.75],"emissiveTexture":{emissive_texture}"#
        ),
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        "",
        include_texcoords,
    )
}

#[derive(Clone, Copy)]
struct NormalTexturedFixture<'a> {
    positions: [[f32; 3]; 3],
    tangents: [[f32; 4]; 3],
    texcoords: [[f32; 2]; 3],
    tangent_count: u32,
    tangent_kind: &'a str,
    tangent_normalized: bool,
    include_normals: bool,
    include_tangents: bool,
    texcoord_attribute: &'a str,
    normal_texture_fields: &'a str,
    root_fields: &'a str,
}

impl Default for NormalTexturedFixture<'_> {
    fn default() -> Self {
        Self {
            positions: [[-0.75, -0.75, 0.0], [0.75, -0.75, 0.0], [0.0, 0.75, 0.0]],
            tangents: [[1.0, 0.0, 0.0, 1.0]; 3],
            texcoords: [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            tangent_count: 3,
            tangent_kind: "VEC4",
            tangent_normalized: false,
            include_normals: true,
            include_tangents: true,
            texcoord_attribute: r#""TEXCOORD_0":3"#,
            normal_texture_fields: r#""index":0"#,
            root_fields: "",
        }
    }
}

#[derive(Clone, Copy)]
struct ClearcoatNormalFixture<'a> {
    texcoord_0: [[f32; 2]; 3],
    texcoord_1: [[f32; 2]; 3],
    include_base_normal: bool,
    include_tangents: bool,
    base_texture_fields: &'a str,
    clearcoat_texture_fields: &'a str,
    root_fields: &'a str,
}

impl Default for ClearcoatNormalFixture<'_> {
    fn default() -> Self {
        Self {
            texcoord_0: [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            texcoord_1: [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75]],
            include_base_normal: true,
            include_tangents: false,
            base_texture_fields: r#""index":0,"texCoord":0"#,
            clearcoat_texture_fields: r#""index":1,"texCoord":0"#,
            root_fields: r#","extensionsUsed":["KHR_materials_clearcoat"]"#,
        }
    }
}

fn clearcoat_normal_textured_triangle_glb(fixture: ClearcoatNormalFixture<'_>) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let tangent_offset = binary.len();
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let texcoord_0_offset = binary.len();
    for texcoord in fixture.texcoord_0 {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let texcoord_1_offset = binary.len();
    for texcoord in fixture.texcoord_1 {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let image_offset = binary.len();
    binary.extend_from_slice(&png);

    let tangent_attribute = if fixture.include_tangents {
        r#", "TANGENT":2"#
    } else {
        ""
    };
    let base_normal = if fixture.include_base_normal {
        format!(r#""normalTexture":{{{}}},"#, fixture.base_texture_fields)
    } else {
        String::new()
    };
    let textures = if fixture.include_base_normal {
        r#"{"source":0},{"source":0}"#
    } else {
        r#"{"source":0}"#
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}}{root_fields},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":{tangent_offset},"byteLength":48}},{{"buffer":0,"byteOffset":{texcoord_0_offset},"byteLength":24}},{{"buffer":0,"byteOffset":{texcoord_1_offset},"byteLength":24}},{{"buffer":0,"byteOffset":{image_offset},"byteLength":{image_length}}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}},{{"bufferView":4,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{{base_normal}"extensions":{{"KHR_materials_clearcoat":{{"clearcoatFactor":1.0,"clearcoatNormalTexture":{{{clearcoat_texture_fields}}}}}}}}}],"textures":[{textures}],"images":[{{"bufferView":5,"mimeType":"image/png"}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1{tangent_attribute},"TEXCOORD_0":3,"TEXCOORD_1":4}},"material":0,"mode":4}}]}}]}}"#,
        root_fields = fixture.root_fields,
        binary_length = binary.len(),
        image_length = png.len(),
        clearcoat_texture_fields = fixture.clearcoat_texture_fields,
        textures = textures,
    );
    glb_with_json(&json, &binary)
}

fn normal_textured_triangle_glb(png: &[u8], fixture: NormalTexturedFixture<'_>) -> Vec<u8> {
    let NormalTexturedFixture {
        positions,
        tangents,
        texcoords,
        tangent_count,
        tangent_kind,
        tangent_normalized,
        include_normals,
        include_tangents,
        texcoord_attribute,
        normal_texture_fields,
        root_fields,
    } = fixture;
    let mut binary = Vec::with_capacity(144 + png.len());
    for position in positions {
        for value in position {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in tangents {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in texcoords {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let image_offset = binary.len();
    binary.extend_from_slice(png);
    let mut attributes = vec![r#""POSITION":0"#];
    if include_normals {
        attributes.push(r#""NORMAL":1"#);
    }
    if include_tangents {
        attributes.push(r#""TANGENT":2"#);
    }
    if !texcoord_attribute.is_empty() {
        attributes.push(texcoord_attribute);
    }
    let attributes = attributes.join(",");
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}}{root_fields},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{{"buffer":0,"byteOffset":{image_offset},"byteLength":{image_length}}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":{tangent_count},"type":"{tangent_kind}","normalized":{tangent_normalized}}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"normalTexture":{{{normal_texture_fields}}}}}],"textures":[{{"source":0}}],"images":[{{"bufferView":4,"mimeType":"image/png"}}],"meshes":[{{"primitives":[{{"attributes":{{{attributes}}},"material":0,"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        image_length = png.len(),
    );
    glb_with_json(&json, &binary)
}

fn generated_normal_textured_glb(
    png: &[u8],
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    texcoords: &[[f32; 2]],
    indices: Option<&[u32]>,
) -> Vec<u8> {
    generated_normal_textured_glb_with_transform(
        png, positions, normals, texcoords, indices, "", "",
    )
}

fn generated_normal_textured_glb_with_transform(
    png: &[u8],
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    texcoords: &[[f32; 2]],
    indices: Option<&[u32]>,
    root_fields: &str,
    normal_texture_extension: &str,
) -> Vec<u8> {
    assert_eq!(positions.len(), normals.len());
    assert_eq!(positions.len(), texcoords.len());
    let mut binary = Vec::new();
    for position in positions {
        for value in position {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let normal_offset = binary.len();
    for normal in normals {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let texcoord_offset = binary.len();
    for texcoord in texcoords {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let index_offset = binary.len();
    if let Some(indices) = indices {
        for index in indices {
            binary.extend_from_slice(&index.to_le_bytes());
        }
    }
    let image_offset = binary.len();
    binary.extend_from_slice(png);

    let position_bytes = positions.len() * 12;
    let normal_bytes = normals.len() * 12;
    let texcoord_bytes = texcoords.len() * 8;
    let mut views = vec![
        format!(r#"{{"buffer":0,"byteOffset":0,"byteLength":{position_bytes}}}"#),
        format!(r#"{{"buffer":0,"byteOffset":{normal_offset},"byteLength":{normal_bytes}}}"#),
        format!(r#"{{"buffer":0,"byteOffset":{texcoord_offset},"byteLength":{texcoord_bytes}}}"#),
    ];
    let indices_field = if let Some(indices) = indices {
        let index_bytes = indices.len() * 4;
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{index_offset},"byteLength":{index_bytes}}}"#
        ));
        r#","indices":3"#
    } else {
        ""
    };
    let image_view = views.len();
    views.push(format!(
        r#"{{"buffer":0,"byteOffset":{image_offset},"byteLength":{}}}"#,
        png.len()
    ));
    let count = positions.len();
    let mut accessors = vec![
        format!(r#"{{"bufferView":0,"componentType":5126,"count":{count},"type":"VEC3"}}"#),
        format!(r#"{{"bufferView":1,"componentType":5126,"count":{count},"type":"VEC3"}}"#),
        format!(r#"{{"bufferView":2,"componentType":5126,"count":{count},"type":"VEC2"}}"#),
    ];
    if let Some(indices) = indices {
        let index_count = indices.len();
        accessors.push(format!(
            r#"{{"bufferView":3,"componentType":5125,"count":{index_count},"type":"SCALAR"}}"#
        ));
    }
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}}{root_fields},"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}],"materials":[{{"normalTexture":{{"index":0{normal_texture_extension}}}}}],"textures":[{{"source":0}}],"images":[{{"bufferView":{image_view},"mimeType":"image/png"}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2}}{indices_field},"material":0,"mode":4}}]}}]}}"#,
        binary.len(),
        views.join(","),
        accessors.join(","),
    );
    glb_with_json(&json, &binary)
}

fn dual_textured_triangle_glb(base_png: &[u8], normal_png: &[u8], shared_image: bool) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let base_offset = binary.len();
    binary.extend_from_slice(base_png);
    let normal_offset = binary.len();
    if !shared_image {
        binary.extend_from_slice(normal_png);
    }
    let (images, normal_source, image_views) = if shared_image {
        (
            r#"{"bufferView":4,"mimeType":"image/png"}"#.to_owned(),
            0,
            String::new(),
        )
    } else {
        (
            r#"{"bufferView":4,"mimeType":"image/png"},{"bufferView":5,"mimeType":"image/png"}"#
                .to_owned(),
            1,
            format!(
                r#",{{"buffer":0,"byteOffset":{normal_offset},"byteLength":{}}}"#,
                normal_png.len()
            ),
        )
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{{"buffer":0,"byteOffset":{base_offset},"byteLength":{base_length}}}{image_views}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}},"normalTexture":{{"index":1,"scale":0.5}}}}],"textures":[{{"source":0}},{{"source":{normal_source}}}],"images":[{images}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TANGENT":2,"TEXCOORD_0":3}},"material":0,"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        base_length = base_png.len(),
    );
    glb_with_json(&json, &binary)
}

fn triple_textured_triangle_glb(
    base_png: &[u8],
    metallic_roughness_png: &[u8],
    normal_png: &[u8],
    shared_image: bool,
) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let base_offset = binary.len();
    binary.extend_from_slice(base_png);
    let metallic_roughness_offset = binary.len();
    let normal_offset;
    if shared_image {
        normal_offset = base_offset;
    } else {
        binary.extend_from_slice(metallic_roughness_png);
        normal_offset = binary.len();
        binary.extend_from_slice(normal_png);
    }
    let (image_views, images, metallic_roughness_source, normal_source) = if shared_image {
        (
            String::new(),
            r#"{"bufferView":4,"mimeType":"image/png"}"#.to_owned(),
            0,
            0,
        )
    } else {
        (
            format!(
                r#",{{"buffer":0,"byteOffset":{metallic_roughness_offset},"byteLength":{}}},{{"buffer":0,"byteOffset":{normal_offset},"byteLength":{}}}"#,
                metallic_roughness_png.len(),
                normal_png.len()
            ),
            r#"{"bufferView":4,"mimeType":"image/png"},{"bufferView":5,"mimeType":"image/png"},{"bufferView":6,"mimeType":"image/png"}"#.to_owned(),
            1,
            2,
        )
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{{"buffer":0,"byteOffset":{base_offset},"byteLength":{base_length}}}{image_views}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}},"metallicRoughnessTexture":{{"index":1}},"metallicFactor":0.75,"roughnessFactor":0.5}},"normalTexture":{{"index":2,"scale":0.5}}}}],"textures":[{{"source":0}},{{"source":{metallic_roughness_source}}},{{"source":{normal_source}}}],"images":[{images}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TANGENT":2,"TEXCOORD_0":3}},"material":0,"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        base_length = base_png.len(),
    );
    glb_with_json(&json, &binary)
}

fn four_textured_triangle_glb(images: [&[u8]; 4], shared_image: bool) -> Vec<u8> {
    four_textured_triangle_glb_with_samplers(images, shared_image, [None; 4], "")
}

fn four_textured_triangle_glb_with_samplers(
    images: [&[u8]; 4],
    shared_image: bool,
    sampler_indices: [Option<u32>; 4],
    sampler_records: &str,
) -> Vec<u8> {
    four_textured_triangle_glb_with_options(
        images,
        shared_image,
        sampler_indices,
        sampler_records,
        [""; 4],
        "",
    )
}

fn four_textured_triangle_glb_with_options(
    images: [&[u8]; 4],
    shared_image: bool,
    sampler_indices: [Option<u32>; 4],
    sampler_records: &str,
    texture_info_extensions: [&str; 4],
    root_fields: &str,
) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let selected = if shared_image { &images[..1] } else { &images };
    let mut image_views = Vec::with_capacity(selected.len());
    let mut image_defs = Vec::with_capacity(selected.len());
    for (index, image) in selected.iter().enumerate() {
        let offset = binary.len();
        binary.extend_from_slice(image);
        image_views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{}}}"#,
            image.len()
        ));
        image_defs.push(format!(
            r#"{{"bufferView":{},"mimeType":"image/png"}}"#,
            index + 4
        ));
    }
    let sources = if shared_image { [0; 4] } else { [0, 1, 2, 3] };
    let textures = sources
        .into_iter()
        .zip(sampler_indices)
        .map(|(source, sampler)| {
            sampler.map_or_else(
                || format!(r#"{{"source":{source}}}"#),
                |sampler| format!(r#"{{"sampler":{sampler},"source":{source}}}"#),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let samplers = if sampler_records.is_empty() {
        String::new()
    } else {
        format!(r#", "samplers":[{sampler_records}]"#)
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}}{root_fields},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{image_views}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0{base_extension}}},"metallicRoughnessTexture":{{"index":1{metallic_roughness_extension}}},"metallicFactor":0.75,"roughnessFactor":0.5}},"normalTexture":{{"index":2,"scale":0.5{normal_extension}}},"emissiveFactor":[0.25,0.5,0.75],"emissiveTexture":{{"index":3{emissive_extension}}}}}],"textures":[{textures}],"images":[{image_defs}]{samplers},"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TANGENT":2,"TEXCOORD_0":3}},"material":0,"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        image_views = image_views.join(","),
        image_defs = image_defs.join(","),
        base_extension = texture_info_extensions[0],
        normal_extension = texture_info_extensions[1],
        metallic_roughness_extension = texture_info_extensions[2],
        emissive_extension = texture_info_extensions[3],
    );
    glb_with_json(&json, &binary)
}

fn six_textured_triangle_glb(images: [&[u8]; 6], shared_image: bool) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.25_f32, 0.75], [0.75, 0.75], [0.25, 0.25]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let selected = if shared_image { &images[..1] } else { &images };
    let mut image_views = Vec::with_capacity(selected.len());
    let mut image_defs = Vec::with_capacity(selected.len());
    for (index, image) in selected.iter().enumerate() {
        let offset = binary.len();
        binary.extend_from_slice(image);
        image_views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{}}}"#,
            image.len()
        ));
        image_defs.push(format!(
            r#"{{"bufferView":{},"mimeType":"image/png"}}"#,
            index + 5
        ));
    }
    let sources = if shared_image {
        [0; 6]
    } else {
        [0, 1, 2, 3, 4, 5]
    };
    let textures = sources
        .into_iter()
        .enumerate()
        .map(|(sampler, source)| format!(r#"{{"sampler":{sampler},"source":{source}}}"#))
        .collect::<Vec<_>>()
        .join(",");
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"extensionsUsed":["KHR_materials_specular","KHR_texture_transform"],"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{{"buffer":0,"byteOffset":144,"byteLength":24}},{image_views}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}},{{"bufferView":4,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}},"metallicRoughnessTexture":{{"index":1,"texCoord":1}},"metallicFactor":0.75,"roughnessFactor":0.5}},"normalTexture":{{"index":2,"scale":0.5}},"emissiveFactor":[0.25,0.5,0.75],"emissiveTexture":{{"index":3,"texCoord":1}},"extensions":{{"KHR_materials_specular":{{"specularFactor":0.75,"specularColorFactor":[0.5,0.75,1.0],"specularTexture":{{"index":4,"texCoord":0,"extensions":{{"KHR_texture_transform":{{"offset":[0.25,-0.5],"scale":[0.5,2.0]}}}}}},"specularColorTexture":{{"index":5,"texCoord":0,"extensions":{{"KHR_texture_transform":{{"texCoord":1,"offset":[-0.25,0.75],"scale":[2.0,0.25]}}}}}}}}}}}}],"textures":[{textures}],"images":[{image_defs}],"samplers":[{{}},{{}},{{}},{{}},{{"magFilter":9728,"minFilter":9986,"wrapS":33648,"wrapT":33071}},{{"magFilter":9729,"minFilter":9985,"wrapS":33071,"wrapT":33648}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TANGENT":2,"TEXCOORD_0":3,"TEXCOORD_1":4}},"material":0,"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        image_views = image_views.join(","),
        image_defs = image_defs.join(","),
    );
    glb_with_json(&json, &binary)
}

fn nine_textured_triangle_glb(images: [&[u8]; 9], shared_image: bool) -> Vec<u8> {
    let mut binary = triangle_binary();
    for normal in [[0.0_f32, 0.0, 1.0]; 3] {
        for value in normal {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in [[1.0_f32, 0.0, 0.0, 1.0]; 3] {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.0_f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in [[0.25_f32, 0.75], [0.75, 0.75], [0.25, 0.25]] {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let selected = if shared_image { &images[..1] } else { &images };
    let mut image_views = Vec::with_capacity(selected.len());
    let mut image_defs = Vec::with_capacity(selected.len());
    for (index, image) in selected.iter().enumerate() {
        let offset = binary.len();
        binary.extend_from_slice(image);
        image_views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{}}}"#,
            image.len()
        ));
        image_defs.push(format!(
            r#"{{"bufferView":{},"mimeType":"image/png"}}"#,
            index + 5
        ));
    }
    let sources = if shared_image {
        [0; 9]
    } else {
        [0, 1, 2, 3, 4, 5, 6, 7, 8]
    };
    let textures = sources
        .into_iter()
        .enumerate()
        .map(|(sampler, source)| format!(r#"{{"sampler":{sampler},"source":{source}}}"#))
        .collect::<Vec<_>>()
        .join(",");
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"extensionsUsed":["KHR_materials_specular","KHR_materials_clearcoat","KHR_texture_transform"],"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":36}},{{"buffer":0,"byteOffset":72,"byteLength":48}},{{"buffer":0,"byteOffset":120,"byteLength":24}},{{"buffer":0,"byteOffset":144,"byteLength":24}},{image_views}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"}},{{"bufferView":3,"componentType":5126,"count":3,"type":"VEC2"}},{{"bufferView":4,"componentType":5126,"count":3,"type":"VEC2"}}],"materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}},"metallicRoughnessTexture":{{"index":1,"texCoord":1}},"metallicFactor":0.75,"roughnessFactor":0.5}},"normalTexture":{{"index":2,"scale":0.5}},"emissiveFactor":[0.25,0.5,0.75],"emissiveTexture":{{"index":3,"texCoord":1}},"extensions":{{"KHR_materials_specular":{{"specularFactor":0.75,"specularColorFactor":[0.5,0.75,1.0],"specularTexture":{{"index":4}},"specularColorTexture":{{"index":5,"texCoord":1}}}},"KHR_materials_clearcoat":{{"clearcoatFactor":0.75,"clearcoatRoughnessFactor":0.25,"clearcoatTexture":{{"index":6,"texCoord":1,"extensions":{{"KHR_texture_transform":{{"offset":[0.25,-0.5],"scale":[0.5,2.0]}}}}}},"clearcoatRoughnessTexture":{{"index":7,"extensions":{{"KHR_texture_transform":{{"texCoord":1,"offset":[-0.25,0.75],"scale":[2.0,0.25]}}}}}},"clearcoatNormalTexture":{{"index":8,"texCoord":1,"scale":-0.5}}}}}}}}],"textures":[{textures}],"images":[{image_defs}],"samplers":[{{}},{{}},{{}},{{}},{{}},{{}},{{"magFilter":9728,"minFilter":9986,"wrapS":33648,"wrapT":33071}},{{"magFilter":9729,"minFilter":9985,"wrapS":33071,"wrapT":33648}},{{"magFilter":9728,"minFilter":9984,"wrapS":10497,"wrapT":33071}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TANGENT":2,"TEXCOORD_0":3,"TEXCOORD_1":4}},"material":0,"mode":4}}]}}]}}"#,
        binary_length = binary.len(),
        image_views = image_views.join(","),
        image_defs = image_defs.join(","),
    );
    glb_with_json(&json, &binary)
}

fn glb_with_normals(
    normals: [[f32; 3]; 3],
    normal_count: u32,
    normal_view_length: u32,
    normalized: bool,
) -> Vec<u8> {
    let positions = [
        [-0.75_f32, -0.75, 0.0],
        [0.75, -0.75, 0.0],
        [0.0, 0.75, 0.0],
    ];
    let mut binary = Vec::with_capacity(72);
    for vertex in positions.into_iter().chain(normals) {
        for value in vertex {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":72}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":{normal_view_length}}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}},{{"bufferView":1,"byteOffset":0,"componentType":5126,"count":{normal_count},"type":"VEC3","normalized":{normalized}}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1}},"mode":4}}]}}]}}"#
    );
    glb_with_json(&json, &binary)
}

fn process_with_proxy_policy(bytes: Vec<u8>) -> (AssetStore, cogniform_protocol::ContentHash) {
    let hash = content_hash(&bytes);
    let mut store = AssetStore::new(AssetStoreConfig {
        unsupported_policy: UnsupportedAssetPolicy::ProxyCuboid,
        ..AssetStoreConfig::default()
    });
    store.enqueue(hash, bytes).unwrap();
    store.process_next().unwrap();
    (store, hash)
}

fn ready_material(bytes: Vec<u8>) -> cogniform_assets::AssetMaterial {
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap()
        .material()
}

fn indexed_glb_with_normals() -> Vec<u8> {
    let positions = [
        [-0.75_f32, -0.75, 0.0],
        [0.75, -0.75, 0.0],
        [0.0, 0.75, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let normals = [
        [0.0_f32, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
    ];
    let mut binary = Vec::with_capacity(104);
    for vertex in positions.into_iter().chain(normals) {
        for value in vertex {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for index in [2_u16, 0, 1] {
        binary.extend_from_slice(&index.to_le_bytes());
    }
    let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":102}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":48},{"buffer":0,"byteOffset":48,"byteLength":48},{"buffer":0,"byteOffset":96,"byteLength":6}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":4,"type":"VEC3"},{"bufferView":1,"byteOffset":0,"componentType":5126,"count":4,"type":"VEC3"},{"bufferView":2,"byteOffset":0,"componentType":5123,"count":3,"type":"SCALAR"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1},"indices":2,"mode":4}]}]}"#;
    glb_with_json(json, &binary)
}

fn indexed_glb_with_texcoords(
    texcoords: [[f32; 2]; 4],
    texcoord_count: u32,
    texcoord_view_length: u32,
    component_type: u32,
    normalized: bool,
) -> Vec<u8> {
    let positions = [
        [-0.75_f32, -0.75, 0.0],
        [0.75, -0.75, 0.0],
        [0.0, 0.75, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let mut binary = Vec::with_capacity(88);
    for vertex in positions {
        for value in vertex {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for texcoord in texcoords {
        for value in texcoord {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for index in [2_u16, 0, 1] {
        binary.extend_from_slice(&index.to_le_bytes());
    }
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":86}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":48}},{{"buffer":0,"byteOffset":48,"byteLength":{texcoord_view_length}}},{{"buffer":0,"byteOffset":80,"byteLength":6}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":4,"type":"VEC3"}},{{"bufferView":1,"byteOffset":0,"componentType":{component_type},"count":{texcoord_count},"type":"VEC2","normalized":{normalized}}},{{"bufferView":2,"byteOffset":0,"componentType":5123,"count":3,"type":"SCALAR"}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"TEXCOORD_0":1}},"indices":2,"mode":4}}]}}]}}"#
    );
    glb_with_json(&json, &binary)
}

struct RawAttribute<'a> {
    semantic: &'a str,
    component_type: u32,
    kind: &'a str,
    normalized: bool,
    count: u32,
    byte_stride: usize,
    bytes: Vec<u8>,
    bounds_fields: &'a str,
}

fn raw_attribute_glb(attributes: &[RawAttribute<'_>], root_fields: &str) -> Vec<u8> {
    raw_attribute_glb_with_indices(attributes, root_fields, None)
}

fn raw_attribute_glb_with_indices(
    attributes: &[RawAttribute<'_>],
    root_fields: &str,
    indices: Option<&[u16]>,
) -> Vec<u8> {
    assert_eq!(
        attributes.first().map(|value| value.semantic),
        Some("POSITION")
    );
    let mut binary = Vec::new();
    let mut views = Vec::with_capacity(attributes.len());
    let mut accessors = Vec::with_capacity(attributes.len());
    let mut primitive_attributes = Vec::with_capacity(attributes.len());
    for (index, attribute) in attributes.iter().enumerate() {
        binary.resize(binary.len().next_multiple_of(4), 0);
        let offset = binary.len();
        binary.extend_from_slice(&attribute.bytes);
        let component_width = match attribute.component_type {
            5_120 | 5_121 => 1,
            5_122 | 5_123 => 2,
            5_125 | 5_126 => 4,
            _ => 0,
        };
        let component_count = match attribute.kind {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => 0,
        };
        let stride_field = if attribute.byte_stride == component_width * component_count {
            String::new()
        } else {
            format!(r#","byteStride":{}"#, attribute.byte_stride)
        };
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{}{stride_field}}}"#,
            attribute.bytes.len(),
        ));
        accessors.push(format!(
            r#"{{"bufferView":{index},"componentType":{},"count":{},"type":"{}","normalized":{}{}}}"#,
            attribute.component_type,
            attribute.count,
            attribute.kind,
            attribute.normalized,
            attribute.bounds_fields,
        ));
        primitive_attributes.push(format!(r#""{}":{index}"#, attribute.semantic));
    }
    let indices_field = if let Some(indices) = indices {
        binary.resize(binary.len().next_multiple_of(4), 0);
        let offset = binary.len();
        for index in indices {
            binary.extend_from_slice(&index.to_le_bytes());
        }
        let view_index = views.len();
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{}}}"#,
            indices.len() * 2,
        ));
        let accessor_index = accessors.len();
        accessors.push(format!(
            r#"{{"bufferView":{view_index},"componentType":5123,"count":{},"type":"SCALAR"}}"#,
            indices.len(),
        ));
        format!(r#","indices":{accessor_index}"#)
    } else {
        String::new()
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}}{root_fields},"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}],"meshes":[{{"primitives":[{{"attributes":{{{}}}{indices_field},"mode":4}}]}}]}}"#,
        binary.len(),
        views.join(","),
        accessors.join(","),
        primitive_attributes.join(","),
    );
    glb_with_json(&json, &binary)
}

fn float_attribute_bytes<const N: usize>(values: &[[f32; N]], stride: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * stride);
    for value in values {
        let start = bytes.len();
        for component in value {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
        assert!(bytes.len() - start <= stride);
        bytes.resize(start + stride, 0);
    }
    bytes
}

fn integer_attribute_bytes<const N: usize>(
    component_type: u32,
    values: &[[i32; N]],
    stride: usize,
) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * stride);
    for value in values {
        let start = bytes.len();
        for &component in value {
            match component_type {
                5_120 => bytes.extend_from_slice(&i8::try_from(component).unwrap().to_le_bytes()),
                5_121 => bytes.extend_from_slice(&u8::try_from(component).unwrap().to_le_bytes()),
                5_122 => {
                    bytes.extend_from_slice(&i16::try_from(component).unwrap().to_le_bytes());
                }
                5_123 => {
                    bytes.extend_from_slice(&u16::try_from(component).unwrap().to_le_bytes());
                }
                _ => panic!("unsupported integer test component type"),
            }
        }
        assert!(bytes.len() - start <= stride);
        bytes.resize(start + stride, 0);
    }
    bytes
}

fn exact_integer_f32(value: i32) -> f32 {
    if value < 0 {
        f32::from(i16::try_from(value).unwrap())
    } else {
        f32::from(u16::try_from(value).unwrap())
    }
}

fn float_position_attribute() -> RawAttribute<'static> {
    RawAttribute {
        semantic: "POSITION",
        component_type: 5_126,
        kind: "VEC3",
        normalized: false,
        count: 3,
        byte_stride: 12,
        bytes: float_attribute_bytes(
            &[[-0.75, -0.75, 0.0], [0.75, -0.75, 0.0], [0.0, 0.75, 0.0]],
            12,
        ),
        bounds_fields: "",
    }
}

fn indexed_glb_with_color_bytes(
    color_bytes: &[u8],
    color_count: u32,
    component_type: u32,
    kind: &str,
    normalized: bool,
    byte_stride: u32,
    color_attributes: &str,
) -> Vec<u8> {
    indexed_glb_with_color_spec(
        color_bytes,
        ColorGlbSpec {
            color_count,
            component_type,
            kind,
            normalized,
            byte_stride,
            color_attributes,
            primitive_mode: 4,
            canceling_offsets: false,
            include_position: true,
            primitive_count: 1,
        },
    )
}

#[derive(Clone, Copy)]
struct ColorGlbSpec<'a> {
    color_count: u32,
    component_type: u32,
    kind: &'a str,
    normalized: bool,
    byte_stride: u32,
    color_attributes: &'a str,
    primitive_mode: u32,
    canceling_offsets: bool,
    include_position: bool,
    primitive_count: usize,
}

fn indexed_glb_with_color_spec(color_bytes: &[u8], spec: ColorGlbSpec<'_>) -> Vec<u8> {
    let ColorGlbSpec {
        color_count,
        component_type,
        kind,
        normalized,
        byte_stride,
        color_attributes,
        primitive_mode,
        canceling_offsets,
        include_position,
        primitive_count,
    } = spec;
    let positions = [
        [-0.75_f32, -0.75, 0.0],
        [0.75, -0.75, 0.0],
        [0.0, 0.75, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let mut binary = Vec::with_capacity(48 + color_bytes.len() + 6);
    for position in positions {
        for value in position {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    binary.extend_from_slice(color_bytes);
    let index_offset = binary.len();
    for index in [2_u16, 0, 1] {
        binary.extend_from_slice(&index.to_le_bytes());
    }
    let (color_view_offset, color_accessor_offset, color_view_length) = if canceling_offsets {
        (46, 2, color_bytes.len() + 2)
    } else {
        (48, 0, color_bytes.len())
    };
    let attributes = if include_position {
        format!(r#""POSITION":0,{color_attributes}"#)
    } else {
        color_attributes.to_owned()
    };
    let primitive =
        format!(r#"{{"attributes":{{{attributes}}},"indices":2,"mode":{primitive_mode}}}"#);
    let primitives = vec![primitive; primitive_count].join(",");
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{binary_length}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":48}},{{"buffer":0,"byteOffset":{color_view_offset},"byteLength":{color_view_length},"byteStride":{byte_stride}}},{{"buffer":0,"byteOffset":{index_offset},"byteLength":6}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":4,"type":"VEC3"}},{{"bufferView":1,"byteOffset":{color_accessor_offset},"componentType":{component_type},"count":{color_count},"type":"{kind}","normalized":{normalized}}},{{"bufferView":2,"componentType":5123,"count":3,"type":"SCALAR"}}],"meshes":[{{"primitives":[{primitives}]}}]}}"#,
        binary_length = binary.len(),
    );
    glb_with_json(&json, &binary)
}

fn indexed_glb_with_tangents(tangents: [[f32; 4]; 4]) -> Vec<u8> {
    let positions = [
        [-0.75_f32, -0.75, 0.0],
        [0.75, -0.75, 0.0],
        [0.0, 0.75, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let mut binary = Vec::with_capacity(120);
    for position in positions {
        for value in position {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tangent in tangents {
        for value in tangent {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    for index in [2_u16, 0, 1] {
        binary.extend_from_slice(&index.to_le_bytes());
    }
    let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":118}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":48},{"buffer":0,"byteOffset":48,"byteLength":64},{"buffer":0,"byteOffset":112,"byteLength":6}],"accessors":[{"bufferView":0,"componentType":5126,"count":4,"type":"VEC3"},{"bufferView":1,"componentType":5126,"count":4,"type":"VEC4"},{"bufferView":2,"componentType":5123,"count":3,"type":"SCALAR"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0,"TANGENT":1},"indices":2,"mode":4}]}]}"#;
    glb_with_json(json, &binary)
}

fn degenerate_position_only_glb() -> Vec<u8> {
    let mut binary = Vec::with_capacity(36);
    for vertex in [[0.0_f32; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]] {
        for value in vertex {
            binary.extend_from_slice(&value.to_le_bytes());
        }
    }
    let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"mode":4}]}]}"#;
    glb_with_json(json, &binary)
}

#[test]
fn verified_fixture_decodes_only_when_explicitly_processed() {
    let bytes = fixture();
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();

    store.enqueue(hash, bytes).expect("fixture should queue");
    assert_eq!(store.record(hash).unwrap().state, AssetState::Queued);
    assert_eq!(store.stats().pending_imports, 1);
    assert!(store.stats().oldest_pending_import_age_micros.is_some());
    assert_eq!(store.stats().resident_cpu_bytes, 0);

    let outcome = store.process_next().expect("one import should process");
    assert_eq!(outcome.state, AssetState::Ready);
    assert_eq!(outcome.mesh_count, 1);
    assert_eq!(store.stats().pending_imports, 0);
    assert_eq!(store.stats().oldest_pending_import_age_micros, None);
    assert_eq!(store.stats().resident_cpu_bytes, 216);

    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .expect("decoded fixture should produce an upload job");
    assert_eq!(upload.vertices().len(), 3);
    assert_eq!(upload.byte_len(), 216);
    for vertex in upload.vertices() {
        assert_normal(vertex.normal, [0.0, 0.0, 1.0]);
        assert_texcoord(vertex.texcoord_0, [0.0, 0.0]);
        assert_texcoord(vertex.texcoord_1, [0.0, 0.0]);
        assert_color(vertex.color_0, [1.0; 4]);
    }
    assert_color(upload.base_color(), [0.2, 0.6, 0.9, 1.0]);
    assert_color(upload.material().base_color(), [0.2, 0.6, 0.9, 1.0]);
    assert_eq!(
        upload.material().metallic().get().to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        upload.material().roughness().get().to_bits(),
        0.8_f32.to_bits()
    );
}

#[test]
fn queued_eviction_releases_exact_capacity_and_preserves_unrelated_fifo_order() {
    let first = fixture();
    let first_hash = content_hash(&first);
    let second = triangle_glb_without_material();
    let second_hash = content_hash(&second);
    let mut store = AssetStore::default();
    store.enqueue(first_hash, first.clone()).unwrap();
    store.enqueue(second_hash, second.clone()).unwrap();

    let eviction = store.evict(first_hash);
    assert_eq!(eviction.content_hash, first_hash);
    assert_eq!(eviction.previous_state, Some(AssetState::Queued));
    assert_eq!(eviction.removed_pending_imports, 1);
    assert_eq!(
        eviction.released_pending_source_bytes,
        u64::try_from(first.len()).unwrap()
    );
    assert_eq!(eviction.released_resident_cpu_bytes, 0);
    assert_eq!(eviction.removed_meshes, 0);
    assert_eq!(eviction.removed_textures, 0);
    assert_eq!(store.stats().records, 1);
    assert_eq!(store.stats().pending_imports, 1);
    assert_eq!(
        store.stats().pending_source_bytes,
        u64::try_from(second.len()).unwrap()
    );
    assert_eq!(store.process_next().unwrap().content_hash, second_hash);

    let absent = store.evict(first_hash);
    assert!(absent.is_already_absent());
    assert_eq!(absent.released_pending_source_bytes, 0);

    assert_eq!(
        store.enqueue(first_hash, first).unwrap(),
        cogniform_assets::AssetAdmission::Queued {
            content_hash: first_hash
        }
    );
}

#[test]
fn ready_and_rejected_eviction_release_only_their_retained_state() {
    let ready = fixture();
    let ready_hash = content_hash(&ready);
    let rejected = Vec::new();
    let rejected_hash = content_hash(&rejected);
    let mut store = AssetStore::default();
    store.enqueue(ready_hash, ready).unwrap();
    store.enqueue(rejected_hash, rejected).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    let ready_bytes = store.record(ready_hash).unwrap().decoded_bytes;
    assert!(ready_bytes > 0);

    let rejected_eviction = store.evict(rejected_hash);
    assert_eq!(rejected_eviction.previous_state, Some(AssetState::Rejected));
    assert_eq!(rejected_eviction.released_resident_cpu_bytes, 0);
    assert_eq!(rejected_eviction.removed_meshes, 0);
    assert_eq!(rejected_eviction.removed_textures, 0);
    assert_eq!(store.stats().resident_cpu_bytes, ready_bytes);

    let ready_eviction = store.evict(ready_hash);
    assert_eq!(ready_eviction.previous_state, Some(AssetState::Ready));
    assert_eq!(ready_eviction.released_resident_cpu_bytes, ready_bytes);
    assert_eq!(ready_eviction.removed_meshes, 1);
    assert_eq!(ready_eviction.removed_textures, 0);
    assert_eq!(store.stats().records, 0);
    assert_eq!(store.stats().resident_cpu_bytes, 0);
}

#[test]
fn explicit_material_defaults_and_no_material_fallback_are_retained() {
    let explicit = triangle_glb_with_material(r#""baseColorFactor":[0.3,0.4,0.5,0.6]"#);
    let explicit_hash = content_hash(&explicit);
    let mut explicit_store = AssetStore::default();
    explicit_store.enqueue(explicit_hash, explicit).unwrap();
    assert_eq!(
        explicit_store.process_next().unwrap().state,
        AssetState::Ready
    );
    let explicit_upload = explicit_store
        .upload_job(AssetMeshKey {
            content_hash: explicit_hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_color(
        explicit_upload.material().base_color(),
        [0.3, 0.4, 0.5, 0.6],
    );
    assert_eq!(
        explicit_upload.material().metallic().get().to_bits(),
        1.0_f32.to_bits()
    );
    assert_eq!(
        explicit_upload.material().roughness().get().to_bits(),
        1.0_f32.to_bits()
    );
    assert_emissive(explicit_upload.material().emissive(), [0.0; 3]);
    assert_eq!(
        explicit_upload.material().shading_model(),
        AssetShadingModel::MetallicRoughness
    );
    assert!(!explicit_upload.material().double_sided());

    let unmaterialed = triangle_glb_without_material();
    let unmaterialed_hash = content_hash(&unmaterialed);
    let mut unmaterialed_store = AssetStore::default();
    unmaterialed_store
        .enqueue(unmaterialed_hash, unmaterialed)
        .unwrap();
    assert_eq!(
        unmaterialed_store.process_next().unwrap().state,
        AssetState::Ready
    );
    let unmaterialed_upload = unmaterialed_store
        .upload_job(AssetMeshKey {
            content_hash: unmaterialed_hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_color(
        unmaterialed_upload.material().base_color(),
        [0.8, 0.8, 0.8, 1.0],
    );
    assert_eq!(
        unmaterialed_upload.material().metallic().get().to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        unmaterialed_upload.material().roughness().get().to_bits(),
        0.8_f32.to_bits()
    );
    assert_emissive(unmaterialed_upload.material().emissive(), [0.0; 3]);
    assert_eq!(
        unmaterialed_upload.material().shading_model(),
        AssetShadingModel::MetallicRoughness
    );
    assert!(!unmaterialed_upload.material().double_sided());
    assert_eq!(explicit_upload.byte_len(), unmaterialed_upload.byte_len());
}

#[test]
fn double_sided_defaults_and_explicit_values_are_retained_without_accounting_growth() {
    let cases = [
        ("", false),
        (r#""doubleSided":false"#, false),
        (r#""doubleSided":true"#, true),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (fields, expected) in cases {
        let bytes = triangle_glb_with_material_fields(fields);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(upload.material().double_sided(), expected);
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn unlit_declarations_and_selected_or_unused_markers_are_typed_and_bounded() {
    let cases = [
        ("", r"[{}]", 0, AssetShadingModel::MetallicRoughness),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_unlit":{}}}]"#,
            0,
            AssetShadingModel::Unlit,
        ),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"extensionsRequired":["KHR_materials_unlit"],"#,
            r#"[{}, {"extensions":{"KHR_materials_unlit":{}}}]"#,
            1,
            AssetShadingModel::Unlit,
        ),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"#,
            r#"[{}, {"extensions":{"KHR_materials_unlit":{}}}]"#,
            0,
            AssetShadingModel::MetallicRoughness,
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (root_fields, materials, selected, expected) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, selected);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(upload.material().shading_model(), expected);
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn malformed_unlit_declarations_and_markers_never_receive_a_proxy() {
    let cases = [
        (r#""extensionsUsed":[],"#, r"[{}]"),
        (
            r#""extensionsUsed":["KHR_materials_unlit","KHR_materials_unlit"],"#,
            r"[{}]",
        ),
        (r#""extensionsUsed":[""],"#, r"[{}]"),
        (r#""extensionsUsed":[1],"#, r"[{}]"),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"extensionsRequired":[],"#,
            r"[{}]",
        ),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"extensionsRequired":["KHR_materials_unlit","KHR_materials_unlit"],"#,
            r"[{}]",
        ),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"extensionsRequired":[1],"#,
            r"[{}]",
        ),
        (r#""extensionsRequired":["KHR_materials_unlit"],"#, r"[{}]"),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"extensionsRequired":["EXT_other"],"#,
            r"[{}]",
        ),
        ("", r#"[{"extensions":{"KHR_materials_unlit":{}}}]"#),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_unlit":null}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_unlit":[]}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"#,
            r#"[{}, {"extensions":{"KHR_materials_unlit":1}}]"#,
        ),
    ];
    for (root_fields, materials) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn wider_extensions_proxy_only_after_malformed_material_peers_are_excluded() {
    for (root_fields, materials) in [
        (
            r#""extensionsUsed":["KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_unlit":{"future":true}}}]"#,
        ),
        (r#""extensionsUsed":["EXT_other"],"#, r"[{}]"),
    ] {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::UnsupportedExtension
        );
    }

    let bytes = triangle_glb_with_extension_materials(
        r#""extensionsUsed":["KHR_materials_unlit","EXT_other"],"#,
        r#"[{"extensions":{"KHR_materials_unlit":{}},"doubleSided":null}, {"extensions":{"EXT_other":{}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );

    for payload in ["null", "true", "1", r#""value""#, "[]"] {
        let materials = format!(r#"[{{"extensions":{{"EXT_other":{payload}}}}}]"#);
        let bytes = triangle_glb_with_extension_materials(
            r#""extensionsUsed":["EXT_other"],"#,
            &materials,
            0,
        );
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
    let bytes =
        triangle_glb_with_extension_materials("", r#"[{"extensions":{"EXT_other":{}}}]"#, 0);
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
    let bytes = triangle_glb_with_extension_materials(
        r#""extensionsUsed":["KHR_materials_unlit","EXT_other"],"#,
        r#"[{"extensions":{"KHR_materials_unlit":{"future":true},"EXT_other":null}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );

    for unused_material in [
        r#"{"pbrMetallicRoughness":{"baseColorFactor":[1.1,0.0,0.0,1.0]}}"#,
        r#"{"pbrMetallicRoughness":{"metallicFactor":1.1}}"#,
        r#"{"pbrMetallicRoughness":{"roughnessFactor":-0.1}}"#,
    ] {
        let materials = format!(r"[{{}}, {unused_material}]");
        let bytes = triangle_glb_with_extension_materials(
            r#""extensionsUsed":["EXT_other"],"#,
            &materials,
            0,
        );
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn malformed_double_sided_is_rejected_without_proxy_substitution() {
    for fields in [
        r#""doubleSided":null"#,
        r#""doubleSided":1"#,
        r#""doubleSided":"true""#,
        r#""doubleSided":{}"#,
        r#""doubleSided":[]"#,
        r#""occlusionTexture":{},"doubleSided":null"#,
        r#""alphaMode":"BLEND","doubleSided":1"#,
    ] {
        let bytes = triangle_glb_with_material_fields(fields);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }

    for materials in [
        r#"[{"doubleSided":null},{}]"#,
        r#"[{"alphaMode":"BLEND"},{"doubleSided":1}]"#,
        r#"[{"doubleSided":"false"},{"occlusionTexture":{}}]"#,
    ] {
        let json = format!(
            r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":36}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}}],"materials":{materials},"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"material":1,"mode":4}}]}}]}}"#,
        );
        let (store, hash) = process_with_proxy_policy(glb_with_json(&json, &triangle_binary()));
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn alpha_coverage_defaults_and_mask_cutoffs_are_retained_without_accounting_growth() {
    let cases = [
        ("", AssetAlphaMode::Opaque, None),
        (r#""alphaMode":"OPAQUE""#, AssetAlphaMode::Opaque, None),
        (
            r#""alphaMode":"OPAQUE","alphaCutoff":0.75"#,
            AssetAlphaMode::Opaque,
            None,
        ),
        (r#""alphaMode":"MASK""#, AssetAlphaMode::Mask, Some(0.5)),
        (
            r#""alphaMode":"MASK","alphaCutoff":1.25"#,
            AssetAlphaMode::Mask,
            Some(1.25),
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (fields, expected_mode, expected_cutoff) in cases {
        let bytes = triangle_glb_with_material_fields(fields);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(upload.material().alpha_mode(), expected_mode);
        assert_eq!(
            upload.material().alpha_cutoff().map(f32::to_bits),
            expected_cutoff.map(f32::to_bits)
        );
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn malformed_alpha_coverage_is_rejected_without_proxy_substitution() {
    for fields in [
        r#""alphaMode":null"#,
        r#""alphaMode":1"#,
        r#""alphaMode":"MASK","alphaCutoff":null"#,
        r#""alphaMode":"MASK","alphaCutoff":"0.5""#,
        r#""alphaMode":"MASK","alphaCutoff":-0.1"#,
        r#""alphaMode":"MASK","alphaCutoff":1e999"#,
        r#""alphaCutoff":0.5"#,
    ] {
        let bytes = triangle_glb_with_material_fields(fields);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }

    let unused_invalid = glb_with_json(
        r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}],"materials":[{"alphaMode":"MASK","alphaCutoff":-1.0},{}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"material":1,"mode":4}]}]}"#,
        &triangle_binary(),
    );
    let (store, hash) = process_with_proxy_policy(unused_invalid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(store.record(hash).unwrap().diagnostics[0].index, Some(0));
}

#[test]
fn wider_alpha_modes_proxy_only_after_malformed_peer_data_is_excluded() {
    for mode in ["BLEND", "FUTURE_MODE"] {
        let bytes = triangle_glb_with_material_fields(&format!(r#""alphaMode":"{mode}""#));
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::UnsupportedFeature
        );
    }

    let malformed_peer = glb_with_json(
        r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}],"materials":[{"alphaMode":"BLEND"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"material":999,"mode":4}]}]}"#,
        &triangle_binary(),
    );
    let (store, hash) = process_with_proxy_policy(malformed_peer);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );
}

#[test]
fn emissive_factors_are_bounded_and_do_not_change_asset_accounting() {
    let emissive = triangle_glb_with_material_fields(
        r#""pbrMetallicRoughness":{"baseColorFactor":[0.3,0.4,0.5,0.6]},"emissiveFactor":[0.25,0.5,0.75]"#,
    );
    let baseline = triangle_glb_with_material_fields(
        r#""pbrMetallicRoughness":{"baseColorFactor":[0.3,0.4,0.5,0.6]}"#,
    );
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (bytes, expected) in [(emissive, [0.25, 0.5, 0.75]), (baseline, [0.0; 3])] {
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_emissive(upload.material().emissive(), expected);
        upload_bytes.push(upload.byte_len());
    }
    assert_eq!(decoded_bytes[0], decoded_bytes[1]);
    assert_eq!(upload_bytes[0], upload_bytes[1]);
}

#[test]
fn emissive_strength_defaults_and_finite_non_negative_values_are_retained_exactly() {
    let cases = [
        ("", r#"[{"emissiveFactor":[0.25,0.5,0.75]}]"#, 0, 1.0_f32),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength"],"#,
            r#"[{"emissiveFactor":[0.25,0.5,0.75],"extensions":{"KHR_materials_emissive_strength":{}}}]"#,
            0,
            1.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength"],"extensionsRequired":["KHR_materials_emissive_strength"],"#,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":0.0}}}]"#,
            0,
            0.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength"],"#,
            r#"[{}, {"emissiveFactor":[0.25,0.5,0.75],"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":2.5}}}]"#,
            1,
            2.5,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength"],"#,
            r#"[{"emissiveFactor":[0.25,0.5,0.75]}, {"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":8.0}}}]"#,
            0,
            1.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength"],"#,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":3.4028235e38}}}]"#,
            0,
            f32::MAX,
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (root_fields, materials, selected, expected) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, selected);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(
            upload.material().emissive_strength().to_bits(),
            expected.to_bits()
        );
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
#[allow(clippy::cast_possible_truncation)]
fn ior_defaults_valid_values_and_f64_derived_f0_are_retained_exactly() {
    let cases = [
        ("", r"[{}]", 0, 1.5_f32),
        (
            r#""extensionsUsed":["KHR_materials_ior"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{}}}]"#,
            0,
            1.5,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior"],"extensionsRequired":["KHR_materials_ior"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":-0.0}}}]"#,
            0,
            0.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":1.0}}}]"#,
            0,
            1.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior"],"#,
            r#"[{}, {"extensions":{"KHR_materials_ior":{"ior":1.33}}}]"#,
            1,
            1.33,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":2.42}}}, {}]"#,
            1,
            1.5,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":3.4028235e38}}}]"#,
            0,
            f32::MAX,
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (root_fields, materials, selected, expected_ior) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, selected);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        let expected_f0 = if expected_ior == 0.0 {
            1.0
        } else {
            let ior = f64::from(expected_ior);
            let ratio = (ior - 1.0) / (ior + 1.0);
            (ratio * ratio) as f32
        };
        assert_eq!(upload.material().ior().to_bits(), expected_ior.to_bits());
        assert_eq!(
            upload.material().dielectric_f0().to_bits(),
            expected_f0.to_bits()
        );
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn specular_defaults_strength_and_unbounded_color_are_retained_exactly() {
    let cases = [
        ("", r"[{}]", 0, 1.0_f32, [1.0_f32; 3]),
        (
            r#""extensionsUsed":["KHR_materials_specular"],"#,
            r#"[{"extensions":{"KHR_materials_specular":{}}}]"#,
            0,
            1.0,
            [1.0; 3],
        ),
        (
            r#""extensionsUsed":["KHR_materials_specular"],"extensionsRequired":["KHR_materials_specular"],"#,
            r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":0.0,"specularColorFactor":[0.0,1.5,3.4028235e38]}}}]"#,
            0,
            0.0,
            [0.0, 1.5, f32::MAX],
        ),
        (
            r#""extensionsUsed":["KHR_materials_specular"],"#,
            r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":0.25,"specularColorFactor":[2.0,3.0,4.0]}}},{}]"#,
            1,
            1.0,
            [1.0; 3],
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (root_fields, materials, selected, expected_factor, expected_color) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, selected);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(
            upload.material().specular_factor().to_bits(),
            expected_factor.to_bits()
        );
        assert_eq!(
            upload.material().specular_color_factor().map(f32::to_bits),
            expected_color.map(f32::to_bits)
        );
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn clearcoat_defaults_and_unit_factors_are_retained_without_accounting_growth() {
    let cases = [
        ("", r"[{}]", 0, 0.0_f32, 0.0_f32),
        (
            r#""extensionsUsed":["KHR_materials_clearcoat"],"#,
            r#"[{"extensions":{"KHR_materials_clearcoat":{}}}]"#,
            0,
            0.0,
            0.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_clearcoat"],"extensionsRequired":["KHR_materials_clearcoat"],"#,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":1.0,"clearcoatRoughnessFactor":1.0}}}]"#,
            0,
            1.0,
            1.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_clearcoat"],"#,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":0.25,"clearcoatRoughnessFactor":0.75}}},{}]"#,
            1,
            0.0,
            0.0,
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (root_fields, materials, selected, expected_factor, expected_roughness) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, selected);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(
            upload.material().clearcoat_factor().to_bits(),
            expected_factor.to_bits()
        );
        assert_eq!(
            upload.material().clearcoat_roughness_factor().to_bits(),
            expected_roughness.to_bits()
        );
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn malformed_or_forbidden_clearcoat_never_receives_a_proxy() {
    let declared = r#""extensionsUsed":["KHR_materials_clearcoat"],"#;
    let cases = [
        ("", r#"[{"extensions":{"KHR_materials_clearcoat":{}}}]"#),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":null}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":[]}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":"1"}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":-0.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":1.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatRoughnessFactor":1e100}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatTexture":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatRoughnessTexture":{}}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatNormalTexture":{"index":"0"}}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatNormalTexture":{"index":0,"scale":null}}}}]"#,
        ),
        (
            declared,
            r#"[{}, {"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":2.0}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_clearcoat","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_clearcoat":{},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_clearcoat","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{"extensions":{"KHR_materials_clearcoat":{},"KHR_materials_pbrSpecularGlossiness":{}}}]"#,
        ),
    ];
    for (root_fields, materials) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn clearcoat_textures_are_retained_after_info_and_root_references_validate() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[255, 128, 64, 255],
    );
    let material = r#""extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":0.75,"clearcoatRoughnessFactor":0.25,"clearcoatTexture":{"index":0},"clearcoatRoughnessTexture":{"index":0},"clearcoatNormalTexture":{"index":0,"scale":-2.0}}}"#;
    let bytes = material_textured_triangle_glb(
        &png,
        material,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#", "extensionsUsed":["KHR_materials_clearcoat"]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_clearcoat_texture_upload(&upload);
}

#[test]
fn wider_clearcoat_payload_proxies_only_after_supported_fields_validate() {
    let declared = r#""extensionsUsed":["KHR_materials_clearcoat"],"#;
    let wider = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":0.5,"clearcoatRoughnessFactor":0.25,"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedExtension
    );

    let invalid = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_clearcoat":{"clearcoatFactor":2.0,"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(invalid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn anisotropy_defaults_strength_and_rotation_are_retained_without_accounting_growth() {
    let cases = [
        ("", r"[{}]", 0, false, 0.0_f32, 0.0_f32),
        (
            r#""extensionsUsed":["KHR_materials_anisotropy"],"#,
            r#"[{"extensions":{"KHR_materials_anisotropy":{}}}]"#,
            0,
            true,
            0.0,
            0.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_anisotropy"],"extensionsRequired":["KHR_materials_anisotropy"],"#,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":0.75,"anisotropyRotation":1.5707964}}}]"#,
            0,
            true,
            0.75,
            core::f32::consts::FRAC_PI_2,
        ),
        (
            r#""extensionsUsed":["KHR_materials_anisotropy"],"#,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":1.0,"anisotropyRotation":-0.5}}},{}]"#,
            1,
            false,
            0.0,
            0.0,
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (root_fields, materials, selected, present, expected_strength, expected_rotation) in cases {
        let bytes = tangent_triangle_glb_with_extension_materials(
            root_fields,
            materials,
            selected,
            true,
            true,
        );
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        let material = upload.material();
        assert_eq!(material.has_anisotropy(), present);
        assert_eq!(
            material.anisotropy_strength().to_bits(),
            expected_strength.to_bits()
        );
        assert_eq!(
            material.anisotropy_rotation().to_bits(),
            expected_rotation.to_bits()
        );
        let (expected_sin, expected_cos) = expected_rotation.sin_cos();
        assert_eq!(
            material.anisotropy_rotation_cos_sin().map(f32::to_bits),
            [expected_cos, expected_sin].map(f32::to_bits)
        );
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn malformed_or_forbidden_anisotropy_never_receives_a_proxy() {
    let declared = r#""extensionsUsed":["KHR_materials_anisotropy"],"#;
    let cases = [
        ("", r#"[{"extensions":{"KHR_materials_anisotropy":{}}}]"#),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":null}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":[]}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":"1"}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":-0.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":1.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":1e100}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyRotation":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyRotation":"0"}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyRotation":1e100}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyTexture":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyTexture":{}}}}]"#,
        ),
        (
            declared,
            r#"[{}, {"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":2.0}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_anisotropy","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_anisotropy":{},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_anisotropy","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{"extensions":{"KHR_materials_anisotropy":{},"KHR_materials_pbrSpecularGlossiness":{}}}]"#,
        ),
    ];
    for (root_fields, materials) in cases {
        let bytes =
            tangent_triangle_glb_with_extension_materials(root_fields, materials, 0, true, true);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn anisotropy_requires_defined_tangent_space_or_base_normal_texture_generation() {
    let declared = r#""extensionsUsed":["KHR_materials_anisotropy"],"#;
    let material = r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":0.5}}}]"#;

    let explicit = tangent_triangle_glb_with_extension_materials(declared, material, 0, true, true);
    let (store, hash) = process_with_proxy_policy(explicit);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);

    for (include_normals, include_tangents) in [(false, false), (true, false), (false, true)] {
        let missing = tangent_triangle_glb_with_extension_materials(
            declared,
            material,
            0,
            include_normals,
            include_tangents,
        );
        let (store, hash) = process_with_proxy_policy(missing);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        let diagnostic = &store.record(hash).unwrap().diagnostics[0];
        assert_eq!(diagnostic.code, AssetDiagnosticCode::InvalidTangent);
        assert_eq!(diagnostic.location, "glb.decoded.anisotropy_tangent_space");
    }

    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let generated = anisotropy_textured_triangle_glb(
        &png,
        r#""anisotropyStrength":0.5"#,
        r#""source":0"#,
        r#", "extensionsUsed":["KHR_materials_anisotropy"]"#,
        true,
        false,
    );
    let (store, hash) = process_with_proxy_policy(generated);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert!(upload.material().has_anisotropy());
    let expected_tangent = [1.0_f32, 0.0, 0.0, 1.0].map(f32::to_bits);
    assert!(
        upload.vertices().iter().all(|vertex| {
            vertex.tangent.map(|value| value.get().to_bits()) == expected_tangent
        })
    );
}

#[test]
fn anisotropy_texture_is_retained_only_after_info_root_and_coordinate_validation() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let root = r#", "extensionsUsed":["KHR_materials_anisotropy","KHR_texture_transform"], "samplers":[{"magFilter":9728,"minFilter":9729,"wrapS":33071,"wrapT":33648}]"#;
    let valid = anisotropy_textured_triangle_glb(
        &png,
        r#""anisotropyStrength":0.5,"anisotropyTexture":{"index":0,"extensions":{"KHR_texture_transform":{"offset":[0.25,-0.5],"scale":[2,3]}}}"#,
        r#""sampler":0,"source":0"#,
        root,
        true,
        true,
    );
    let (store, hash) = process_with_proxy_policy(valid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_retained_anisotropy_texture(&upload);

    let dangling = anisotropy_textured_triangle_glb(
        &png,
        r#""anisotropyTexture":{"index":1}"#,
        r#""source":0"#,
        root,
        true,
        true,
    );
    let (store, hash) = process_with_proxy_policy(dangling);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let missing_coordinates = anisotropy_textured_triangle_glb(
        &png,
        r#""anisotropyTexture":{"index":0}"#,
        r#""source":0"#,
        root,
        false,
        true,
    );
    let (store, hash) = process_with_proxy_policy(missing_coordinates);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );

    let transformed = anisotropy_textured_triangle_glb(
        &png,
        r#""anisotropyTexture":{"index":0,"extensions":{"KHR_texture_transform":{"texCoord":1}}}"#,
        r#""source":0"#,
        r#", "extensionsUsed":["KHR_materials_anisotropy","KHR_texture_transform"]"#,
        true,
        true,
    );
    let (store, hash) = process_with_proxy_policy(transformed);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );

    let overflowing_transform = anisotropy_textured_triangle_glb(
        &png,
        r#""anisotropyTexture":{"index":0,"extensions":{"KHR_texture_transform":{"offset":[3.4028235e38,0],"scale":[3.4028235e38,1]}}}"#,
        r#""source":0"#,
        r#", "extensionsUsed":["KHR_materials_anisotropy","KHR_texture_transform"]"#,
        true,
        true,
    );
    let (store, hash) = process_with_proxy_policy(overflowing_transform);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    let diagnostic = &store.record(hash).unwrap().diagnostics[0];
    assert_eq!(diagnostic.code, AssetDiagnosticCode::InvalidTexcoord);
    assert_eq!(diagnostic.location, "glb.decoded.texture_transform");
}

fn assert_retained_anisotropy_texture(upload: &AssetUploadJob) {
    assert!(upload.material().has_anisotropy_texture());
    assert_eq!(
        upload.material().anisotropy_texture_coordinate_set(),
        Some(0)
    );
    assert_eq!(
        upload
            .material()
            .anisotropy_texture_transform()
            .unwrap()
            .affine_rows(),
        [[2.0, 0.0, 0.25, 0.0], [0.0, 3.0, -0.5, 0.0]]
    );
    let anisotropy_sampler = upload.material().anisotropy_sampler().unwrap();
    assert_eq!(anisotropy_sampler.mag_filter(), AssetSamplerFilter::Nearest);
    assert_eq!(
        anisotropy_sampler.min_filter(),
        AssetSamplerMinFilter::Linear
    );
    assert_eq!(anisotropy_sampler.wrap_s(), AssetSamplerWrap::ClampToEdge);
    assert_eq!(
        anisotropy_sampler.wrap_t(),
        AssetSamplerWrap::MirroredRepeat
    );
    assert_eq!(
        upload
            .material()
            .normal_texture_transform()
            .unwrap()
            .affine_rows(),
        [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]]
    );
    let texture = upload.anisotropy_texture().unwrap();
    assert_eq!((texture.width(), texture.height()), (1, 1));
    assert_eq!(texture.rgba8(), &[128, 128, 255, 255]);
}

#[test]
fn anisotropy_texture_accounts_shared_and_distinct_cpu_images_exactly() {
    let normal_texel = [128, 128, 255, 255];
    let anisotropy_texel = [255, 127, 64, 7];
    let normal_png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &normal_texel,
    );
    let anisotropy_png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &anisotropy_texel,
    );
    for (shared_image, expected_bytes) in [(true, 220), (false, 224)] {
        let bytes =
            dual_anisotropy_textured_triangle_glb(&normal_png, &anisotropy_png, shared_image);
        let hash = content_hash(&bytes);
        let mut exact_config = AssetStoreConfig::default();
        exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes).unwrap();
        exact_config.limits.max_resident_cpu_bytes = NonZeroU64::new(expected_bytes).unwrap();
        let mut store = AssetStore::new(exact_config);
        store.enqueue(hash, bytes.clone()).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        assert_eq!(store.record(hash).unwrap().decoded_bytes, expected_bytes);
        assert_eq!(store.stats().resident_cpu_bytes, expected_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(upload.normal_texture().unwrap().rgba8(), normal_texel);
        assert_eq!(
            upload.anisotropy_texture().unwrap().rgba8(),
            if shared_image {
                normal_texel
            } else {
                anisotropy_texel
            }
        );
        let eviction = store.evict(hash);
        assert_eq!(eviction.removed_textures, 2);
        assert_eq!(eviction.released_resident_cpu_bytes, expected_bytes);

        let mut narrow_config = exact_config;
        narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes - 1).unwrap();
        let mut narrow = AssetStore::new(narrow_config);
        narrow.enqueue(hash, bytes).unwrap();
        assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
        assert_eq!(narrow.stats().resident_cpu_bytes, 0);
    }
}

#[test]
fn wider_anisotropy_payload_proxies_only_after_supported_fields_validate() {
    let declared = r#""extensionsUsed":["KHR_materials_anisotropy"],"#;
    let wider = tangent_triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":0.5,"anisotropyRotation":0.25,"future":true}}}]"#,
        0,
        true,
        true,
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedExtension
    );

    let invalid = tangent_triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_anisotropy":{"anisotropyStrength":2.0,"future":true}}}]"#,
        0,
        true,
        true,
    );
    let (store, hash) = process_with_proxy_policy(invalid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn sheen_defaults_and_unit_factors_are_retained_without_accounting_growth() {
    let cases = [
        ("", r"[{}]", 0, [0.0_f32; 3], 0.0_f32),
        (
            r#""extensionsUsed":["KHR_materials_sheen"],"#,
            r#"[{"extensions":{"KHR_materials_sheen":{}}}]"#,
            0,
            [0.0; 3],
            0.0,
        ),
        (
            r#""extensionsUsed":["KHR_materials_sheen"],"extensionsRequired":["KHR_materials_sheen"],"#,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[0.25,0.5,1.0],"sheenRoughnessFactor":0.75}}}]"#,
            0,
            [0.25, 0.5, 1.0],
            0.75,
        ),
        (
            r#""extensionsUsed":["KHR_materials_sheen"],"#,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[1.0,1.0,1.0],"sheenRoughnessFactor":1.0}}},{}]"#,
            1,
            [0.0; 3],
            0.0,
        ),
    ];
    let mut decoded_bytes = Vec::new();
    let mut upload_bytes = Vec::new();
    for (root_fields, materials, selected, expected_color, expected_roughness) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, selected);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        decoded_bytes.push(store.record(hash).unwrap().decoded_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(
            upload.material().sheen_color_factor().map(f32::to_bits),
            expected_color.map(f32::to_bits)
        );
        assert_eq!(
            upload.material().sheen_roughness_factor().to_bits(),
            expected_roughness.to_bits()
        );
        upload_bytes.push(upload.byte_len());
    }
    assert!(decoded_bytes.windows(2).all(|pair| pair[0] == pair[1]));
    assert!(upload_bytes.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn malformed_or_forbidden_sheen_never_receives_a_proxy() {
    let declared = r#""extensionsUsed":["KHR_materials_sheen"],"#;
    let cases = [
        ("", r#"[{"extensions":{"KHR_materials_sheen":{}}}]"#),
        (declared, r#"[{"extensions":{"KHR_materials_sheen":null}}]"#),
        (declared, r#"[{"extensions":{"KHR_materials_sheen":[]}}]"#),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[1.0,1.0]}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[1.0,-0.1,1.0]}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[1.0,1.1,1.0]}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenRoughnessFactor":1e100}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenRoughnessFactor":-0.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorTexture":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenRoughnessTexture":{}}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorTexture":{"index":"0"}}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_sheen","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_sheen":{},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_sheen","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{"extensions":{"KHR_materials_sheen":{},"KHR_materials_pbrSpecularGlossiness":{}}}]"#,
        ),
    ];
    for (root_fields, materials) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn sheen_textures_are_retained_after_info_root_and_uv_references_validate() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[255, 128, 64, 255],
    );
    let material = r#""extensions":{"KHR_materials_sheen":{"sheenColorFactor":[0.25,0.5,1.0],"sheenRoughnessFactor":0.75,"sheenColorTexture":{"index":0},"sheenRoughnessTexture":{"index":0}}}"#;
    let fixture = |material: &str, include_texcoords| {
        material_textured_triangle_glb(
            &png,
            material,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            r#", "extensionsUsed":["KHR_materials_sheen"]"#,
            include_texcoords,
        )
    };

    let (store, hash) = process_with_proxy_policy(fixture(material, true));
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    assert_retained_sheen_textures(&store, hash);

    let (store, hash) = process_with_proxy_policy(fixture(material, false));
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );

    let transformed = r#""extensions":{"KHR_materials_sheen":{"sheenColorTexture":{"index":0,"texCoord":1,"extensions":{"KHR_texture_transform":{"texCoord":0,"offset":[0.25,-0.5],"scale":[0.5,2.0]}}}}}"#;
    let transformed = material_textured_triangle_glb(
        &png,
        transformed,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#", "extensionsUsed":["KHR_materials_sheen","KHR_texture_transform"]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(transformed);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    let transformed = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap()
        .material();
    assert_eq!(transformed.sheen_color_texture_coordinate_set(), Some(0));
    assert_eq!(
        transformed
            .sheen_color_texture_transform()
            .unwrap()
            .affine_rows(),
        [[0.5, 0.0, 0.25, 0.0], [0.0, 2.0, -0.5, 0.0]]
    );

    let missing_transformed_coordinates = r#""extensions":{"KHR_materials_sheen":{"sheenRoughnessTexture":{"index":0,"extensions":{"KHR_texture_transform":{"texCoord":1}}}}}"#;
    let missing_transformed_coordinates = material_textured_triangle_glb(
        &png,
        missing_transformed_coordinates,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#", "extensionsUsed":["KHR_materials_sheen","KHR_texture_transform"]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(missing_transformed_coordinates);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );

    let dangling = material.replace(r#""index":0"#, r#""index":1"#);
    let (store, hash) = process_with_proxy_policy(fixture(&dangling, true));
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );
}

fn assert_retained_sheen_textures(store: &AssetStore, hash: cogniform_protocol::ContentHash) {
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(
        upload.sheen_color_texture().unwrap().rgba8(),
        &[255, 128, 64, 255]
    );
    assert_eq!(
        upload.sheen_roughness_texture().unwrap().rgba8(),
        &[255, 128, 64, 255]
    );
    let retained = upload.material();
    assert_eq!(
        retained.sheen_color_factor().map(f32::to_bits),
        [0.25, 0.5, 1.0].map(f32::to_bits)
    );
    assert_eq!(
        retained.sheen_roughness_factor().to_bits(),
        0.75_f32.to_bits()
    );
    assert_eq!(retained.sheen_color_texture_coordinate_set(), Some(0));
    assert_eq!(retained.sheen_roughness_texture_coordinate_set(), Some(0));
    assert_eq!(
        retained.sheen_color_sampler(),
        Some(AssetSampler::LINEAR_REPEAT)
    );
    assert_eq!(
        retained.sheen_roughness_sampler(),
        Some(AssetSampler::LINEAR_REPEAT)
    );
    assert_eq!(
        retained.sheen_color_texture_transform(),
        Some(AssetTextureTransform::IDENTITY)
    );
    assert_eq!(
        retained.sheen_roughness_texture_transform(),
        Some(AssetTextureTransform::IDENTITY)
    );
}

#[test]
fn wider_sheen_payload_proxies_only_after_supported_fields_validate() {
    let declared = r#""extensionsUsed":["KHR_materials_sheen"],"#;
    let wider = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[0.25,0.5,1.0],"sheenRoughnessFactor":0.75,"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedExtension
    );

    let invalid = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_sheen":{"sheenColorFactor":[0.25,2.0,1.0],"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(invalid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn malformed_or_forbidden_specular_never_receives_a_proxy() {
    let declared = r#""extensionsUsed":["KHR_materials_specular"],"#;
    let cases = [
        ("", r#"[{"extensions":{"KHR_materials_specular":{}}}]"#),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":null}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":[]}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":"1"}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":-0.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":1.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":1e100}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularColorFactor":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularColorFactor":[1.0,1.0]}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularColorFactor":[1.0,-0.1,1.0]}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularTexture":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularTexture":{}}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularTexture":{"index":"0"}}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_specular":{"specularColorTexture":{"index":0,"texCoord":-1}}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_specular"],"#,
            r#"[{"extensions":{"KHR_materials_specular":{"specularTexture":{"index":0,"extensions":{"KHR_texture_transform":{}}}}}}]"#,
        ),
        (
            declared,
            r#"[{}, {"extensions":{"KHR_materials_specular":{"specularFactor":2.0}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_specular","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_specular":{},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_specular","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{"extensions":{"KHR_materials_specular":{},"KHR_materials_pbrSpecularGlossiness":{}}}]"#,
        ),
    ];
    for (root_fields, materials) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn specular_textures_are_retained_after_info_resource_and_coordinate_validation() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[255, 255, 255, 255],
    );
    let cases = [
        (
            r#", "extensionsUsed":["KHR_materials_specular"]"#,
            r#"{"index":0}"#,
            AssetTextureTransform::IDENTITY.affine_rows(),
        ),
        (
            r#", "extensionsUsed":["KHR_materials_specular"]"#,
            r#"{"index":0,"texCoord":0}"#,
            AssetTextureTransform::IDENTITY.affine_rows(),
        ),
        (
            r#", "extensionsUsed":["KHR_materials_specular","KHR_texture_transform"]"#,
            r#"{"index":0,"texCoord":1,"extensions":{"KHR_texture_transform":{"texCoord":0,"offset":[0.25,-0.5],"scale":[0.5,2.0]}}}"#,
            [[0.5, 0.0, 0.25, 0.0], [0.0, 2.0, -0.5, 0.0]],
        ),
    ];
    for (declarations, texture_info, expected_transform) in cases {
        assert_ready_specular_texture_case(&png, declarations, texture_info, expected_transform);
    }

    let dangling = triangle_glb_with_extension_materials(
        r#""extensionsUsed":["KHR_materials_specular"],"#,
        r#"[{"extensions":{"KHR_materials_specular":{"specularTexture":{"index":0}}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(dangling);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let unused_dangling = triangle_glb_with_extension_materials(
        r#""extensionsUsed":["KHR_materials_specular"],"#,
        r#"[{"extensions":{"KHR_materials_specular":{"specularColorTexture":{"index":0}}}},{}]"#,
        1,
    );
    let (store, hash) = process_with_proxy_policy(unused_dangling);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let missing_coordinates = material_textured_triangle_glb(
        &png,
        r#""extensions":{"KHR_materials_specular":{"specularColorTexture":{"index":0,"texCoord":0}}}"#,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#", "extensionsUsed":["KHR_materials_specular"]"#,
        false,
    );
    let (store, hash) = process_with_proxy_policy(missing_coordinates);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );

    let unsupported_unused_coordinate = material_list_textured_triangle_glb(
        &png,
        r#"[{"extensions":{"KHR_materials_specular":{"specularTexture":{"index":0}}}},{"extensions":{"KHR_materials_specular":{"specularTexture":{"index":0,"texCoord":2}}}}]"#,
        0,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#", "extensionsUsed":["KHR_materials_specular"]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(unsupported_unused_coordinate);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedFeature
    );
}

fn assert_ready_specular_texture_case(
    png: &[u8],
    declarations: &str,
    texture_info: &str,
    expected_transform: [[f32; 4]; 2],
) {
    let material = format!(
        r#""extensions":{{"KHR_materials_specular":{{"specularTexture":{texture_info},"specularColorTexture":{texture_info}}}}}"#
    );
    let bytes = material_textured_triangle_glb(
        png,
        &material,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        declarations,
        true,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    let record = store.record(hash).unwrap();
    assert_eq!(record.state, AssetState::Ready);
    assert_eq!(record.decoded_bytes, 220);
    assert!(record.diagnostics.is_empty());
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.specular_texture().unwrap().rgba8(), [255; 4]);
    assert_eq!(upload.specular_color_texture().unwrap().rgba8(), [255; 4]);
    let material = upload.material();
    assert!(material.has_specular_texture());
    assert!(material.has_specular_color_texture());
    assert_eq!(material.specular_texture_coordinate_set(), Some(0));
    assert_eq!(material.specular_color_texture_coordinate_set(), Some(0));
    assert_eq!(
        material.specular_sampler(),
        Some(AssetSampler::LINEAR_REPEAT)
    );
    assert_eq!(
        material.specular_color_sampler(),
        Some(AssetSampler::LINEAR_REPEAT)
    );
    assert_eq!(
        material.specular_texture_transform().unwrap().affine_rows(),
        expected_transform
    );
    assert_eq!(
        material
            .specular_color_texture_transform()
            .unwrap()
            .affine_rows(),
        expected_transform
    );
}

#[test]
fn wider_specular_payload_proxies_only_after_numeric_fields_validate() {
    let declared = r#""extensionsUsed":["KHR_materials_specular"],"#;
    let wider = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":0.5,"specularColorFactor":[2.0,0.5,1.0],"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedExtension
    );

    let invalid = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_specular":{"specularFactor":2.0,"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(invalid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn malformed_or_forbidden_ior_never_receives_a_proxy() {
    let declared = r#""extensionsUsed":["KHR_materials_ior"],"#;
    let cases = [
        ("", r#"[{"extensions":{"KHR_materials_ior":{}}}]"#),
        (declared, r#"[{"extensions":{"KHR_materials_ior":null}}]"#),
        (declared, r#"[{"extensions":{"KHR_materials_ior":[]}}]"#),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":"1.5"}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":true}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":[]}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":{}}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":-0.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":0.5}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":0.99999994}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":1e100}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":1.5},"KHR_materials_unlit":{"future":true}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","KHR_materials_unlit"],"#,
            r#"[{}, {"extensions":{"KHR_materials_ior":{},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{},"KHR_materials_pbrSpecularGlossiness":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":2.0},"KHR_materials_pbrSpecularGlossiness":{"future":true}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{},"KHR_materials_pbrSpecularGlossiness":null}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","KHR_materials_pbrSpecularGlossiness"],"#,
            r#"[{}, {"extensions":{"KHR_materials_ior":{},"KHR_materials_pbrSpecularGlossiness":{}}}]"#,
        ),
        (
            declared,
            r#"[{}, {"extensions":{"KHR_materials_ior":{"ior":0.5}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_ior","EXT_other"],"#,
            r#"[{"extensions":{"KHR_materials_ior":{"ior":0.5},"EXT_other":{}}}]"#,
        ),
    ];
    for (root_fields, materials) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn wider_ior_payload_proxies_only_after_supported_fields_validate() {
    let declared = r#""extensionsUsed":["KHR_materials_ior"],"#;
    let wider = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_ior":{"ior":1.33,"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedExtension
    );

    for payload in [
        r#"{"ior":0.5,"future":true}"#,
        r#"{"ior":1.33,"future":true,"extensions":{"EXT_other":null}}"#,
    ] {
        let materials = format!(r#"[{{"extensions":{{"KHR_materials_ior":{payload}}}}}]"#);
        let root = if payload.contains("EXT_other") {
            r#""extensionsUsed":["KHR_materials_ior","EXT_other"],"#
        } else {
            declared
        };
        let bytes = triangle_glb_with_extension_materials(root, &materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn malformed_or_unlit_emissive_strength_never_receives_a_proxy() {
    let declared = r#""extensionsUsed":["KHR_materials_emissive_strength"],"#;
    let cases = [
        (
            "",
            r#"[{"extensions":{"KHR_materials_emissive_strength":{}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":null}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":[]}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":null}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":"2"}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":true}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":[]}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":{}}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":-0.1}}}]"#,
        ),
        (
            declared,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":1e100}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":2.0},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength","KHR_materials_unlit"],"#,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{},"KHR_materials_unlit":{"future":true}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength","KHR_materials_unlit"],"#,
            r#"[{}, {"extensions":{"KHR_materials_emissive_strength":{},"KHR_materials_unlit":{}}}]"#,
        ),
        (
            declared,
            r#"[{}, {"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":null}}}]"#,
        ),
        (
            r#""extensionsUsed":["KHR_materials_emissive_strength","EXT_other"],"#,
            r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":null},"EXT_other":{}}}]"#,
        ),
    ];
    for (root_fields, materials) in cases {
        let bytes = triangle_glb_with_extension_materials(root_fields, materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn wider_emissive_strength_payload_proxies_only_after_supported_fields_validate() {
    let declared = r#""extensionsUsed":["KHR_materials_emissive_strength"],"#;
    let wider = triangle_glb_with_extension_materials(
        declared,
        r#"[{"extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":2.0,"future":true}}}]"#,
        0,
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedExtension
    );

    for payload in [
        r#"{"emissiveStrength":null,"future":true}"#,
        r#"{"emissiveStrength":2.0,"future":true,"extensions":{"EXT_other":null}}"#,
    ] {
        let materials =
            format!(r#"[{{"extensions":{{"KHR_materials_emissive_strength":{payload}}}}}]"#);
        let root = if payload.contains("EXT_other") {
            r#""extensionsUsed":["KHR_materials_emissive_strength","EXT_other"],"#
        } else {
            declared
        };
        let bytes = triangle_glb_with_extension_materials(root, &materials, 0);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn emissive_texture_is_typed_bounded_and_retained_with_exact_accounting() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 64, 32, 7],
    );
    let bytes = emissive_texture_glb(&png, r#"{"index":0,"texCoord":0}"#, true);
    let hash = content_hash(&bytes);
    let mut config = AssetStoreConfig::default();
    config.limits.max_asset_decoded_bytes = NonZeroU64::new(220).unwrap();
    config.limits.max_resident_cpu_bytes = NonZeroU64::new(220).unwrap();
    let mut store = AssetStore::new(config);
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(store.record(hash).unwrap().decoded_bytes, 220);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert!(upload.material().has_emissive_texture());
    assert!(!upload.material().has_base_color_texture());
    assert!(!upload.material().has_metallic_roughness_texture());
    assert!(!upload.material().has_normal_texture());
    assert_eq!(upload.emissive_texture().unwrap().rgba8(), [128, 64, 32, 7]);
    assert_eq!(upload.byte_len(), 3 * ASSET_VERTEX_BYTES);
    let eviction = store.evict(hash);
    assert_eq!(eviction.removed_textures, 1);
    assert_eq!(eviction.released_resident_cpu_bytes, 220);
}

#[test]
fn malformed_emissive_texture_roles_reject_without_proxy() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    let cases = [
        (
            emissive_texture_glb(&png, "null", true),
            AssetDiagnosticCode::InvalidJson,
        ),
        (
            emissive_texture_glb(&png, r#"{"index":"zero"}"#, true),
            AssetDiagnosticCode::InvalidJson,
        ),
        (
            emissive_texture_glb(&png, r#"{"index":0,"texCoord":"zero"}"#, true),
            AssetDiagnosticCode::InvalidJson,
        ),
        (
            emissive_texture_glb(&png, r#"{"index":999}"#, true),
            AssetDiagnosticCode::InvalidBufferRange,
        ),
        (
            emissive_texture_glb(&png, r#"{"index":0}"#, false),
            AssetDiagnosticCode::InvalidTexcoord,
        ),
    ];
    for (bytes, expected) in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(store.record(hash).unwrap().diagnostics[0].code, expected);
    }
}

#[test]
fn valid_but_unsupported_emissive_texture_shapes_obey_proxy_policy() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    let missing_selected_coordinates =
        emissive_texture_glb(&png, r#"{"index":0,"texCoord":1}"#, true);
    let (store, hash) = process_with_proxy_policy(missing_selected_coordinates);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );

    let cases = [
        material_textured_triangle_glb(
            &png,
            r#""pbrMetallicRoughness":{},"emissiveTexture":{"index":0}"#,
            r#"{"source":0},{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        ),
        material_textured_triangle_glb(
            &png,
            r#""pbrMetallicRoughness":{},"emissiveTexture":{"index":0}"#,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        ),
    ];
    for bytes in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::UnsupportedFeature
        );
        assert!(
            !store
                .upload_job(AssetMeshKey {
                    content_hash: hash,
                    mesh_index: 0,
                })
                .unwrap()
                .material()
                .has_emissive_texture()
        );
    }
}

#[test]
fn malformed_unused_or_mixed_emissive_resources_never_proxy() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    let material = r#""pbrMetallicRoughness":{},"emissiveTexture":{"index":0}"#;
    let cases = [
        (
            material_textured_triangle_glb(
                &png,
                material,
                r#"{"source":0},{}"#,
                r#"{"bufferView":2,"mimeType":"image/png"}"#,
                "",
                true,
            ),
            AssetDiagnosticCode::InvalidJson,
        ),
        (
            material_textured_triangle_glb(
                &png,
                material,
                r#"{"source":0},{"source":999}"#,
                r#"{"bufferView":2,"mimeType":"image/png"}"#,
                "",
                true,
            ),
            AssetDiagnosticCode::InvalidBufferRange,
        ),
        (
            material_textured_triangle_glb(
                &png,
                material,
                r#"{"source":0}"#,
                r#"{"bufferView":2,"mimeType":"image/png"},{"bufferView":999,"mimeType":"image/png"}"#,
                "",
                true,
            ),
            AssetDiagnosticCode::InvalidBufferRange,
        ),
        (
            material_textured_triangle_glb(
                &png,
                material,
                r#"{"source":0}"#,
                r#"{"bufferView":2,"mimeType":"image/png"},{"bufferView":0,"mimeType":"image/png"}"#,
                "",
                true,
            ),
            AssetDiagnosticCode::InvalidImage,
        ),
        (
            emissive_texture_glb(b"not a png", r#"{"index":0,"texCoord":1}"#, true),
            AssetDiagnosticCode::InvalidImage,
        ),
    ];
    for (bytes, expected) in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(store.record(hash).unwrap().diagnostics[0].code, expected);
    }
}

#[test]
fn unsupported_resources_do_not_mask_malformed_emissive_roles() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    let cases = [
        (
            material_textured_triangle_glb(
                &png,
                r#""pbrMetallicRoughness":{},"emissiveTexture":{"index":999}"#,
                r#"{"source":0}"#,
                r#"{"uri":"texture.png"}"#,
                "",
                true,
            ),
            AssetDiagnosticCode::InvalidBufferRange,
        ),
        (
            material_textured_triangle_glb(
                &png,
                r#""pbrMetallicRoughness":{},"emissiveTexture":{"index":0}"#,
                r#"{"source":0}"#,
                r#"{"uri":"texture.png"}"#,
                "",
                false,
            ),
            AssetDiagnosticCode::InvalidTexcoord,
        ),
        (
            material_textured_triangle_glb(
                &png,
                r#""pbrMetallicRoughness":{},"emissiveTexture":{"index":999}"#,
                r#"{"source":0}"#,
                r#"{"bufferView":2,"mimeType":"image/png"}"#,
                r#","samplers":[{}]"#,
                true,
            ),
            AssetDiagnosticCode::InvalidBufferRange,
        ),
    ];
    for (bytes, expected) in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(store.record(hash).unwrap().diagnostics[0].code, expected);
    }
}

#[test]
fn embedded_rgba_and_rgb_base_color_textures_are_bounded_and_retained() {
    let rgba = rgba_texture_glb(
        &[
            [255, 0, 0, 255],
            [0, 255, 0, 128],
            [0, 0, 255, 64],
            [255, 255, 255, 0],
        ],
        2,
        2,
    );
    let rgba_hash = content_hash(&rgba);
    let mut rgba_store = AssetStore::default();
    rgba_store.enqueue(rgba_hash, rgba).unwrap();
    assert_eq!(rgba_store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(rgba_store.record(rgba_hash).unwrap().decoded_bytes, 232);
    assert_eq!(rgba_store.stats().resident_cpu_bytes, 232);
    let upload = rgba_store
        .upload_job(AssetMeshKey {
            content_hash: rgba_hash,
            mesh_index: 0,
        })
        .unwrap();
    assert!(upload.material().has_base_color_texture());
    let texture = upload.base_color_texture().unwrap();
    assert_eq!(
        (texture.width(), texture.height(), texture.byte_len()),
        (2, 2, 16)
    );
    assert_eq!(
        texture.rgba8(),
        [
            255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 64, 255, 255, 255, 0,
        ]
    );
    let rgba_eviction = rgba_store.evict(rgba_hash);
    assert_eq!(rgba_eviction.removed_meshes, 1);
    assert_eq!(rgba_eviction.removed_textures, 1);
    assert_eq!(rgba_eviction.released_resident_cpu_bytes, 232);
    assert_eq!(rgba_store.stats().resident_cpu_bytes, 0);

    let rgb_png = encode_png(
        2,
        1,
        png::ColorType::Rgb,
        png::BitDepth::Eight,
        &[10, 20, 30, 40, 50, 60],
    );
    let expanded = textured_triangle_glb(
        &rgb_png,
        r#""baseColorTexture":{"index":0,"texCoord":0}"#,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        "",
        true,
    );
    let expanded_hash = content_hash(&expanded);
    let mut expanded_store = AssetStore::default();
    expanded_store.enqueue(expanded_hash, expanded).unwrap();
    assert_eq!(
        expanded_store.process_next().unwrap().state,
        AssetState::Ready
    );
    assert_eq!(
        expanded_store
            .upload_job(AssetMeshKey {
                content_hash: expanded_hash,
                mesh_index: 0,
            })
            .unwrap()
            .base_color_texture()
            .unwrap()
            .rgba8(),
        [10, 20, 30, 255, 40, 50, 60, 255]
    );
}

#[test]
fn source_tangent_normal_texture_is_typed_normalized_and_retained() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 255, 255, 7],
    );
    let bytes = normal_textured_triangle_glb(
        &png,
        NormalTexturedFixture {
            tangents: [[2.0, 0.0, 0.0, -1.0]; 3],
            normal_texture_fields: r#""index":0,"texCoord":0,"scale":0.25"#,
            ..NormalTexturedFixture::default()
        },
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(store.record(hash).unwrap().decoded_bytes, 220);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert!(!upload.material().has_base_color_texture());
    assert!(upload.base_color_texture().is_none());
    assert!(upload.material().has_normal_texture());
    assert_eq!(
        upload.material().normal_scale().to_bits(),
        0.25_f32.to_bits()
    );
    assert_eq!(upload.normal_texture().unwrap().rgba8(), [128, 255, 255, 7]);
    for vertex in upload.vertices() {
        assert_eq!(
            vertex.tangent.map(|value| value.get().to_bits()),
            [1.0_f32, 0.0, 0.0, -1.0].map(f32::to_bits)
        );
    }
    let eviction = store.evict(hash);
    assert_eq!(eviction.removed_textures, 1);
    assert_eq!(eviction.released_resident_cpu_bytes, 220);
}

#[test]
fn metallic_roughness_texture_is_linear_role_metadata_with_exact_texels() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[17, 64, 192, 231],
    );
    let bytes = textured_triangle_glb(
        &png,
        r#""metallicFactor":0.75,"roughnessFactor":0.5,"metallicRoughnessTexture":{"index":0,"texCoord":0}"#,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        "",
        true,
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(store.record(hash).unwrap().decoded_bytes, 220);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert!(!upload.material().has_base_color_texture());
    assert!(upload.material().has_metallic_roughness_texture());
    assert!(!upload.material().has_normal_texture());
    assert_eq!(
        upload.material().roughness().get().to_bits(),
        0.5_f32.to_bits()
    );
    assert_eq!(
        upload.material().metallic().get().to_bits(),
        0.75_f32.to_bits()
    );
    assert_eq!(
        upload.metallic_roughness_texture().unwrap().rgba8(),
        [17, 64, 192, 231]
    );
}

#[test]
fn dual_texture_roles_account_shared_and_distinct_images_exactly() {
    let base_png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[255, 0, 0, 255],
    );
    let normal_png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    for (shared_image, expected_bytes) in [(true, 220), (false, 224)] {
        let bytes = dual_textured_triangle_glb(&base_png, &normal_png, shared_image);
        let hash = content_hash(&bytes);
        let mut exact_config = AssetStoreConfig::default();
        exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes).unwrap();
        exact_config.limits.max_resident_cpu_bytes = NonZeroU64::new(expected_bytes).unwrap();
        let mut store = AssetStore::new(exact_config);
        store.enqueue(hash, bytes.clone()).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        assert_eq!(store.record(hash).unwrap().decoded_bytes, expected_bytes);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert!(upload.base_color_texture().is_some());
        assert!(upload.normal_texture().is_some());
        if shared_image {
            assert_eq!(
                upload.base_color_texture().unwrap().rgba8(),
                upload.normal_texture().unwrap().rgba8()
            );
        } else {
            assert_ne!(
                upload.base_color_texture().unwrap().rgba8(),
                upload.normal_texture().unwrap().rgba8()
            );
        }
        let eviction = store.evict(hash);
        assert_eq!(eviction.removed_textures, 2);
        assert_eq!(eviction.released_resident_cpu_bytes, expected_bytes);

        let mut narrow_config = exact_config;
        narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes - 1).unwrap();
        let mut narrow = AssetStore::new(narrow_config);
        narrow.enqueue(hash, bytes).unwrap();
        assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
        assert_eq!(narrow.stats().resident_cpu_bytes, 0);
        assert_eq!(
            narrow.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::ByteLimitExceeded
        );
    }
}

#[test]
fn three_texture_roles_count_shared_cpu_images_once_and_roles_exactly() {
    let base_png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[255, 0, 0, 255],
    );
    let metallic_roughness_png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[7, 64, 192, 9],
    );
    let normal_png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    for (shared_image, expected_bytes) in [(true, 220), (false, 228)] {
        let bytes = triple_textured_triangle_glb(
            &base_png,
            &metallic_roughness_png,
            &normal_png,
            shared_image,
        );
        let hash = content_hash(&bytes);
        let mut exact_config = AssetStoreConfig::default();
        exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes).unwrap();
        exact_config.limits.max_resident_cpu_bytes = NonZeroU64::new(expected_bytes).unwrap();
        let mut store = AssetStore::new(exact_config);
        store.enqueue(hash, bytes.clone()).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert!(upload.base_color_texture().is_some());
        assert!(upload.metallic_roughness_texture().is_some());
        assert!(upload.normal_texture().is_some());
        if shared_image {
            assert_eq!(
                upload.base_color_texture().unwrap().rgba8(),
                upload.metallic_roughness_texture().unwrap().rgba8()
            );
        }
        let eviction = store.evict(hash);
        assert_eq!(eviction.removed_textures, 3);
        assert_eq!(eviction.released_resident_cpu_bytes, expected_bytes);

        let mut narrow_config = exact_config;
        narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes - 1).unwrap();
        let mut narrow = AssetStore::new(narrow_config);
        narrow.enqueue(hash, bytes).unwrap();
        assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
        assert_eq!(narrow.stats().resident_cpu_bytes, 0);
    }
}

#[test]
fn four_texture_roles_count_shared_cpu_images_once_and_roles_exactly() {
    let images = [
        encode_png(
            1,
            1,
            png::ColorType::Rgba,
            png::BitDepth::Eight,
            &[255, 0, 0, 255],
        ),
        encode_png(
            1,
            1,
            png::ColorType::Rgba,
            png::BitDepth::Eight,
            &[7, 64, 192, 9],
        ),
        encode_png(
            1,
            1,
            png::ColorType::Rgba,
            png::BitDepth::Eight,
            &[128, 128, 255, 255],
        ),
        encode_png(
            1,
            1,
            png::ColorType::Rgba,
            png::BitDepth::Eight,
            &[32, 64, 128, 3],
        ),
    ];
    for (shared_image, expected_bytes) in [(true, 220), (false, 232)] {
        let bytes = four_textured_triangle_glb(images.each_ref().map(Vec::as_slice), shared_image);
        let hash = content_hash(&bytes);
        let mut exact_config = AssetStoreConfig::default();
        exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes).unwrap();
        exact_config.limits.max_resident_cpu_bytes = NonZeroU64::new(expected_bytes).unwrap();
        let mut store = AssetStore::new(exact_config);
        store.enqueue(hash, bytes.clone()).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert!(upload.base_color_texture().is_some());
        assert!(upload.emissive_texture().is_some());
        assert!(upload.metallic_roughness_texture().is_some());
        assert!(upload.normal_texture().is_some());
        if shared_image {
            assert_eq!(
                upload.base_color_texture().unwrap().rgba8(),
                upload.emissive_texture().unwrap().rgba8()
            );
        } else {
            assert_eq!(upload.emissive_texture().unwrap().rgba8(), [32, 64, 128, 3]);
        }
        let eviction = store.evict(hash);
        assert_eq!(eviction.removed_textures, 4);
        assert_eq!(eviction.released_resident_cpu_bytes, expected_bytes);

        let mut narrow_config = exact_config;
        narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes - 1).unwrap();
        let mut narrow = AssetStore::new(narrow_config);
        narrow.enqueue(hash, bytes).unwrap();
        assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
        assert_eq!(narrow.stats().resident_cpu_bytes, 0);
    }
}

#[test]
fn six_texture_roles_retain_independent_specular_state_and_exact_accounting() {
    let texels = [
        [255, 0, 0, 255],
        [7, 64, 192, 9],
        [128, 128, 255, 255],
        [32, 64, 128, 3],
        [9, 8, 7, 64],
        [128, 64, 32, 200],
    ];
    let images =
        texels.map(|texel| encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &texel));
    for (shared_image, expected_bytes) in [(true, 220), (false, 240)] {
        let bytes = six_textured_triangle_glb(images.each_ref().map(Vec::as_slice), shared_image);
        let hash = content_hash(&bytes);
        let mut exact_config = AssetStoreConfig::default();
        exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes).unwrap();
        exact_config.limits.max_resident_cpu_bytes = NonZeroU64::new(expected_bytes).unwrap();
        let mut store = AssetStore::new(exact_config);
        store.enqueue(hash, bytes.clone()).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        assert_eq!(store.record(hash).unwrap().decoded_bytes, expected_bytes);
        assert_eq!(store.stats().resident_cpu_bytes, expected_bytes);

        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        let uploaded_texels = [
            upload.base_color_texture().unwrap().rgba8(),
            upload.metallic_roughness_texture().unwrap().rgba8(),
            upload.normal_texture().unwrap().rgba8(),
            upload.emissive_texture().unwrap().rgba8(),
            upload.specular_texture().unwrap().rgba8(),
            upload.specular_color_texture().unwrap().rgba8(),
        ];
        assert_eq!(
            uploaded_texels,
            if shared_image { [texels[0]; 6] } else { texels }
        );

        let material = upload.material();
        assert_eq!(material.specular_texture_coordinate_set(), Some(0));
        assert_eq!(material.specular_color_texture_coordinate_set(), Some(1));
        assert_eq!(
            material.specular_texture_transform().unwrap().affine_rows(),
            [[0.5, 0.0, 0.25, 0.0], [0.0, 2.0, -0.5, 0.0]]
        );
        assert_eq!(
            material
                .specular_color_texture_transform()
                .unwrap()
                .affine_rows(),
            [[2.0, 0.0, -0.25, 0.0], [0.0, 0.25, 0.75, 0.0]]
        );
        assert_eq!(
            material.specular_sampler().map(|sampler| (
                sampler.mag_filter(),
                sampler.min_filter(),
                sampler.wrap_s(),
                sampler.wrap_t(),
            )),
            Some((
                AssetSamplerFilter::Nearest,
                AssetSamplerMinFilter::NearestMipmapLinear,
                AssetSamplerWrap::MirroredRepeat,
                AssetSamplerWrap::ClampToEdge,
            ))
        );
        assert_eq!(
            material.specular_color_sampler().map(|sampler| (
                sampler.mag_filter(),
                sampler.min_filter(),
                sampler.wrap_s(),
                sampler.wrap_t(),
            )),
            Some((
                AssetSamplerFilter::Linear,
                AssetSamplerMinFilter::LinearMipmapNearest,
                AssetSamplerWrap::ClampToEdge,
                AssetSamplerWrap::MirroredRepeat,
            ))
        );

        let eviction = store.evict(hash);
        assert_eq!(eviction.removed_textures, 6);
        assert_eq!(eviction.released_resident_cpu_bytes, expected_bytes);

        let mut narrow_config = exact_config;
        narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes - 1).unwrap();
        let mut narrow = AssetStore::new(narrow_config);
        narrow.enqueue(hash, bytes).unwrap();
        assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
        assert_eq!(narrow.stats().resident_cpu_bytes, 0);
    }
}

#[test]
fn nine_texture_roles_retain_independent_clearcoat_state_and_exact_accounting() {
    let texels = [
        [255, 0, 0, 255],
        [7, 64, 192, 9],
        [128, 128, 255, 255],
        [32, 64, 128, 3],
        [9, 8, 7, 64],
        [128, 64, 32, 200],
        [17, 23, 29, 31],
        [37, 41, 43, 47],
        [96, 160, 255, 53],
    ];
    let images =
        texels.map(|texel| encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &texel));
    for (shared_image, expected_bytes) in [(true, 220), (false, 252)] {
        let bytes = nine_textured_triangle_glb(images.each_ref().map(Vec::as_slice), shared_image);
        let hash = content_hash(&bytes);
        let mut exact_config = AssetStoreConfig::default();
        exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes).unwrap();
        exact_config.limits.max_resident_cpu_bytes = NonZeroU64::new(expected_bytes).unwrap();
        let mut store = AssetStore::new(exact_config);
        store.enqueue(hash, bytes.clone()).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        assert_eq!(store.record(hash).unwrap().decoded_bytes, expected_bytes);
        assert_eq!(store.stats().resident_cpu_bytes, expected_bytes);

        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        let uploaded_texels = [
            upload.base_color_texture().unwrap().rgba8(),
            upload.metallic_roughness_texture().unwrap().rgba8(),
            upload.normal_texture().unwrap().rgba8(),
            upload.emissive_texture().unwrap().rgba8(),
            upload.specular_texture().unwrap().rgba8(),
            upload.specular_color_texture().unwrap().rgba8(),
            upload.clearcoat_texture().unwrap().rgba8(),
            upload.clearcoat_roughness_texture().unwrap().rgba8(),
            upload.clearcoat_normal_texture().unwrap().rgba8(),
        ];
        assert_eq!(
            uploaded_texels,
            if shared_image { [texels[0]; 9] } else { texels }
        );

        let material = upload.material();
        assert_nine_role_clearcoat_state(&material);

        let eviction = store.evict(hash);
        assert_eq!(eviction.removed_textures, 9);
        assert_eq!(eviction.released_resident_cpu_bytes, expected_bytes);

        let mut narrow_config = exact_config;
        narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(expected_bytes - 1).unwrap();
        let mut narrow = AssetStore::new(narrow_config);
        narrow.enqueue(hash, bytes).unwrap();
        assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
        assert_eq!(narrow.stats().resident_cpu_bytes, 0);
    }
}

fn assert_nine_role_clearcoat_state(material: &AssetMaterial) {
    for coordinate_set in [
        material.clearcoat_texture_coordinate_set(),
        material.clearcoat_roughness_texture_coordinate_set(),
        material.clearcoat_normal_texture_coordinate_set(),
    ] {
        assert_eq!(coordinate_set, Some(1));
    }
    assert_eq!(
        material
            .clearcoat_texture_transform()
            .unwrap()
            .affine_rows(),
        [[0.5, 0.0, 0.25, 0.0], [0.0, 2.0, -0.5, 0.0]]
    );
    assert_eq!(
        material
            .clearcoat_roughness_texture_transform()
            .unwrap()
            .affine_rows(),
        [[2.0, 0.0, -0.25, 0.0], [0.0, 0.25, 0.75, 0.0]]
    );
    assert_eq!(
        material.clearcoat_normal_texture_transform(),
        Some(AssetTextureTransform::IDENTITY)
    );
    assert_eq!(
        material.clearcoat_normal_scale().to_bits(),
        (-0.5_f32).to_bits()
    );
    let sampler_state = |sampler: AssetSampler| {
        (
            sampler.mag_filter(),
            sampler.min_filter(),
            sampler.wrap_s(),
            sampler.wrap_t(),
        )
    };
    assert_eq!(
        material.clearcoat_sampler().map(sampler_state),
        Some((
            AssetSamplerFilter::Nearest,
            AssetSamplerMinFilter::NearestMipmapLinear,
            AssetSamplerWrap::MirroredRepeat,
            AssetSamplerWrap::ClampToEdge,
        ))
    );
    assert_eq!(
        material.clearcoat_roughness_sampler().map(sampler_state),
        Some((
            AssetSamplerFilter::Linear,
            AssetSamplerMinFilter::LinearMipmapNearest,
            AssetSamplerWrap::ClampToEdge,
            AssetSamplerWrap::MirroredRepeat,
        ))
    );
    assert_eq!(
        material.clearcoat_normal_sampler().map(sampler_state),
        Some((
            AssetSamplerFilter::Nearest,
            AssetSamplerMinFilter::NearestMipmapNearest,
            AssetSamplerWrap::Repeat,
            AssetSamplerWrap::ClampToEdge,
        ))
    );
}

#[test]
fn texture_transforms_retain_exact_defaults_and_independent_affine_rows() {
    let image = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let images = [image.as_slice(); 4];
    let bytes = four_textured_triangle_glb_with_options(
        images,
        true,
        [None; 4],
        "",
        [
            r#", "extensions":{"KHR_texture_transform":{}}"#,
            r#", "extensions":{"KHR_texture_transform":{"offset":[0.25,-0.5],"rotation":1.5707963267948966,"scale":[2.0,3.0]}}"#,
            r#", "extensions":{"KHR_texture_transform":{"scale":[2.0,-3.0]}}"#,
            r#", "extensions":{"KHR_texture_transform":{"offset":[-0.25,0.75]}}"#,
        ],
        r#", "extensionsUsed":["KHR_texture_transform"],"extensionsRequired":["KHR_texture_transform"]"#,
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(store.record(hash).unwrap().decoded_bytes, 220);
    let material = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap()
        .material();

    assert_eq!(
        material.base_color_texture_transform(),
        Some(AssetTextureTransform::IDENTITY)
    );
    assert_eq!(
        material
            .metallic_roughness_texture_transform()
            .unwrap()
            .affine_rows(),
        [[2.0, 0.0, 0.0, 0.0], [0.0, -3.0, 0.0, 0.0]]
    );
    assert_eq!(
        material.emissive_texture_transform().unwrap().affine_rows(),
        [[1.0, 0.0, -0.25, 0.0], [0.0, 1.0, 0.75, 0.0]]
    );
    let normal = material.normal_texture_transform().unwrap().affine_rows();
    for (actual, expected) in normal
        .into_iter()
        .flatten()
        .zip([0.0, -3.0, 0.25, 0.0, 2.0, 0.0, -0.5, 0.0])
    {
        assert!((actual - expected).abs() <= 1e-6, "{actual} != {expected}");
    }
}

#[test]
fn secondary_texture_coordinates_retain_role_selectors_overrides_and_exact_accounting() {
    let texcoord_0 = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let texcoord_1 = [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75]];
    let bytes = secondary_texcoord_four_role_glb(texcoord_0, &texcoord_1, 3, true, true, true);
    let hash = content_hash(&bytes);
    let mut config = AssetStoreConfig::default();
    config.limits.max_asset_decoded_bytes = NonZeroU64::new(220).unwrap();
    config.limits.max_resident_cpu_bytes = NonZeroU64::new(220).unwrap();
    let mut store = AssetStore::new(config);
    store.enqueue(hash, bytes.clone()).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(store.record(hash).unwrap().decoded_bytes, 220);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.byte_len(), 216);
    for (vertex, (primary, secondary)) in upload
        .vertices()
        .iter()
        .zip(texcoord_0.into_iter().zip(texcoord_1))
    {
        assert_texcoord(vertex.texcoord_0, primary);
        assert_texcoord(vertex.texcoord_1, secondary);
    }
    let material = upload.material();
    assert_eq!(material.base_color_texture_coordinate_set(), Some(1));
    assert_eq!(
        material.metallic_roughness_texture_coordinate_set(),
        Some(1)
    );
    assert_eq!(material.normal_texture_coordinate_set(), Some(1));
    assert_eq!(material.emissive_texture_coordinate_set(), Some(0));
    assert_eq!(
        material
            .metallic_roughness_texture_transform()
            .unwrap()
            .affine_rows(),
        [[1.0, 0.0, 0.25, 0.0], [0.0, 1.0, 0.0, 0.0]]
    );
    assert_eq!(
        material.normal_texture_transform().unwrap().affine_rows(),
        [[2.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]]
    );
    assert_eq!(
        material.emissive_texture_transform().unwrap().affine_rows(),
        [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.5, 0.0]]
    );

    let mut narrow = AssetStoreConfig::default();
    narrow.limits.max_asset_decoded_bytes = NonZeroU64::new(219).unwrap();
    let mut narrow_store = AssetStore::new(narrow);
    narrow_store.enqueue(hash, bytes).unwrap();
    assert_eq!(
        narrow_store.process_next().unwrap().state,
        AssetState::Rejected
    );
    assert_eq!(
        narrow_store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::ByteLimitExceeded
    );
}

#[test]
fn secondary_texture_coordinate_validation_and_generated_tangents_fail_closed() {
    let degenerate_primary = [[0.0, 0.0]; 3];
    let secondary = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let generated =
        secondary_texcoord_four_role_glb(degenerate_primary, &secondary, 3, true, true, false);
    let hash = content_hash(&generated);
    let mut store = AssetStore::default();
    store.enqueue(hash, generated).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let vertices = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap()
        .vertices()
        .to_vec();
    assert!(vertices.iter().all(|vertex| {
        vertex.tangent[..3]
            .iter()
            .any(|component| component.get().to_bits() != 0.0_f32.to_bits())
    }));

    let skipped =
        secondary_texcoord_four_role_glb(degenerate_primary, &secondary, 3, false, true, true);
    let mismatched =
        secondary_texcoord_four_role_glb(degenerate_primary, &secondary[..2], 2, true, true, true);
    let non_finite = secondary_texcoord_four_role_glb(
        degenerate_primary,
        &[[0.0, 0.0], [f32::NAN, 0.0], [0.0, 1.0]],
        3,
        true,
        true,
        true,
    );
    for bytes in [skipped, mismatched, non_finite] {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidTexcoord
        );
    }

    let over_limit = secondary_texcoord_four_role_glb(
        degenerate_primary,
        &[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
        4,
        true,
        true,
        true,
    );
    let hash = content_hash(&over_limit);
    let mut config = AssetStoreConfig::default();
    config.limits.max_vertices_per_mesh = NonZeroU32::new(3).unwrap();
    config.unsupported_policy = UnsupportedAssetPolicy::ProxyCuboid;
    let mut store = AssetStore::new(config);
    store.enqueue(hash, over_limit).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );
}

#[test]
fn generated_tangents_follow_clearcoat_normal_coordinates_and_reject_ambiguity() {
    let coat_only = clearcoat_normal_textured_triangle_glb(ClearcoatNormalFixture {
        texcoord_0: [[0.0, 0.0]; 3],
        include_base_normal: false,
        clearcoat_texture_fields: r#""index":0,"texCoord":1"#,
        ..ClearcoatNormalFixture::default()
    });
    let hash = content_hash(&coat_only);
    let mut store = AssetStore::default();
    store.enqueue(hash, coat_only).unwrap();
    let record = store.process_next().unwrap();
    assert_eq!(
        record.state,
        AssetState::Ready,
        "{:?}",
        store.record(hash).unwrap().diagnostics
    );
    assert!(
        store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap()
            .vertices()
            .iter()
            .all(|vertex| vertex.tangent[0].get().abs() > 0.0)
    );

    let shared_coordinates = clearcoat_normal_textured_triangle_glb(ClearcoatNormalFixture {
        base_texture_fields: r#""index":0,"texCoord":1"#,
        clearcoat_texture_fields: r#""index":1,"texCoord":1"#,
        ..ClearcoatNormalFixture::default()
    });
    let (store, hash) = process_with_proxy_policy(shared_coordinates);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);

    let mismatched_coordinates = clearcoat_normal_textured_triangle_glb(ClearcoatNormalFixture {
        base_texture_fields: r#""index":0,"texCoord":0"#,
        clearcoat_texture_fields: r#""index":1,"texCoord":1"#,
        ..ClearcoatNormalFixture::default()
    });
    let (store, hash) = process_with_proxy_policy(mismatched_coordinates.clone());
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedFeature
    );
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].location,
        "glb.decoded.generated_tangent_space"
    );

    let mismatched_transforms = clearcoat_normal_textured_triangle_glb(ClearcoatNormalFixture {
        clearcoat_texture_fields: r#""index":1,"texCoord":0,"extensions":{"KHR_texture_transform":{"offset":[0.25,0.0]}}"#,
        root_fields: r#","extensionsUsed":["KHR_materials_clearcoat","KHR_texture_transform"],"extensionsRequired":["KHR_texture_transform"]"#,
        ..ClearcoatNormalFixture::default()
    });
    let (store, hash) = process_with_proxy_policy(mismatched_transforms);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].location,
        "glb.decoded.generated_tangent_space"
    );

    let authored_tangents = clearcoat_normal_textured_triangle_glb(ClearcoatNormalFixture {
        include_tangents: true,
        base_texture_fields: r#""index":0,"texCoord":0"#,
        clearcoat_texture_fields: r#""index":1,"texCoord":1"#,
        ..ClearcoatNormalFixture::default()
    });
    let (store, hash) = process_with_proxy_policy(authored_tangents);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
}

#[test]
fn texture_transform_malformed_paths_fail_closed() {
    let image = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let images = [image.as_slice(); 4];
    let declared = r#", "extensionsUsed":["KHR_texture_transform"]"#;
    for payload in [
        "null",
        "[]",
        r#"{"offset":[0.0]}"#,
        r#"{"offset":[0.0,1.0,2.0]}"#,
        r#"{"offset":[0.0,"one"]}"#,
        r#"{"rotation":"zero"}"#,
        r#"{"scale":[1.0]}"#,
        r#"{"texCoord":null}"#,
        r#"{"texCoord":-1}"#,
    ] {
        let extension = format!(r#", "extensions":{{"KHR_texture_transform":{payload}}}"#);
        let bytes = four_textured_triangle_glb_with_options(
            images,
            true,
            [None; 4],
            "",
            [extension.as_str(), "", "", ""],
            declared,
        );
        let (store, hash) = process_with_proxy_policy(bytes);
        let record = store.record(hash).unwrap();
        assert_eq!(record.state, AssetState::Rejected, "{payload}");
        assert_eq!(
            record.diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson,
            "{payload}"
        );
    }

    let undeclared = r#", "extensions":{"KHR_texture_transform":{}}"#;
    let (store, hash) = process_with_proxy_policy(four_textured_triangle_glb_with_options(
        images,
        true,
        [None; 4],
        "",
        [undeclared, "", "", ""],
        "",
    ));
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn texture_transform_wider_and_overflow_paths_fail_closed() {
    let image = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let images = [image.as_slice(); 4];
    let declared = r#", "extensionsUsed":["KHR_texture_transform"]"#;

    let missing_selected = r#", "extensions":{"KHR_texture_transform":{"texCoord":1}}"#;
    let (store, hash) = process_with_proxy_policy(four_textured_triangle_glb_with_options(
        images,
        true,
        [None; 4],
        "",
        [missing_selected, "", "", ""],
        declared,
    ));
    let record = store.record(hash).unwrap();
    assert_eq!(record.state, AssetState::Rejected);
    assert_eq!(
        record.diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );

    {
        let payload = r#"{"future":true}"#;
        let extension = format!(r#", "extensions":{{"KHR_texture_transform":{payload}}}"#);
        let (store, hash) = process_with_proxy_policy(four_textured_triangle_glb_with_options(
            images,
            true,
            [None; 4],
            "",
            [extension.as_str(), "", "", ""],
            declared,
        ));
        let record = store.record(hash).unwrap();
        assert_eq!(record.state, AssetState::ProxyReady, "{payload}");
        assert_eq!(
            record.diagnostics[0].code,
            AssetDiagnosticCode::UnsupportedExtension,
            "{payload}"
        );
    }

    let wider = r#", "extensions":{"KHR_texture_transform":{"future":true}}"#;
    let (store, hash) = process_with_proxy_policy(four_textured_triangle_glb_with_options(
        images,
        true,
        [Some(999), None, None, None],
        r"{}",
        [wider, "", "", ""],
        declared,
    ));
    let record = store.record(hash).unwrap();
    assert_eq!(record.state, AssetState::Rejected);
    assert_eq!(
        record.diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let overflow = r#", "extensions":{"KHR_texture_transform":{"offset":[3.4028235e38,0.0],"scale":[3.4028235e38,1.0]}}"#;
    let (store, hash) = process_with_proxy_policy(four_textured_triangle_glb_with_options(
        images,
        true,
        [None; 4],
        "",
        [overflow, "", "", ""],
        declared,
    ));
    let record = store.record(hash).unwrap();
    assert_eq!(record.state, AssetState::Rejected);
    assert_eq!(
        record.diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );
    assert_eq!(
        record.diagnostics[0].location,
        "glb.decoded.texture_transform"
    );
}

#[test]
fn generated_tangents_use_transformed_normal_coordinates_without_mutating_uvs() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[255, 128, 128, 255],
    );
    let positions = [[-0.75, -0.75, 0.0], [0.75, -0.75, 0.0], [0.0, 0.75, 0.0]];
    let normals = [[0.0, 0.0, 1.0]; 3];
    let texcoords = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let load = |extension: &str, root_fields: &str| {
        let bytes = generated_normal_textured_glb_with_transform(
            &png,
            &positions,
            &normals,
            &texcoords,
            None,
            root_fields,
            extension,
        );
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap()
            .vertices()
            .to_vec()
    };
    let identity = load("", "");
    let root = r#", "extensionsUsed":["KHR_texture_transform"],"extensionsRequired":["KHR_texture_transform"]"#;
    let rotated = load(
        r#", "extensions":{"KHR_texture_transform":{"rotation":1.5707963267948966}}"#,
        root,
    );
    let mirrored = load(
        r#", "extensions":{"KHR_texture_transform":{"scale":[-1.0,1.0]}}"#,
        root,
    );

    for ((source, rotated), mirrored) in identity.iter().zip(&rotated).zip(&mirrored) {
        assert_eq!(source.texcoord_0, rotated.texcoord_0);
        assert_eq!(source.texcoord_0, mirrored.texcoord_0);
        assert!((source.tangent[0].get() - 1.0).abs() <= 1e-6);
        assert!((rotated.tangent[0].get() + 0.447_213_6).abs() <= 1e-5);
        assert!((rotated.tangent[1].get() + 0.894_427_2).abs() <= 1e-5);
        assert_eq!(source.tangent[3].get().to_bits(), 1.0_f32.to_bits());
        assert_eq!(rotated.tangent[3].get().to_bits(), 1.0_f32.to_bits());
        assert!((mirrored.tangent[0].get() + 1.0).abs() <= 1e-6);
        assert_eq!(mirrored.tangent[3].get().to_bits(), (-1.0_f32).to_bits());
    }

    let explicit_source = [[0.0, 1.0, 0.0, -1.0]; 3];
    let explicit = normal_textured_triangle_glb(
        &png,
        NormalTexturedFixture {
            tangents: explicit_source,
            normal_texture_fields: r#""index":0,"extensions":{"KHR_texture_transform":{"rotation":1.5707963267948966}}"#,
            root_fields: root,
            ..NormalTexturedFixture::default()
        },
    );
    let hash = content_hash(&explicit);
    let mut store = AssetStore::default();
    store.enqueue(hash, explicit).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    for (vertex, expected) in upload.vertices().iter().zip(explicit_source) {
        assert_eq!(
            vertex.tangent.map(|value| value.get().to_bits()),
            expected.map(f32::to_bits)
        );
    }
}

#[test]
fn four_texture_roles_retain_independent_samplers_without_accounting_growth() {
    let image = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let images = [image.as_slice(); 4];
    let bytes = four_textured_triangle_glb_with_samplers(
        images,
        true,
        [Some(0), Some(1), Some(2), Some(3)],
        r#"{"magFilter":9728,"minFilter":9728,"wrapS":10497,"wrapT":10497},{"magFilter":9729,"minFilter":9729,"wrapS":33071,"wrapT":10497},{"magFilter":9728,"minFilter":9986,"wrapS":33648,"wrapT":33071},{"magFilter":9729,"minFilter":9987,"wrapS":10497,"wrapT":33648}"#,
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(store.record(hash).unwrap().decoded_bytes, 220);
    assert_eq!(store.stats().resident_cpu_bytes, 220);

    let material = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap()
        .material();
    let sampler_key = |sampler: AssetSampler| {
        (
            sampler.mag_filter(),
            sampler.min_filter(),
            sampler.effective_min_filter(),
            sampler.wrap_s(),
            sampler.wrap_t(),
        )
    };
    assert_eq!(
        sampler_key(material.base_color_sampler().unwrap()),
        (
            AssetSamplerFilter::Nearest,
            AssetSamplerMinFilter::Nearest,
            AssetSamplerFilter::Nearest,
            AssetSamplerWrap::Repeat,
            AssetSamplerWrap::Repeat,
        )
    );
    assert_eq!(
        sampler_key(material.metallic_roughness_sampler().unwrap()),
        (
            AssetSamplerFilter::Linear,
            AssetSamplerMinFilter::Linear,
            AssetSamplerFilter::Linear,
            AssetSamplerWrap::ClampToEdge,
            AssetSamplerWrap::Repeat,
        )
    );
    assert_eq!(
        sampler_key(material.normal_sampler().unwrap()),
        (
            AssetSamplerFilter::Nearest,
            AssetSamplerMinFilter::NearestMipmapLinear,
            AssetSamplerFilter::Nearest,
            AssetSamplerWrap::MirroredRepeat,
            AssetSamplerWrap::ClampToEdge,
        )
    );
    assert_eq!(
        sampler_key(material.emissive_sampler().unwrap()),
        (
            AssetSamplerFilter::Linear,
            AssetSamplerMinFilter::LinearMipmapLinear,
            AssetSamplerFilter::Linear,
            AssetSamplerWrap::Repeat,
            AssetSamplerWrap::MirroredRepeat,
        )
    );

    let eviction = store.evict(hash);
    assert_eq!(eviction.removed_textures, 4);
    assert_eq!(eviction.released_resident_cpu_bytes, 220);

    assert_shared_sampler_accounting(images);
}

fn assert_shared_sampler_accounting(images: [&[u8]; 4]) {
    let shared_bytes = four_textured_triangle_glb_with_samplers(images, true, [Some(0); 4], r"{}");
    let shared_hash = content_hash(&shared_bytes);
    let mut shared_store = AssetStore::default();
    shared_store.enqueue(shared_hash, shared_bytes).unwrap();
    assert_eq!(
        shared_store.process_next().unwrap().state,
        AssetState::Ready
    );
    assert_eq!(shared_store.record(shared_hash).unwrap().decoded_bytes, 220);
    assert_eq!(shared_store.stats().resident_cpu_bytes, 220);
    let shared_material = shared_store
        .upload_job(AssetMeshKey {
            content_hash: shared_hash,
            mesh_index: 0,
        })
        .unwrap()
        .material();
    assert_eq!(
        [
            shared_material.base_color_sampler(),
            shared_material.metallic_roughness_sampler(),
            shared_material.normal_sampler(),
            shared_material.emissive_sampler(),
        ],
        [Some(AssetSampler::LINEAR_REPEAT); 4]
    );
    let shared_eviction = shared_store.evict(shared_hash);
    assert_eq!(shared_eviction.removed_textures, 4);
    assert_eq!(shared_eviction.released_resident_cpu_bytes, 220);
}

#[test]
fn invalid_source_tangent_values_fail_closed() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let invalid_tangents = [
        [[0.0, 0.0, 0.0, 1.0]; 3],
        [[f32::NAN, 0.0, 0.0, 1.0]; 3],
        [[1.0, 0.0, 0.0, 0.0]; 3],
        [
            [1.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0, 1.0],
        ],
    ];
    for tangents in invalid_tangents {
        for include_normals in [true, false] {
            let bytes = normal_textured_triangle_glb(
                &png,
                NormalTexturedFixture {
                    tangents,
                    include_normals,
                    ..NormalTexturedFixture::default()
                },
            );
            let (store, hash) = process_with_proxy_policy(bytes);
            assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
            assert_eq!(
                store.record(hash).unwrap().diagnostics[0].code,
                AssetDiagnosticCode::InvalidTangent
            );
        }
    }
}

#[test]
fn missing_normal_or_tangent_generates_default_mikktspace_values() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    for fixture in [
        NormalTexturedFixture {
            include_tangents: false,
            ..NormalTexturedFixture::default()
        },
        NormalTexturedFixture {
            tangents: [[0.0, 1.0, 0.0, -1.0]; 3],
            include_normals: false,
            ..NormalTexturedFixture::default()
        },
        NormalTexturedFixture {
            include_normals: false,
            include_tangents: false,
            ..NormalTexturedFixture::default()
        },
    ] {
        let bytes = normal_textured_triangle_glb(&png, fixture);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        for vertex in upload.vertices() {
            assert_eq!(
                vertex.tangent.map(|value| value.get().to_bits()),
                [1.0_f32, 0.0, 0.0, 1.0].map(f32::to_bits)
            );
        }
    }
}

#[test]
fn indexed_missing_tangents_expand_and_generate_per_corner() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let positions = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [9.0, 9.0, 9.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let texcoords = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.5, 0.5]];
    let bytes =
        generated_normal_textured_glb(&png, &positions, &normals, &texcoords, Some(&[0, 1, 2]));
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    let expected = [1.0_f32, 0.0, 0.0, 1.0].map(f32::to_bits);
    assert_eq!(upload.vertices().len(), 3);
    assert!(
        upload
            .vertices()
            .iter()
            .all(|vertex| { vertex.tangent.map(|value| value.get().to_bits()) == expected })
    );
}

#[test]
fn generated_tangent_work_guard_accepts_447_overlaps_and_rejects_448() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    for (faces, expected_state) in [(447, AssetState::Ready), (448, AssetState::Rejected)] {
        let mut positions = Vec::with_capacity(faces * 3);
        let mut normals = Vec::with_capacity(faces * 3);
        let mut texcoords = Vec::with_capacity(faces * 3);
        for _ in 0..faces {
            positions.extend([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
            normals.extend([[0.0, 0.0, 1.0]; 3]);
            texcoords.extend([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
        }
        let bytes = generated_normal_textured_glb(&png, &positions, &normals, &texcoords, None);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, expected_state);
        if expected_state == AssetState::Rejected {
            let diagnostic = &store.record(hash).unwrap().diagnostics[0];
            assert_eq!(
                diagnostic.code,
                AssetDiagnosticCode::CollectionLimitExceeded
            );
            assert_eq!(diagnostic.location, "glb.decoded.generated_tangent_work");
            assert_eq!(diagnostic.index, Some(0));
        }
    }
}

#[test]
#[allow(clippy::cast_precision_loss)]
fn unique_weld_keys_do_not_bypass_the_degenerate_search_guard() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let mut positions = Vec::with_capacity((1_365 + 1_366) * 3);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut texcoords = Vec::with_capacity(positions.capacity());
    for face in 0..1_365 {
        let coordinate = (face * 2) as f32;
        for corner in 0..3 {
            positions.push([coordinate, 0.0, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            let key = (face * 3 + corner) as f32;
            texcoords.push([key, key]);
        }
    }
    for face in 0..1_366 {
        let coordinate = ((1_365 + face) * 2) as f32;
        positions.extend([
            [coordinate, 0.0, 0.0],
            [coordinate + 1.0, 0.0, 0.0],
            [coordinate, 1.0, 0.0],
        ]);
        normals.extend([[0.0, 0.0, 1.0]; 3]);
        let key = ((1_365 + face) * 3) as f32;
        texcoords.extend([[key, 0.0], [key + 1.0, 0.0], [key, 1.0]]);
    }
    let bytes = generated_normal_textured_glb(&png, &positions, &normals, &texcoords, None);
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    let diagnostic = &store.record(hash).unwrap().diagnostics[0];
    assert_eq!(
        diagnostic.code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );
    assert_eq!(diagnostic.location, "glb.decoded.generated_tangent_work");
    assert_eq!(diagnostic.index, Some(0));
}

#[test]
fn isolated_degenerate_generated_tangent_rejects_without_partial_admission() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let bytes = normal_textured_triangle_glb(
        &png,
        NormalTexturedFixture {
            positions: [[0.0, 0.0, 0.0]; 3],
            include_tangents: false,
            ..NormalTexturedFixture::default()
        },
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    assert!(matches!(
        store.upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0
        }),
        Err(AssetError::AssetNotReady { .. })
    ));
    let diagnostic = &store.record(hash).unwrap().diagnostics[0];
    assert_eq!(diagnostic.code, AssetDiagnosticCode::InvalidTangent);
    assert_eq!(diagnostic.location, "glb.decoded.generated_tangents");
}

#[test]
#[ignore = "resource-bound whole-import measurement"]
#[allow(clippy::cast_precision_loss)]
fn generated_tangent_maximum_resource_boundaries() {
    const CORNERS: usize = 262_143;
    const FACES: usize = CORNERS / 3;
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    let mut config = AssetStoreConfig::default();
    config.limits.max_asset_decoded_bytes =
        NonZeroU64::new(ASSET_VERTEX_BYTES * u64::try_from(CORNERS).unwrap() + 4).unwrap();

    for shared_positions in [false, true] {
        let mut positions = Vec::with_capacity(CORNERS);
        let mut normals = Vec::with_capacity(CORNERS);
        let mut texcoords = Vec::with_capacity(CORNERS);
        for face in 0..FACES {
            let position_offset = if shared_positions {
                0.0
            } else {
                (face * 2) as f32
            };
            let texcoord_offset = if shared_positions {
                (face * 2) as f32
            } else {
                0.0
            };
            positions.extend([
                [position_offset, 0.0, 0.0],
                [position_offset + 1.0, 0.0, 0.0],
                [position_offset, 1.0, 0.0],
            ]);
            normals.extend([[0.0, 0.0, 1.0]; 3]);
            texcoords.extend([
                [texcoord_offset, 0.0],
                [texcoord_offset + 1.0, 0.0],
                [texcoord_offset, 1.0],
            ]);
        }
        let bytes = generated_normal_textured_glb(&png, &positions, &normals, &texcoords, None);
        let hash = content_hash(&bytes);
        let mut store = AssetStore::new(config);
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        assert_eq!(
            store
                .upload_job(AssetMeshKey {
                    content_hash: hash,
                    mesh_index: 0
                })
                .unwrap()
                .vertices()
                .len(),
            CORNERS
        );
    }

    let mut positions = Vec::with_capacity(CORNERS);
    let mut normals = Vec::with_capacity(CORNERS);
    let mut texcoords = Vec::with_capacity(CORNERS);
    for _ in 0..FACES {
        positions.extend([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        normals.extend([[0.0, 0.0, 1.0]; 3]);
        texcoords.extend([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
    }
    let bytes = generated_normal_textured_glb(&png, &positions, &normals, &texcoords, None);
    let hash = content_hash(&bytes);
    let mut store = AssetStore::new(config);
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    let diagnostic = &store.record(hash).unwrap().diagnostics[0];
    assert_eq!(
        diagnostic.code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );
    assert_eq!(diagnostic.location, "glb.decoded.generated_tangent_work");
}

#[test]
fn unsupported_tangent_encodings_fail_closed_before_generated_fallback() {
    let png = encode_png(
        1,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[128, 128, 255, 255],
    );
    for bytes in [
        normal_textured_triangle_glb(
            &png,
            NormalTexturedFixture {
                tangent_count: 2,
                ..NormalTexturedFixture::default()
            },
        ),
        normal_textured_triangle_glb(
            &png,
            NormalTexturedFixture {
                tangent_kind: "VEC3",
                ..NormalTexturedFixture::default()
            },
        ),
        normal_textured_triangle_glb(
            &png,
            NormalTexturedFixture {
                tangent_normalized: true,
                ..NormalTexturedFixture::default()
            },
        ),
    ] {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert!(matches!(
            store.record(hash).unwrap().state,
            AssetState::Rejected | AssetState::ProxyReady
        ));
        assert!(matches!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidTangent | AssetDiagnosticCode::UnsupportedAccessor
        ));
    }

    for fields in [r#""index":0,"texCoord":1"#, r#""index":0,"scale":1e999"#] {
        let bytes = normal_textured_triangle_glb(
            &png,
            NormalTexturedFixture {
                normal_texture_fields: fields,
                ..NormalTexturedFixture::default()
            },
        );
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_ne!(store.record(hash).unwrap().state, AssetState::Ready);
    }

    let invalid_index = normal_textured_triangle_glb(
        &png,
        NormalTexturedFixture {
            normal_texture_fields: r#""index":999"#,
            ..NormalTexturedFixture::default()
        },
    );
    let (store, hash) = process_with_proxy_policy(invalid_index);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let missing_coordinates = normal_textured_triangle_glb(
        &png,
        NormalTexturedFixture {
            texcoord_attribute: "",
            ..NormalTexturedFixture::default()
        },
    );
    let (store, hash) = process_with_proxy_policy(missing_coordinates);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTexcoord
    );
}

#[test]
fn core_sampler_enums_are_retained_with_the_specified_one_mip_fallback() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    let magnification = [
        (9_728, AssetSamplerFilter::Nearest, 0_usize),
        (9_729, AssetSamplerFilter::Linear, 1),
    ];
    let minification = [
        (
            9_728,
            AssetSamplerMinFilter::Nearest,
            AssetSamplerFilter::Nearest,
            0_usize,
        ),
        (
            9_729,
            AssetSamplerMinFilter::Linear,
            AssetSamplerFilter::Linear,
            1,
        ),
        (
            9_984,
            AssetSamplerMinFilter::NearestMipmapNearest,
            AssetSamplerFilter::Nearest,
            0,
        ),
        (
            9_985,
            AssetSamplerMinFilter::LinearMipmapNearest,
            AssetSamplerFilter::Linear,
            1,
        ),
        (
            9_986,
            AssetSamplerMinFilter::NearestMipmapLinear,
            AssetSamplerFilter::Nearest,
            0,
        ),
        (
            9_987,
            AssetSamplerMinFilter::LinearMipmapLinear,
            AssetSamplerFilter::Linear,
            1,
        ),
    ];
    let wrapping = [
        (33_071, AssetSamplerWrap::ClampToEdge),
        (33_648, AssetSamplerWrap::MirroredRepeat),
        (10_497, AssetSamplerWrap::Repeat),
    ];
    let mut effective = std::collections::BTreeSet::new();
    let mut authored = 0_usize;
    for &(mag_value, mag_filter, mag_index) in &magnification {
        for &(min_value, min_filter, effective_min, min_index) in &minification {
            for (wrap_s_index, &(wrap_s_value, wrap_s)) in wrapping.iter().enumerate() {
                for (wrap_t_index, &(wrap_t_value, wrap_t)) in wrapping.iter().enumerate() {
                    let root_fields = format!(
                        r#","samplers":[{{"magFilter":{mag_value},"minFilter":{min_value},"wrapS":{wrap_s_value},"wrapT":{wrap_t_value}}}]"#,
                    );
                    let material = ready_material(textured_triangle_glb(
                        &png,
                        r#""baseColorTexture":{"index":0}"#,
                        r#"{"sampler":0,"source":0}"#,
                        r#"{"bufferView":2,"mimeType":"image/png"}"#,
                        &root_fields,
                        true,
                    ));
                    let sampler = material.base_color_sampler().unwrap();
                    assert_eq!(sampler.mag_filter(), mag_filter);
                    assert_eq!(sampler.min_filter(), min_filter);
                    assert_eq!(sampler.effective_min_filter(), effective_min);
                    assert_eq!(sampler.wrap_s(), wrap_s);
                    assert_eq!(sampler.wrap_t(), wrap_t);
                    effective.insert((wrap_s_index, wrap_t_index, mag_index, min_index));
                    authored += 1;
                }
            }
        }
    }
    assert_eq!(authored, 108);
    assert_eq!(effective.len(), 36);
}

#[test]
fn omitted_and_partial_sampler_defaults_preserve_linear_repeat() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    let omitted = ready_material(textured_triangle_glb(
        &png,
        r#""baseColorTexture":{"index":0}"#,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        "",
        true,
    ));
    assert_eq!(
        omitted.base_color_sampler(),
        Some(AssetSampler::LINEAR_REPEAT)
    );
    for sampler_fields in [
        "",
        r#""magFilter":9729"#,
        r#""minFilter":9729"#,
        r#""wrapS":10497"#,
        r#""wrapT":10497"#,
        r#""magFilter":9729,"minFilter":9729,"wrapS":10497,"wrapT":10497"#,
    ] {
        let root_fields = format!(r#","samplers":[{{{sampler_fields}}}]"#);
        let material = ready_material(textured_triangle_glb(
            &png,
            r#""baseColorTexture":{"index":0}"#,
            r#"{"sampler":0,"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            &root_fields,
            true,
        ));
        assert_eq!(
            material.base_color_sampler(),
            Some(AssetSampler::LINEAR_REPEAT)
        );
    }
}

#[test]
fn malformed_sampler_record_shapes_and_fields_fail_closed_before_proxy() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    for record in [
        "null",
        "true",
        "0",
        r#""sampler""#,
        "[]",
        r#"{"unknown":0}"#,
    ] {
        for records in [record.to_owned(), format!(r"{{}},{record}")] {
            let root_fields = format!(r#","samplers":[{records}]"#);
            let bytes = textured_triangle_glb(
                &png,
                r#""baseColorTexture":{"index":0}"#,
                r#"{"sampler":0,"source":0}"#,
                r#"{"bufferView":2,"mimeType":"image/png"}"#,
                &root_fields,
                true,
            );
            let (store, hash) = process_with_proxy_policy(bytes);
            assert_eq!(
                store.record(hash).unwrap().state,
                AssetState::Rejected,
                "sampler records {records}"
            );
            assert_eq!(
                store.record(hash).unwrap().diagnostics[0].code,
                AssetDiagnosticCode::InvalidJson
            );
        }
    }

    for field in ["magFilter", "minFilter", "wrapS", "wrapT"] {
        let invalid_enum = if field.starts_with("wrap") {
            "9728"
        } else {
            "33071"
        };
        for value in [
            "null",
            "true",
            r#""nearest""#,
            "{}",
            "[]",
            "1.5",
            "-1",
            "4294967296",
            invalid_enum,
        ] {
            for records in [
                format!(r#"{{"{field}":{value}}}"#),
                format!(r#"{{}},{{"{field}":{value}}}"#),
            ] {
                let root_fields = format!(r#","samplers":[{records}]"#);
                let bytes = textured_triangle_glb(
                    &png,
                    r#""baseColorTexture":{"index":0}"#,
                    r#"{"sampler":0,"source":0}"#,
                    r#"{"bufferView":2,"mimeType":"image/png"}"#,
                    &root_fields,
                    true,
                );
                let (store, hash) = process_with_proxy_policy(bytes);
                assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
                assert_eq!(
                    store.record(hash).unwrap().diagnostics[0].code,
                    AssetDiagnosticCode::InvalidJson
                );
            }
        }
    }
}

#[test]
fn malformed_sampler_indices_counts_and_precedence_fail_closed() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    for sampler_value in [
        "null",
        "true",
        r#""0""#,
        "{}",
        "[]",
        "-1",
        "4294967296",
        "1.5",
        "1",
    ] {
        for unused in [false, true] {
            let root_fields = if unused || sampler_value == "1" {
                r#","samplers":[{}]"#
            } else {
                ""
            };
            let texture = if unused {
                format!(r#"{{"sampler":0,"source":0}},{{"sampler":{sampler_value},"source":0}}"#)
            } else {
                format!(r#"{{"sampler":{sampler_value},"source":0}}"#)
            };
            let bytes = textured_triangle_glb(
                &png,
                r#""baseColorTexture":{"index":0}"#,
                &texture,
                r#"{"bufferView":2,"mimeType":"image/png"}"#,
                root_fields,
                true,
            );
            let (store, hash) = process_with_proxy_policy(bytes);
            assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
            assert!(matches!(
                store.record(hash).unwrap().diagnostics[0].code,
                AssetDiagnosticCode::InvalidJson | AssetDiagnosticCode::InvalidBufferRange
            ));
        }
    }

    let thirteen_records = textured_triangle_glb(
        &png,
        r#""baseColorTexture":{"index":0}"#,
        r#"{"sampler":0,"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#","samplers":[{},{},{},{},{},{},{},{},{},{},{},{},{}]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(thirteen_records);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );

    let twelve_records = textured_triangle_glb(
        &png,
        r#""baseColorTexture":{"index":0}"#,
        r#"{"sampler":0,"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#","samplers":[{},{},{},{},{},{},{},{},{},{},{},{}]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(twelve_records);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedFeature
    );

    let valid_unused = textured_triangle_glb(
        &png,
        r#""baseColorTexture":{"index":0}"#,
        r#"{"sampler":0,"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#","samplers":[{},{}]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(valid_unused);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedFeature
    );

    let malformed_before_uri = textured_triangle_glb(
        &png,
        r#""baseColorTexture":{"index":0}"#,
        r#"{"sampler":0,"source":0}"#,
        r#"{"uri":"external.png","mimeType":"image/png"}"#,
        r#","samplers":[{"minFilter":null}]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(malformed_before_uri);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn texture_resource_shape_and_coordinate_contract_is_typed() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    for pbr_fields in [
        r#""baseColorTexture":{"index":0,"texCoord":1}"#,
        r#""metallicRoughnessTexture":{"index":0,"texCoord":1}"#,
    ] {
        let (store, hash) = process_with_proxy_policy(textured_triangle_glb(
            &png,
            pbr_fields,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        ));
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidTexcoord
        );
    }

    let cases = [
        textured_triangle_glb(
            &png,
            r#""baseColorTexture":{"index":0}"#,
            r#"{"source":0}"#,
            r#"{"uri":"data:image/png;base64,AA==","mimeType":"image/png"}"#,
            "",
            true,
        ),
        textured_triangle_glb(
            &png,
            r#""baseColorTexture":{"index":0}"#,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/jpeg"}"#,
            "",
            true,
        ),
    ];
    for bytes in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::UnsupportedFeature
        );
        assert!(
            !store
                .upload_job(AssetMeshKey {
                    content_hash: hash,
                    mesh_index: 0,
                })
                .unwrap()
                .material()
                .has_base_color_texture()
        );
    }

    for pbr_fields in [
        r#""baseColorTexture":{"index":0}"#,
        r#""metallicRoughnessTexture":{"index":0}"#,
    ] {
        let missing_coordinates = textured_triangle_glb(
            &png,
            pbr_fields,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            false,
        );
        let (store, hash) = process_with_proxy_policy(missing_coordinates);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidTexcoord
        );
    }

    let invalid_metallic_roughness_index = textured_triangle_glb(
        &png,
        r#""metallicRoughnessTexture":{"index":999}"#,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        "",
        true,
    );
    let (store, hash) = process_with_proxy_policy(invalid_metallic_roughness_index);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );
}

fn assert_clearcoat_texture_upload(upload: &AssetUploadJob) {
    for texture in [
        upload.clearcoat_texture(),
        upload.clearcoat_roughness_texture(),
        upload.clearcoat_normal_texture(),
    ] {
        assert_eq!(texture.unwrap().rgba8(), [255, 128, 64, 255]);
    }
    let material = upload.material();
    assert_eq!(material.clearcoat_factor().to_bits(), 0.75_f32.to_bits());
    assert_eq!(
        material.clearcoat_roughness_factor().to_bits(),
        0.25_f32.to_bits()
    );
    assert_eq!(
        material.clearcoat_normal_scale().to_bits(),
        (-2.0_f32).to_bits()
    );
    for coordinate_set in [
        material.clearcoat_texture_coordinate_set(),
        material.clearcoat_roughness_texture_coordinate_set(),
        material.clearcoat_normal_texture_coordinate_set(),
    ] {
        assert_eq!(coordinate_set, Some(0));
    }
    for transform in [
        material.clearcoat_texture_transform(),
        material.clearcoat_roughness_texture_transform(),
        material.clearcoat_normal_texture_transform(),
    ] {
        assert_eq!(transform, Some(AssetTextureTransform::IDENTITY));
    }
    for sampler in [
        material.clearcoat_sampler(),
        material.clearcoat_roughness_sampler(),
        material.clearcoat_normal_sampler(),
    ] {
        assert_eq!(sampler, Some(AssetSampler::LINEAR_REPEAT));
    }
}

#[test]
fn explicit_default_sampler_is_supported_and_retained() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    let bytes = textured_triangle_glb(
        &png,
        r#""baseColorTexture":{"index":0}"#,
        r#"{"sampler":0,"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        r#","samplers":[{}]"#,
        true,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    assert_eq!(
        store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap()
            .material()
            .base_color_sampler(),
        Some(AssetSampler::LINEAR_REPEAT)
    );
}

#[test]
fn more_than_twelve_texture_or_image_resources_fail_closed() {
    let png = encode_png(1, 1, png::ColorType::Rgba, png::BitDepth::Eight, &[255; 4]);
    for bytes in [
        textured_triangle_glb(
            &png,
            r#""baseColorTexture":{"index":0}"#,
            r#"{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        ),
        textured_triangle_glb(
            &png,
            r#""baseColorTexture":{"index":0}"#,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        ),
    ] {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::CollectionLimitExceeded
        );
    }

    for bytes in [
        textured_triangle_glb(
            &png,
            r#""baseColorTexture":{"index":0}"#,
            r#"{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0},{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        ),
        textured_triangle_glb(
            &png,
            r#""baseColorTexture":{"index":0}"#,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"},{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        ),
    ] {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::UnsupportedFeature
        );
    }
}

#[test]
fn malformed_and_truncated_png_never_receive_a_proxy() {
    let png = encode_png(2, 2, png::ColorType::Rgba, png::BitDepth::Eight, &[7; 16]);
    for end in [0, 7, 28, png.len() - 1] {
        let bytes = textured_triangle_glb(
            &png[..end],
            r#""baseColorTexture":{"index":0}"#,
            r#"{"source":0}"#,
            r#"{"bufferView":2,"mimeType":"image/png"}"#,
            "",
            true,
        );
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidImage
        );
    }
    let mut trailing = png.clone();
    trailing.extend_from_slice(b"junk");
    let bytes = textured_triangle_glb(
        &trailing,
        r#""baseColorTexture":{"index":0}"#,
        r#"{"source":0}"#,
        r#"{"bufferView":2,"mimeType":"image/png"}"#,
        "",
        true,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidImage
    );
}

#[test]
fn texture_dimension_pixel_and_decoded_byte_limits_fail_before_adoption() {
    let bytes = rgba_texture_glb(&[[9; 4]; 4], 2, 2);
    let hash = content_hash(&bytes);
    let cases = [
        ("dimension", 1_u64),
        ("pixels", 3_u64),
        ("texture_bytes", 15_u64),
        ("decoder_bytes", 1_u64),
        ("asset_bytes", 159_u64),
        ("resident_bytes", 159_u64),
    ];
    for (kind, limit) in cases {
        let mut config = AssetStoreConfig::default();
        match kind {
            "dimension" => {
                config.limits.max_texture_dimension_2d =
                    NonZeroU32::new(u32::try_from(limit).unwrap()).unwrap();
            }
            "pixels" => config.limits.max_texture_pixels = NonZeroU64::new(limit).unwrap(),
            "texture_bytes" => {
                config.limits.max_texture_decoded_bytes = NonZeroU64::new(limit).unwrap();
            }
            "decoder_bytes" => {
                config.limits.max_texture_decoder_bytes = NonZeroU64::new(limit).unwrap();
            }
            "asset_bytes" => {
                config.limits.max_asset_decoded_bytes = NonZeroU64::new(limit).unwrap();
            }
            "resident_bytes" => {
                config.limits.max_resident_cpu_bytes = NonZeroU64::new(limit).unwrap();
            }
            _ => unreachable!(),
        }
        let mut store = AssetStore::new(config);
        store.enqueue(hash, bytes.clone()).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
        assert_eq!(store.stats().resident_cpu_bytes, 0);
        assert!(matches!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::CollectionLimitExceeded | AssetDiagnosticCode::ByteLimitExceeded
        ));
    }
}

#[test]
fn out_of_range_material_factors_are_rejected() {
    for fields in [
        r#""metallicFactor":-0.1,"roughnessFactor":0.5"#,
        r#""metallicFactor":0.5,"roughnessFactor":1.1"#,
    ] {
        let bytes = triangle_glb_with_material(fields);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }
}

#[test]
fn malformed_emissive_factors_are_rejected_without_a_proxy() {
    for emissive in [
        "[0.0,0.0]",
        "[0.0,0.0,0.0,0.0]",
        "null",
        "{}",
        r#"[0.0,"green",0.0]"#,
        "[-0.1,0.0,0.0]",
        "[0.0,1.1,0.0]",
        "[0.0,1e999,0.0]",
    ] {
        let bytes = triangle_glb_with_material_fields(&format!(r#""emissiveFactor":{emissive}"#));
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }

    let unused_invalid = glb_with_json(
        r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}],"materials":[{"emissiveFactor":[2.0,0.0,0.0]},{}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"material":1,"mode":4}]}]}"#,
        &triangle_binary(),
    );
    let (store, hash) = process_with_proxy_policy(unused_invalid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
    assert_eq!(store.record(hash).unwrap().diagnostics[0].index, Some(0));
}

#[test]
fn finite_source_normals_are_normalized_and_retained() {
    let bytes = glb_with_normals([[0.0, 2.0, 2.0]; 3], 3, 36, false);
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.byte_len(), 216);
    for vertex in upload.vertices() {
        assert_normal(
            vertex.normal,
            [
                0.0,
                core::f32::consts::FRAC_1_SQRT_2,
                core::f32::consts::FRAC_1_SQRT_2,
            ],
        );
        assert_texcoord(vertex.texcoord_0, [0.0, 0.0]);
    }
}

#[test]
fn indexed_positions_and_normals_expand_with_the_same_source_index() {
    let bytes = indexed_glb_with_normals();
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.byte_len(), 216);
    for (vertex, expected) in
        upload
            .vertices()
            .iter()
            .zip([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]])
    {
        assert_normal(vertex.normal, expected);
        assert_texcoord(vertex.texcoord_0, [0.0, 0.0]);
    }
}

#[test]
fn indexed_primary_texcoords_expand_with_the_same_source_index() {
    let bytes = indexed_glb_with_texcoords(
        [[-0.25, 1.25], [2.0, -3.0], [0.5, 0.75], [9.0, 11.0]],
        4,
        32,
        5_126,
        false,
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.byte_len(), 3 * ASSET_VERTEX_BYTES);
    for (vertex, expected) in
        upload
            .vertices()
            .iter()
            .zip([[0.5, 0.75], [-0.25, 1.25], [2.0, -3.0]])
    {
        assert_texcoord(vertex.texcoord_0, expected);
    }
}

#[test]
fn float_vertex_colors_clamp_expand_and_synthesize_vec3_alpha() {
    let vec3_source = [
        [-0.25_f32, 0.25, 1.5, 0.0],
        [0.5, 0.75, 0.25, 0.0],
        [1.0, 0.0, 0.5, 0.0],
        [0.25, 1.0, 0.0, 0.0],
    ];
    let vec3_bytes = vec3_source
        .into_iter()
        .flat_map(|color| {
            color[..3]
                .iter()
                .copied()
                .flat_map(f32::to_le_bytes)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_indexed_vertex_colors(
        indexed_glb_with_color_bytes(&vec3_bytes, 4, 5_126, "VEC3", false, 12, r#""COLOR_0":1"#),
        [
            [0.0, 0.25, 1.0, 1.0],
            [0.5, 0.75, 0.25, 1.0],
            [1.0, 0.0, 0.5, 1.0],
            [0.25, 1.0, 0.0, 1.0],
        ],
    );

    let vec4_source = [
        [0.0_f32, 0.25, 0.5, 0.75],
        [1.0, 0.75, 0.5, 0.25],
        [0.2, 0.4, 0.6, 0.8],
        [1.25, -0.25, 0.5, 2.0],
    ];
    let vec4_bytes = vec4_source
        .into_iter()
        .flatten()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    assert_indexed_vertex_colors(
        indexed_glb_with_color_bytes(&vec4_bytes, 4, 5_126, "VEC4", false, 16, r#""COLOR_0":1"#),
        [
            [0.0, 0.25, 0.5, 0.75],
            [1.0, 0.75, 0.5, 0.25],
            [0.2, 0.4, 0.6, 0.8],
            [1.0, 0.0, 0.5, 1.0],
        ],
    );
}

#[test]
fn normalized_integer_vertex_colors_decode_all_core_shapes() {
    let u8_vec3 = [
        [0_u8, 64, 255, 0],
        [128, 255, 0, 0],
        [255, 0, 128, 0],
        [32, 16, 8, 0],
    ];
    assert_indexed_vertex_colors(
        indexed_glb_with_color_bytes(
            &u8_vec3.into_iter().flatten().collect::<Vec<_>>(),
            4,
            5_121,
            "VEC3",
            true,
            4,
            r#""COLOR_0":1"#,
        ),
        u8_vec3.map(|value| {
            [
                f32::from(value[0]) / 255.0,
                f32::from(value[1]) / 255.0,
                f32::from(value[2]) / 255.0,
                1.0,
            ]
        }),
    );

    let u8_vec4 = [
        [0_u8, 64, 128, 255],
        [255, 128, 64, 0],
        [32, 96, 160, 224],
        [1; 4],
    ];
    assert_indexed_vertex_colors(
        indexed_glb_with_color_bytes(
            &u8_vec4.into_iter().flatten().collect::<Vec<_>>(),
            4,
            5_121,
            "VEC4",
            true,
            4,
            r#""COLOR_0":1"#,
        ),
        u8_vec4.map(|value| value.map(|component| f32::from(component) / 255.0)),
    );

    assert_normalized_u16_vertex_colors("VEC3");
    assert_normalized_u16_vertex_colors("VEC4");
}

#[test]
fn malformed_vertex_colors_never_receive_a_proxy() {
    let float_bytes = [0.5_f32; 16]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    let mut non_finite = float_bytes.clone();
    non_finite[..4].copy_from_slice(&f32::NAN.to_le_bytes());
    let cases = [
        indexed_glb_with_color_bytes(&float_bytes, 4, 5_126, "VEC2", false, 16, r#""COLOR_0":1"#),
        indexed_glb_with_color_bytes(&[128; 16], 4, 5_121, "VEC4", false, 4, r#""COLOR_0":1"#),
        indexed_glb_with_color_bytes(&float_bytes, 4, 5_126, "VEC4", true, 16, r#""COLOR_0":1"#),
        indexed_glb_with_color_bytes(&float_bytes, 3, 5_126, "VEC4", false, 16, r#""COLOR_0":1"#),
        indexed_glb_with_color_bytes(&[], 0, 5_126, "VEC4", false, 16, r#""COLOR_0":1"#),
        indexed_glb_with_color_bytes(&non_finite, 4, 5_126, "VEC4", false, 16, r#""COLOR_0":1"#),
        indexed_glb_with_color_bytes(&[128; 12], 4, 5_121, "VEC3", true, 3, r#""COLOR_0":1"#),
        indexed_glb_with_color_bytes(&float_bytes, 4, 5_126, "VEC4", false, 16, r#""COLOR_1":1"#),
        indexed_glb_with_color_bytes(
            &float_bytes,
            4,
            5_126,
            "VEC4",
            false,
            16,
            r#""COLOR_0":1,"COLOR_1":2"#,
        ),
        indexed_glb_with_color_bytes(
            &float_bytes,
            4,
            5_126,
            "VEC4",
            false,
            16,
            r#""COLOR_0":1,"COLOR_2":1"#,
        ),
        indexed_glb_with_color_bytes(&float_bytes, 4, 5_126, "VEC4", false, 16, r#""COLOR_01":1"#),
    ];
    for bytes in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidColor
        );
    }

    let truncated =
        indexed_glb_with_color_bytes(&[128; 8], 4, 5_121, "VEC4", true, 4, r#""COLOR_0":1"#);
    let (store, hash) = process_with_proxy_policy(truncated);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let invalid_index =
        indexed_glb_with_color_bytes(&float_bytes, 4, 5_126, "VEC4", false, 16, r#""COLOR_0":99"#);
    let (store, hash) = process_with_proxy_policy(invalid_index);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let canceling_offsets = indexed_glb_with_color_spec(
        &float_bytes,
        ColorGlbSpec {
            color_count: 4,
            component_type: 5_126,
            kind: "VEC4",
            normalized: false,
            byte_stride: 16,
            color_attributes: r#""COLOR_0":1"#,
            primitive_mode: 4,
            canceling_offsets: true,
            include_position: true,
            primitive_count: 1,
        },
    );
    let (store, hash) = process_with_proxy_policy(canceling_offsets);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );
}

#[test]
fn vertex_color_preflight_bounds_attributes_and_never_proxies_invalid_peers() {
    let mut invalid = [0.5_f32; 16]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    invalid[..4].copy_from_slice(&f32::NAN.to_le_bytes());
    let missing_position = indexed_glb_with_color_spec(
        &invalid,
        ColorGlbSpec {
            color_count: 4,
            component_type: 5_126,
            kind: "VEC4",
            normalized: false,
            byte_stride: 16,
            color_attributes: r#""COLOR_0":1"#,
            primitive_mode: 4,
            canceling_offsets: false,
            include_position: false,
            primitive_count: 1,
        },
    );
    let (store, hash) = process_with_proxy_policy(missing_position);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );

    let multiple_primitives = indexed_glb_with_color_spec(
        &invalid,
        ColorGlbSpec {
            color_count: 4,
            component_type: 5_126,
            kind: "VEC4",
            normalized: false,
            byte_stride: 16,
            color_attributes: r#""COLOR_0":1"#,
            primitive_mode: 4,
            canceling_offsets: false,
            include_position: true,
            primitive_count: 2,
        },
    );
    let (store, hash) = process_with_proxy_policy(multiple_primitives);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );

    let attributes = (0..16)
        .map(|set| format!(r#""COLOR_{set}":1"#))
        .collect::<Vec<_>>()
        .join(",");
    let too_many_attributes =
        indexed_glb_with_color_bytes(&[128; 16], 4, 5_121, "VEC4", true, 4, &attributes);
    let (store, hash) = process_with_proxy_policy(too_many_attributes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );
}

#[test]
fn wider_color_sets_proxy_only_after_primary_color_validation() {
    let valid = [0.5_f32; 16]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    let wider = indexed_glb_with_color_bytes(
        &valid,
        4,
        5_126,
        "VEC4",
        false,
        16,
        r#""COLOR_0":1,"COLOR_1":1"#,
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedFeature
    );

    let mut invalid = valid;
    invalid[..4].copy_from_slice(&f32::INFINITY.to_le_bytes());
    let mixed = indexed_glb_with_color_bytes(
        &invalid,
        4,
        5_126,
        "VEC4",
        false,
        16,
        r#""COLOR_0":1,"COLOR_1":1,"JOINTS_0":1"#,
    );
    let (store, hash) = process_with_proxy_policy(mixed);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidColor
    );

    let unsupported_mode = indexed_glb_with_color_spec(
        &invalid,
        ColorGlbSpec {
            color_count: 4,
            component_type: 5_126,
            kind: "VEC4",
            normalized: false,
            byte_stride: 16,
            color_attributes: r#""COLOR_0":1"#,
            primitive_mode: 1,
            canceling_offsets: false,
            include_position: true,
            primitive_count: 1,
        },
    );
    let (store, hash) = process_with_proxy_policy(unsupported_mode);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidColor
    );

    let valid_unsupported_mode = indexed_glb_with_color_spec(
        &[0.5_f32; 16]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>(),
        ColorGlbSpec {
            color_count: 4,
            component_type: 5_126,
            kind: "VEC4",
            normalized: false,
            byte_stride: 16,
            color_attributes: r#""COLOR_0":1"#,
            primitive_mode: 1,
            canceling_offsets: false,
            include_position: true,
            primitive_count: 1,
        },
    );
    let (store, hash) = process_with_proxy_policy(valid_unsupported_mode);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedPrimitiveMode
    );
}

#[test]
fn vertex_color_bytes_hold_exact_decoded_limits() {
    let colors = [0.5_f32; 16]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    let bytes =
        indexed_glb_with_color_bytes(&colors, 4, 5_126, "VEC4", false, 16, r#""COLOR_0":1"#);
    let hash = content_hash(&bytes);
    let mut exact_config = AssetStoreConfig::default();
    exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(216).unwrap();
    exact_config.limits.max_resident_cpu_bytes = NonZeroU64::new(216).unwrap();
    let mut exact = AssetStore::new(exact_config);
    exact.enqueue(hash, bytes.clone()).unwrap();
    assert_eq!(exact.process_next().unwrap().state, AssetState::Ready);
    assert_eq!(exact.record(hash).unwrap().decoded_bytes, 216);

    let mut narrow_config = exact_config;
    narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(215).unwrap();
    let mut narrow = AssetStore::new(narrow_config);
    narrow.enqueue(hash, bytes).unwrap();
    assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(
        narrow.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::ByteLimitExceeded
    );
}

#[test]
fn indexed_source_tangents_expand_and_validate_unused_values() {
    let bytes = indexed_glb_with_tangents([
        [2.0, 0.0, 0.0, 1.0],
        [0.0, 3.0, 0.0, 1.0],
        [0.0, 0.0, 4.0, 1.0],
        [1.0, 1.0, 0.0, -1.0],
    ]);
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    for (vertex, expected) in upload.vertices().iter().zip([
        [0.0, 0.0, 1.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0, 1.0],
    ]) {
        assert_eq!(
            vertex.tangent.map(FiniteF32::get).map(f32::to_bits),
            expected.map(f32::to_bits)
        );
    }

    let invalid_unused = indexed_glb_with_tangents([
        [1.0, 0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        [f32::NAN, 0.0, 0.0, 1.0],
    ]);
    let (store, hash) = process_with_proxy_policy(invalid_unused);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidTangent
    );
}

#[test]
fn invalid_primary_texcoords_never_receive_a_proxy() {
    let cases = [
        (
            indexed_glb_with_texcoords(
                [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [f32::NAN, 0.0]],
                4,
                32,
                5_126,
                false,
            ),
            AssetDiagnosticCode::InvalidTexcoord,
        ),
        (
            indexed_glb_with_texcoords([[0.0; 2]; 4], 3, 32, 5_126, false),
            AssetDiagnosticCode::InvalidTexcoord,
        ),
        (
            indexed_glb_with_texcoords([[0.0; 2]; 4], 4, 24, 5_126, false),
            AssetDiagnosticCode::InvalidBufferRange,
        ),
    ];
    for (bytes, expected) in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(store.record(hash).unwrap().diagnostics[0].code, expected);
        assert!(
            store
                .upload_job(AssetMeshKey {
                    content_hash: hash,
                    mesh_index: 0,
                })
                .is_err()
        );
    }
}

#[test]
fn unsupported_primary_texcoord_encodings_obey_proxy_policy() {
    for bytes in [
        indexed_glb_with_texcoords([[0.0; 2]; 4], 4, 32, 5_126, true),
        indexed_glb_with_texcoords([[0.0; 2]; 4], 4, 32, 5_125, false),
    ] {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::UnsupportedAccessor
        );
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(upload.byte_len(), 36 * ASSET_VERTEX_BYTES);
        assert!(upload.vertices().iter().all(|vertex| {
            vertex.texcoord_0.iter().all(|value| value.get() == 0.0)
                && vertex.texcoord_1.iter().all(|value| value.get() == 0.0)
        }));
    }
}

#[test]
fn wider_texture_coordinate_sets_proxy_only_after_every_declared_set_is_valid() {
    let coordinate = |semantic, values| RawAttribute {
        semantic,
        component_type: 5_126,
        kind: "VEC2",
        normalized: false,
        count: 3,
        byte_stride: 8,
        bytes: float_attribute_bytes(values, 8),
        bounds_fields: "",
    };
    let valid = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let wider = raw_attribute_glb(
        &[
            float_position_attribute(),
            coordinate("TEXCOORD_0", &valid),
            coordinate("TEXCOORD_1", &valid),
            coordinate("TEXCOORD_2", &valid),
        ],
        "",
    );
    let (store, hash) = process_with_proxy_policy(wider);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedFeature
    );

    let invalid = [[0.0, 0.0], [f32::NAN, 0.0], [0.0, 1.0]];
    for bytes in [
        raw_attribute_glb(
            &[
                float_position_attribute(),
                coordinate("TEXCOORD_0", &valid),
                coordinate("TEXCOORD_1", &valid),
                coordinate("TEXCOORD_2", &invalid),
            ],
            "",
        ),
        raw_attribute_glb(
            &[
                float_position_attribute(),
                coordinate("TEXCOORD_0", &valid),
                coordinate("TEXCOORD_2", &valid),
            ],
            "",
        ),
        raw_attribute_glb(
            &[
                float_position_attribute(),
                coordinate("TEXCOORD_0", &valid),
                coordinate("TEXCOORD_01", &valid),
            ],
            "",
        ),
    ] {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidTexcoord
        );
    }
}

#[test]
fn core_normalized_integer_texcoords_decode_without_mesh_quantization() {
    for (component_type, maximum, stride) in [(5_121, 255, 2), (5_123, 65_535, 4)] {
        let bytes = raw_attribute_glb(
            &[
                float_position_attribute(),
                RawAttribute {
                    semantic: "TEXCOORD_0",
                    component_type,
                    kind: "VEC2",
                    normalized: true,
                    count: 3,
                    byte_stride: stride,
                    bytes: integer_attribute_bytes(
                        component_type,
                        &[[0, maximum], [maximum, 0], [0, 0]],
                        stride,
                    ),
                    bounds_fields: "",
                },
            ],
            "",
        );
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(
            upload.vertices()[0]
                .texcoord_0
                .map(FiniteF32::get)
                .map(f32::to_bits),
            [0.0_f32, 1.0].map(f32::to_bits)
        );
        assert_eq!(upload.byte_len(), 3 * ASSET_VERTEX_BYTES);
    }
}

#[test]
fn mesh_quantization_position_matrix_decodes_into_the_fixed_vertex_abi() {
    let extension_fields = r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#;
    for (component_type, normalized, minimum, maximum, stride) in [
        (5_120, false, -128, 127, 4),
        (5_120, true, -128, 127, 4),
        (5_121, false, 0, 255, 4),
        (5_121, true, 0, 255, 4),
        (5_122, false, -32_768, 32_767, 8),
        (5_122, true, -32_768, 32_767, 8),
        (5_123, false, 0, 65_535, 8),
        (5_123, true, 0, 65_535, 8),
    ] {
        let signed = minimum < 0;
        let rows = if signed {
            [
                [minimum, minimum, 0],
                [maximum, minimum, 0],
                [0, maximum, 0],
            ]
        } else {
            [
                [minimum, minimum, 0],
                [maximum, minimum, 0],
                [minimum, maximum, 0],
            ]
        };
        let bounds = format!(r#","min":[{minimum},{minimum},0],"max":[{maximum},{maximum},0]"#);
        let bytes = raw_attribute_glb(
            &[RawAttribute {
                semantic: "POSITION",
                component_type,
                kind: "VEC3",
                normalized,
                count: 3,
                byte_stride: stride,
                bytes: integer_attribute_bytes(component_type, &rows, stride),
                bounds_fields: &bounds,
            }],
            extension_fields,
        );
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        assert_eq!(upload.byte_len(), 3 * ASSET_VERTEX_BYTES);
        let first_x = upload.vertices()[0].position[0].get();
        let expected = if normalized && signed {
            -1.0
        } else {
            exact_integer_f32(minimum)
        };
        assert_eq!(first_x.to_bits(), expected.to_bits());
        assert_eq!(store.record(hash).unwrap().decoded_bytes, 216);
        drop(upload);
        let eviction = store.evict(hash);
        assert_eq!(eviction.released_resident_cpu_bytes, 216);
    }
}

#[test]
fn mesh_quantization_normal_and_tangent_matrix_decodes_exact_boundaries() {
    let extension_fields = r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#;
    for (component_type, minimum, maximum, stride) in
        [(5_120, -128, 127, 4), (5_122, -32_768, 32_767, 8)]
    {
        let bytes = raw_attribute_glb(
            &[
                float_position_attribute(),
                RawAttribute {
                    semantic: "NORMAL",
                    component_type,
                    kind: "VEC3",
                    normalized: true,
                    count: 3,
                    byte_stride: stride,
                    bytes: integer_attribute_bytes(
                        component_type,
                        &[[minimum, 0, maximum]; 3],
                        stride,
                    ),
                    bounds_fields: "",
                },
            ],
            extension_fields,
        );
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        let normal = upload.vertices()[0].normal.map(FiniteF32::get);
        assert!(normal[0] < 0.0 && normal[2] > 0.0);
        assert!((normal.iter().map(|value| value * value).sum::<f32>() - 1.0).abs() < 1.0e-6);

        for handedness in [minimum, maximum] {
            let tangent_stride = if component_type == 5_120 { 4 } else { 8 };
            let bytes = raw_attribute_glb(
                &[
                    float_position_attribute(),
                    RawAttribute {
                        semantic: "TANGENT",
                        component_type,
                        kind: "VEC4",
                        normalized: true,
                        count: 3,
                        byte_stride: tangent_stride,
                        bytes: integer_attribute_bytes(
                            component_type,
                            &[[maximum, 0, 0, handedness]; 3],
                            tangent_stride,
                        ),
                        bounds_fields: "",
                    },
                ],
                extension_fields,
            );
            let hash = content_hash(&bytes);
            let mut store = AssetStore::default();
            store.enqueue(hash, bytes).unwrap();
            assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
            let upload = store
                .upload_job(AssetMeshKey {
                    content_hash: hash,
                    mesh_index: 0,
                })
                .unwrap();
            let expected_w = if handedness < 0 { -1.0_f32 } else { 1.0_f32 };
            assert_eq!(
                upload.vertices()[0]
                    .tangent
                    .map(FiniteF32::get)
                    .map(f32::to_bits),
                [1.0_f32, 0.0, 0.0, expected_w].map(f32::to_bits)
            );
        }
    }
}

#[test]
fn mesh_quantization_texcoord_matrix_decodes_exact_boundaries() {
    let extension_fields = r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#;
    for (component_type, normalized, minimum, maximum, stride) in [
        (5_120, false, -128, 127, 4),
        (5_120, true, -128, 127, 4),
        (5_121, false, 0, 255, 4),
        (5_121, true, 0, 255, 4),
        (5_122, false, -32_768, 32_767, 4),
        (5_122, true, -32_768, 32_767, 4),
        (5_123, false, 0, 65_535, 4),
        (5_123, true, 0, 65_535, 4),
    ] {
        let bytes = raw_attribute_glb(
            &[
                float_position_attribute(),
                RawAttribute {
                    semantic: "TEXCOORD_0",
                    component_type,
                    kind: "VEC2",
                    normalized,
                    count: 3,
                    byte_stride: stride,
                    bytes: integer_attribute_bytes(
                        component_type,
                        &[[minimum, maximum], [maximum, minimum], [0, 0]],
                        stride,
                    ),
                    bounds_fields: "",
                },
                RawAttribute {
                    semantic: "TEXCOORD_1",
                    component_type,
                    kind: "VEC2",
                    normalized,
                    count: 3,
                    byte_stride: stride,
                    bytes: integer_attribute_bytes(
                        component_type,
                        &[[maximum, minimum], [minimum, maximum], [0, 0]],
                        stride,
                    ),
                    bounds_fields: "",
                },
            ],
            extension_fields,
        );
        let hash = content_hash(&bytes);
        let mut store = AssetStore::default();
        store.enqueue(hash, bytes).unwrap();
        assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
        let upload = store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0,
            })
            .unwrap();
        let texcoord = upload.vertices()[0].texcoord_0.map(FiniteF32::get);
        let secondary = upload.vertices()[0].texcoord_1.map(FiniteF32::get);
        let expected_min = if normalized && minimum < 0 {
            -1.0
        } else if normalized {
            0.0
        } else {
            exact_integer_f32(minimum)
        };
        let expected_max = if normalized {
            1.0
        } else {
            exact_integer_f32(maximum)
        };
        assert_eq!(texcoord[0].to_bits(), expected_min.to_bits());
        assert_eq!(texcoord[1].to_bits(), expected_max.to_bits());
        assert_eq!(secondary[0].to_bits(), expected_max.to_bits());
        assert_eq!(secondary[1].to_bits(), expected_min.to_bits());
    }
}

#[test]
fn mesh_quantization_validates_unused_indexed_source_values() {
    let extension_fields = r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#;
    let bytes = raw_attribute_glb_with_indices(
        &[
            RawAttribute {
                semantic: "POSITION",
                component_type: 5_126,
                kind: "VEC3",
                normalized: false,
                count: 4,
                byte_stride: 12,
                bytes: float_attribute_bytes(
                    &[
                        [-0.75, -0.75, 0.0],
                        [0.75, -0.75, 0.0],
                        [0.0, 0.75, 0.0],
                        [0.0, 0.0, 1.0],
                    ],
                    12,
                ),
                bounds_fields: "",
            },
            RawAttribute {
                semantic: "NORMAL",
                component_type: 5_120,
                kind: "VEC3",
                normalized: true,
                count: 4,
                byte_stride: 4,
                bytes: integer_attribute_bytes(
                    5_120,
                    &[[0, 0, 127], [0, 0, 127], [0, 0, 127], [0, 0, 0]],
                    4,
                ),
                bounds_fields: "",
            },
        ],
        extension_fields,
        Some(&[0, 1, 2]),
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidNormal
    );
}

#[test]
fn mesh_quantization_requires_ratified_markers_and_exact_raw_bounds() {
    let rows = [[-128, -128, 0], [127, -128, 0], [0, 127, 0]];
    let position = |bounds_fields| RawAttribute {
        semantic: "POSITION",
        component_type: 5_120,
        kind: "VEC3",
        normalized: true,
        count: 3,
        byte_stride: 4,
        bytes: integer_attribute_bytes(5_120, &rows, 4),
        bounds_fields,
    };
    for (root_fields, bounds_fields) in [
        ("", r#","min":[-128,-128,0],"max":[127,127,0]"#),
        (
            r#","extensionsUsed":["KHR_mesh_quantization"]"#,
            r#","min":[-128,-128,0],"max":[127,127,0]"#,
        ),
        (
            r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#,
            r#","max":[127,127,0]"#,
        ),
        (
            r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#,
            r#","min":[-127,-128,0],"max":[127,127,0]"#,
        ),
        (
            r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#,
            r#","min":[-128,-128],"max":[127,127,0]"#,
        ),
        (
            r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#,
            r#","min":[-127.5,-128,0],"max":[127,127,0]"#,
        ),
        (
            r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#,
            r#","min":[-129,-128,0],"max":[127,127,0]"#,
        ),
        (
            r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#,
            r#","min":[1,-128,0],"max":[0,127,0]"#,
        ),
    ] {
        let bytes = raw_attribute_glb(&[position(bounds_fields)], root_fields);
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::InvalidJson
        );
    }

    let normalized_texcoords = RawAttribute {
        semantic: "TEXCOORD_0",
        component_type: 5_121,
        kind: "VEC2",
        normalized: true,
        count: 3,
        byte_stride: 4,
        bytes: integer_attribute_bytes(5_121, &[[0, 255], [255, 0], [0, 0]], 4),
        bounds_fields: r#","min":[0,0],"max":[255,255]"#,
    };
    let bytes = raw_attribute_glb(&[float_position_attribute(), normalized_texcoords], "");
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);

    let mismatched_texcoords = RawAttribute {
        semantic: "TEXCOORD_0",
        component_type: 5_121,
        kind: "VEC2",
        normalized: true,
        count: 3,
        byte_stride: 4,
        bytes: integer_attribute_bytes(5_121, &[[0, 255], [255, 0], [0, 0]], 4),
        bounds_fields: r#","min":[0,0],"max":[254,255]"#,
    };
    let bytes = raw_attribute_glb(&[float_position_attribute(), mismatched_texcoords], "");
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn floating_accessor_bounds_compare_after_f32_rounding() {
    let bytes = raw_attribute_glb(
        &[RawAttribute {
            semantic: "POSITION",
            component_type: 5_126,
            kind: "VEC3",
            normalized: false,
            count: 3,
            byte_stride: 12,
            bytes: float_attribute_bytes(&[[0.1, 0.1, 0.0], [0.2, 0.1, 0.0], [0.1, 0.2, 0.0]], 12),
            bounds_fields: r#","min":[0.1,0.1,0],"max":[0.2,0.2,0]"#,
        }],
        "",
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
}

#[test]
fn null_accessor_bounds_are_not_treated_as_omitted() {
    let null_texcoords = RawAttribute {
        semantic: "TEXCOORD_0",
        component_type: 5_121,
        kind: "VEC2",
        normalized: true,
        count: 3,
        byte_stride: 2,
        bytes: integer_attribute_bytes(5_121, &[[0, 255], [255, 0], [0, 0]], 2),
        bounds_fields: r#","min":null,"max":[255,255]"#,
    };
    let bytes = raw_attribute_glb(&[float_position_attribute(), null_texcoords], "");
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn mesh_quantization_alignment_and_source_count_limits_fail_before_decode() {
    let extension_fields = r#","extensionsUsed":["KHR_mesh_quantization"],"extensionsRequired":["KHR_mesh_quantization"]"#;
    let bounds = r#","min":[-128,-128,0],"max":[127,127,0]"#;
    let bytes = raw_attribute_glb(
        &[RawAttribute {
            semantic: "POSITION",
            component_type: 5_120,
            kind: "VEC3",
            normalized: true,
            count: 3,
            byte_stride: 3,
            bytes: integer_attribute_bytes(
                5_120,
                &[[-128, -128, 0], [127, -128, 0], [0, 127, 0]],
                3,
            ),
            bounds_fields: bounds,
        }],
        extension_fields,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedAccessor
    );

    let mut truncated =
        integer_attribute_bytes(5_120, &[[-128, -128, 0], [127, -128, 0], [0, 127, 0]], 4);
    truncated.truncate(10);
    let bytes = raw_attribute_glb(
        &[RawAttribute {
            semantic: "POSITION",
            component_type: 5_120,
            kind: "VEC3",
            normalized: true,
            count: 3,
            byte_stride: 4,
            bytes: truncated,
            bounds_fields: bounds,
        }],
        extension_fields,
    );
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidBufferRange
    );

    let bytes = raw_attribute_glb(
        &[RawAttribute {
            semantic: "POSITION",
            component_type: 5_120,
            kind: "VEC3",
            normalized: true,
            count: 3,
            byte_stride: 4,
            bytes: integer_attribute_bytes(
                5_120,
                &[[-128, -128, 0], [127, -128, 0], [0, 127, 0]],
                4,
            ),
            bounds_fields: bounds,
        }],
        extension_fields,
    );
    let hash = content_hash(&bytes);
    let mut exact_config = AssetStoreConfig::default();
    exact_config.limits.max_vertices_per_mesh = NonZeroU32::new(3).unwrap();
    let mut exact = AssetStore::new(exact_config);
    exact.enqueue(hash, bytes.clone()).unwrap();
    assert_eq!(exact.process_next().unwrap().state, AssetState::Ready);

    let mut config = AssetStoreConfig::default();
    config.limits.max_vertices_per_mesh = NonZeroU32::new(2).unwrap();
    let mut narrow = AssetStore::new(config);
    narrow.enqueue(hash, bytes).unwrap();
    assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(
        narrow.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );
}

#[test]
fn invalid_normal_values_and_ranges_never_receive_a_proxy() {
    let cases = [
        (
            glb_with_normals([[0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]], 3, 36, false),
            AssetDiagnosticCode::InvalidNormal,
        ),
        (
            glb_with_normals(
                [[f32::NAN, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
                3,
                36,
                false,
            ),
            AssetDiagnosticCode::InvalidNormal,
        ),
        (
            glb_with_normals([[0.0, 0.0, 1.0]; 3], 2, 36, false),
            AssetDiagnosticCode::InvalidNormal,
        ),
        (
            glb_with_normals([[0.0, 0.0, 1.0]; 3], 3, 24, false),
            AssetDiagnosticCode::InvalidBufferRange,
        ),
    ];
    for (bytes, expected) in cases {
        let (store, hash) = process_with_proxy_policy(bytes);
        assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
        assert_eq!(store.record(hash).unwrap().diagnostics[0].code, expected);
    }
}

#[test]
fn degenerate_position_only_triangle_never_receives_a_proxy() {
    let (store, hash) = process_with_proxy_policy(degenerate_position_only_glb());
    assert_eq!(store.record(hash).unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidNormal
    );
}

#[test]
fn unsupported_normal_encoding_obeys_explicit_proxy_policy() {
    let bytes = glb_with_normals([[0.0, 0.0, 1.0]; 3], 3, 36, true);
    let (store, hash) = process_with_proxy_policy(bytes);
    assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedAccessor
    );
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.byte_len(), 36 * ASSET_VERTEX_BYTES);
    assert_emissive(upload.material().emissive(), [0.0; 3]);
    for vertex in upload.vertices() {
        let length = vertex
            .normal
            .iter()
            .map(|value| value.get() * value.get())
            .sum::<f32>()
            .sqrt();
        assert!((length - 1.0).abs() <= f32::EPSILON);
        assert_texcoord(vertex.texcoord_0, [0.0, 0.0]);
    }
}

#[test]
fn content_hash_mismatch_fails_before_record_or_queue_mutation() {
    let bytes = fixture();
    let wrong = content_hash(b"different immutable bytes");
    let mut store = AssetStore::default();
    assert!(matches!(
        store.enqueue(wrong, bytes),
        Err(AssetError::ContentHashMismatch { .. })
    ));
    assert_eq!(store.stats().records, 0);
    assert_eq!(store.stats().pending_imports, 0);
    assert_eq!(store.stats().oldest_pending_import_age_micros, None);
}

#[test]
fn every_truncated_fixture_prefix_is_rejected_without_a_panic() {
    let bytes = fixture();
    for end in 0..bytes.len() {
        let source = bytes[..end].to_vec();
        let hash = content_hash(&source);
        let mut store = AssetStore::default();
        store
            .enqueue(hash, source)
            .expect("bounded prefix should queue");
        let outcome = store.process_next().expect("prefix should be processed");
        assert_eq!(outcome.state, AssetState::Rejected, "prefix length {end}");
        assert_eq!(store.record(hash).unwrap().diagnostics.len(), 1);
    }
}

#[test]
fn unsupported_extensions_are_typed_and_proxy_policy_is_explicit() {
    let source = fixture();
    let json = r#"{"asset":{"version":"2.0"},"extensionsUsed":["EXT_example"],"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"mode":4}]}]}"#;
    let bytes = glb_with_json(json, &source[source.len() - 36..]);
    let hash = content_hash(&bytes);
    let mut rejecting = AssetStore::default();
    rejecting.enqueue(hash, bytes.clone()).unwrap();
    assert_eq!(
        rejecting.process_next().unwrap().state,
        AssetState::Rejected
    );
    assert_eq!(
        rejecting.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedExtension
    );

    let proxy_bytes = 36 * ASSET_VERTEX_BYTES;
    let mut exact_config = AssetStoreConfig {
        unsupported_policy: UnsupportedAssetPolicy::ProxyCuboid,
        ..AssetStoreConfig::default()
    };
    exact_config.limits.max_asset_decoded_bytes = NonZeroU64::new(proxy_bytes).unwrap();
    let mut proxying = AssetStore::new(exact_config);
    proxying.enqueue(hash, bytes.clone()).unwrap();
    assert_eq!(
        proxying.process_next().unwrap().state,
        AssetState::ProxyReady
    );
    let upload = proxying
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.vertices().len(), 36);
    assert_color(upload.base_color(), [1.0, 0.0, 1.0, 1.0]);
    assert_eq!(
        upload.material().metallic().get().to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        upload.material().roughness().get().to_bits(),
        0.8_f32.to_bits()
    );
    assert!(!upload.material().double_sided());
    let decoded_bytes = proxying.record(hash).unwrap().decoded_bytes;
    let eviction = proxying.evict(hash);
    assert_eq!(eviction.previous_state, Some(AssetState::ProxyReady));
    assert_eq!(eviction.released_resident_cpu_bytes, decoded_bytes);
    assert_eq!(eviction.removed_meshes, 1);
    assert_eq!(eviction.removed_textures, 0);
    assert_eq!(proxying.stats().records, 0);

    let mut narrow_config = exact_config;
    narrow_config.limits.max_asset_decoded_bytes = NonZeroU64::new(proxy_bytes - 1).unwrap();
    let mut narrow = AssetStore::new(narrow_config);
    narrow.enqueue(hash, bytes).unwrap();
    assert_eq!(narrow.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(narrow.record(hash).unwrap().decoded_bytes, 0);
    assert_eq!(narrow.stats().resident_cpu_bytes, 0);
    assert_eq!(
        narrow.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::ByteLimitExceeded
    );
}

#[test]
fn malformed_extension_declarations_never_receive_a_proxy() {
    let bytes = glb_with_json(
        r#"{"asset":{"version":"2.0"},"extensionsUsed":"not-an-array","buffers":[],"bufferViews":[],"accessors":[],"meshes":[]}"#,
        &[],
    );
    let hash = content_hash(&bytes);
    let mut store = AssetStore::new(AssetStoreConfig {
        unsupported_policy: UnsupportedAssetPolicy::ProxyCuboid,
        ..AssetStoreConfig::default()
    });
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn standard_scene_selector_is_typed_but_malformed_selector_never_proxies() {
    let source = fixture();
    let base = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"byteOffset":0,"componentType":5126,"count":3,"type":"VEC3"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"mode":4}]}]}"#;
    let base = base.strip_suffix('}').unwrap();
    let binary = &source[source.len() - 36..];
    let valid = glb_with_json(&format!(r#"{base},"scene":0,"scenes":[{{}}]}}"#), binary);
    let valid_hash = content_hash(&valid);
    let mut store = AssetStore::new(AssetStoreConfig {
        unsupported_policy: UnsupportedAssetPolicy::ProxyCuboid,
        ..AssetStoreConfig::default()
    });
    store.enqueue(valid_hash, valid).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    assert!(
        store
            .scene_blueprint(valid_hash)
            .unwrap()
            .nodes()
            .is_empty()
    );

    let malformed = glb_with_json(&format!(r#"{base},"scene":"zero"}}"#), binary);
    let malformed_hash = content_hash(&malformed);
    store.enqueue(malformed_hash, malformed).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(malformed_hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::InvalidJson
    );
}

#[test]
fn decoded_vertex_and_pending_source_limits_fail_closed() {
    let bytes = fixture();
    let hash = content_hash(&bytes);
    let mut config = AssetStoreConfig::default();
    config.limits.max_vertices_per_mesh = NonZeroU32::new(2).unwrap();
    let mut store = AssetStore::new(config);
    store.enqueue(hash, bytes.clone()).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::CollectionLimitExceeded
    );

    let mut config = AssetStoreConfig::default();
    config.limits.max_asset_decoded_bytes = NonZeroU64::new(95).unwrap();
    let mut store = AssetStore::new(config);
    store.enqueue(hash, bytes.clone()).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Rejected);
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::ByteLimitExceeded
    );

    let mut config = AssetStoreConfig::default();
    config.limits.max_pending_imports = NonZeroU32::new(2).unwrap();
    config.limits.max_pending_source_bytes =
        NonZeroU64::new(u64::try_from(bytes.len()).unwrap()).unwrap();
    let mut store = AssetStore::new(config);
    store.enqueue(hash, bytes).unwrap();
    let second = vec![0_u8];
    assert!(matches!(
        store.enqueue(content_hash(&second), second),
        Err(AssetError::PendingSourceBytesExceeded { .. })
    ));
}

fn assert_indexed_vertex_colors(bytes: Vec<u8>, source_colors: [[f32; 4]; 4]) {
    let hash = content_hash(&bytes);
    let mut store = AssetStore::default();
    store.enqueue(hash, bytes).unwrap();
    assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
    let upload = store
        .upload_job(AssetMeshKey {
            content_hash: hash,
            mesh_index: 0,
        })
        .unwrap();
    assert_eq!(upload.byte_len(), 3 * ASSET_VERTEX_BYTES);
    for (vertex, source_index) in upload.vertices().iter().zip([2, 0, 1]) {
        assert_color(vertex.color_0, source_colors[source_index]);
    }
}

fn assert_normalized_u16_vertex_colors(kind: &str) {
    let source = [
        [0_u16, 16_384, 65_535, 32_768],
        [65_535, 32_768, 16_384, 0],
        [8_192, 24_576, 40_960, 57_344],
        [1, 2, 3, 4],
    ];
    let component_count = if kind == "VEC3" { 3 } else { 4 };
    let mut bytes = Vec::with_capacity(32);
    for color in source {
        let start = bytes.len();
        for component in color.into_iter().take(component_count) {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
        bytes.resize(start + 8, 0);
    }
    let expected = source.map(|value| {
        let mut decoded = value.map(|component| f32::from(component) / 65_535.0);
        if component_count == 3 {
            decoded[3] = 1.0;
        }
        decoded
    });
    assert_indexed_vertex_colors(
        indexed_glb_with_color_bytes(&bytes, 4, 5_123, kind, true, 8, r#""COLOR_0":1"#),
        expected,
    );
}

fn assert_color(actual: [cogniform_protocol::UnitF32; 4], expected: [f32; 4]) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert!((actual.get() - expected).abs() <= f32::EPSILON);
    }
}

fn assert_emissive(actual: [f32; 3], expected: [f32; 3]) {
    assert_eq!(actual.map(f32::to_bits), expected.map(f32::to_bits));
}

fn assert_normal(actual: [cogniform_protocol::FiniteF32; 3], expected: [f32; 3]) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert!((actual.get() - expected).abs() <= 1.0e-6);
    }
}

fn assert_texcoord(actual: [cogniform_protocol::FiniteF32; 2], expected: [f32; 2]) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert_eq!(actual.get().to_bits(), expected.to_bits());
    }
}

#[test]
fn textured_glbs_recover_after_aggregate_residency_pressure_in_either_order() {
    // Two distinct 2x2 textures, each with 216 mesh bytes and 16 texel bytes.
    const SIZE: u64 = 232;
    for (first, second) in [(17, 231), (231, 17)] {
        let a = rgba_texture_glb(&[[first, 0, 0, 255]; 4], 2, 2);
        let b = rgba_texture_glb(&[[second, 0, 0, 255]; 4], 2, 2);
        let left = content_hash(&a);
        let right = content_hash(&b);
        let key = |content_hash| AssetMeshKey {
            content_hash,
            mesh_index: 0,
        };
        for budget in [SIZE * 2 - 1, SIZE * 2] {
            let mut config = AssetStoreConfig::default();
            config.limits.max_resident_cpu_bytes = NonZeroU64::new(budget).unwrap();
            let mut store = AssetStore::new(config);
            store.enqueue(left, a.clone()).unwrap();
            store.enqueue(right, b.clone()).unwrap();
            assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
            let retained = store.upload_job(key(left)).unwrap();
            let outcome = store.process_next().unwrap();
            assert_eq!(outcome.content_hash, right);
            assert_eq!(store.stats().pending_source_bytes, 0);
            assert_eq!(store.stats().pending_imports, 0);
            if budget == SIZE * 2 {
                assert_eq!(outcome.state, AssetState::Ready);
                assert_eq!(store.stats().resident_cpu_bytes, budget);
            } else {
                assert_eq!(outcome.state, AssetState::Rejected);
                let record = store.record(right).unwrap();
                assert_eq!(record.decoded_bytes, 0);
                assert_eq!(
                    record.diagnostics[0].code,
                    AssetDiagnosticCode::ByteLimitExceeded
                );
                assert!(store.upload_job(key(right)).is_err());
                assert_eq!(store.stats().resident_cpu_bytes, SIZE);
                assert_eq!(store.evict(right).released_resident_cpu_bytes, 0);
            }
            assert_eq!(
                store
                    .upload_job(key(left))
                    .unwrap()
                    .base_color_texture()
                    .unwrap()
                    .rgba8()[0],
                first
            );
            assert_eq!(store.evict(left).released_resident_cpu_bytes, SIZE);
            assert!(store.upload_job(key(left)).is_err());
            if budget < SIZE * 2 {
                store.enqueue(right, b.clone()).unwrap();
                assert_eq!(store.process_next().unwrap().state, AssetState::Ready);
            }
            assert_eq!(store.stats().resident_cpu_bytes, SIZE);
            assert_eq!(store.stats().records, 1);
            let recovered = store.upload_job(key(right)).unwrap();
            assert_eq!(
                recovered.base_color_texture().unwrap().rgba8(),
                [second, 0, 0, 255].repeat(4)
            );
            assert_eq!(
                retained.base_color_texture().unwrap().rgba8(),
                [first, 0, 0, 255].repeat(4)
            );
            assert_eq!(store.evict(right).removed_textures, 1);
            assert_eq!(store.stats().resident_cpu_bytes, 0);
            assert_eq!(store.stats().records, 0);
        }
    }
}

#[test]
fn embedded_png_ends_at_first_terminal_chunk_in_either_texture_slot() {
    let base = encode_png(2, 2, png::ColorType::Rgba, png::BitDepth::Eight, &[19; 16]);
    let normal = encode_png(2, 2, png::ColorType::Rgba, png::BitDepth::Eight, &[127; 16]);
    let valid = dual_textured_triangle_glb(&base, &normal, false);
    let (store, hash) = process_with_proxy_policy(valid);
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);

    let end = &base[base.len() - 12..];
    let mut overrun = base.clone();
    overrun[33..37].copy_from_slice(&u32::MAX.to_be_bytes());
    for broken in [
        [base.as_slice(), end].concat(),
        [base.as_slice(), normal.as_slice()].concat(),
        [base.as_slice(), b"junk", end].concat(),
        overrun,
    ] {
        for bytes in [
            dual_textured_triangle_glb(&broken, &normal, false),
            dual_textured_triangle_glb(&base, &broken, false),
        ] {
            let (store, hash) = process_with_proxy_policy(bytes);
            let record = store.record(hash).unwrap();
            assert_eq!(record.state, AssetState::Rejected);
            assert_eq!(
                record.diagnostics[0].code,
                AssetDiagnosticCode::InvalidImage
            );
            assert_eq!(store.stats().pending_source_bytes, 0);
            assert_eq!(store.stats().resident_cpu_bytes, 0);
            assert!(
                store
                    .upload_job(AssetMeshKey {
                        content_hash: hash,
                        mesh_index: 0
                    })
                    .is_err()
            );
        }
    }
}
