use std::collections::{BTreeMap, BTreeSet, VecDeque};

use cogniform_protocol::{FiniteF32, LocalTransform, PositiveF32, PositiveVec3, Quaternion, Vec3};
use serde::Deserialize;
use serde_json::Value;

use crate::{AssetDiagnostic, AssetDiagnosticCode, AssetLimits};

/// One validated source node, independent of any world or renderer identity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssetSceneNode {
    source_index: u32,
    parent_index: Option<u32>,
    mesh_index: Option<u32>,
    transform: LocalTransform,
}

impl AssetSceneNode {
    /// Original zero-based node index in the exact source.
    #[must_use]
    pub const fn source_index(&self) -> u32 {
        self.source_index
    }
    /// Original parent index, absent for selected roots.
    #[must_use]
    pub const fn parent_index(&self) -> Option<u32> {
        self.parent_index
    }
    /// Existing decoded mesh index, when this node instances a mesh.
    #[must_use]
    pub const fn mesh_index(&self) -> Option<u32> {
        self.mesh_index
    }
    /// Positive finite TRS, with rotation normalized once during decoding.
    #[must_use]
    pub const fn transform(&self) -> LocalTransform {
        self.transform
    }
}

/// Immutable default-scene closure; importing it does not create world entities.
#[derive(Debug, Clone, PartialEq)]
pub struct AssetSceneBlueprint {
    scene_index: u32,
    roots: Box<[u32]>,
    nodes: Box<[AssetSceneNode]>,
    decoded_bytes: u64,
}

impl AssetSceneBlueprint {
    /// Explicit default scene selected by the source.
    #[must_use]
    pub const fn scene_index(&self) -> u32 {
        self.scene_index
    }
    /// Root source-node indices in ascending order.
    #[must_use]
    pub fn roots(&self) -> &[u32] {
        &self.roots
    }
    /// Reachable source nodes in ascending original index order.
    #[must_use]
    pub fn nodes(&self) -> &[AssetSceneNode] {
        &self.nodes
    }
    /// Resolve a selected source node and its parents in root-to-leaf order.
    ///
    /// Indices refer to the original GLB, including gaps from unselected scenes.
    /// Returns None for an absent source index. No transforms are composed.
    #[must_use]
    pub fn lineage(&self, source_index: u32) -> Option<Vec<&AssetSceneNode>> {
        let mut path = Vec::new();
        let mut current = Some(source_index);
        // Admission already validated the forest and bounded its depth.
        while let Some(index) = current {
            let offset = self
                .nodes
                .binary_search_by_key(&index, AssetSceneNode::source_index)
                .ok()?;
            let node = &self.nodes[offset];
            path.push(node);
            current = node.parent_index();
        }
        path.reverse();
        Some(path)
    }

    /// Mesh-bearing nodes at or below a selected source node, in source order.
    ///
    /// Each instance is retained, even for a shared mesh. Returns None for an
    /// unselected node and an empty vector for a selected, meshless subtree.
    #[must_use]
    pub fn subtree_instances(&self, source_index: u32) -> Option<Vec<&AssetSceneNode>> {
        self.nodes
            .binary_search_by_key(&source_index, AssetSceneNode::source_index)
            .ok()?;
        // A parent may follow its children in the source. Build a temporary
        // index over the admitted forest without changing retained budgets.
        let mut children = BTreeMap::<u32, Vec<u32>>::new();
        for node in &self.nodes {
            if let Some(parent) = node.parent_index() {
                children
                    .entry(parent)
                    .or_default()
                    .push(node.source_index());
            }
        }
        let mut pending = vec![source_index];
        let mut selected = BTreeSet::new();
        while let Some(index) = pending.pop() {
            selected.insert(index);
            if let Some(next) = children.remove(&index) {
                pending.extend(next);
            }
        }
        Some(
            self.nodes
                .iter()
                .filter(|node| {
                    node.mesh_index().is_some() && selected.contains(&node.source_index())
                })
                .collect(),
        )
    }

