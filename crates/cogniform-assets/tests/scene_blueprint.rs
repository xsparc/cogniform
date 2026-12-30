//! Selected-scene hierarchy, accounting, malformed-input, and lifecycle contracts.

use core::num::{NonZeroU32, NonZeroU64};

use cogniform_assets::{
    AssetDiagnosticCode, AssetLimits, AssetMeshKey, AssetSceneNode, AssetState, AssetStore,
    AssetStoreConfig, UnsupportedAssetPolicy, content_hash,
};
use serde_json::{Value, json};

fn source(fields: Value) -> Vec<u8> {
    let hex = include_str!("../../../tests/assets/triangle.glb.hex").trim();
    let source: Vec<_> = hex
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    let length = u32::from_le_bytes(source[12..16].try_into().unwrap()) as usize;
    let binary = &source[28 + length..];
    let mut document: Value = serde_json::from_slice(&source[20..20 + length]).unwrap();
    let Value::Object(fields) = fields else {
        panic!("fixture fields are an object")
    };
    document.as_object_mut().unwrap().extend(fields);
    let mut json = serde_json::to_vec(&document).unwrap();
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut glb = b"glTF".to_vec();
    for number in [
        2,
        u32::try_from(28 + json.len() + binary.len()).unwrap(),
        u32::try_from(json.len()).unwrap(),
        0x4e4f_534a,
    ] {
        glb.extend(number.to_le_bytes());
    }
    glb.extend(json);
    glb.extend(u32::try_from(binary.len()).unwrap().to_le_bytes());
    glb.extend(0x004e_4942_u32.to_le_bytes());
    glb.extend(binary);
    glb
}

fn fields() -> Value {
    json!({"scene": 1, "scenes": [{"nodes": [3]}, {"nodes": [0], "name": "discard me"}],
        "nodes": [{"children": [2, 1], "translation": [1, 2, 3]},
                  {"mesh": 0, "scale": [2, 3, 4]}, {"mesh": 0}, {"mesh": 0}]})
}

fn import(
    fields: Value,
    config: AssetStoreConfig,
) -> (AssetStore, cogniform_protocol::ContentHash) {
    let source = source(fields);
    let hash = content_hash(&source);
    let mut store = AssetStore::new(config);
    store.enqueue(hash, source).unwrap();
    assert!(store.scene_blueprint(hash).is_none());
    store.process_next().unwrap();
    (store, hash)
}

fn rejects(fields: &Value, code: AssetDiagnosticCode) {
    for policy in [
        UnsupportedAssetPolicy::Reject,
        UnsupportedAssetPolicy::ProxyCuboid,
    ] {
        let (store, hash) = import(
            fields.clone(),
            AssetStoreConfig {
                unsupported_policy: policy,
                ..Default::default()
            },
        );
        let record = store.record(hash).unwrap();
        assert_eq!(record.state, AssetState::Rejected);
        assert_eq!(record.diagnostics[0].code, code);
        assert!(store.scene_blueprint(hash).is_none());
        assert_eq!(record.decoded_bytes, 0);
        assert_eq!(store.stats().resident_cpu_bytes, 0);
    }
}

