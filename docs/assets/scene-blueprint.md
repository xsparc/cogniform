# CF086: bounded selected-scene decoding

Status: implemented for draft review. Authorized by the 9 December 2026 portfolio
development request. Baseline: `618312ce6c9318d8b08c07d109c30bc48ea807d4`.
This implements slice one of [ADR 0084](../adr/0084-bounded-gltf-scene-import-identity.md).
The asset store can now retain an authored hierarchy for later explicit compilation.
It does not instantiate entities or change renderer traversal.

## Use

```sh
cargo run -p cogniform-assets --example scene_blueprint -- scene.glb
```

The example reads one bounded local GLB and prints selected scene, original node
indices, parents and mesh references. It initializes no renderer and performs no
network work. Library callers enqueue exact-hash source, call `process_next`, and
borrow `AssetStore::scene_blueprint(hash)`. A blueprint is available only for a
ready asset with a supported selected scene. Legacy mesh-only assets, pending or
rejected records, proxies, and evicted assets return `None`.

The blueprint stores ascending original source indices, parent indices, mesh
references and `LocalTransform` values. Root indices are sorted. Repeated mesh
instances preserve separate source nodes while sharing the existing mesh index.
Only the selected scene's reachable closure is retained; all declared scenes and
nodes are validated before it is adopted. Presentation names are discarded.

## Bounds and semantics

The supported caps are 16 scenes, 256 complete source nodes, depth 64 measured as
root-to-leaf node count, and 256 UTF-8 name bytes. The new `AssetLimits` fields may
lower these caps. A full-forest worklist rejects cycles, duplicate children, shared
parents, invalid scene roots and out-of-range references, including in unselected
branches. Strict trees also bound total edges and reachable mesh instances.

Translation must fit finite f32. Scale must fit strictly positive f32; valid glTF
zero or signed scales are unsupported. Rotation's f64 squared norm must be within
`1e-5` of one; it is then normalized once in f64 before f32 conversion. Null fields,
unknown fields, invalid arrays and non-unit quaternions are rejected. Matrices,
cameras, skins, weights, node/scene extensions or extras remain unsupported.
Existing animation and root-feature boundaries also remain in effect.

Malformed scene structure rejects before proxy classification. Unsupported scene
features are deferred until existing mesh/resource validation succeeds. Proxies
never contain a blueprint. This also corrects the older acceptance of an empty
scene array with a dangling default selector as a proxyable feature.

The blueprint contributes its fixed record plus exact node/root slice payload
sizes to checked decoded-byte accounting; allocator bookkeeping is excluded, as
with other asset payloads. Both per-asset and aggregate residency limits apply
before `Ready`. Eviction releases the blueprint with its meshes. Re-ingesting
identical source reproduces the same blueprint. None of these operations changes
world state or replay; the pure patch compiler is the next F01 slice.

## Evidence

- `crates/cogniform-assets/tests/scene_blueprint.rs`: selected closure, repeated
  meshes, positive TRS, exact default/normalization values, malformed graphs and
  unselected data, unsupported/proxy boundaries, names/depth/collection limits,
  decoded-byte refusal, eviction and exact rehydration.
- `crates/cogniform-assets/tests/asset_store.rs`: existing mesh/material/texture
  contracts and updated valid/invalid scene-selector regression.
- The example provides an actual file-to-blueprint path; the full workspace
  formatting, strict Clippy, tests and documentation gates cover integration.
- Public repository, package policy and source-candidate checks remain the
  repository's governance gates; no release is produced by this milestone.

Research checked the [Khronos glTF 2.0.1 scene and hierarchy specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#scenes)
on 9 December 2026. The accepted ADR provides the project-specific subset. A healthy
baseline and no open PR overlap make this planned importer capability the next
step ahead of unrelated material extensions or infrastructure churn.

Independent review and the subsequent patch compiler/application slices remain
pending. This evidence does not claim rendered imported hierarchies yet.

Local Windows verification: full workspace tests passed (451 passed, 78 existing
explicitly ignored conformance cases), strict workspace Clippy passed, and rustdoc
passed with warnings denied. The real-file inspector reported three source nodes,
two references to mesh zero, and one root. Public-content safeguards, package policy
and source-candidate tests passed. The latter needed a test-only mock correction:
replacing Python's environment mapping preserves inherited empty Windows Git
configuration values instead of deleting them while restoring a patched mapping.

Commands: `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`,
`cargo test --workspace --all-features --locked --offline`,
`cargo doc --workspace --no-deps --all-features --locked --offline` with
`RUSTDOCFLAGS=-D warnings`, the inspector command above, and the Python safeguard
and release-policy commands in `.github/workflows/quality.yml`.

## Three-node graph coverage

Run `cargo test --locked -p cogniform-assets --test scene_blueprint`.
The fixed-root fixture enumerates every subset of the nine directed edges
on three mesh nodes. Eight forests are legal, including two with a detached
edge. The retained hierarchy must contain exactly the reachable source
indices and parents. The other 504 graphs must reject under both policies
without retaining a blueprint or charging resident bytes.

## Trace a mesh instance to its root

The inspector prints a lineage for each selected node. For example, [4, 3, 0]
means that mesh node 0 inherits local transforms through nodes 4 and 3.
Call AssetSceneBlueprint::lineage with the original node index to obtain
the same borrowed records, including the selected node. An unselected node
returns None even if its mesh is shared. Lookup uses binary search at each
validated parent, with temporary storage proportional to depth. No matrices
are composed and no world entity is created.

## Inspect part of a scene

Run `cargo run -p cogniform-assets --example scene_blueprint -- model.glb 4`
to list the mesh instances under source node 4, including 4 if it has a mesh.
`subtree_instances` walks through grouping nodes and keeps each instance
in source order, even for shared meshes. An empty group succeeds with zero
instances. An absent or unselected index fails. The temporary child index
uses space proportional to the selected scene and creates no entities.