    /// Retained record and slice payload bytes, excluding allocator bookkeeping.
    #[must_use]
    pub const fn decoded_bytes(&self) -> u64 {
        self.decoded_bytes
    }
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Node {
    #[serde(default)]
    children: Vec<u32>,
    mesh: Option<u32>,
    name: Option<String>,
    translation: Option<[f64; 3]>,
    rotation: Option<[f64; 4]>,
    scale: Option<[f64; 3]>,
    matrix: Option<[f64; 16]>,
    camera: Option<u32>,
    skin: Option<u32>,
    weights: Option<Vec<f64>>,
    extensions: Option<BTreeMap<String, Value>>,
    extras: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    #[serde(default)]
    nodes: Vec<u32>,
    name: Option<String>,
    extensions: Option<BTreeMap<String, Value>>,
    extras: Option<Value>,
}

fn error(code: AssetDiagnosticCode) -> AssetDiagnostic {
    AssetDiagnostic::new(code, "glb.scene", None)
}

fn invalid() -> AssetDiagnostic {
    error(AssetDiagnosticCode::InvalidJson)
}
fn limited() -> AssetDiagnostic {
    error(AssetDiagnosticCode::CollectionLimitExceeded)
}

fn array(value: Option<Value>, limit: u32) -> Result<Vec<Value>, AssetDiagnostic> {
    match value {
        None => Ok(Vec::new()),
        Some(Value::Array(values)) if !values.is_empty() => {
            if values.len() > limit as usize {
                return Err(limited());
            }
            Ok(values)
        }
        _ => Err(invalid()),
    }
}

fn record(value: &Value, child_key: &str, node_limit: u32) -> Result<bool, AssetDiagnostic> {
    let map = value.as_object().ok_or_else(invalid)?;
    if map
        .iter()
        .any(|(key, value)| key != "extras" && value.is_null())
    {
        return Err(invalid());
    }
    if let Some(children) = map.get(child_key) {
        let children = children.as_array().ok_or_else(invalid)?;
        if children.is_empty() {
            return Err(invalid());
        }
        if children.len() > node_limit as usize {
            return Err(limited());
        }
    }
    Ok(map.contains_key("extras") || map.contains_key("extensions"))
}

#[allow(clippy::cast_possible_truncation)] // Conversion is checked before construction.
fn finite(value: f64) -> Result<FiniteF32, AssetDiagnostic> {
    FiniteF32::new(value as f32).map_err(|_| invalid())
}

fn transform(node: &Node) -> Result<(LocalTransform, bool), AssetDiagnostic> {
    let [x, y, z] = node.translation.unwrap_or([0.0; 3]);
    let translation = Vec3 {
        x: finite(x)?,
        y: finite(y)?,
        z: finite(z)?,
    };
    let rotation = node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let squared = rotation.into_iter().map(|v| v * v).sum::<f64>();
    // Fixture-pinned squared-norm tolerance; not a general quaternion repair path.
    if !squared.is_finite() || (squared - 1.0).abs() > 1.0e-5 {
        return Err(invalid());
    }
    let norm = squared.sqrt();
    let [x, y, z, w] = rotation.map(|v| v / norm);
    let rotation = Quaternion {
        x: finite(x)?,
        y: finite(y)?,
        z: finite(z)?,
        w: finite(w)?,
    };
    let scale = node.scale.unwrap_or([1.0; 3]);
    let [x, y, z] = [finite(scale[0])?, finite(scale[1])?, finite(scale[2])?];
    let unsupported = scale.into_iter().any(|v| v <= 0.0);
    let positive = |v: FiniteF32| PositiveF32::new(v.get()).map_err(|_| invalid());
    // A valid signed/zero glTF transform is classified after full graph validation.
    let scale = if unsupported {
        let one = PositiveF32::new(1.0).expect("one is positive");
        PositiveVec3 {
            x: one,
            y: one,
            z: one,
        }
    } else {
        PositiveVec3 {
            x: positive(x)?,
            y: positive(y)?,
            z: positive(z)?,
        }
    };
    Ok((
        LocalTransform {
            translation,
            rotation,
            scale,
        },
        unsupported,
    ))
}

struct ParsedNodes {
    nodes: Vec<Node>,
    transforms: Vec<LocalTransform>,
    unsupported: bool,
}

fn parse_nodes(
    raw_nodes: Vec<Value>,
    root: &serde_json::Map<String, Value>,
    limits: AssetLimits,
) -> Result<ParsedNodes, AssetDiagnostic> {
    let node_limit = limits.max_scene_nodes.get().min(256);
    let mesh_count = root
        .get("meshes")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let mut unsupported = false;
    let mut parsed = Vec::with_capacity(raw_nodes.len());
    let mut transforms = Vec::with_capacity(raw_nodes.len());
    for value in raw_nodes {
        unsupported |= record(&value, "children", node_limit)?;
        let node: Node = serde_json::from_value(value).map_err(|_| invalid())?;
        if node
            .name
            .as_ref()
            .is_some_and(|name| name.len() > limits.max_scene_name_bytes.get().min(256) as usize)
        {
            return Err(limited());
        }
        if node.mesh.is_some_and(|mesh| mesh as usize >= mesh_count) {
            return Err(invalid());
        }
        for (index, field) in [(node.camera, "cameras"), (node.skin, "skins")] {
            if let Some(index) = index {
                let count = root
                    .get(field)
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len);
                if index as usize >= count {
                    return Err(invalid());
                }
                unsupported = true;
            }
        }
        if let Some(matrix) = node.matrix {
            if node.translation.is_some()
                || node.rotation.is_some()
                || node.scale.is_some()
                || matrix.into_iter().any(|v| !v.is_finite())
            {
                return Err(invalid());
            }
            unsupported = true;
        }
        if let Some(weights) = &node.weights {
            if weights.is_empty() || weights.iter().any(|v| !v.is_finite()) {
                return Err(invalid());
            }
            unsupported = true;
        }
        // Read excluded fields explicitly; their contents never enter retained metadata.
        unsupported |= node.extensions.is_some() || node.extras.is_some();
        let (transform, excluded_scale) = transform(&node)?;
        unsupported |= excluded_scale;
        transforms.push(transform);
        parsed.push(node);
    }
    Ok(ParsedNodes {
        nodes: parsed,
        transforms,
        unsupported,
    })
}