#[test]
fn selected_closure_preserves_source_indices_repeated_meshes_and_positive_trs() {
    let (store, hash) = import(fields(), AssetStoreConfig::default());
    assert_eq!(store.record(hash).unwrap().state, AssetState::Ready);
    let scene = store.scene_blueprint(hash).unwrap();
    assert_eq!(scene.scene_index(), 1);
    assert_eq!(scene.roots(), &[0]);
    assert_eq!(
        scene
            .nodes()
            .iter()
            .map(AssetSceneNode::source_index)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert_eq!(
        scene
            .nodes()
            .iter()
            .map(AssetSceneNode::parent_index)
            .collect::<Vec<_>>(),
        vec![None, Some(0), Some(0)]
    );
    assert_eq!(
        scene
            .nodes()
            .iter()
            .map(AssetSceneNode::mesh_index)
            .collect::<Vec<_>>(),
        vec![None, Some(0), Some(0)]
    );
    assert_eq!(
        scene.nodes()[0].transform().translation.z.get().to_bits(),
        3.0_f32.to_bits()
    );
    assert_eq!(
        scene.nodes()[1].transform().scale.y.get().to_bits(),
        3.0_f32.to_bits()
    );
    assert_eq!(
        scene.nodes()[2].transform().rotation.w.get().to_bits(),
        1.0_f32.to_bits()
    );
    assert!(
        store
            .upload_job(AssetMeshKey {
                content_hash: hash,
                mesh_index: 0
            })
            .is_ok()
    );
    let (legacy, legacy_hash) = import(json!({}), AssetStoreConfig::default());
    assert!(legacy.scene_blueprint(legacy_hash).is_none());
    assert_eq!(
        store.record(hash).unwrap().decoded_bytes,
        legacy.record(legacy_hash).unwrap().decoded_bytes + scene.decoded_bytes()
    );
}

#[test]
fn invalid_complete_graphs_never_proxy_even_outside_selected_closure() {
    let mut cases = Vec::new();
    let mut value = fields();
    value["nodes"][3]["children"] = json!([3]);
    cases.push(value);
    let mut value = fields();
    value["nodes"][3]["children"] = json!([1]);
    cases.push(value);
    let mut value = fields();
    value["nodes"][0]["children"] = json!([1, 1]);
    cases.push(value);
    let mut value = fields();
    value["nodes"][0]["children"] = json!([99]);
    cases.push(value);
    let mut value = fields();
    value["scenes"][0]["nodes"] = json!([1]);
    cases.push(value);
    let mut value = fields();
    value["scenes"][0]["nodes"] = json!([3, 3]);
    cases.push(value);
    let mut value = fields();
    value["scene"] = json!(9);
    cases.push(value);
    let mut value = fields();
    value["nodes"][3]["mesh"] = json!(9);
    cases.push(value);
    let mut value = fields();
    value["nodes"][3]["rotation"] = json!([0, 0, 0, 0]);
    cases.push(value);
    let mut value = fields();
    value["nodes"][3]["translation"] = json!([1e100, 0, 0]);
    cases.push(value);
    let mut value = fields();
    value["nodes"][0]["children"] = Value::Null;
    cases.push(value);
    let mut value = fields();
    value["scenes"] = json!([]);
    cases.push(value);
    let mut value = fields();
    value["nodes"][0]["typo"] = json!(true);
    cases.push(value);
    for value in cases {
        rejects(&value, AssetDiagnosticCode::InvalidJson);
    }
}

#[test]
fn excluded_features_have_no_blueprint_including_when_proxy_is_enabled() {
    for node in [
        json!({"scale": [0, 1, 1]}),
        json!({"scale": [-1, 1, 1]}),
        json!({"matrix": [1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]}),
        json!({"extensions": {}}),
        json!({"extras": null}),
        json!({"weights": [1]}),
    ] {
        let mut value = fields();
        value["nodes"][3] = node;
        let (store, hash) = import(
            value,
            AssetStoreConfig {
                unsupported_policy: UnsupportedAssetPolicy::ProxyCuboid,
                ..Default::default()
            },
        );
        assert_eq!(store.record(hash).unwrap().state, AssetState::ProxyReady);
        assert!(store.scene_blueprint(hash).is_none());
    }
    let mut value = fields();
    value.as_object_mut().unwrap().remove("scene");
    let (store, hash) = import(value, AssetStoreConfig::default());
    assert_eq!(
        store.record(hash).unwrap().diagnostics[0].code,
        AssetDiagnosticCode::UnsupportedFeature
    );
}

#[test]
fn malformed_scene_wins_over_an_unrelated_unsupported_feature() {
    let mut value = fields();
    value["nodes"][3]["children"] = json!([3]);
    value["extensionsUsed"] = json!(["UNKNOWN_extension"]);
    rejects(&value, AssetDiagnosticCode::InvalidJson);
}

#[test]
fn collection_depth_and_utf8_name_limits_apply_to_every_record() {
    for limits in [
        AssetLimits {
            max_scenes: NonZeroU32::new(1).unwrap(),
            ..Default::default()
        },
        AssetLimits {
            max_scene_nodes: NonZeroU32::new(3).unwrap(),
            ..Default::default()
        },
        AssetLimits {
            max_scene_depth: NonZeroU32::new(1).unwrap(),
            ..Default::default()
        },
        AssetLimits {
            max_scene_name_bytes: NonZeroU32::new(2).unwrap(),
            ..Default::default()
        },
    ] {
        let (store, hash) = import(
            fields(),
            AssetStoreConfig {
                limits,
                ..Default::default()
            },
        );
        assert_eq!(
            store.record(hash).unwrap().diagnostics[0].code,
            AssetDiagnosticCode::CollectionLimitExceeded
        );
    }
    let mut value = fields();
    value["nodes"][3]["name"] = json!("é".repeat(129));
    rejects(&value, AssetDiagnosticCode::CollectionLimitExceeded);
}

#[test]
fn accounting_limits_and_eviction_are_atomic_and_rehydration_is_exact() {
    let (mut store, hash) = import(fields(), AssetStoreConfig::default());
    let original = store.scene_blueprint(hash).unwrap().clone();
    let bytes = store.record(hash).unwrap().decoded_bytes;
    for limits in [
        AssetLimits {
            max_asset_decoded_bytes: NonZeroU64::new(bytes - 1).unwrap(),
            ..Default::default()
        },
        AssetLimits {
            max_resident_cpu_bytes: NonZeroU64::new(bytes - 1).unwrap(),
            ..Default::default()
        },
    ] {
        let (limited, key) = import(
            fields(),
            AssetStoreConfig {
                limits,
                ..Default::default()
            },
        );
        assert_eq!(limited.record(key).unwrap().state, AssetState::Rejected);
        assert_eq!(limited.stats().resident_cpu_bytes, 0);
        assert!(limited.scene_blueprint(key).is_none());
    }
    store.evict(hash);
    assert!(store.scene_blueprint(hash).is_none());
    assert_eq!(store.stats().resident_cpu_bytes, 0);
    store.enqueue(hash, source(fields())).unwrap();
    store.process_next().unwrap();
    assert_eq!(store.scene_blueprint(hash), Some(&original));
}

#[test]
fn empty_selected_scene_and_quaternion_tolerance_are_explicit() {
    let (store, hash) = import(
        json!({"scene": 0, "scenes": [{}]}),
        AssetStoreConfig::default(),
    );
    assert_eq!(store.scene_blueprint(hash).unwrap().nodes().len(), 0);
    let mut value = fields();
    value["nodes"][3]["rotation"] = json!([0, 0, 0, 1.000_001]);
    value["scene"] = json!(0);
    let (store, hash) = import(value, AssetStoreConfig::default());
    assert_eq!(
        store.scene_blueprint(hash).unwrap().nodes()[0]
            .transform()
            .rotation
            .w
            .get()
            .to_bits(),
        1.0_f32.to_bits()
    );
    let mut value = fields();
    value["nodes"][3]["rotation"] = json!([0, 0, 0, 1.00001]);
    rejects(&value, AssetDiagnosticCode::InvalidJson);
}

#[test]
fn every_three_node_edge_set_preserves_only_the_selected_forest() {
    // Bit 3*i+j denotes i -> j. With node 0 as the only selected root,
    // enumerate the legal forests independently of the importer's traversal.
    for mask in 0_u16..512 {
        let mut nodes = vec![json!({"mesh": 0}); 3];
        for (i, node) in nodes.iter_mut().enumerate() {
            let children: Vec<_> = (0..3).filter(|&j| mask & (1 << (3 * i + j)) != 0).collect();
            if !children.is_empty() {
                node["children"] = json!(children);
            }
        }
        let document = json!({"scene": 0, "scenes": [{"nodes": [0]}], "nodes": nodes});
        let expected = match mask {
            0 | 32 | 128 => vec![(0, None)],
            2 => vec![(0, None), (1, Some(0))],
            4 => vec![(0, None), (2, Some(0))],
            6 => vec![(0, None), (1, Some(0)), (2, Some(0))],
            34 => vec![(0, None), (1, Some(0)), (2, Some(1))],
            132 => vec![(0, None), (1, Some(2)), (2, Some(0))],
            _ => {
                rejects(&document, AssetDiagnosticCode::InvalidJson);
                continue;
            }
        };
        let (store, hash) = import(document, AssetStoreConfig::default());
        let scene = store.scene_blueprint(hash).unwrap();
        let actual: Vec<_> = scene
            .nodes()
            .iter()
            .map(|node| (node.source_index(), node.parent_index()))
            .collect();
        assert_eq!(actual, expected, "edge mask {mask}");
    }
}

#[test]
fn lineage_follows_sparse_source_indices_and_distinguishes_mesh_instances() {
    let document = json!({
        "scene": 0, "scenes": [{"nodes": [4, 2]}, {"nodes":[1]}],
        "nodes": [{"mesh":0}, {"mesh":0}, {"mesh":0}, {"children":[0]},
                  {"children":[3, 5]}, {"mesh":0}]
    });
    let (store, hash) = import(document, AssetStoreConfig::default());
    let scene = store.scene_blueprint(hash).unwrap();
    let path = |index| {
        scene
            .lineage(index)
            .unwrap()
            .into_iter()
            .map(AssetSceneNode::source_index)
            .collect::<Vec<_>>()
    };
    assert_eq!(path(0), [4, 3, 0]);
    assert_eq!(path(5), [4, 5]);
    assert_eq!(path(2), [2]);
    assert_eq!(path(4), [4]);
    assert!(scene.lineage(1).is_none());
    assert!(scene.lineage(u32::MAX).is_none());
    assert_eq!(path(0), [4, 3, 0]);
}

#[test]
fn subtree_preserves_instances_across_groups_without_collecting_other_roots() {
    let document = json!({
        "scene": 0, "scenes": [{"nodes": [4, 2]}, {"nodes":[1]}],
        "nodes": [{"mesh":0}, {"mesh":0}, {"mesh":0}, {"children":[0]},
                  {"mesh":0,"children":[5, 3, 6]}, {"mesh":0}, {}]
    });
    let (store, hash) = import(document, AssetStoreConfig::default());
    let scene = store.scene_blueprint(hash).unwrap();
    let indices = |root| {
        scene
            .subtree_instances(root)
            .unwrap()
            .into_iter()
            .map(AssetSceneNode::source_index)
            .collect::<Vec<_>>()
    };
    assert_eq!(indices(4), [0, 4, 5]);
    assert_eq!(indices(3), [0]);
    assert_eq!(indices(2), [2]);
    assert!(indices(6).is_empty());
    assert!(scene.subtree_instances(1).is_none());
    assert!(scene.subtree_instances(u32::MAX).is_none());
    assert_eq!(indices(4), [0, 4, 5]);
}