fn validate_forest(
    parsed: &[Node],
    limits: AssetLimits,
) -> Result<Vec<Option<usize>>, AssetDiagnostic> {
    let mut parents = vec![None; parsed.len()];
    for (index, node) in parsed.iter().enumerate() {
        for &child in &node.children {
            let parent = parents.get_mut(child as usize).ok_or_else(invalid)?;
            if parent.replace(index).is_some() {
                return Err(invalid());
            }
        }
    }
    let mut queue: VecDeque<_> = parents
        .iter()
        .enumerate()
        .filter(|(_, parent)| parent.is_none())
        .map(|(index, _)| (index, 1_u32))
        .collect();
    let mut visited = 0;
    while let Some((index, depth)) = queue.pop_front() {
        if depth > limits.max_scene_depth.get().min(64) {
            return Err(limited());
        }
        visited += 1;
        queue.extend(
            parsed[index]
                .children
                .iter()
                .map(|&child| (child as usize, depth + 1)),
        );
    }
    if visited != parsed.len() {
        return Err(invalid());
    }
    Ok(parents)
}

/// Removes the scene-owned fields even on failure, leaving other asset validation intact.
pub(crate) fn extract(
    value: &mut Value,
    limits: AssetLimits,
) -> Result<Option<AssetSceneBlueprint>, AssetDiagnostic> {
    let root = value.as_object_mut().ok_or_else(invalid)?;
    let selection = root.remove("scene");
    let scenes = root.remove("scenes");
    let nodes = root.remove("nodes");
    if selection.is_none() && scenes.is_none() && nodes.is_none() {
        return Ok(None);
    }
    let node_limit = limits.max_scene_nodes.get().min(256);
    let raw_nodes = array(nodes, node_limit)?;
    let raw_scenes = array(scenes, limits.max_scenes.get().min(16))?;
    let ParsedNodes {
        nodes: parsed,
        transforms,
        mut unsupported,
    } = parse_nodes(raw_nodes, root, limits)?;
    let parents = validate_forest(&parsed, limits)?;
    let mut scenes = Vec::with_capacity(raw_scenes.len());
    for value in raw_scenes {
        unsupported |= record(&value, "nodes", node_limit)?;
        let scene: Scene = serde_json::from_value(value).map_err(|_| invalid())?;
        if scene
            .name
            .as_ref()
            .is_some_and(|name| name.len() > limits.max_scene_name_bytes.get().min(256) as usize)
        {
            return Err(limited());
        }
        unsupported |= scene.extensions.is_some() || scene.extras.is_some();
        let mut unique = BTreeSet::new();
        for &index in &scene.nodes {
            if !unique.insert(index) || parents.get(index as usize).ok_or_else(invalid)?.is_some() {
                return Err(invalid());
            }
        }
        scenes.push(unique);
    }
    let selection: Option<u32> = selection
        .map(|v| serde_json::from_value(v).map_err(|_| invalid()))
        .transpose()?;
    let Some(selection) = selection else {
        return Err(error(AssetDiagnosticCode::UnsupportedFeature));
    };
    let roots = scenes.get(selection as usize).ok_or_else(invalid)?;
    if unsupported {
        return Err(error(AssetDiagnosticCode::UnsupportedFeature));
    }
    let mut reachable = vec![false; parsed.len()];
    let mut work: Vec<_> = roots.iter().copied().collect();
    while let Some(index) = work.pop() {
        reachable[index as usize] = true;
        work.extend(&parsed[index as usize].children);
    }
    let nodes: Box<[_]> = parsed
        .iter()
        .enumerate()
        .filter(|(index, _)| reachable[*index])
        .map(|(index, node)| AssetSceneNode {
            source_index: u32::try_from(index).expect("bounded source index"),
            parent_index: parents[index]
                .map(|parent| u32::try_from(parent).expect("bounded parent index")),
            mesh_index: node.mesh,
            transform: transforms[index],
        })
        .collect();
    let roots: Box<[_]> = roots.iter().copied().collect();
    let bytes = size_of::<AssetSceneBlueprint>()
        .checked_add(size_of_val(nodes.as_ref()))
        .and_then(|n| n.checked_add(size_of_val(roots.as_ref())))
        .and_then(|n| u64::try_from(n).ok())
        .ok_or_else(|| error(AssetDiagnosticCode::ByteLimitExceeded))?;
    Ok(Some(AssetSceneBlueprint {
        scene_index: selection,
        roots,
        nodes,
        decoded_bytes: bytes,
    }))
}
