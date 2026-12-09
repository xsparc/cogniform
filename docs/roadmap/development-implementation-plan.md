# Cogniform Development Implementation Plan

Status: proposed dependency-ordered delivery plan derived from the supplied research on 2026-08-02. Presence here does not approve implementation; approval must be explicit in an issue, pull request, or maintainer conversation.

## 1. Delivery strategy

Cogniform will be built through small pull requests that each prove one architectural claim. The sequence retires semantic and determinism risk before expensive rendering breadth, keeps optional transports/models out of the critical path, and gives contributors a usable test boundary early.

Rules for every slice:

- one Ready/In Progress task at a time;
- no unrelated dependency or public-contract expansion;
- targeted tests first, then the configured broader checks;
- no unmeasured performance claims;
- no paid calls, deployment, release publication, or GPU larger runner;
- one reviewable branch and pull request per task unless a task is explicitly split;
- merge dependency order before starting a branch whose base would otherwise be ambiguous.

## 2. Pull-request sequence

### PR 1 - CF000: OSS and Rust workspace foundation

Outcome: a contributor can clone, build, test, lint, and understand the intended boundaries with a minimal offline toolchain.

Scope:

- Cargo workspace and pinned Rust toolchain compatible with the selected crate set;
- minimal crate skeletons for protocol, world, replay, renderer, engine, and CLI without pretending later behavior exists;
- workspace lint/unsafe/dependency rules;
- README, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, and ADR index;
- one cost-conscious Linux PR workflow with cancellation, timeout, no routine artifacts, and no paid services;
- dependency/license policy that preserves Apache-2.0 compatibility.

Non-scope: ECS behavior, GPU initialization, public network schemas, benchmarks, release packaging.

Gate: local and CI formatting, Clippy, tests, and docs pass from a clean checkout; the GitHub Actions definition is linted; crate dependency direction is documented and skeleton code contains no false implementation claims.

### PR 2 - CF001: Bounded public core contracts

Outcome: stable typed contracts express IDs, revisions, limits, operations, patches, receipts, queue semantics, and observation metadata without leaking ECS/GPU/transport types.

Gate: serialization fixtures are deterministic, invalid values and configured limits fail clearly, idempotency/transaction fields are mandatory, and public types contain no backend handles.

### PR 3 - CF002: Atomic deterministic world core

Outcome: an authoritative `hecs` world applies create/delete/component patches against stable IDs and revisions atomically.

Gate: invalid multi-operation patches leave the revision, stable-ID index, and logical snapshot unchanged; stable IDs survive ECS slot reuse; repeated idempotency keys do not duplicate effects; randomized operation/property tests preserve invariants.

### PR 4 - CF003: Hierarchy, transforms, canonical hash, and replay

Outcome: deterministic parent/child updates, generation-based world transforms, canonical scene hashes, and an integrity-checked replay log.

Gate: cycles/depth violations reject atomically; sparse propagation touches changed branches; repeated replay yields the same logical hash; corrupt/reordered log entries are detected.

Implemented contract: stable-ID hierarchy indexes, copy-on-write topology
preflight, parent-before-child derived matrices, versioned SHA-256 logical
hashes, and bounded hash-chained replay with verified-prefix tail recovery. See
[ADR 0004](../adr/0004-stable-hierarchy-canonical-hash-and-replay-chain.md).

### PR 5 - CF004: Headless primitive renderer

Outcome: negotiated `wgpu` initialization renders a deterministic primitive reference scene to offscreen color, depth, and entity-ID targets.

Gate: no visible window is required; exact entity-ID probes and tolerant depth/color probes pass on the declared reference adapter; unsupported adapters return structured capability diagnostics.

Implemented contract: exact-pinned `wgpu` initialization with no surface,
bounded offscreen `Rgba8Unorm`/`Depth32Float`/`R32Uint` targets, a built-in cube
and camera, separate submission/readback, backend-neutral adapter diagnostics,
and exact/tolerant probes on the declared DX12/Vulkan baseline. See
[ADR 0005](../adr/0005-bounded-headless-wgpu-baseline.md).

### PR 6 - CF005: Incremental extraction and revision-linked observation

Outcome: compact changed-record extraction connects world revisions to rendered frame metadata and asynchronous observations without cloning the world or blocking rendering.

Gate: sparse edits update only affected records; every observation reports its source revision/frame; bounded readback pools degrade explicitly under pressure.

Implemented contract: bounded coalesced stable-ID extraction, ordered
generation/base-revision packets, atomic renderer-owned scene updates,
frame-local compact identity mapping, extracted cuboid/camera rendering, fixed
readback leases, and globally bounded asynchronous color/depth/ID/visibility
observations. See [ADR 0006](../adr/0006-coalesced-extraction-and-bounded-observations.md).

### PR 7 - CF006: Bounded agent gateway and imagination compiler

Outcome: a local in-process/loopback gateway accepts explicit patches and a minimal deterministic primitive imagination, enforces budgets and queue semantics, and returns explanations/receipts.

Gate: `MustApply`, `LatestWins`, and `BestEffort` remain bounded; same imagination/scene/seed produces the same normalized patch; substitutions and unresolved constraints are structured.

Implemented contract: canonical bounded imagination/query values, a pure
seeded primitive compiler with stable-key normalization and structured
decisions, exact-revision queries, a fixed command queue implementing all three
delivery semantics, and bounded queued/accepted idempotency routing. See
[ADR 0007](../adr/0007-pure-imagination-compiler-and-bounded-local-gateway.md).

### PR 8 - CF007: Content-addressed assets and built-in procedures

Outcome: immutable asset records, bounded asynchronous glTF/GLB import for an approved subset, and deterministic built-in procedures integrate with world and renderer.

Gate: content-hash mismatch and decompression/size limits fail closed; unsupported glTF features produce diagnostics; asset decode never runs on world/render critical paths; seeded procedures replay exactly.

Implemented contract: exact SHA-256 source admission, retained typed asset
states and diagnostics, an explicit bounded GLB decode queue, immutable logical
mesh references, separately reserved renderer upload/residency, and pure seeded
cuboid-grid procedures that emit ordinary atomic patches. See
[ADR 0008](../adr/0008-content-addressed-assets-and-pure-built-in-procedures.md)
and the [GLB asset guide](../assets/glb-subset.md).

### PR 9 - CF008: Local headless service and canonical MVP scenario

Outcome: a local CLI/service runs the complete room/table/light/camera flow, returns color/entity-ID observation metadata and visibility, and replays to the same hash.

Gate: the six-step MVP scenario passes unattended with no external service, no visible window, and bounded queues. The protocol surface and known limitations are documented.

Implemented contract: the engine records every newly accepted patch through a
bounded `RecordedWorld`; a local typed service composes command admission,
caller-driven processing, exact queries, revision-linked observations, status,
and replay verification without a socket or external side effect. The CLI and
controlled integration test share the six-step canonical scenario. See
[ADR 0009](../adr/0009-recorded-engine-and-local-typed-service.md), the
[local service guide](../protocol/local-service.md), and the
[canonical scenario guide](../getting-started/canonical-scenario.md).

### PR 10 - CF009: MVP hardening and release-candidate evidence

Outcome: threat model, performance fixtures, compatibility evidence, failure injection, packaging decision, and contributor/release documentation support an honest first release candidate.

Gate: correctness/security matrices pass; measured budgets are reported without silent threshold changes; supported platforms are named; release remains a separate explicit action.

Implemented contract: the local single-user threat model and failure/recovery
matrix name every current trust boundary and residual risk; every-byte replay
corruption injection proves verified-prefix containment; the versioned
`world-create-empty-v1` command records controlled release-mode distributions;
guarded GPU retirement keeps renderer destruction off a pending readback's
bounded caller path; and the compatibility baseline names one validated
Windows/Vulkan runtime profile without generalizing it to untested backends.
[ADR 0010](../adr/0010-source-first-release-profile.md)
selects source-first candidate packaging while leaving all publication manual
and separately authorized. See the
[validation baseline](../operations/validation-baseline.md),
[threat model](../threat-model/mvp.md),
[failure guide](../operations/failure-and-recovery.md), and
[release-candidate checklist](../release/release-candidate.md).

### PR 11 - CF011: Revision-linked surface-normal observations

Outcome: the headless renderer and local observation path expose quantized flat
world-space geometric normals with the same bounded lifecycle and exact
revision/frame/camera causality as existing image observations.

Gate: geometry pixels decode to finite unit normals within the documented
RGBA8 quantization tolerance; background pixels are explicitly absent; normals
follow source triangle winding; existing color/depth/entity-ID/visibility
contracts remain unchanged; the fourth readback buffer stays inside each fixed
lease; and unavailable attachment capabilities remain structured.

Implemented contract: schema-v1 metadata accepts the additive `normal` kind;
the local engine returns owned optional unit vectors; the renderer derives flat
geometric normals from rasterized world positions, writes signed directions to
an `Rgba8Unorm` attachment, and decodes and renormalizes them after readback.
The selected adapter must support three color attachments and twelve color
bytes per sample. Smooth imported normals, normal maps, tangent space,
higher-precision targets, remote encoding, and release publication remain
separate work. See
[ADR 0011](../adr/0011-quantized-world-space-normal-observations.md).

### PR 12 - CF012: Complete verified local-service restoration

Outcome: a caller can capture the bounded in-memory state needed to restore a
fresh local service without losing accepted-event, logical-world, renderer
revision, idempotency, or frame causality.

Gate: complete replay bytes and the source renderer's next frame identity
restore the same logical hash, revision, exact replay chain, query results, and
next observation frame; a prior patch remains idempotent; a new patch appends
the next revision; malformed, truncated, noncanonical, integrity-invalid,
over-limit, or frame-inconsistent input fails before GPU initialization; and
transient queues start empty.

Implemented contract: `EngineRecoveryPoint` captures complete replay bytes and
the next unreserved frame identity. Restoration verifies and replays the whole
stream before GPU initialization, rejects verified-prefix-only adoption,
synchronizes one final-state extraction into a fresh renderer, retains the log
for append continuation, and deliberately resets gateway and observation
queues. Storage, atomic persistence, assets, automatic startup, device
recreation, snapshots, revert, and log rotation remain caller or future
concerns. See
[ADR 0012](../adr/0012-complete-in-memory-service-restoration.md), the
[local service guide](../protocol/local-service.md), and the
[failure guide](../operations/failure-and-recovery.md).

### PR 13 - CF013: Versioned recovery-point envelope

Outcome: callers can preserve complete replay bytes and the next renderer frame
identity as one deterministic, bounded, integrity-protected portable value.

Gate: repeated encoding is byte-identical; exact decoding round-trips both
parts; header, version, configured bound, declared length, exact total length,
non-zero frame, and SHA-256 integrity fail closed before replay bytes are
copied; every one-byte corruption is rejected; and the decoded point completes
the CF012 restore/query/observe/idempotency/append scenario.

Implemented contract: `EngineRecoveryPoint` owns version-one envelope encode
and decode methods under an explicit `ReplayConfig`. The 52-byte fixed overhead
contains magic, version, frame, replay length, and digest; the payload remains
the complete independently verified replay stream. The digest detects
corruption but does not authenticate or encrypt the caller's data. Filesystem
I/O, atomic replacement, automatic startup, retention, snapshots, rollback
protection, assets, transient work, device recreation, transport, deployment,
and release remain outside the slice. See
[ADR 0013](../adr/0013-versioned-recovery-point-envelope.md), the
[determinism and replay guide](../architecture/determinism-and-replay.md), and
the [local service guide](../protocol/local-service.md).

### PR 14 - CF014: Exact-revision historical recovery forks

Outcome: a caller can select any retained exact revision and restore it as a
separate fresh-service branch without mutating the source or reusing a frame
identity issued before capture.

Gate: revision zero and every retained revision encode as complete deterministic
standalone replay streams; a newer revision returns a typed requested/latest
error; capture preserves source status, hash, and full replay bytes; the point
uses the source renderer's current next unreserved frame identity; and the
restored fork reproduces exact revision/hash/query state before continuing
observation and append causality.

Implemented contract: `ReplayLog::to_bytes_through_revision` creates one
complete exact-revision prefix. Engine and local-service capture wrap it in the
existing recovery point with the current source frame frontier, and the
existing restoration path validates and reconstructs a fresh branch. This is
not an in-place revert, live source swap, snapshot registry, retention policy,
branch manager, persistence layer, rollback-protection mechanism, asset
restore, transient-work migration, cross-branch frame allocation, or release
action. See
[ADR 0014](../adr/0014-exact-revision-historical-recovery-forks.md), the
[determinism and replay guide](../architecture/determinism-and-replay.md), and
the [local service guide](../protocol/local-service.md).

### PR 15 - CF015: Local-service asset resolution and rehydration

Outcome: the local typed service owns bounded asset ingestion and drives
renderer residency through narrow explicit methods, while logical recovery
preserves content references and requires exact-hash rehydration.

Gate: a hash mismatch consumes no service asset capacity; one explicit call
processes at most one CPU import or GPU upload; aggregate status exposes only
bounded counters; a checked triangle GLB renders with its exact stable entity
identity; fresh and restored services start with empty CPU/GPU asset state; a
restored logical reference fails with its exact missing mesh key until the same
hash is reimported and uploaded; and rehydration changes no world revision,
logical hash, or replay bytes.

Implemented contract: `LocalServiceConfig` bounds a service-owned
`AssetStore`; `LocalService` exposes source admission, import processing,
immutable records, upload admission/processing, and aggregate asset status;
and `CogniformEngine` forwards immutable upload jobs without exposing renderer
handles. No path performs implicit decoding, upload, external fetching, or
asset persistence. See
[ADR 0015](../adr/0015-service-owned-asset-resolution-and-rehydration.md), the
[GLB asset guide](../assets/glb-subset.md), and the
[local service guide](../protocol/local-service.md).

### PR 16 - CF016: Local-service built-in procedure composition

Outcome: the local typed service executes a supported pure built-in procedure
and admits its generated scene change through the ordinary patch lifecycle.

Gate: invalid procedure or text budgets fail before gateway admission; a 2x3
grid reports deterministic stable IDs without mutating before processing;
ordinary delivery, queue, and output-oriented idempotency semantics apply; the
processed entities are exactly queryable; live and replayed hashes match; and
exact resubmission before and after restoration adds no world revision or
replay entry.

Implemented contract: `LocalService::submit_procedure` executes under the
engine's active runtime limits and returns the generated entity IDs with an
ordinary `GatewayAdmission`. The gateway sees only the generated canonical
patch, and replay retains only that accepted patch and receipt. No procedure
command/response schema, ambient I/O, plugin/Wasm host, user code, background
scheduler, or new procedure kind is added. See
[ADR 0016](../adr/0016-service-procedure-composition-through-ordinary-patches.md),
the [gateway guide](../protocol/local-gateway-and-imagination.md), and the
[local service guide](../protocol/local-service.md).

### PR 17 - CF017: Quiescent in-place historical revert

Outcome: a live local service can move to an exact older retained revision by
building a complete restored replacement before an atomic swap.

Gate: equal/future targets and queued commands, observations, imports, or
uploads fail with typed bounded evidence and no state change; a successful
revert returns explicit removed-replay/cache/asset counts, restores exact
query/hash/replay/renderer state, preserves the source frame frontier, clears
transient and asset residency, records no lifecycle event, retains prefix
idempotency, and lets removed-tail keys form one ordinary new branch.

Implemented contract: `LocalService::revert_to_revision` reuses the accepted
exact-prefix and fresh-restoration paths under a privately retained validated
configuration. The old service is assigned over only after replacement
initialization succeeds. No persistence, automatic rollback, snapshot
registry, transient migration, asset preservation, authentication, transport,
device-loss recovery, or release action is added. See
[ADR 0017](../adr/0017-quiescent-live-revert-through-fresh-replacement.md),
the [replay guide](../architecture/determinism-and-replay.md), and the
[local service guide](../protocol/local-service.md).

### PR 18 - CF018: Immutable bounded local recovery files

Outcome: an operator can explicitly persist one complete recovery envelope to
a new local file and load it later without moving filesystem authority into the
engine, world, renderer, or replay domains.

Gate: encoding and bounds validation finish before the target is touched; an
existing target is never overwritten; complete writes are synchronized and
write/sync failures report whether partial cleanup succeeded; load accepts only
a regular non-symlink final path component, bounds metadata before allocation,
detects growth after that snapshot, and returns no recovery point until the
complete envelope digest validates. A controlled save/drop/load/restore path
must preserve exact query/hash/replay/frame state and continue observe/append
causality.

Implemented contract: `cogniform-storage::RecoveryFileStore` is an opt-in,
caller-driven service adapter over the public recovery envelope and replay
bounds. It creates no directories, chooses no paths, and provides no overwrite,
rotation, latest-pointer, automatic checkpoint/startup/rollback, encryption,
authentication, remote storage, asset/transient persistence, deployment, or
release action. See
[ADR 0018](../adr/0018-immutable-bounded-local-recovery-files.md), the
[recovery-file guide](../persistence/recovery-files.md), and the
[failure guide](../operations/failure-and-recovery.md).

### PR 19 - CF019: Immutable exact-hash asset source files

Outcome: an operator can explicitly persist one exact asset source to a
separate new local file and later load it by its expected logical hash for
caller-driven post-recovery rehydration.

Gate: source size and SHA-256 identity validate before the target is touched;
an existing target is never overwritten; complete writes are synchronized and
write/sync failures report partial cleanup; load accepts only a regular
non-symlink final path component, bounds metadata before allocation, detects
growth, and returns no bytes until the complete file matches the supplied
hash. A controlled save/drop/load/restore/rehydrate path must preserve exact
revision, logical hash, replay bytes, reference identity, and observation.

Implemented contract: `cogniform-storage::AssetFileStore` shares only private
bounded file mechanics with recovery storage. It does not bundle files,
discover content, map hashes to paths, decode/import/upload automatically, or
provide directories, overwrite, rename, deletion, catalogs, retention,
eviction, startup, encryption, authentication, remote storage, deployment, or
release action. See
[ADR 0019](../adr/0019-immutable-exact-hash-asset-source-files.md), the
[asset-file guide](../persistence/asset-files.md), and the
[GLB asset guide](../assets/glb-subset.md).

### PR 20 - CF020: Bounded imported vertex normals

Outcome: an approved GLB can carry finite smooth vertex normals through strict
decode, exact CPU/GPU accounting, model transformation, interpolation, and the
existing quantized world-space normal observation.

Gate: a primitive accepts exactly `POSITION` alone or `POSITION` plus a
same-count non-normalized f32 `VEC3` `NORMAL`; accepted directions normalize
deterministically and expand with the same index, while invalid ranges,
non-finite or zero values, count mismatches, and degenerate fallback triangles
reject without proxy adoption. Position-only geometry synthesizes one
winding-derived normal per expanded triangle. Admission reserves exactly 24
bytes per vertex before allocation, the renderer interleaves both attributes,
and controlled GPU tests prove inverse-transpose behavior under non-uniform
scale while preserving the position-only GLB and cube outputs.

Implemented contract: `AssetVertex` now carries position plus a unit normal;
the renderer transforms and interpolates that direction into the unchanged
signed RGBA8 observation target. UVs, tangents, textures, normal maps, material
lighting, alternate normal encodings, scene traversal, compression, automatic
asset work, persistence/catalog changes, transport, and release action remain
excluded. See [ADR 0020](../adr/0020-bounded-imported-vertex-normals.md), the
[GLB asset guide](../assets/glb-subset.md), and the
[renderer guide](../renderer/headless-reference-scene.md).

### PR 21 - CF021: Centered built-in plane rendering

Outcome: the already-public plane primitive renders through the same bounded
headless color, depth, stable-identity, and world-space-normal path as cuboids.

Gate: one immutable six-vertex buffer encodes a centered unit XY square as two
counter-clockwise positive-Z triangles in the existing 24-byte vertex layout;
all positive XYZ dimensions scale the model while local positions remain at
Z = 0. Scene preparation selects the exact cuboid or plane shape, an unavailable
asset honors its explicit primitive fallback, resident assets retain
precedence, and direct or fallback spheres preserve the typed unsupported
error. Unit tests prove layout, selection, dimensions, precedence, and failure;
a controlled adapter test proves plane color, finite depth, stable entity ID,
background, and tolerant positive-Z normal output.

Implemented contract: plane frames add no tessellation, upload job, dependency,
pipeline, or observation format. Sphere tessellation, subdivisions, UVs,
tangents, textures, two-sided lighting policy, collision, asset changes,
transport, persistence, and release action remain excluded. See
[ADR 0021](../adr/0021-centered-built-in-plane-rendering.md) and the
[renderer guide](../renderer/headless-reference-scene.md).

### PR 22 - CF022: Fixed built-in UV-sphere rendering

Outcome: the final already-public primitive shape renders through the bounded
headless color, depth, stable-identity, and world-space-normal path.

Gate: a centered unit-diameter sphere with a positive-Z polar axis uses 16
longitude sectors and 8 latitude bands. Its 224 outward counter-clockwise
triangles expand to 672 vertices with unit radial normals in the existing
24-byte layout. The exact 16,128-byte payload is generated once at renderer
initialization. Positive XYZ dimensions are bounding diameters; direct and
unavailable-asset fallback spheres select this mesh while resident assets keep
precedence. CPU tests prove topology, byte count, radius, winding, radial
normals, selection, precedence, and dimensions. A controlled adapter test
proves color, curved depth, stable identity, background, and smoothly changing
world-space normals.

Implemented contract: sphere frames add no tessellation, upload job, index
buffer, dependency, pipeline, protocol field, or observation format. Fixed
`f32` trigonometry is confined to renderer initialization and visual outputs
retain their tolerant contract. Configurable subdivisions, UV attributes,
tangents, textures, normal maps, LOD, collision, lighting, culling, batching,
asset changes, transport, persistence, and release action remain excluded. See
[ADR 0022](../adr/0022-fixed-built-in-uv-sphere-rendering.md) and the
[renderer guide](../renderer/headless-reference-scene.md).

### PR 23 - CF023: Bounded directional diffuse lighting

Outcome: the already-public directional light produces deterministic bounded
diffuse color through the existing headless render and observation path.

Gate: transformed local positive Z is the normalized surface-to-light
direction, matching negative-Z emission. Directional definitions are processed
in stable entity-ID order and limited to four per scene; zero-intensity
definitions count toward that limit but are inactive. A fifth definition or
an active degenerate direction fails before GPU submission. Active lights sum
clamped Lambert RGB contributions, clamp the result to the unit interval,
multiply material base RGB, and preserve alpha. No active directional light,
including a point-only scene, preserves exact unlit output. CPU tests prove
ordering, direction, inactive-kind behavior, errors, and the exact 304-byte
uniform; controlled GPU tests prove front/back diffuse response while retaining
identity, depth, normals, background, and every prior renderer output.

Implemented contract: four fixed directional-light slots extend the existing
per-draw bind group and pipeline. Point shading/attenuation, ambient,
metallic/roughness response, specular/PBR/IBL, shadows, emissive, textures,
normal maps, HDR/tone mapping, lighting configuration, culling, clustering,
asset work, transport, persistence, and release action remain excluded. See
[ADR 0023](../adr/0023-bounded-directional-diffuse-lighting.md) and the
[renderer guide](../renderer/headless-reference-scene.md).

### PR 24 - CF024: Bounded point diffuse lighting

Outcome: the remaining public point-light kind produces deterministic bounded
diffuse color through the existing headless render and observation path.

Gate: a Point source uses its extracted finite GPU-f32 world translation.
Definitions are processed in stable entity-ID order and limited to four per
scene independently of the directional limit; zero intensity counts but is
inactive. A fifth definition or out-of-range active position fails before GPU
submission. Non-coincident fragments use capped unit-distance inverse-square
attenuation and Lambert facing; exact coincidence or a finite-input derived
f32 squared-distance overflow contributes zero. Point and directional
contributions share one clamped RGB sum, multiply material base RGB, and
preserve alpha. With neither kind active, exact unlit output remains;
without active Point definitions, CF023 directional output remains exact. CPU
tests prove ordering, capacity, finite conversion, and the exact appended
448-byte uniform. Controlled GPU tests prove near/far/back-facing Point output
while retaining identity, depth, normals, background, prior renderer behavior,
and the canonical scenario.

Implemented contract: a point count and four fixed position/color-intensity
slots append to the existing directional per-draw bind group and pipeline.
Configurable range/cutoff/radius, spot lights, ambient, metallic/roughness
response, specular/PBR/IBL, shadows, emissive, textures, normal maps, HDR/tone
mapping, lighting configuration, culling, clustering, asset work, transport,
persistence, and release action remain excluded. See
[ADR 0024](../adr/0024-bounded-point-diffuse-lighting.md) and the
[renderer guide](../renderer/headless-reference-scene.md).

### PR 25 - CF025: Outward built-in cuboid winding

Outcome: built-in cuboid normals and diffuse lighting describe exterior rather
than interior faces.

Gate: the centered unit cuboid remains exactly six faces, 12 non-degenerate
triangles, 36 expanded vertices, 24 bytes per vertex, and one immutable
864-byte initialization payload. Every triangle winds counter-clockwise from
outside, each face has two triangles, and the synthesized normals are the six
exact axis-aligned exterior directions. The fixed reference projection reports
negative Z on its near face; the canonical camera observes the table's
positive-Z exterior and its Point source produces a positive tolerant color.
Unlit color, depth, coverage, exact identity, background, observation
causality, replay, and all non-cuboid geometry remain controlled.

Implemented contract: reverse only the faulty built-in cuboid triangle order.
Positions, face diagonals, extents, transforms, geometry selection, draw path,
pipeline, and no-culling policy remain unchanged. Imported triangles retain
their source winding. Asset rewriting, culling, two-sided normal/lighting
policy, geometry configuration, wider materials/PBR, textures, shadows,
protocol/world/hash/replay changes, transport, persistence, dependencies, CI
expansion, and release action remain excluded. See
[ADR 0025](../adr/0025-outward-built-in-cuboid-winding.md) and the
[renderer guide](../renderer/headless-reference-scene.md).

### PR 26 - CF026: Bounded direct metallic-roughness response

Outcome: the public metallic and perceptual-roughness material inputs produce
distinct bounded color through the existing directional and point path.

Gate: each prepared draw carries the selected camera's finite GPU-f32 world
translation and exact material values. Active lights use one documented direct
Cook-Torrance response with GGX distribution, Schlick-GGX Smith visibility,
Schlick Fresnel, dielectric `0.04` normal reflectance, metallic reflectance
blending, and an energy-conserving Lambert diffuse split. Roughness has a
`0.05` distribution floor only for numerical safety. Directional radiance,
point inverse-square attenuation, exact coincidence/derived-overflow handling,
stable ordering, and independent four-definition limits remain unchanged.
Output and per-light accumulation remain bounded in linear RGB; alpha is
unchanged. With neither kind active, exact base RGBA bypasses the BRDF.

Implemented contract: preserve the complete 448-byte CF024 draw-uniform prefix
and append zero-padded camera-position and metallic/roughness `vec4` slots for
an exact 480-byte layout. Missing materials retain the existing fallback color
with neutral `metallic = 0`, `roughness = 0.8`. Controlled adapter tests pin
dielectric, metallic, rough-metal, and exact unlit color while holding depth,
stable identity, normals, and background constant; all prior geometry, asset,
lighting, observation, and engine regressions remain controlled. Textures,
UVs, tangents, normal maps, IBL, ambient/emissive response, shadows, spot
lights, HDR, tone mapping, gamma changes, transparency, configurable lighting,
culling/clustering, schema/world/hash/replay changes, asset-format work,
transport, persistence, dependencies, CI expansion, deployment, and release
action remain excluded. See
[ADR 0026](../adr/0026-bounded-direct-metallic-roughness-response.md) and the
[renderer guide](../renderer/headless-reference-scene.md).

### PR 27 - CF027: Imported GLB metallic-roughness materials

Outcome: validated numeric GLB material factors reach the existing bounded
direct-light response without duplicating them in world state.

Gate: one typed immutable asset material retains linear base RGBA, metallic,
and perceptual roughness from the approved GLB subset through decoded mesh,
upload job, renderer residency, and scene preparation. Explicitly selected GLB
materials apply the glTF default of one for omitted factors; a primitive with
no material preserves Cogniform's existing `(0.8, 0.8, 0.8, 1.0)`, metallic
`0`, roughness `0.8` fallback, and the magenta proxy keeps the same neutral
numeric factors. Every value is unit-bounded before a record becomes ready.

Implemented contract: a resident asset supplies all three imported values only
when its entity has no `MaterialComponent`; an explicit scene material
overrides all three together. No active light preserves exact selected base
RGBA. Material metadata uses no vertex or GPU buffer bytes, so the 24-byte
expanded vertex, upload reservation, residency accounting, content hash,
explicit import/upload/rehydration, 480-byte draw uniform, bind group, shader,
pipeline, and causal observation contracts remain unchanged. CPU tests pin
retention, defaults, rejection, proxy, accounting, and override precedence; a
controlled adapter probe pins distinct imported and overridden direct color
while depth, stable identity, normals, background, and revision progression
remain fixed. Textures, images, samplers, UVs, tangents, normal maps,
emissive/alpha modes, image-based lighting, shadows, HDR, tone mapping,
schema/world/hash/replay changes, persistence, transport, dependencies, CI
expansion, deployment, and release action remain excluded. See
[ADR 0027](../adr/0027-imported-glb-metallic-roughness-materials.md) and the
[GLB guide](../assets/glb-subset.md).

### PR 28 - CF028: Bounded primary texture-coordinate residency

Outcome: one primary GLB coordinate set reaches renderer residency without
claiming texture support or changing any rendered observation.

Gate: an accepted primitive may add non-normalized finite f32 `VEC2`
`TEXCOORD_0` with exactly the position source count. Values outside the unit
interval are retained unchanged, and indexed expansion uses the same checked
source index as position and normal. The complete coordinate accessor is
validated before expanded allocation; non-finite values, count mismatches, and
invalid ranges reject without proxy, while syntactically valid unsupported
encodings remain typed and obey explicit proxy policy.

Implemented contract: decoded and renderer vertices use one exact 32-byte
position/normal/coordinate layout with shader location 2. Missing coordinates,
built-ins, and proxies use exact zero; cuboid, plane, and sphere payloads become
1,152, 192, and 21,504 bytes. The shader does not read the coordinate, and a
controlled adapter comparison pins every color, depth, stable-identity,
normal, and background sample across equivalent missing/present-coordinate
assets. Images, textures, samplers, `baseColorTexture`, transforms, other
coordinate sets or encodings, tangents, normal maps, shader sampling,
schema/world/hash/replay changes, persistence, transport, dependencies, CI
expansion, deployment, and release action remain excluded. See
[ADR 0028](../adr/0028-bounded-primary-texture-coordinates.md) and the
[GLB guide](../assets/glb-subset.md).

### PR 29 - CF029: Bounded embedded PNG base-color texture

Outcome: one observable embedded GLB base-color texture reaches the existing
causal unlit and direct-light paths without implicit work or schema changes.

Gate: accept at most one shared texture and one in-BIN `image/png` buffer view,
only through `baseColorTexture` texture zero, omitted/zero `texCoord`, omitted
sampler, and an approved `TEXCOORD_0`. Decode only static non-interlaced 8-bit
RGB/RGBA into immutable RGBA8 under dimension, pixel, decoder-working,
retained-byte, per-asset, and aggregate CPU limits. Malformed, truncated,
range-invalid, or over-limit image input rejects without proxy.

Implemented contract: exact-pinned vendored `png` 0.18.1 performs bounded
caller-driven decode. Upload jobs carry shared immutable texels; renderer
admission separately reserves unique texture count/bytes and explicit upload
creates one `Rgba8UnormSrgb` texture per source hash. One fixed repeat/linear
one-mip sampler and white fallback extend the existing bind group. Sampled
linear RGBA multiplies `baseColorFactor`; an explicit scene material disables
the imported texture. Controlled evidence pins top-to-bottom texel orientation,
factor multiplication, lit/unlit distinction, override, unchanged
depth/identity/normals/background, one shared GPU texture, and exact-hash
rehydration. JPEG, URIs, custom samplers, mipmaps, other texture roles, alpha
modes, image-based lighting, persistence catalogs, transport, CI expansion,
deployment, and release action remain excluded. See
[ADR 0029](../adr/0029-bounded-embedded-png-base-color-textures.md) and the
[GLB guide](../assets/glb-subset.md).

### PR 30 - CF030: Explicit content-hash asset eviction

Outcome: a long-lived local service can reclaim every bounded CPU and GPU
asset capacity for one exact source without replacing the service or changing
logical scene history.

Gate: one caller-driven content-hash operation removes its retained lifecycle
record, queued source, decoded meshes/shared texture, all pending uploads,
resident meshes, and unique pending/resident GPU texture. Exact typed outcomes
report each released count and byte total; repeated absence is idempotent and
unrelated import/upload FIFO order is unchanged.

Implemented contract: the world is not scanned or mutated. Asset references,
revision, logical hash, replay bytes, recovery state, frame frontier, and
separate exact-hash source files remain unchanged. A dependent draw uses its
authored primitive fallback or returns `AssetUnavailable`; explicit exact-hash
re-import/upload restores rendering. Submitted frames remain readable while a
backend defers physical GPU destruction. Per-mesh, LRU, reference-counted,
automatic/background eviction, retry policy, catalogs, file deletion,
automatic rehydration, device recreation, dependencies, CI expansion,
deployment, and release action remain excluded. See
[ADR 0030](../adr/0030-explicit-content-hash-asset-eviction.md), the
[GLB guide](../assets/glb-subset.md), and the
[local service guide](../protocol/local-service.md).

### PR 31 - CF031: Monotonic pending-work age status

Outcome: an operator can distinguish healthy caller-driven progress from
stalled commands, observations, imports, or uploads without inspecting queued
payloads or enabling background telemetry.

Gate: the existing command, service, asset-store, and renderer status values
report optional monotonic oldest-pending age in saturating microseconds. Empty
lifecycles report `None`. Exact deterministic tests cover duplicate retention,
`LatestWins` reset, capacity rejection and drop neutrality, FIFO-preserving
processing/eviction, and observation permit reservation through delivery or
error release.

Implemented contract: one process-local `Instant` follows each retained
transient lifecycle object. Status sampling is explicit and bounded; output is
aggregate only. Timestamps never enter canonical encoding, fingerprints,
asset identity, world state, logical hash, replay, recovery, persistence, or
observation metadata. Active-operation timing, background sampling, logging,
tracing, exporters, alerts, remote transport, authentication, CI expansion,
deployment, and release action remain excluded. See
[ADR 0031](../adr/0031-monotonic-pending-work-age-status.md), the
[local gateway guide](../protocol/local-gateway-and-imagination.md), and the
[local service guide](../protocol/local-service.md).

### PR 32 - CF032: Offline recovery-file inspection

Outcome: a local operator can validate one immutable recovery file through the
complete CPU restoration preflight and inspect bounded aggregate evidence
without requiring a compatible GPU or exposing replay contents.

Gate: `inspect_recovery_point` reuses restoration configuration, complete-tail,
frame-frontier, authoritative replay, revision, and logical-hash checks and
returns only entry/byte counts, final revision, next frame, logical hash, and
final replay-entry hash. `cogniform-cli inspect-recovery <path>` accepts exactly
one OS-native path, uses the declared `default-local-64x64` profile, loads
through `RecoveryFileStore`, performs no writes or adapter selection, and keeps
success/error output path- and payload-redacted.

Implemented contract: malformed, corrupt, truncated, extended, oversized,
growing, or non-file inputs fail at the existing bounded storage/envelope
boundary; semantically invalid replay or frame state fails at the exact engine
preflight. Passing proves CPU restorable state under the declared profile, not
GPU compatibility, asset residency, authenticity, freshness, or authorization.
Automatic startup/restore, catalogs, path discovery, latest pointers, directory
sync, asset association/rehydration, profile selection, JSON output, remote
transport, authentication, CI expansion, deployment, versioning, and release
action remain excluded. See
[ADR 0032](../adr/0032-offline-recovery-file-inspection.md) and the
[recovery-file guide](../persistence/recovery-files.md).

### PR 33 - CF033: Versioned recovery-inspection JSON

Outcome: scripts and local agents can consume a stable versioned aggregate
recovery-inspection report without parsing the unchanged human presentation or
gaining access to a path or replay payload.

Gate: `cogniform-cli inspect-recovery --json <path>` emits one deterministic
compact schema-version-one object followed by one line feed. Field names,
order, JSON types, fixed profile, counts, revision/frame values, and lowercase
hashes are exact. `--` permits a reserved option-like filename. Both output
modes finish the existing bounded load and complete CPU restoration preflight
before stdout; failures are nonzero with empty stdout and path/payload-redacted
stderr.

Implemented contract: the JSON report is a CLI-private serializable view over
the existing `RecoveryInspection`; neither the engine nor the recovery
protocol gains encoding. The CLI adds only direct edges to already pinned and
vendored `serde` and `serde_json`, with no package or version change. JSON
input, a general diagnostic schema, profile selection, automatic
startup/restore, discovery/catalog/latest pointers, asset association or
rehydration, remote transport, authentication, logging/exporters, CI
expansion, deployment, versioning, and release action remain excluded. See
[ADR 0033](../adr/0033-versioned-recovery-inspection-json.md) and the
[recovery-file guide](../persistence/recovery-files.md).

### PR 34 - CF034: Versioned controlled-measurement JSON

Outcome: scripts, CI helpers, and researchers can consume the existing
controlled CPU world measurement without parsing the unchanged human report.

Gate: `cogniform-cli measure-world --json` emits one fixed-layout compact
schema-version-one object followed by one line feed after all samples finish.
Top-level and nested field order, JSON types, fixed fixture/profile/sample
metadata, integer nanosecond units, monotonic distributions, and the explicit
informational-only flag are exact. The default human labels, ordering,
microsecond formatting, threshold statement, and debug warning remain intact.
Invalid or extra arguments fail with empty stdout.

Implemented contract: the JSON report is a CLI-private serializable view over
the existing engine measurement result. Checked conversion from engine `u128`
nanoseconds to JSON `u64` and complete in-memory serialization happen before
stdout. Existing CLI serialization dependencies are reused, so no manifest,
lockfile, package, vendor, engine, protocol, fixture, or baseline changes.
Threshold enforcement, arbitrary fixtures/sample counts, hardware identity,
JSON input, scenario JSON, logging/exporters, background sampling, telemetry,
transport, authentication, CI expansion, GPU work, deployment, versioning, and
release action remain excluded. See
[ADR 0034](../adr/0034-versioned-controlled-measurement-json.md) and the
[validation baseline](../operations/validation-baseline.md).

### PR 35 - CF035: Versioned canonical-scenario JSON

Outcome: scripts, CI helpers, and local operators can consume a stable
versioned proof of the successful canonical unattended scenario without
parsing its unchanged human report.

Gate: `cogniform-cli scenario --json` emits one fixed-layout compact
schema-version-one object followed by one line feed after adapter creation,
the complete scenario, three observations, replay verification, and in-memory
serialization succeed. Exact fields cover the fixed scenario/profile,
backend-neutral adapter summary, revision/query evidence, stable IDs, ordered
frames, center color/entity, visible pixels, matching live/replayed logical
hashes, and replay counts. The default 19-line human report remains byte for
byte intact. Invalid or extra arguments fail before GPU work with empty
stdout.

Implemented contract: the JSON report is a CLI-private serializable view over
the existing public `AdapterSummary` and successful `CanonicalScenarioReport`.
Existing CLI serialization dependencies are reused, so no manifest, lockfile,
package, vendor, engine, protocol, scenario, profile, tolerance, or supported-
adapter change. JSON input, scenario configuration, a general diagnostic
schema, adapter selection, performance timings/thresholds, logging/exporters,
telemetry, transport, authentication, CI expansion, deployment, versioning,
and release action remain excluded. See
[ADR 0035](../adr/0035-versioned-canonical-scenario-json.md), the
[canonical scenario guide](../getting-started/canonical-scenario.md), and the
[validation baseline](../operations/validation-baseline.md).

### PR 36 - CF036: Offline exact-hash asset-source inspection

Outcome: a trusted local operator can verify one caller-mapped immutable asset
source against its expected SHA-256 identity without decoding it, selecting a
GPU adapter, or exposing its path or payload.

Gate: `cogniform-cli inspect-asset <content-hash> <path>` accepts exactly one
lowercase 64-character public `ContentHash` and one OS-native path. Hash syntax
validates before filesystem work. The command reuses
`AssetFileStore::default().load` so regular-file, final-symlink, size,
allocation, growth, complete-read, and exact-hash checks remain singular.
Success occurs only after complete verification and reports exactly the hash
and bounded source byte count. Invalid arguments, file failures, and mismatch
are nonzero with empty stdout and path/payload-redacted diagnostics; the file
remains unchanged.

Implemented contract: inspection drops the verified bytes without GLB/PNG
decode, importer/service mutation, network access, upload, or GPU work. The CLI
moves its existing workspace protocol edge from test-only to regular use; no
external package, lockfile entry, storage API, engine, renderer, protocol type,
or asset-format change. JSON, format validation, catalogs/discovery, manifests,
automatic startup/import/upload/rehydration, profile selection, telemetry,
transport, authentication, CI expansion, deployment, versioning, and release
action remain excluded. See
[ADR 0036](../adr/0036-offline-asset-source-inspection.md), the
[asset-file guide](../persistence/asset-files.md), and the
[validation baseline](../operations/validation-baseline.md).

### PR 37 - CF037: Versioned asset-source inspection JSON

Outcome: scripts and local operators can consume stable machine-readable
asset-source identity evidence without parsing the human report or weakening
the CF036 storage and privacy boundary.

Gate: `cogniform-cli inspect-asset --json <content-hash> <path>` retains the
exact strict hash and single OS-native path contract. The default human output
is byte-for-byte unchanged, and a positional path named `--json` remains
ordinary input. After complete bounded file and SHA-256 verification, JSON is
constructed and serialized in memory as one compact LF-terminated object with
fixed order and types: integer `schema_version` 1, lowercase string
`content_hash`, and integer `source_bytes`. Failures are nonzero with empty
stdout and path/payload-redacted diagnostics in both modes.

Implemented contract: the schema is private to the CLI and reuses its existing
Serde dependencies. No package, vendor, lockfile, storage API, engine,
renderer, protocol, asset-format, decode, service, upload, rehydration, GPU,
CI, deployment, version, or release boundary changes. See
[ADR 0037](../adr/0037-versioned-asset-source-inspection-json.md), the
[asset-file guide](../persistence/asset-files.md), and the
[validation baseline](../operations/validation-baseline.md).

### PR 38 - CF038: Bounded observation-payload envelope

Outcome: future local, shared-memory, and authenticated remote adapters can
reuse one deterministic bounded payload representation that remains separate
from canonical causal metadata and renderer/service ownership.

Gate: a new dependency-neutral `cogniform-observation` crate owns the existing
public color, depth, normal, entity-ID, and visibility payload values plus a
version-one binary envelope. The fixed header and big-endian per-kind layouts
are byte-pinned. Encoding validates metadata, kind, counts, canonical values,
ordering, runtime pixels, visibility entries, and complete size before output
allocation. Decoding validates the borrowed input bound, exact framing and
length, metadata binding, and SHA-256 integrity before allocating the decoded
vector. All five kinds round-trip; truncation, extension, metadata substitution,
every-byte corruption, invalid tags/floats/IDs/order, and limit failures reject
with typed payload-redacted errors.

Implemented contract: `cogniform-engine` re-exports the moved values for source
compatibility and offers one explicit encoding method after observation
delivery. The codec performs no I/O and introduces no listener, session,
authentication, authorization, tenancy, shared-memory allocation, gRPC/QUIC,
compression, image format, retention, renderer scheduling, automatic delivery,
deployment, version, or release action. SHA-256 supplies corruption detection,
not writer authenticity or confidentiality. See
[ADR 0038](../adr/0038-bounded-observation-payload-envelope.md), the
[observation-payload envelope guide](../protocol/observation-payload-envelope.md),
and the [validation baseline](../operations/validation-baseline.md).

### PR 39 - CF039: Bounded local stream framing

Outcome: a later stdio agent session can reject declared local-stream bodies
before allocation and carry complete CF038 observations without inventing a
second metadata/payload association or opening a remote security boundary.

Gate: a new dependency-neutral `cogniform-local-transport` crate operates only
on caller-supplied synchronous `Read` and `Write` values. A byte-pinned
version-one 68-byte header carries magic, version, control/observation kind,
reserved zero byte, non-zero correlation ID, control and bulk lengths, and a
SHA-256 digest over the header prefix and both body sections. Independent
control, bulk, and complete-frame limits reject from the stack-read header
before body allocation. Clean pre-frame EOF, partial header/control/bulk,
short/interrupted reads and writes, back-to-back frames, trailing borrowed
input, corruption, invalid layouts, and I/O categories are deterministic and
payload-redacted.

Control bytes remain schema-owned and uninterpreted. Observation frames require
exact canonical `ObservationMetadata` JSON and the CF038 envelope; outer
integrity, canonical metadata, and inner semantic binding all validate before
return. Complete encoding precedes the first write, but arbitrary writer
failure can leave a physical prefix and is not claimed atomic.

Implemented contract: no external package or vendor source is added. The crate
opens no standard stream, pipe, process, file, shared memory, listener, or
socket; starts no thread or async runtime; and defines no operation schema,
version negotiation, session, scheduling, cancellation, authorization,
confidentiality, tenancy, rate policy, retention, automatic delivery,
deployment, version, or release action. SHA-256 detects corruption rather than
authenticating a writer. See
[ADR 0039](../adr/0039-bounded-local-stream-framing.md), the
[local stream-framing guide](../protocol/local-stream-framing.md), and the
[validation baseline](../operations/validation-baseline.md).

### PR 40 - CF040: Bounded local-session control messages

Outcome: one local patch/query/observation agent loop has interoperable,
direction-specific, versioned control semantics before any stdio endpoint or
service executor owns ambient I/O or scheduling.

Gate: a new `cogniform-local-session` crate defines compact canonical
LF-terminated schema-version-one client and server messages carried only by
CF039 control frames. The outer non-zero frame value is the sole correlation
identity. Hello exchanges self-consistent receive/effective limits; patches
separate immediate queued/already-queued/superseded/dropped/replayed admission
from newly applied completion; queries and observations require exact scene
revisions; observation acceptance/pending remains separate from the eventual
complete CF039 observation frame; failure codes are stable and payload-redacted;
and close is explicit.

Decode rejects complete bytes and nesting before deserialization, then rejects
direction/version/unknown/nested semantic failures before returning a value,
and finally requires exact canonical re-encoding. Bounded output serialization
does not first allocate an unbounded intermediate value. The effective control
ceiling is the minimum of core encoded, frame control, and post-header complete
frame limits.

Implemented contract: `ObservationRequest` moves to `cogniform-protocol` with
engine re-export compatibility, mandatory core schema version, exact expected
revision, and canonical bounded JSON. The engine rejects mismatch before
capacity reservation or renderer submission and verifies completion source
revision. No stream, stdin/stdout, pipe, process, file, shared memory, listener,
socket, service driver, scheduler, automatic queue processing, polling loop,
timeout/cancellation, authentication, authorization, confidentiality, replay
protection, tenancy, rate policy, deployment, version, or release action is
added. See [ADR 0040](../adr/0040-bounded-versioned-local-session-messages.md),
the [local-session message guide](../protocol/local-session-messages.md), and
the [validation baseline](../operations/validation-baseline.md).

### PR 41 - CF041: Bounded caller-driven local-session executor

Outcome: one reusable in-process state machine now runs the complete bounded
hello/patch/query/observation/close session contract over an owned local service
before any stdio, pipe, process, or endpoint composition receives authority.

Gate: a separate `cogniform-local-executor` crate requires exactly one hello
and intersects peer, local-frame, and service runtime limits field by field. It
rejects pre-hello work, duplicate hello, duplicate live correlation, duplicate
outstanding observation identity, over-limit renderer dimensions, and
non-quiescent close. Queries are immediate and exact-revision. Patch queue,
idempotency, replay, drop, and latest-wins supersession outcomes preserve exact
outer correlation and deterministic queue position; one explicit `advance`
processes no more than one command. Observation acceptance retains one bounded
mapping, reports pending at most once, and uses correlated completion or
failure delivery to release exactly once.

Every call returns at most two already-validated frames. Oversized completed
observations become redacted limit failures, and service diagnostics map to
stable session codes without payloads or arbitrary strings. The executor opens
no stream, stdin/stdout, pipe, process, file, shared memory, listener, socket,
thread, timer, scheduler, polling loop, or endpoint and adds no timeout,
cancellation, retry, authentication, authorization, confidentiality, remote
replay/rate/tenancy policy, deployment, version, or release action. See
[ADR 0041](../adr/0041-bounded-caller-driven-local-session-executor.md), the
[local-session executor guide](../protocol/local-session-executor.md), and the
[validation baseline](../operations/validation-baseline.md).

### PR 42 - CF042: Bounded fixed-profile stdio session

Outcome: `cogniform-cli serve-stdio` now composes CF039 framing, CF040 messages,
and the CF041 executor into the first executable local agent loop over one
inherited redirected stdin/stdout pair and one fixed 64x64 local service.

Gate: exact arguments and terminal misuse reject before adapter selection. A
frame-boundary EOF before any frame is a successful no-op; truncation,
corruption, EOF after a complete pre-hello frame or active hello, service or
executor failure, output/flush failure, and operation timeout terminate with a
stable redacted stderr category. Hello is emitted first, its effective frame
limits apply immediately, every frame is flushed, and admitted patch or
observation work reaches one terminal response before another input read. Live
completion uses a positive 2 ms poll cadence and fixed 15-second deadline, with
no busy spin or whole-frame retry; synchronous I/O, initialization, and
executor calls are not preempted. A failed write may leave a physical prefix.

The command creates no pipe, process, file, listener, socket, thread, shared
memory, daemon, configuration profile, remote identity, authentication,
authorization, confidentiality, freshness/replay/rate/tenancy policy,
deployment, version, or release action. CPU fake-stream tests cover scheduling
and fault behavior, while one controlled ignored child-process test proves the
hello/patch/query/observation/close exchange on an approved local adapter. See
[ADR 0042](../adr/0042-bounded-fixed-profile-stdio-session.md), the
[stdio-session guide](../protocol/local-stdio-session.md), and the
[validation baseline](../operations/validation-baseline.md).

### PR 43 - CF043: Bounded transport-neutral compilation results

Outcome: deterministic imagination compilation outcomes now have one
dependency-neutral schema-version-one value contract before any session
message or executor transports them.

Gate: a new `cogniform-compilation` crate owns the result schema, decision and
unresolved codes, explicit non-zero report limits, exact canonical LF JSON,
bounded pre-decode bytes/nesting, aggregate text/logical-byte accounting,
code-specific optional-field roles, strict order/uniqueness, and exact
compiled-versus-unresolved outcome and revision binding. Compiled results have
one valid normalized patch and no unresolved entry; unresolved results have no
patch and at least one issue.

`cogniform-compiler` constructs and validates the moved values and re-exports
their original public names. Default result limits derive from the compiler's
existing runtime limits. Normalization, stable IDs, patch bytes, gateway
admission, world/replay state, rendering, and every CF042 schema-version-one
session/stdio byte remain unchanged. The value crate performs no compilation,
service/world/render mutation, I/O, endpoint work, model call, authentication,
deployment, version, or release action. See
[ADR 0043](../adr/0043-bounded-transport-neutral-compilation-results.md), the
[compilation result guide](../protocol/compilation-results.md), and the
[validation baseline](../operations/validation-baseline.md).

### PR 44 - CF044: Versioned local imagination session mapping

Outcome: a local parent can submit one bounded semantic imagination and receive
its deterministic compilation and optional applied patch receipt through the
existing caller-driven executor and fixed inherited-stdio endpoint.

Gate: local-session schema version two preserves every schema-version-one byte
and operation, requires explicit `CompilationLimits` hello negotiation, and
adds imagination submission, admission, completion, and exact retained replay.
Nested imagination, compilation, patch, receipt, identity, revision,
idempotency, and role invariants fail closed. Negotiated compilation bounds are
installed before semantic work is admitted, so an over-limit result fails
before patch application. The executor uses one typed patch/imagination FIFO,
preserves all gateway admission semantics, terminates superseded and failed
correlations exactly once, compiles/applies only during explicit advancement,
and never processes a replay twice. The generic stdio driver remains
half-duplex and unchanged except for pending-imagination accounting. See
[ADR 0044](../adr/0044-versioned-local-imagination-session-mapping.md), the
[message guide](../protocol/local-session-messages.md), and the
[executor guide](../protocol/local-session-executor.md).

### PR 45 - CF045: Bounded MCP stdio adapter

Outcome: a standard local MCP parent can discover one exact-revision query
tool and one bounded semantic imagination tool without importing MCP concerns
into the engine or changing the existing binary local-session profile.

Gate: a separate `cogniform-mcp` crate pins official `rmcp` 2.2.0 and stable
MCP `2025-11-25`, exposes exactly `cogniform.query_scene` followed by
`cogniform.submit_imagination`, and declares deterministic pessimistic tool
annotations. A custom newline transport enforces independent input/output byte
bounds and outer JSON nesting before decode or first write, flushes every
complete line, and reports stable payload-redacted failures. The fixed 64x64
local service is created lazily only for a valid tool call, all calls are
serialized, typed core inputs and outputs are revalidated, and retained replay
cannot compile or mutate twice.

The CLI owns only inherited redirected streams and a current-thread runtime.
No resource, prompt, task, sampling, model, patch, procedure, asset,
observation, recovery, HTTP, socket, OAuth, listener, multiple-client,
full-duplex, deployment, version, or release surface is added. Ordinary SDK
and black-box tests prove initialize/list, exact tool metadata, malformed and
bounded framing, lazy failure, query, application, replay, EOF, and stdout
purity; one controlled ignored child test repeats query/application/replay on
an approved adapter. See [ADR 0045](../adr/0045-bounded-mcp-stdio-adapter.md)
and the [MCP adapter guide](../protocol/mcp-stdio-adapter.md).

### PR 46 - CF046: Bounded MCP apply-patch prerequisite

Outcome: a standard local MCP parent can submit one complete bounded atomic
scene patch, including camera components outside the current semantic compiler
subset, without bypassing the local service or changing narrower domain
contracts.

Gate: append exactly `cogniform.apply_patch` after the two CF045 tools while
preserving MCP `2025-11-25`, the exact dependency graph, bounded newline
transport, fixed lazy 64x64 service, and serialized single-user boundary. Parse
and validate one core `ScenePatch` before service creation; accept it only while
the command queue is empty; submit only through `LocalService`; process at most
one newly queued command; and return one bounded schema-version-one admission
plus receipt. Revalidate transaction, idempotency key, exact base revision,
operation count, and applied/replayed status. Exact retained retry must not
process or mutate twice; stale, conflicting, busy, invalid, and inconsistent
outcomes remain stable and payload-redacted.

No observation tool/resource, compiler change, bootstrap world, procedure,
asset, recovery, prompt, task, sampling, model, HTTP, socket, OAuth,
authentication, multiple-client, shared-memory, deployment, version, or
release surface is added. Ordinary contract tests and controlled official
client/CLI tests prove camera patch application, exact replay, conflict/stale
rejection, query/imagination continuation, protocol-pure stdout, and clean EOF.
See [ADR 0046](../adr/0046-bounded-mcp-apply-patch-tool.md) and the
[MCP adapter guide](../protocol/mcp-stdio-adapter.md).

### PR 47 - CF047: Bounded MCP observation resource

Outcome: a standard local MCP parent can request one exact-revision
observation and explicitly read its canonical CF038 payload as the sole
latest-value MCP resource.

Gate: append exactly `cogniform.observe_scene` after the three merged tools and
advertise resources without subscription or list-change support. Validate one
complete `ObservationRequest` before lazy service creation, submit and poll
only through `LocalService` at a fixed positive 2 ms cadence and 15 second
deadline, and require exact request, revision, camera, kind, quality,
dimensions, metadata, and zero-staleness causality. Encode the existing
`COGOBS01` envelope under the default 4 MiB bound. Return closed structured
success/error output plus one resource link; list zero or one deterministic
resource; read only the exact custom URI as base64 binary content; and replace
the prior resource atomically only after complete success. Admit only one MCP
request through complete response flush so pipelined reads cannot accumulate
handler tasks, payload clones, or encoded buffers.

No resource template, subscription, list-change notification, observation
history, persistence, compression, shared memory, prompt, task, sampling,
model, HTTP, socket, OAuth, authentication, multiple-client, SDK upgrade,
deployment, version, or release surface is added. Ordinary official-client
tests prove observation, link, list, read, exact base64, replacement, bounded
output, and failure preservation. Controlled production-service and CLI child
tests prove camera patching, canonical readback, exact causality, stdout purity,
and clean EOF. See
[ADR 0047](../adr/0047-bounded-mcp-observation-resource.md) and the
[MCP adapter guide](../protocol/mcp-stdio-adapter.md).

### PR 48 - CF048: Current MCP SDK maintenance with a fixed 2025 contract

Outcome: the isolated MCP adapter builds offline on the current stable official
Rust SDK without changing its accepted public protocol, authority, or runtime
behavior.

Gate: replace exact-pinned `rmcp` 2.2.0 with exact-pinned 3.1.2, regenerate the
locked vendored graph, and keep production on default-features-off `server`
only. Restrict the handler's supported revisions to exactly `2025-11-25`, reject
`server/discover`, Tasks and per-request `2026-07-28`, advertise no extensions,
and emit no 2026 `resultType`. Preserve the exact four-tool order, schemas,
annotations, structured results, one-resource list/read behavior, newline and
nesting limits, one-request-through-response-flush backpressure, lazy serialized
`LocalService`, stable failures, CLI stdout, and inherited-stdio trust boundary.

The dependency delta removes `async-trait` and adds the SDK-required
`uuid`/`getrandom` plus target-only `r-efi`; their features, checksums, licenses,
build scripts, and reachable call sites require explicit review. Ordinary
official-client and raw CLI tests prove fixed 2025 bytes and rejection of SDK-
added lifecycle/capability surfaces. Controlled production-service and CLI
child tests repeat the complete query, patch, imagination replay, observation,
resource readback, and clean-close flow. MCP 2026 lifecycle support remains a
separately designed and approved successor. See
[ADR 0048](../adr/0048-pin-current-rust-mcp-sdk-without-protocol-expansion.md).

### PR 49 - CF049: Conformant MCP discovery contract

Outcome: an MCP agent can discover output schemas that accept every actual
structured tool result and receive enough bounded initialization guidance to
use the four-tool workflow without inventing revision, retry, camera, resource,
serialization, or uncertain-effect policy.

Gate: replace the query and imagination success-only output schemas with
closed, mutually exclusive success/error alternatives. Pin their complete
stable error vocabularies to the implemented outcomes while retaining typed
core validation as the recursive authority. Emit one exact 508-byte server
instruction that starts a fresh child at revision zero, requires exact returned
revisions, distinguishes semantic from direct changes, limits idempotency reuse
to exact retries, requires a camera before observation, names resource readback,
states serialized execution, and identifies the outcomes that require child
discard without inferred retry.

Official-client and raw CLI tests assert the exact instruction bytes, all four
closed output-schema branches, error vocabularies, tool order, and representative
success/error results. Tool execution, protocol version, capabilities, core
types, dependencies, transport bounds, service authority, deployment, release,
and workspace version remain unchanged. See
[ADR 0049](../adr/0049-conformant-mcp-discovery-contract.md).

### PR 50 - CF050: Deterministic source-candidate archive

Outcome: a maintainer can prepare and independently verify the exact bounded
source asset required by ADR 0010 without trusting a dirty worktree, ambient
Git attributes, GitHub's regenerated compression bytes, or a tar extractor.

Gate: accept only an exact `refs/tags/...` direct annotated tag whose peeled
commit equals clean `HEAD`; retain and recheck the tag object, commit, `HEAD`,
cleanliness, and Git implementation identity. Create one uncompressed built-in
Git tar and one exact sha256sum-style sidecar with create-new semantics in one
existing caller-owned directory outside the worktree and Git directories.
Neutralize inherited/system/global Git configuration and archive attributes,
disable replacement objects, lazy object fetching, filesystem-monitor commands,
and submodule traversal, reject repository-info overrides, force
`tar.umask=0022`, use one fixed safe root, and enforce bounded Git metadata,
268,435,456 archive bytes, and 20,000 filesystem members while streaming.

Raw re-verification permits only the one Git commit PAX comment; canonical zero
padding/termination; exact stable portable directory/file inventory and Git
blob identities; fixed commit time, owner, group, and modes; and mandatory
offline source, vendor, license, docs, and tests. The actual non-vendor member
bytes pass the reusable public-repository rules without extraction. Disposable
Windows/Linux tests cover exact equality and limit edges plus identity,
attribute, path, type, metadata, PAX, substitution, corruption, sidecar,
trailing-data, existing-output, and cleanup failures. Version changes, tag
creation, network/API access, release assets, upload, signing, attestations,
SBOMs, deployment, and publication remain separately approved work. See
[ADR 0050](../adr/0050-deterministic-source-candidate-archive.md).

### PR 51 - CF051: Exact unpublished source-candidate identity

Outcome: the complete workspace identifies the prospective source-first
candidate consistently while every package remains non-publishable and all
tag, archive, upload, and publication authority stays closed.

Gate: set the shared workspace version, all exact first-party workspace
requirements, and every source-less first-party lock entry to `0.1.0-rc.1`.
Require all sixteen explicit members to inherit the shared version and retain
`publish = false`; require the fifteen crate dependencies to use their exact
reviewed local paths and forbid member-level first-party version/path/package
overrides. Run a bounded standard-library-only checker and disposable drift
matrix in the existing cost-conscious quality job.

Publish candidate notes and synchronize architecture, dependency, security,
failure, support, contributor, and release records. Reproduce the complete
ordinary and approved Windows/Vulkan controlled checklist before review. Do
not create a tag or real archive, mutate repository release settings, upload,
sign, attest, generate an SBOM, publish crates/binaries/containers, deploy,
merge, or publish a release. See
[ADR 0051](../adr/0051-version-source-candidate-without-publication.md).

### PR 52 - CF052: Immutable source-release and support contract

Outcome: maintainers and consumers have one exact publication, verification,
and support contract before any source candidate becomes public, while every
live release authority remains closed.

Gate: accept ADR 0052; require GitHub release immutability before draft
creation; pin the official `v0.1.0-rc.1` assets to
`cogniform-0.1.0-rc.1.tar` and
`cogniform-0.1.0-rc.1.tar.sha256`; document draft-first assembly and distinct
repository-setting, tag, archive, draft, upload, and publication approvals.
Give consumers exact repository-scoped release and per-asset attestation checks
plus an independent `sha256sum --check` step. Define support as latest-
published-candidate only, beginning at publication and ending on replacement
or withdrawal, with fixes issued only as a new incremented candidate.

Synchronize the SDD, release checklist/notes, security policy, README,
changelog, ADR index, and validation evidence. Do not change runtime or MCP
behavior, dependencies, manifests, lockfiles, workflows, permissions, package
version, repository settings, tags, archives, assets, drafts, uploads,
publication, deployment, or merge state. See
[ADR 0052](../adr/0052-immutable-source-release-and-support-contract.md).

### PR 53 - CF053: Bounded terminal MCP cancellation

Outcome: a parent can cancel one active inherited-stdio MCP request without
reopening concurrent tool dispatch or reusing a causally ambiguous child.

Gate: preserve exact MCP `2025-11-25`, four tools, one retained resource, and
all uncancelled bytes. Retain one semantically dispatched request and at most
one decoded bounded pending message. Deliver only an exact matching numeric or
string `notifications/cancelled` before response writing; suppress that
request's response, prevent pending/later dispatch, and terminate the child
successfully after bounded RMCP cleanup. Keep missing, mismatched, pending-
blocked, and post-write cancellation on the prior response-through-flush path.
Convert observation polling to cooperative Tokio waits, poison/drop the service
when an admitted observation is cancelled, and preserve the prior completed
resource until teardown.

Prove exact matching and wrong/missing/late IDs, numeric/string roles, one
pending-message bound, stalled output, cancelled response/error suppression,
cooperative poll wakeup, official-client terminal behavior, prior-resource
preservation, and unchanged ordinary/controlled compatibility. Do not add MCP
`2026-07-28`, concurrent tools, rollback, reusable cancellation, a general
deadline, new dependencies, remote authority, deployment, or release action.
See [ADR 0053](../adr/0053-bounded-terminal-mcp-cancellation.md).

### PR 54 - CF054: Bounded dual-era MCP stdio lifecycle

Outcome: modern MCP clients can discover or directly use Cogniform through
exact self-contained `2026-07-28` requests while legacy `2025-11-25` bytes,
bounds, surface, and authority remain fixed.

Gate: keep the project-owned bounded transport and use RMCP's dual-era server
lifecycle only after a bounded opening preflight preserves identified legacy
wrong-order/version responses. Pin one connection era before semantic
dispatch. Require exact protocol and client-capability metadata on every
modern request without inheriting discovery context. Reject modern initialize,
missing/malformed/unsupported/mixed metadata, unsupported methods, and client
Response/Error directions. Accept an unadvertised client extension declaration
only as authority-neutral metadata for an otherwise core request.

Modern discovery advertises only `2026-07-28`, tools, and resources. Preserve
the exact four-tool order, closed schemas, 508-byte instructions, one latest
resource, lazy serialized service, response-flush backpressure, and terminal
cancellation. Require `resultType` and informational server identity on every
supported modern success; use `ttlMs: 0` and private scope for discovery,
tool/resource lists, and resource reads. Prove official-client, direct-request,
raw mixed-era, malformed metadata, invalid-direction, cancellation, exact
legacy compatibility, controlled production-service, and legacy/modern CLI
child flows. Do not add Tasks, MRTR, subscriptions, Apps, prompts, sampling,
models, transports, clients, auth, persistence, dependencies, deployment, or a
release action. See
[ADR 0054](../adr/0054-bounded-dual-era-mcp-stdio-lifecycle.md).

### PR 55 - CF055: Bounded source-tangent glTF normal textures

Outcome: the approved GLB path can use one bounded source-tangent normal map
for direct lighting without changing geometric-normal observations or making
asset processing implicit.

Gate: accept finite non-zero same-count f32 `TANGENT` `VEC4` accessors with
exact `-1`/`1` handedness and complete-source validation. Accept one shared
`normalTexture` index using `TEXCOORD_0`, finite scale, embedded static PNG
pixels, and explicit source `NORMAL` plus `TANGENT`; retain at most two texture
and image records across base-color and normal roles. Count a source image
shared by both roles once on CPU, but atomically reserve and upload separate
sRGB base-color and linear normal GPU resources.

Expand the interleaved vertex ABI to an exact 48-byte
position/normal/primary-coordinate/tangent layout while preserving the prior
32-byte prefix. Build a transform-safe tangent basis, apply the perturbed
normal only to direct-light response, preserve unlit/depth/identity/geometric-
normal output, and disable both imported texture roles under a scene material
override. Prove malformed tangents/roles, exact shared/distinct accounting,
atomic reservation, eviction/rehydration semantics, and controlled GPU color
change with unchanged geometric outputs. Do not generate tangents, add other
UV sets/samplers/image formats/material textures, alter transport or recovery,
or take release action. See
[ADR 0055](../adr/0055-bounded-source-tangent-normal-textures.md).

### PR 56 - CF056: Bounded glTF metallic-roughness textures

Outcome: the approved GLB path can multiply numeric direct-light material
factors by one bounded packed metallic-roughness texture without changing
unlit or machine-observation semantics.

Gate: accept one shared-per-role
`pbrMetallicRoughness.metallicRoughnessTexture` index using `TEXCOORD_0` and
the existing embedded static PNG subset. Retain at most three texture/image
records across base-color, metallic-roughness, and normal roles; decode a
source image shared by roles once on CPU, but reserve each linear/sRGB GPU role
independently and atomically. Sample the linear texture's green roughness and
blue metallic channels, multiply the existing numeric factors, ignore red and
alpha, and bind a neutral factor-one fallback. Apply the result only to the
existing directional and point direct-light BRDF. Explicit scene material
override disables every imported texture role.

Prove malformed coordinates/resources fail before adoption, exact shared and
distinct CPU accounting, zero-to-three GPU reservation and
eviction/rehydration, channel/factor semantics under both light kinds, and
unchanged unlit color, depth, identity, background, geometric normal,
revision, replay, and world hash. Do not add occlusion/emissive/alpha roles,
ambient or image-based lighting, additional UV/sampler/image support,
dependencies, transport/recovery changes, or release action. See
[ADR 0056](../adr/0056-bounded-metallic-roughness-textures.md).

### PR 57 - CF057: Bounded core glTF emissive factors

Outcome: approved GLBs can retain core unit-bounded `emissiveFactor` and add it
to their own bounded surface color without gaining light, texture, exposure,
or scene authority.

Gate: accept exactly three finite unit-interval linear RGB values with the
core glTF zero default. Reject malformed length, type, finiteness, or range
before readiness and without proxy substitution. Preserve the existing public
material constructor by defaulting it to zero emission. Imported emission is
used only when no explicit scene `MaterialComponent` is present; built-in,
material-free, proxy, and overridden draws remain non-emissive.

Append one aligned emissive vector after the existing 480-byte private draw-
uniform prefix. Add emission after either the unlit base-color path or the
directional/point direct-light response, clamp RGB to one, and preserve alpha,
depth, identity, background, geometric-normal observation, decoded/GPU asset
accounting, revision, replay, and world hash. Do not add `emissiveTexture`,
`KHR_materials_emissive_strength`, illumination of other entities, ambient or
image-based lighting, HDR/exposure/tone mapping, bloom, new texture/image
support, dependencies, transport/recovery changes, or release action. See
[ADR 0057](../adr/0057-bounded-glb-emissive-factors.md).

### PR 58 - CF058: Bounded core glTF emissive textures

Outcome: approved GLBs can multiply their bounded numeric emissive factor by
one embedded core emissive texture without gaining light, exposure, or scene
authority.

Gate: accept one shared-per-role `emissiveTexture` index using omitted/zero
`texCoord`, explicit `TEXCOORD_0`, and the existing embedded static RGB/RGBA
PNG subset. Retain at most four root textures/images across base-color,
metallic-roughness, normal, and emissive roles. Reject malformed/null/type-
invalid/out-of-range indices, malformed coordinates, missing coordinates,
invalid images, and limit failures before readiness and without proxy
substitution. Valid nonzero coordinate sets or unused bounded records retain
the existing explicit proxy classification. Decode shared source images once
on CPU while atomically reserving zero to four content-hash-and-role GPU
resources.

Upload emissive as `Rgba8UnormSrgb`, ignore texture alpha, multiply its
sRGB-decoded RGB by the linear numeric factor, and add it through the existing
bounded CF057 surface path. Use the white fallback when absent, keep a zero
factor neutral, and disable all four imported texture roles plus emission under
an explicit scene material. Preserve vertex/uniform ABI, depth, identity,
background, geometric-normal observation, lifecycle causality, revision,
replay, and world hash. Do not add emissive strength, cross-surface light,
bloom, HDR/exposure/tone mapping, ambient/IBL, occlusion, alpha modes,
additional coordinates/samplers/images, generated tangents, protocol,
recovery, transport, dependencies, or release action. See
[ADR 0058](../adr/0058-bounded-glb-emissive-textures.md).

### PR 59 - CF059: Bounded glTF alpha coverage

Outcome: imported core glTF materials gain deterministic opaque and cutoff-
mask coverage without granting blending or sorting authority.

Gate: strictly decode optional `alphaMode`, default it to `OPAQUE`, and support
only `OPAQUE` and `MASK`. Strictly decode optional finite non-negative
`alphaCutoff`, require its mode declaration, and default a mask cutoff to
`0.5`. Treat `BLEND` and other well-formed wider strings as explicit-policy
proxy candidates only after all malformed peer data has failed closed. Retain
typed coverage in `AssetMaterial` without changing its constructor or asset
accounting.

For imported material selection, make OPAQUE ignore factor/texture alpha and
emit alpha one. Make MASK compare multiplied base-color factor and sampled
texture alpha, discard only below the cutoff before every render attachment,
and emit surviving alpha one. Exact equality survives and cutoff values above
one discard all bounded alpha. An explicit scene material disables imported
coverage and preserves scene alpha. Preserve the 496-byte uniform, texture and
vertex contracts, logical causality, revision, replay, and world hash. Do not
add BLEND, sorting, pipeline blending, alpha-to-coverage, MSAA, double-sided
materials, occlusion/ambient/IBL, new texture/image/UV/sampler support,
protocol/recovery/transport changes, dependencies, or release action. See
[ADR 0059](../adr/0059-bounded-gltf-alpha-coverage.md).

### PR 60 - CF060: Bounded glTF double-sided materials

Outcome: imported core glTF materials follow the single-sided default and can
explicitly render both sides with face-oriented lighting and observations,
without attacker-controlled pipeline growth or draw reordering.

Gate: strictly decode optional boolean `doubleSided` for every material,
default omission to false, retain explicit false/true without changing asset
accounting, and reject null or non-boolean forms without proxy substitution.
Malformed peer material data must take precedence over valid unsupported
features. Preserve the public `AssetMaterial::new` signature and add only a
read-only retained-value accessor.

Create exactly two fixed shared-layout triangle pipelines: CCW back-cull for
selected imported false materials and the existing unculled state for
selected imported true materials, built-ins, authored primitive fallbacks, and
explicit scene materials. Select per draw without sorting or a keyed cache.
Reverse both completed geometric and tangent-mapped shaded normals on imported
double-sided back faces before observation and lighting. Preserve MASK/OPAQUE,
all four texture roles, the 48-byte vertex and 496-byte uniform layouts,
stable identity/visibility, lifecycle, revision, logical hash, and replay. Do
not add BLEND, sorting, blending, MSAA, alpha-to-coverage, mirrored transforms,
new asset features, protocol/recovery/transport changes, dependencies, or
release action. See
[ADR 0060](../adr/0060-bounded-gltf-double-sided-materials.md).

### PR 61 - CF061: Bounded glTF unlit materials

Outcome: imported materials may use the ratified `KHR_materials_unlit` marker
to preserve authored sampled base color independently of direct lights, without
opening general extension, sampler, resource, or pipeline authority.

Gate: strictly preflight non-empty unique string `extensionsUsed` and
`extensionsRequired` arrays, require the required set to be a subset of used,
and require each actual supported or unknown extension member to be declared.
Retain only
one bounded typed shading value per material. Malformed declarations or marker
values reject without proxy; well-formed unknown extensions and non-empty
unlit payloads remain explicit-policy proxy candidates only after every
selected and unused core material and resource validates.

Selected imported unlit materials render only numeric base color multiplied by
the existing sRGB base-color texture across no, directional, point, and
combined lights. Normal, metallic-roughness, and emissive fallback data remain
strictly validated and lifecycle-accounted but visually inert. Preserve
OPAQUE/MASK, single/double-sided faces, face-oriented geometric observations,
and explicit scene-material precedence. Reuse flag bit 4 in the exact 496-byte
uniform, the 48-byte vertex, four texture roles, two fixed pipelines, stable
ordering, lifecycle, revision, logical hash, and replay. Do not add other
extensions, scene-authored unlit authority, samplers, occlusion, BLEND,
ambient/IBL, dependencies, protocol/recovery/transport changes, or release
action. See [ADR 0061](../adr/0061-bounded-gltf-unlit-materials.md).

### PR 62 - CF062: Bounded core glTF samplers

Outcome: all four existing imported texture roles follow bounded core glTF
filtering and independent S/T wrapping without per-asset sampler allocation.

Gate: accept at most four strict sampler objects and only the core optional
`magFilter`, `minFilter`, `wrapS`, and `wrapT` enums. Reject explicit null,
wrong types, unknown fields, invalid enums, out-of-range texture sampler
indices, and a fifth record before any proxy classification, including for
unused records. Omitted sampler fields and an omitted texture sampler preserve
the prior linear/repeat output. Retain exact source minification metadata, but
map nearest-family mip modes to nearest and linear-family mip modes to linear
because the bounded importer retains one image level.

Carry immutable descriptors independently for base-color, normal,
metallic-roughness, and emissive roles. Initialize one fixed 36-entry table
from 3 S wraps by 3 T wraps by 2 magnification by 2 effective minification
filters. Append three fixed sampler bind entries so four roles can select
independently, require adapter minima of four sampled textures, four samplers,
and nine bind-group entries, and bind the linear/repeat entry for inactive
roles. Preserve four role textures, exact accounting, two pipelines, 48-byte
vertices, 496-byte uniforms, MASK/OPAQUE, single/double-sided faces, unlit,
scene override, observations, lifecycle, revision, logical hash, and replay.
Do not add mip generation/storage, anisotropy, comparison/LOD controls,
transforms, additional coordinates or roles, JPEG, BLEND, ambient/IBL/
occlusion, dependencies, protocol/world changes, or release action. See
[ADR 0062](../adr/0062-bounded-core-gltf-samplers.md).

### PR 63 - CF063: Bounded core glTF vertex colors

Outcome: imported meshes may carry one bounded primary linear vertex-color set
that multiplies the existing imported base-color path.

Gate: accept optional same-count `COLOR_0` only as `VEC3` or `VEC4` f32, or
normalized unsigned byte/unsigned short. Reject malformed names, missing or
skipped primary sets, invalid types/normalization/alignment/ranges/counts, and
non-finite values without proxy, including when a valid wider attribute is
present. Clamp finite f32 components, normalize integer components, synthesize
VEC3 alpha one, validate all color sets before proxy classification, and leave
valid `COLOR_1` or later sets unsupported. Bound each primitive to sixteen
attribute semantics, deduplicate aliased color validation, and reject missing
positions, multiple primitives, or excess semantics without proxy.
Apply the per-asset decoded-byte limit to generated proxy geometry before
residency as well as to decoded source geometry.

Append unit RGBA to the prefix-compatible imported vertex ABI, growing exact
decoded/GPU accounting from 48 to 64 bytes. Use white for omitted, built-in,
and proxy vertices. Add shader location 4 and multiply interpolated vertex
RGBA with the base-color factor and optional texture before lit/unlit and
OPAQUE/MASK handling. Explicit scene material disables imported vertex color;
emissive and geometric-normal observations remain independent. Require five
vertex attributes and a 64-byte stride while preserving four texture roles,
nine bindings, 36 samplers, two pipelines, the 496-byte uniform, stable order,
lifecycle, revision, logical hash, and replay. Do not add wider rendered color
sets, morph colors, transforms, BLEND, occlusion/ambient/IBL, HDR,
dependencies, protocol/world changes, or release action. See
[ADR 0063](../adr/0063-bounded-core-gltf-vertex-colors.md).

### PR 64 - CF064: Bounded named stdio profiles

Outcome: a trusted local parent can choose one of three immutable launch-time
observation dimensions for either inherited-stream composition root while all
zero-argument behavior remains exactly 64x64.

Gate: accept only omission or exactly `--profile` followed by
`default-local-64x64`, `local-256x256`, or `local-480x270`, with no other
argument. Reject missing, unknown, non-Unicode, reordered, duplicate, and extra
values before stream inspection, runtime creation, adapter selection, or
service construction through one stable input-redacted allowlist diagnostic.
Map each name directly to immutable constructor dimensions shared by
`serve-stdio` and `serve-mcp-stdio`; expose no protocol field or per-request
authority.

Prove every profile fits existing renderer/runtime pixel limits, the 4 MiB
observation envelope and binary bulk bounds, and the 8 MiB MCP output limit.
For the worst current EntityId payload at 480x270, prove exact 2,203,260-byte
binary and 2,937,680-byte base64 results in unit, official-client, and
optimized real-service child tests. Re-run the zero-argument controlled
binary and both MCP-era flows. Do not add arbitrary dimensions, environment or
file configuration, protocol negotiation, dependencies, package/version/
workflow changes, or release action. See
[ADR 0064](../adr/0064-bounded-named-stdio-profiles.md).

### PR 65 - CF065: Bounded generated MikkTSpace tangents

Outcome: supported normal-textured triangle GLBs may omit source tangents
without changing the renderer ABI or explicit source-tangent behavior.

Gate: preserve complete source accessor and material/coordinate/unsupported-
attribute validation before fallback. When `TANGENT` is absent, generate
default MikkTSpace values from expanded position, normal, and `TEXCOORD_0`.
When `NORMAL` is absent, use existing flat normals and overwrite any completely
validated source tangent. Preserve exact explicit `NORMAL` plus `TANGENT`
values and diagnostics.

Use exact-pinned `bevy_mikktspace` 1.0.0 with only `std`, corrected edge
sorting, and corrected vertex welding. Before library entry, require the sum
of cubed exact welded-key multiplicities to be at most 268,435,456 and nine
times degenerate-face count times good-face count to be at most 16,777,216.
Reject checked overflow or an exceeded work guard at
`glb.decoded.generated_tangent_work`; reject a library error, absent callback,
non-finite/zero result, invalid handedness, or per-triangle sign inconsistency
at `glb.decoded.generated_tangents`. Adopt no partial asset. Preserve the exact
64-byte vertex/GPU ABI, shader/material behavior, texture accounting,
eviction/rehydration, hashing, revision, replay, and observations. Do not add
coordinates, primitive modes, topology changes, material roles, protocols,
persistence, release, or deployment. See
[ADR 0065](../adr/0065-bounded-generated-mikktspace-tangents.md).

### PR 66 - CF066: Bounded glTF texture transforms

Outcome: the four existing imported texture roles apply independent ratified
`KHR_texture_transform` affine mappings without adding coordinates, textures,
or pipelines.

Gate: recognize exact declared texture-transform markers on base-color,
metallic-roughness, normal, and emissive texture infos. Retain finite offset,
rotation, and scale under the Khronos translation-rotation-scale order with
exact defaults; accept only omitted/zero core and extension coordinate
selectors. Reject malformed, undeclared, or non-finite payloads before proxy;
keep valid nonzero coordinate overrides and wider properties under explicit
unsupported-extension policy after malformed peer validation. Reject any
non-finite expanded-coordinate affine result before immutable adoption.

Carry two precomputed padded affine rows per role and append all eight rows
after the exact prior 496-byte draw-uniform prefix for a fixed 624-byte layout.
Transform all four shader samples independently. Generated MikkTSpace tangents
use transformed normal-role coordinates and work keys; retained primary
coordinates and explicit source tangents remain exact. Preserve 64-byte
vertices, role/resource accounting, the nine-entry bind group, 36 samplers,
two pipelines, lifecycle, observations, logical state, replay, protocols,
persistence, and release authority. See
[ADR 0066](../adr/0066-bounded-gltf-texture-transforms.md).

### PR 68 - CF068: Bounded glTF mesh quantization

Outcome: bounded core normalized primary coordinates and ratified
`KHR_mesh_quantization` vertex formats decode through the existing immutable
64-byte CPU/GPU vertex ABI.

Gate: admit the exact core and extension component/normalization matrix for
`POSITION`, `NORMAL`, `TANGENT`, and `TEXCOORD_0`. Require every extension-only
selection to declare `KHR_mesh_quantization` in both the unique
`extensionsUsed` and `extensionsRequired` sets. Decode the exact Khronos
integer equations, normalize normal/tangent XYZ from f64, and retain exact
tangent handedness. Require four-byte element alignment, checked ranges, and a
source-count cap before complete-source validation.

Validate every present selected-attribute min/max against raw source extrema;
require both for quantized POSITION while intentionally preserving legacy
finite-f32 POSITION fixtures without bounds. Materialize only the existing
fixed decoded vertex. Preserve indices, colors, materials, texture transforms,
generated tangents, renderer resources and pipelines, observations, lifecycle,
logical state, and replay. Exclude node dequantization transforms, scenes,
additional coordinates, morphs, skins, animation, sparse accessors,
compression, packed GPU residency, protocol, persistence, release, and
deployment. See
[ADR 0068](../adr/0068-bounded-gltf-mesh-quantization.md).

### PR 69 - CF069: Bounded secondary glTF texture coordinates

Outcome: one optional consecutive secondary coordinate set supports exact
per-role core and ratified texture-transform selection without expanding the
renderer resource topology.

Gate: admit `TEXCOORD_1` only after `TEXCOORD_0`, with the same position count
and the exact core/required-mesh-quantization format matrix. Validate canonical
consecutive names, complete bounded sources, accessor ranges and bounds,
finiteness, counts, and limits for every declared set before wider-feature
classification. Missing, skipped, mismatched, over-limit, or non-finite data
must reject without proxy. `TEXCOORD_2` and later remain unsupported only after
complete validation.

Retain effective zero/one selectors independently for base-color, metallic-
roughness, normal, and emissive roles; extension `texCoord` overrides core
`texCoord`, and each selected set must exist. Apply each role's affine transform
to its selected set and use selected transformed normal coordinates for bounded
MikkTSpace generation. Append secondary float2 data after the exact accepted
64-byte vertex prefix for a 72-byte decoded/GPU ABI. Omission, built-ins, and
proxies use zero. Add shader location five and four selector bits to the
existing exactly represented material-flag value while preserving the
624-byte uniform, nine-entry bind group, 36 samplers, two pipelines, lifecycle,
observations, revision, logical hash, replay, protocol, persistence, dependency,
workflow, release, and deployment boundaries. See
[ADR 0069](../adr/0069-bounded-secondary-texture-coordinates.md).

### PR 71 - CF071: Bounded glTF emissive strength

Outcome: supported imported glTF materials can scale their existing surface-
only emission through the ratified `KHR_materials_emissive_strength`
extension without gaining HDR, light, or resource authority.

Gate: recognize the extension through the strict unique declaration contract.
Require an object payload; retain optional finite non-negative f32
`emissiveStrength` with an exact one default; reject malformed, undeclared,
negative, overflowed, or coexisting exact `KHR_materials_unlit` members without
proxy substitution. Validate the supported field before a well-formed wider
payload may receive unsupported/proxy classification, including unused
materials.

Multiply the existing linear emissive factor and sRGB-decoded emissive texture
RGB by strength before the existing final unit clamp. Keep zero/default,
material-free, unlit exclusion, and explicit scene-material override behavior
deterministic. Carry strength in the prior camera-position padding lane while
preserving the exact 624-byte uniform, 72-byte vertex, nine-entry bind group,
four texture roles, 36 samplers, and two pipelines. Preserve observations,
lifecycle, revision, logical hash, replay, protocol, persistence, dependency,
workflow, release, and deployment boundaries. See
[ADR 0071](../adr/0071-bounded-gltf-emissive-strength.md).

### PR 72 - CF072: Bounded glTF material IOR

Outcome: supported imported metallic-roughness materials replace the fixed
dielectric Fresnel base with one bounded ratified `KHR_materials_ior` value,
without gaining refraction, transmission, texture, or resource authority.

Gate: recognize the extension through the strict unique declaration contract.
Require an object payload and retain optional finite f32 `ior` with exact
default `1.5`. Accept only exact zero or values at least one. Reject malformed,
undeclared, negative, zero-to-one, overflowed, unlit-combined, or
`KHR_materials_pbrSpecularGlossiness`-combined members without proxy
substitution. Validate selected and unused material records and the supported
field before wider-payload classification.

Retain authored IOR and derive finite unit dielectric F0 with f64
intermediates: exact one for IOR zero and `((ior - 1) / (ior + 1))^2`
otherwise. Replace only the imported direct metallic-roughness BRDF's default
`0.04`; omission, explicit scene materials, built-ins, fallbacks, proxies, and
metallic-one response remain compatible. Append one exact `[F0,0,0,0]` row
after the preserved 624-byte prefix for a fixed 640-byte uniform. Preserve the
72-byte vertex, nine-entry bind group, four texture roles, 36 samplers, two
pipelines, emission, observations, lifecycle, revision, logical hash, replay,
protocol, persistence, dependency, workflow, release, and deployment
boundaries. See [ADR 0072](../adr/0072-bounded-gltf-material-ior.md).

### PR 73 - CF073: Bounded glTF material specular factors

Outcome: supported imported metallic-roughness materials apply ratified
numeric dielectric specular strength and color factors through the existing
direct BRDF without gaining a texture role or renderer resource.

Gate: recognize `KHR_materials_specular` through the strict unique declaration
contract. Require an object payload. Retain optional finite unit
`specularFactor` with exact default one and exactly-three finite non-negative
`specularColorFactor` channels with exact default `[1,1,1]` and no upper bound.
Reject malformed, undeclared, non-finite, negative, above-one strength, unlit-
combined, or legacy specular-glossiness-combined members without proxy. Apply
the checks to selected and unused materials before wider classification.

Fully validate optional `specularTexture` and `specularColorTexture` infos,
declared texture transforms, root texture/sampler/source/image/PNG resources,
and selected coordinates, then classify well-formed texture authority as
unsupported/proxy because the two roles remain deferred. Compute dielectric F0
as `min(CF072_IOR_F0 * color, 1) * strength`, f90 as strength, RGB Schlick for
the direct lobe, and maximum-channel dielectric Fresnel for scalar diffuse
energy. Preserve exact CF072 behavior at default factors and metallic-one
independence. Append `[color.r,color.g,color.b,strength]` after the preserved
640-byte prefix for a fixed 656-byte uniform. Preserve the 72-byte vertex,
nine-entry bind group, four texture roles, 36 samplers, two pipelines,
observations, lifecycle, revision, logical hash, replay, protocol, persistence,
dependency, workflow, release, and deployment boundaries. See
[ADR 0073](../adr/0073-bounded-gltf-material-specular-factors.md).

### PR 74 - CF074: Bounded glTF material specular textures

Outcome: supported imported metallic-roughness materials multiply ratified
dielectric specular strength by a bounded linear-alpha texture and color by a
bounded sRGB-RGB texture through two new role resources.

Gate: adopt the CF073-validated `specularTexture` and
`specularColorTexture` infos under the existing strict embedded-PNG, authored
core-sampler, coordinate-set-zero-or-one, and `KHR_texture_transform`
contracts. Ignore strength RGB and color alpha. Preserve exact numeric-factor
behavior through role-correct white fallbacks and explicit neutral textures.
Keep unlit roles visually inert and let an explicit scene material disable
both with the rest of imported material authority.

Raise strict root image, texture, and sampler bounds from four to six. Decode
each shared source once on CPU while retaining and atomically reserving zero
through six content-hash-and-role GPU resources. Preserve exact eviction and
rehydration accounting. Append strength and color affine rows after the exact
656-byte prefix for a fixed 720-byte uniform, add selector bits 10 and 11, and
grow the fixed bind group from nine to thirteen entries. Require six sampled
textures and six samplers per shader stage. Preserve the 72-byte vertex,
36-entry sampler table, two pipelines, attachments, observations, lifecycle,
revision, logical hash, replay, protocol, persistence, dependency, workflow,
release, and deployment boundaries. See
[ADR 0074](../adr/0074-bounded-gltf-material-specular-textures.md).

### PR 75 - CF075: Bounded glTF material clearcoat factors

Outcome: supported imported metallic-roughness materials may add ratified
numeric clearcoat factor and roughness as one bounded fixed direct-light layer
over the complete existing material response.

Gate: recognize `KHR_materials_clearcoat` through the strict unique declaration
contract. Require an object payload. Retain optional finite unit
`clearcoatFactor` and `clearcoatRoughnessFactor`, both with exact default zero.
Reject malformed, undeclared, non-finite, out-of-range, unlit-combined, or
legacy specular-glossiness-combined members without proxy. Fully type-check
optional `clearcoatTexture`, `clearcoatRoughnessTexture`, and
`clearcoatNormalTexture`, including normal scale, declared transforms, root
texture/sampler/source/image/PNG resources, and selected coordinates, then
classify well-formed texture authority as unsupported/proxy because all three
roles remain deferred.

Apply one fixed independent IOR `1.5` white GGX coat with the geometric normal
and view-normal Schlick weight. Attenuate the complete direct or no-light base
response and surface emission exactly once, and preserve exact prior behavior
at factor zero. Append `[factor,roughness,0,0]` after the preserved 720-byte
prefix for a fixed 736-byte uniform. Preserve the 72-byte vertex, thirteen-
entry bind group, six texture roles, 36 samplers, two pipelines, observations,
lifecycle, revision, logical hash, replay, protocol, persistence, dependency,
workflow, release, and deployment boundaries. See
[ADR 0075](../adr/0075-bounded-gltf-material-clearcoat-factors.md).

### PR 76 - CF076: Bounded glTF material clearcoat textures

Outcome: supported imported metallic-roughness materials retain and render all
three ratified clearcoat texture roles under fixed resource and tangent-space
bounds.

Gate: admit linear clearcoat red, linear roughness green, and tangent-space
coat-normal RGB after the existing strict declaration, texture-info, selected-
coordinate, transform, sampler, image, and PNG validation. Retain independent
samplers, effective coordinate sets, affine transforms, and finite coat-normal
scale. Raise root image, texture, and sampler caps from six to nine; decode a
shared source once on CPU while reserving zero through nine content-hash-and-
role GPU resources atomically. Reject a tenth resource.

Generate missing tangents from the coat-normal coordinate stream when it is the
only normal role. When both base and coat normals require generated tangents,
require identical effective coordinate set and transform or return bounded
unsupported; authored tangents permit independent selections. Append six
affine rows after the exact 736-byte prefix for a fixed 832-byte uniform, use
selector bits 12 through 14, and grow the fixed bind group from thirteen to
nineteen entries. Require nine sampled textures and nine samplers per shader
stage. Preserve the 72-byte vertex, 36-entry sampler table, two pipelines,
attachments, observations, lifecycle, revision, logical hash, replay,
protocol, persistence, dependency, workflow, release, and deployment
boundaries. See
[ADR 0076](../adr/0076-bounded-gltf-material-clearcoat-textures.md).

### PR 77 - CF077: Bounded glTF material sheen factors

Outcome: supported imported metallic-roughness materials may add ratified
numeric sheen color and roughness as one bounded colored direct-light lobe
without expanding renderer resource topology.

Gate: recognize `KHR_materials_sheen` through the strict unique declaration
contract. Require an object payload. Retain exact three-channel finite unit
`sheenColorFactor`, default `[0,0,0]`, and finite unit
`sheenRoughnessFactor`, default zero. Reject malformed, undeclared, non-finite,
out-of-range, unlit-combined, or legacy specular-glossiness-combined members
without proxy. Fully type-check optional `sheenColorTexture` and
`sheenRoughnessTexture`, declared transforms, root resources, and selected
coordinates, then classify well-formed texture authority as unsupported/proxy
because both roles remain deferred and root caps remain nine.

Evaluate the Khronos Charlie distribution and fitted visibility through the
selected base shading normal with a `1e-6` roughness floor. Cap the scalar BRDF
pointwise at `1 / PI`, scale the complete base response by
`1 - max(sheenColor)`, and add the colored lobe before existing clearcoat.
Preserve exact zero-color identity, no-light compatibility, emission, scene
overrides, and unlit behavior. Append sheen RGB plus roughness after the exact
832-byte prefix for a fixed 848-byte uniform. Preserve the 72-byte vertex,
nine texture roles, nineteen-entry bind group, 36 samplers, two pipelines,
attachments, observations, lifecycle, revision, logical hash, replay,
protocol, persistence, dependency, workflow, release, and deployment
boundaries. See
[ADR 0077](../adr/0077-bounded-gltf-material-sheen-factors.md).

### PR 78 - CF078: Bounded glTF material sheen textures

Outcome: supported imported metallic-roughness materials retain and render
both ratified sheen texture roles under fixed portable resource bounds.

Gate: admit sRGB sheen-color RGB and linear sheen-roughness alpha after the
existing strict declaration, texture-info, selected-coordinate, transform,
sampler, image, and embedded-PNG validation. Ignore color alpha and roughness
RGB. Retain independent samplers, effective coordinate sets, and affine
transforms. Raise root image, texture, and sampler caps from nine to eleven;
decode a shared source once on CPU while reserving zero through eleven
content-hash-and-role GPU resources atomically. Reject a twelfth resource.

Multiply both sampled values into the retained factors before the accepted
bounded Charlie response, use role-correct white fallbacks, and preserve exact
zero-color identity. Append four affine rows after the exact 848-byte prefix
for a fixed 912-byte uniform, use selector bits 15 and 16, and grow the fixed
bind group from nineteen to twenty-three entries. Require eleven sampled
textures and eleven samplers per shader stage. Preserve the 72-byte vertex,
36-entry sampler table, two pipelines, attachments, observations, lifecycle,
revision, logical hash, replay, protocol, persistence, dependency, workflow,
release, and deployment boundaries. See
[ADR 0078](../adr/0078-bounded-gltf-material-sheen-textures.md).

### PR 79 - CF079: Bounded glTF material anisotropy factors

Outcome: supported imported metallic-roughness materials may rotate one
ratified directional-roughness response without expanding renderer resource
topology.

Gate: recognize `KHR_materials_anisotropy` through the strict unique
declaration contract. Require an object payload. Retain finite unit
`anisotropyStrength`, default zero, and finite-radian `anisotropyRotation`,
default zero, with precomputed finite cosine/sine. Reject malformed,
undeclared, non-finite, out-of-range, unlit-combined, or legacy specular-
glossiness-combined members without proxy. Fully type-check optional
`anisotropyTexture`, declared transforms, root resources, and selected
coordinates, then classify well-formed texture authority as unsupported/proxy
because the role remains deferred and root caps remain eleven.

Require source `NORMAL` plus `TANGENT`, or the existing bounded base normal-
texture tangent-generation path. For nonzero strength, rotate that basis and
evaluate the ratified anisotropic GGX distribution and correlated visibility
for directional and point lights. Preserve an exact zero-strength branch for
the accepted isotropic response. Apply anisotropy only to the base specular
lobe, below existing sheen and clearcoat, while preserving diffuse,
IOR/specular, emission, no-light, scene override, unlit, and observation
behavior. Append strength plus rotation cosine/sine after the exact 912-byte
prefix for a fixed 928-byte uniform. Preserve the 72-byte vertex, eleven
texture roles, twenty-three-entry bind group, 36 samplers, two pipelines,
attachments, lifecycle, revision, logical hash, replay, protocol, persistence,
dependency, workflow, release, and deployment boundaries. See
[ADR 0079](../adr/0079-bounded-gltf-material-anisotropy-factors.md).

### PR 80 - CF080: Bounded glTF material anisotropy texture

Outcome: supported imported metallic-roughness materials retain and render the
ratified linear anisotropy texture through one fixed portable role.

Gate: admit linear red/green direction and blue strength only after the
existing strict declaration, texture-info, selected-coordinate, transform,
sampler, image, embedded-PNG, and tangent-space validation. Ignore alpha. Map
red/green to `[-1,1]`, normalize before composing the retained rotation, and
multiply numeric strength by blue. A degenerate mapped direction disables
anisotropy for that fragment. Raise root image, texture, and sampler caps from
eleven to twelve, preserve shared CPU-image accounting, reserve zero through
twelve role-keyed GPU resources atomically, and reject a thirteenth.

Append two affine rows after the exact 928-byte prefix for a fixed 960-byte
uniform, use selector bit 17, and grow the fixed bind group from twenty-three
to twenty-five entries. Require twelve sampled textures and twelve samplers per
shader stage. Preserve the 72-byte vertex, 36-entry sampler table, two
pipelines, attachments, observations, lifecycle, revision, logical hash,
replay, protocol, persistence, dependency, workflow, release, and deployment
boundaries. See
[ADR 0080](../adr/0080-bounded-gltf-material-anisotropy-texture.md).

### PR 81 - CF081: Create-new rendered observation examples

Outcome: one offline CLI command turns the existing headless reference frame
into human-viewable color, depth, world-space-normal, and stable-identity PNG
examples with a versioned causal manifest.

Gate: `render-example <new-directory>` checks an absent target and existing
parent before adapter selection, renders the fixed 64 by 64 reference scene
once, prepares every output in memory, and writes exactly `color.png`,
`depth.png`, `normals.png`, `identity.png`, and newline-terminated
`manifest.json` through create-new paths. Color preserves linear RGBA8 source
values and a linear gamma marker. Depth maps near to white and far to black.
Normals map world XYZ to RGB with transparent background. Identity uses a
deterministic bright display palette, while the manifest retains exact stable
IDs plus adapter and frame/revision/camera/extraction causality.

Existing files, directories, and symbolic links reject without overwrite.
Errors do not echo paths. The files are local diagnostic derivatives, not new
observation, protocol, conformance, screenshot-baseline, or release formats.
Do not add external assets, checked-in generated images, renderer semantics,
scene/material features, networking, upload, deployment, release, or
publication. See
[ADR 0081](../adr/0081-create-new-rendered-observation-examples.md) and the
[rendered example guide](../getting-started/rendered-observation-example.md).

### PR 82 - CF082: Create-new canonical-scenario graphics bundle

Outcome: the existing canonical room, updated table, point light, and camera
workflow produces human-viewable color, depth, world-normal, and stable-
identity PNG diagnostics linked to the exact final scene and replay evidence.

Gate: `render-scenario <new-directory>` checks one absent target and its
existing parent before adapter selection, creates a fresh fixed 64 by 64 local
service, and runs the unchanged canonical scenario through revision two. It
then submits four sequential low-quality observation requests for the same
final revision and camera, validates their payload shapes and strictly
increasing frame IDs, prepares all encoded output in memory, and create-new
writes exactly `color.png`, `depth.png`, `normals.png`, `identity.png`, and a
newline-terminated schema-version-one `manifest.json`.

The manifest retains canonical room/table/light/camera identities, matching
live and replayed logical hashes, adapter summary, identity palette, and exact
observation/frame/revision/camera causality per file. It must not imply that
the independently requested passes share one frame. Preserve CF081's
visualization, path-redaction, create-new, incomplete-write, and cooperative
filesystem rules. Keep `render-example` byte-compatible. Do not add a new
engine, renderer, observation, protocol, asset, persistence, dependency, CI,
release, or deployment contract; caller scenes, external assets, configurable
dimensions, publication, and screenshot conformance remain outside this
slice. See
[ADR 0082](../adr/0082-create-new-canonical-scenario-render-bundle.md) and the
[canonical scenario guide](../getting-started/canonical-scenario.md#inspect-the-rendered-graphics).

### PR 83 - CF083: Bounded MCP observation image content

Outcome: an MCP caller can opt into a directly viewable diagnostic PNG for an
exact-revision color, depth, normal, or entity-ID observation while retaining
the existing canonical observation resource as the authoritative result.

Gate: extend only `cogniform.observe_scene` with optional
`presentation: "png"`. Omission preserves the exact prior content and
structured result. A successful opt-in call returns text, one base64 MCP
`ImageContent` with media type `image/png`, and the existing resource link;
structured output adds `{mime_type, size, diagnostic_only}`. Reject
visibility-plus-PNG as `invalid_observation` before lazy service creation.

Move the already-proven CF081/CF082 transformations into one pure observation-
owned encoder, preserve both CLI commands byte-for-byte, bound a complete PNG
to 1,048,576 bytes with fallible allocation, and prove the 480 by 270 profile.
Prepare the canonical `COGOBS01` resource first, then the optional derivative,
and replace the retained resource only after the complete tool result is
available. Preserve both accepted MCP eras, exact four-tool order,
cancellation, one latest resource, transport bounds, renderer behavior,
filesystem behavior, and every authority boundary. See
[ADR 0083](../adr/0083-bounded-mcp-observation-image-content.md).

## 3. Dependency graph

```text
CF000 -> CF001 -> CF002 -> CF003 -> CF004
  -> CF005 -> CF006 -> CF007 -> CF008 -> CF009 -> CF011 -> CF012 -> CF013
  -> CF014 -> CF015 -> CF016 -> CF017 -> CF018 -> CF019 -> CF020 -> CF021
  -> CF022 -> CF023 -> CF024 -> CF025 -> CF026 -> CF027 -> CF028 -> CF029
  -> CF030 -> CF031 -> CF032 -> CF033 -> CF034 -> CF035 -> CF036 -> CF037
  -> CF038 -> CF039 -> CF040 -> CF041 -> CF042 -> CF043 -> CF044 -> CF045
  -> CF046 -> CF047 -> CF048 -> CF049 -> CF050 -> CF051 -> CF052 -> CF053
  -> CF054 -> CF055 -> CF056 -> CF057 -> CF058 -> CF059 -> CF060 -> CF061
  -> CF062 -> CF063 -> CF064 -> CF065 -> CF066 -> CF068 -> CF069 -> CF071
  -> CF072 -> CF073 -> CF074 -> CF075 -> CF076 -> CF077 -> CF078 -> CF079
  -> CF080 -> CF081 -> CF082 -> CF083
```

The default is linear merge order so every PR starts from an unambiguous reviewed base. A future maintainer may explicitly approve stacked work, but task dependencies remain the authoritative merge gates. Later work depends on proven semantics rather than only crate existence.

The numbered PR labels above identify product-delivery slices, not guaranteed
GitHub pull-request numbers. Bounded repository, security, or governance work
may interleave without changing the product dependency order.

The tracked roadmap, ADRs, code, tests, and pull-request record are the public
project history.

## 4. CI policy

### 4.1 Default pull-request check

One `ubuntu-latest` job always checks out the repository, runs the disposable
public-tree and source-candidate safeguards, and classifies changed paths using
Git metadata. For Rust-affecting changes it then runs:

1. install the pinned Rust toolchain;
2. `cargo fmt --all --check`;
3. `cargo clippy --workspace --all-targets --all-features -- -D warnings`;
4. `cargo test --workspace --all-features --locked`;
5. `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked`.

Documentation-only changes skip the Rust toolchain and Cargo steps while retaining the same required job result. Changes to Rust sources, tests, shaders, manifests, the lockfile, toolchain/lint policy, or workflows are Rust-affecting. The classifier is a checked-in shell step rather than another third-party action.

Policy details:

- `concurrency` cancels superseded work on the same PR/branch.
- `timeout-minutes` starts at 15 and is changed only with evidence.
- permissions are read-only unless a narrowly scoped workflow needs more.
- routine PR runs upload no logs, binaries, screenshots, or benchmark artifacts.
- no secrets, network tests, provider calls, containers, deployment, or release actions.
- dependency caching is introduced only if build timings justify its storage and supply-chain surface.

### 4.2 Risk-triggered checks

| Check | Trigger | Cost control |
|---|---|---|
| Dependency/license review | Changes to manifests, lockfile, or policy; manual dispatch | No unrelated daily matrix; Dependabot alerts stay platform-native |
| Windows/macOS compile | Manual dispatch and release-candidate gate; later on platform-sensitive paths if support demands it | Never multiply every PR by default |
| GPU conformance | Explicit self-hosted runner and relevant renderer changes/manual dispatch | No paid GitHub larger GPU runner |
| Fuzzing | Changed parser/validator corpus plus bounded manual/scheduled campaigns after those surfaces exist | Fixed time budget, corpus retained deliberately |
| Benchmarks | Manual or release candidate on controlled hardware | Never block ordinary PRs on noisy shared runners |
| Packaging/release | Tags or explicit workflow dispatch after approval | No automatic public release |

GitHub states that standard hosted runners are free for public repositories, while larger runners are billed even for public repositories and artifact/cache storage has separate usage. The policy minimizes resource waste and future private-repository exposure rather than treating free minutes as unlimited engineering budget.

## 5. Validation growth

Validation expands with capability:

- CF000-CF001: compile, lint, docs, contract/unit fixtures.
- CF002-CF003: property tests, invariant tests, deterministic replay fixtures.
- CF004-CF005: headless integration, shader/layout validation, exact ID and tolerant numeric probes.
- CF006-CF007: overload, fuzzable decoders, asset/security corpus, deterministic compiler/procedure fixtures.
- CF008-CF009: unattended end-to-end scenario, controlled performance measurements, fault injection, compatibility and packaging evidence.
- CF011: additive observation contracts, normal decode boundaries, controlled
  winding/tolerance probes, and regression coverage for pooled readback and
  causality.
- CF012: complete-stream rejection, restored idempotency/query/replay
  continuation, empty transient queues, and controlled renderer frame
  continuity.
- CF013: deterministic recovery-envelope round trip, every-byte corruption
  rejection, typed header/version/bound/length/frame/integrity failures, and
  controlled decode-before-restore continuation.
- CF014: deterministic exact-revision prefixes, typed future-revision
  rejection, source immutability, current-frame-frontier preservation, and
  controlled historical query/observe/append continuation.
- CF015: exact-hash service admission, explicit single-item import/upload,
  stable-identity GLB observation, empty recovered asset state, typed missing
  residency, and revision/hash/replay-preserving rehydration.
- CF016: pre-allocation procedure/text-budget rejection, deterministic
  stable-ID output, ordinary queue/delivery/idempotency behavior, exact logical
  query, replay/hash equality, and restored world-idempotent resubmission.
- CF017: quiescence rejection without mutation, fresh-before-swap revert,
  explicit cache/asset clearing, exact prefix/query/hash/renderer restoration,
  source-frame continuity, retained idempotency, and removed-tail continuation.
- CF018: encode-before-I/O, create-new immutability, injected write/sync cleanup,
  path-redacted failures, regular-file and allocation bounds, corruption and
  growth rejection, and controlled persisted restoration continuation.
- CF019: pre-I/O source-size and exact-hash rejection, create-new immutability,
  shared write/sync cleanup, bounded regular-file load, growth/substitution
  rejection, and controlled separate recovery/asset restore and rehydration.
- CF020: strict optional-normal accessor/count/value/range validation,
  deterministic normalization and flat fallback, exact 24-byte CPU/GPU vertex
  accounting, interleaved upload checks, and controlled winding,
  inverse-transpose, interpolation, and observation probes.
- CF021: exact fixed plane layout/winding, shape and fallback selection,
  all-axis model scaling, retained sphere rejection, and controlled color,
  depth, identity, background, and world-space-normal probes.
- CF022: exact fixed sphere topology/bytes/radius/winding, radial normals,
  direct and fallback selection, resident-asset precedence, all-axis bounding
  diameters, and controlled color, curved-depth, identity, background, and
  smooth world-space-normal probes.
- CF023: stable directional ordering, normalized positive-Z direction,
  inactive-definition accounting, fixed capacity and uniform layout, typed
  rejection, exact unlit compatibility, and controlled front/back diffuse
  evidence.
- CF024: stable point ordering and translation, inactive-definition accounting,
  independent fixed capacity, finite GPU conversion, exact appended uniform,
  zero-distance safety, and controlled near/far/back-facing diffuse evidence.
- CF025: exact cuboid topology/layout/extents, two triangles per face,
  non-degeneracy, outward axis-aligned winding/normals, controlled reference
  near-face orientation, and positive canonical exterior Point-light response.
- CF026: finite camera/material preparation, exact 480-byte uniform layout,
  bounded direct-response vectors, exact unlit compatibility, and controlled
  dielectric/metallic/roughness evidence.
- CF027: imported numeric material retention/default/range/proxy behavior,
  immutable residency and scene override precedence, plus controlled unlit and
  direct-light evidence.
- CF028: exact/indexed primary-coordinate retention including out-of-unit
  values, full-source finite/count/range validation, typed unsupported
  encodings, exact 32-byte CPU/GPU and zero-default built-in/proxy layouts, and
  controlled whole-frame visual equivalence.
- CF029: strict embedded PNG/reference validation, bounded RGB/RGBA decode and
  expansion, independent CPU/GPU texture accounting, unique explicit upload,
  fixed repeat/linear sRGB sampling and white fallback, factor/override
  semantics, plus controlled orientation, direct-light, and exact-hash
  rehydration evidence.
- CF030: queued/ready/proxy/rejected CPU-record eviction, exact pending and
  resident mesh/texture release accounting, unrelated FIFO preservation,
  idempotent absence, submitted-frame GPU lifetime, fallback/unavailable
  behavior, and logically neutral exact-hash rehydration.
- CF031: exact monotonic command/import/upload/observation ages under injected
  time, duplicate and supersession semantics, rejection/drop neutrality,
  processing/eviction/delivery cleanup, saturation, empty status, and
  controlled service lifecycle regressions.
- CF032: valid empty/nonempty aggregate recovery inspection; exact reuse of
  complete replay/world/frame preflight; storage corruption, truncation,
  extension, growth, oversize, and non-file rejection; semantic replay/frame
  rejection; exact CLI argument/help behavior; path/payload redaction; file
  immutability; and ordinary CPU-only CI evidence without adapter selection.
- CF033: exact compact schema-version-one recovery JSON, fixed field order and
  JSON types, lowercase hashes, unchanged human bytes, reserved filename
  escape, pre-output semantic validation, empty failure stdout, redaction, and
  no new package/version/vendor or GPU boundary.
- CF034: exact compact schema-version-one controlled-measurement JSON, fixed
  top-level and distribution field order/types, integer nanoseconds, monotonic
  distributions, explicit informational-only semantics, unchanged human
  structure and debug warning, exact argument rejection, empty failure stdout,
  and no manifest, lockfile, baseline, package, or GPU boundary.
- CF035: exact compact schema-version-one canonical-scenario JSON, fixed
  top-level/nested field order and types, lowercase identity/hash/color
  encoding, matching live/replayed proof, causal frame ordering, unchanged
  19-line human bytes, pre-GPU argument rejection, complete-before-output
  behavior, and controlled human/JSON GPU regression without a new engine,
  protocol, dependency, profile, tolerance, or supported-adapter boundary.
- CF036: exact hash/path arity and lowercase hash parsing before file work;
  valid immutable aggregate output; option-like OS-native path; mismatch and
  non-file empty-stdout path/payload redaction; unchanged source bytes; reuse
  of existing bounded storage checks; and structural CPU-only execution with
  no decode, service, network, upload, GPU, external dependency, or release
  boundary.
- CF037: exact compact schema-version-one asset-source inspection JSON, fixed
  field order/types and LF framing, lowercase hash, unchanged human bytes,
  positional `--json` filename behavior, complete verification and in-memory
  serialization before stdout, empty failure stdout, redaction, and no new
  package, lockfile, core schema, or GPU boundary.
- CF038: exact all-kind round trips and byte fixtures, fixed big-endian header
  and value layouts, engine re-export compatibility, metadata substitution,
  every-prefix truncation, trailing input, every-byte corruption, invalid
  canonical float/presence/identity/order/count cases, and independent runtime,
  visibility-entry, and complete-envelope limits without GPU or transport I/O.
- CF039: byte-stable fixed header and kind tags; exact control and complete
  observation round trips; header-first independent limit and overflow
  rejection without body reads; clean EOF versus header/control/bulk
  truncation; short/interrupted reads and writes; back-to-back framing;
  trailing borrowed input; every-byte corruption, metadata substitution,
  noncanonical metadata, invalid nested payload, writer prevalidation, stable
  I/O categories, and debug/error redaction without endpoint or GPU work.
- CF040: one exact LF-terminated schema-v1 fixture and CF039 control-frame round
  trip for every client/server variant; outer-only correlation; direction, version, unknown-field,
  noncanonical, nesting, substitution, truncation, trailing, nested-value,
  advertised/effective-limit, receipt-role, and observation-frame rejection;
  exact-revision observation admission ahead of capacity and renderer work;
  and source-compatible engine re-export without endpoint, executor, or GPU
  output changes.
- CF041: field-wise hello limits, exact patch and observation correlation
  lifecycle, deterministic bounded advancement, pending-at-most-once behavior,
  quiescent close, over-limit completion replacement, stable redacted failures,
  and controlled service composition without endpoint authority.
- CF042: exact pre-adapter argument/terminal/first-frame behavior, immediate
  clean EOF, half-duplex no-read-while-live scheduling, negotiated frame
  limits, partial/interrupted write and flush faults, bounded positive-cadence
  polling with a fixed deadline, fatal service/executor handling, and one
  controlled ignored child-process exchange.
- CF043: exact compiled/unresolved schema-version-one LF fixtures; canonical
  round trips; byte, nesting, logical, text, decision, unresolved, and nested
  patch bounds; version/unknown/code-field/order/duplicate/outcome/revision/
  substitution/truncation/trailing rejection; compiler re-export compatibility;
  and unchanged normalized patch behavior without session or I/O work.
- CF044: unchanged exact version-one fixtures; exact version-two hello,
  imagination, completion, and replay fixtures; field-wise compilation-limit
  negotiation; mixed-version and malformed-role rejection; every imagination
  admission outcome; compiled/unresolved completion; mixed-command
  supersession; service-error release; exact replay without duplicate
  processing or mutation; and one controlled ignored version-two child-process
  exchange.
- CF045: exact MCP `2025-11-25` initialization and newer-version rejection;
  deterministic query/imagination tool order, schemas, and annotations;
  incremental input and encode-before-output byte/nesting bounds with equality
  cases; malformed/truncated/redacted failure behavior; lazy invalid-argument
  handling; ordinary initialize/list/EOF stdout purity; and controlled ignored
  adapter-backed library and CLI exchanges covering exact query, compiled
  application, and retained replay without a second revision.
- CF046: exact three-tool discovery and deterministic top-level patch
  schema/annotations with authoritative typed core validation; malformed,
  invalid, and over-limit rejection before lazy service creation; complete
  transaction/key/base/operation/status receipt roles; queued/replayed/busy and
  invalid-service-output mapping; controlled direct camera patch application,
  exact replay, conflicting-key and stale-base rejection, compatible query and
  imagination continuation, stdout purity, and clean EOF.
- CF047: exact four-tool discovery and resources capability without optional
  subscription/list-change support; authoritative request validation before
  lazy service creation; fixed positive polling and deadline behavior; exact
  completion metadata, dimension, revision, and staleness roles; canonical
  `COGOBS01` base64 readback under the 4 MiB payload and 8 MiB output bounds;
  one-request-through-flush backpressure; zero-or-one listing, exact-URI reads, atomic replacement, failure
  preservation, and controlled production-service plus CLI child evidence.
- CF048: exact-pinned official SDK 3.1.2 builds from the regenerated offline
  vendor graph; the handler advertises only `2025-11-25`; raw requests prove
  `server/discover`, Tasks, and per-request `2026-07-28` reject; 2025
  initialize/list/call/resource results omit extensions, execution metadata,
  and `resultType`; every CF045-CF047 bound, stable outcome, backpressure path,
  and controlled production/CLI flow remains compatible.
- CF049: exact 508-byte initialization guidance covers the fresh-revision,
  exact-revision, mutation-choice, retry, camera/resource, serialization, and
  loss-of-trust workflow; every tool advertises closed mutually exclusive
  success/error output schemas, with query and imagination now pinning their
  complete stable error vocabularies; official-client and raw CLI tests assert
  exact discovery bytes and representative errors without service startup,
  while existing controlled production-service evidence covers successful
  query and imagination execution.
- CF054: exact byte-compatible 2025 initialization and exact self-contained
  2026 discovery/direct requests; connection-era pinning; required modern
  protocol/capability metadata on every request; complete result, server-
  identity, and zero-lifetime private-cache roles; invalid direction,
  missing/malformed/unsupported/mixed-era and unsupported-method rejection
  before semantic dispatch; extension-declaration neutrality; unchanged
  four-tool/resource/cancellation/bounds authority; and official-client,
  raw-wire, ordinary CLI, plus controlled legacy/modern production evidence.
- CF055: strict complete-source tangent shape/count/value/handedness and
  normal-texture role validation; exact 48-byte prefix-compatible vertex ABI;
  shared/distinct image CPU accounting; atomic content-hash-and-role GPU
  reservation, upload, eviction, and rehydration semantics; linear normal
  sampling with finite scale and transform-safe TBN; unchanged unlit, depth,
  identity, background, and geometric-normal observations; and controlled
  direct-light perturbation evidence.
- CF056: strict metallic-roughness texture index/coordinate/image validation;
  shared/distinct three-role CPU accounting; atomic three-role GPU reservation,
  upload, eviction, and rehydration; linear green-roughness and blue-metallic
  factor multiplication; explicit scene-material precedence; unchanged unlit,
  depth, identity, background, geometric-normal, logical, and replay outputs;
  and controlled directional/point direct-light evidence.
- CF057: exact core emissive-factor default/length/type/range validation;
  unchanged asset accounting; prefix-compatible 496-byte uniform layout;
  scene-material suppression; bounded unlit/directional/point surface
  addition with alpha and non-color preservation; and unchanged revision,
  logical hash, and idempotent replay.
- CF058: strict emissive-texture index/coordinate/image validation; exact
  shared/distinct four-role CPU and role-keyed GPU accounting; atomic
  reservation, upload, eviction, and rehydration; sRGB RGB-factor
  multiplication with ignored alpha and white/zero neutrality; scene-material
  suppression; unchanged non-color observations, revision, logical hash, and
  replay; and controlled unlit/directional/point evidence.
- CF059: strict alpha-mode/cutoff defaults, type, range, and proxy-precedence
  validation; unchanged asset and 496-byte uniform accounting; factor-only,
  texture-only, and multiplied MASK coverage; exact cutoff equality and full
  discard above one; OPAQUE alpha-one correction; explicit scene-material
  precedence; unchanged lifecycle, revision, logical hash, and replay; and
  controlled color/depth/identity/normal evidence.
- CF060: strict selected/unused `doubleSided` default, type, and malformed-peer
  validation; unchanged asset and exact 496-byte uniform accounting; exactly
  two fixed shared-layout pipelines with stable per-draw selection; omitted/
  false back-face culling; true back-face geometric and shaded normal reversal;
  normal-map, MASK, explicit scene-material, built-in, and authored fallback
  composition; unchanged lifecycle, revision, logical hash, replay, identity,
  visibility, and all four attachment contracts.
- CF061: strict extension declaration uniqueness/subset/actual-use and exact
  empty unlit-marker validation; selected/unused typed shading retention;
  malformed-peer precedence over wider-extension proxy classification; exact
  sampled base color across no, directional, point, and combined lights;
  visually inert but lifecycle-accounted normal, metallic-roughness, and
  emissive roles; scene-material, OPAQUE/MASK, single/double-sided, observation,
  lifecycle, revision, logical hash, and replay compatibility; unchanged
  48-byte vertices, 496-byte uniforms, four texture roles, and two pipelines.
- CF062: strict zero-to-four selected/unused sampler records and texture
  indices; exact source/default filtering and wrapping metadata; all 36
  effective descriptors; nine independent wrap-axis combinations;
  nearest/linear magnification and one-mip minification families; four
  independently sampled roles including one shared source image; fixed
  initialization-owned 36-sampler table and 9-entry bind group; unchanged
  texture accounting, alpha/unlit/face/override outputs, lifecycle, revision,
  logical hash, replay, 48-byte vertices, 496-byte uniforms, and two pipelines.
- CF063: strict optional primary vertex colors across f32 and normalized
  unsigned-byte/unsigned-short VEC3/VEC4 inputs; finite clamping, VEC3 alpha,
  indexed expansion, malformed/wider-set precedence, and exact 64-byte
  decoded/GPU accounting; interpolated factor/texture multiplication before
  lit/unlit and OPAQUE/MASK handling; scene-material white override; unchanged
  emission, non-color observations, four-role lifecycle, sampler/pipeline/
  uniform counts, revision, logical hash, and replay.
- CF064: exact omission-or-one-name CLI grammar shared by both stdio roots;
  immutable 64x64, 256x256, and 480x270 mappings; rejection before stream,
  runtime, adapter, or service effects; cross-layer payload/output bound proof;
  exact wide EntityId binary, base64, metadata, and official-client resource
  readback; unchanged zero-argument binary and dual-era MCP controlled flows.
- CF065: exact explicit-tangent compatibility and malformed-source precedence;
  indexed/non-indexed generated tangents; flat-normal overwrite; mirrored UV
  seams and neighboring/isolated degenerates; exact cubic-key and degenerate-
  search boundaries including all-unique and signed-zero adversarial input;
  maximum expanded-
  corner acceptance and overlapping pre-library rejection; exact one-package
  dependency/vendor/license/feature audit; equal controlled Vulkan output for
  explicit and generated bases; unchanged 64-byte ABI, material/shader,
  lifecycle, observation, revision, logical hash, and replay behavior.
- CF066: strict exact `KHR_texture_transform` declarations and four-role
  payload/default retention; malformed/undeclared/non-finite rejection before
  wider extension proxy classification; finite affine-result validation;
  independent base-color, metallic-roughness, normal, and emissive sampling;
  transformed normal-coordinate MikkTSpace generation with exact source UV and
  explicit-tangent retention; exact 496-byte uniform prefix in a fixed
  624-byte layout; unchanged vertex, texture, sampler, bind-group, pipeline,
  lifecycle, observation, revision, logical hash, and replay behavior.
- CF068: exact core and required `KHR_mesh_quantization` attribute matrices;
  declaration, alignment, raw-bound, complete-source, and count validation;
  deterministic integer expansion through the existing f32 ABI; unchanged
  renderer, lifecycle, observation, revision, logical hash, and replay paths.
- CF069: canonical consecutive secondary-coordinate admission with the full
  core/quantized format matrix; strict malformed/wider-set precedence; exact
  core and extension override selectors for four independently transformed
  roles; selected transformed normal coordinates for MikkTSpace; an appended
  72-byte vertex ABI and sixth attribute; four selector bits in the unchanged
  624-byte uniform; zero built-in/proxy/omission fallback; unchanged bind group,
  sampler table, pipeline count, lifecycle, observation, revision, logical
  hash, replay, and exact-hash rehydration behavior.
- CF071: strict ratified emissive-strength declaration, finite non-negative
  default/override retention, malformed/unlit/wider-payload precedence,
  factor/texture multiplication before the existing unit clamp, exact scene-
  material suppression, reuse of the camera-position padding lane in the
  unchanged 624-byte uniform, and unchanged resource, lifecycle, observation,
  revision, logical-hash, replay, and rehydration behavior.
- CF072: strict ratified IOR declaration, exact zero-or-at-least-one domain,
  default/authored retention, f64-derived finite unit F0, malformed/unlit/
  specular-glossiness/wider-payload precedence, and selected/unused-material
  validation; imported direct dielectric response under directional and point
  lights; metallic-one and scene-override compatibility; normal-map and
  emissive-strength composition; exact 624-byte prefix and appended optical
  row in a 640-byte uniform; unchanged vertex, texture, sampler, bind-group,
  pipeline, lifecycle, observation, revision, logical-hash, replay, and
  rehydration behavior.
- CF073: strict ratified specular declaration, exact default/unit strength and
  exact three-channel finite non-negative unbounded color, malformed/unused/
  coexistence/wider-payload precedence, complete deferred texture-info/root-
  resource/selected-coordinate validation before proxy classification,
  IOR/color/strength clamp order, f90, RGB Schlick, scalar maximum-channel
  dielectric energy, zero-strength diffuse, default identity, and metallic-one
  independence; exact 640-byte prefix plus appended factor row in a 656-byte
  uniform; directional, point, combined-light, scene-override, emission, and
  observation evidence; unchanged vertex, texture, sampler, bind-group,
  pipeline, lifecycle, revision, logical-hash, replay, and rehydration behavior.
- CF074: strict admission of the two deferred ratified specular texture roles;
  linear strength alpha and sRGB color RGB multiplication with unused channels
  ignored; independent sampler, coordinate selector, and affine-transform
  retention; exact four-to-six root collection and role-accounting growth;
  shared/distinct CPU decode accounting; atomic six-role GPU reservation,
  eviction, and rehydration; exact 656-byte uniform prefix plus four appended
  rows in a 720-byte layout; thirteen fixed bindings with explicit six-texture
  and six-sampler adapter preflight; neutral fallback, directional/point,
  scene-override, patterned selector/transform/sampler, and unchanged non-color
  Vulkan evidence; unchanged vertex, sampler table, pipeline, logical,
  protocol, persistence, dependency, workflow, release, and deployment
  boundaries.
- CF075: strict ratified clearcoat declaration, exact zero-default finite unit
  factor/roughness retention, malformed/unused/coexistence/wider-payload
  precedence, and complete validation of all three deferred texture infos and
  root resources before proxy classification; fixed IOR `1.5`, white GGX,
  geometric-normal, view-Schlick layering over the complete direct response;
  exact no-light and emission attenuation; exact factor-zero identity; exact
  720-byte prefix plus one appended row in a 736-byte uniform; controlled
  directional, point, combined-light, base-normal, IOR/specular, scene-
  override, emission, and unchanged non-color evidence; unchanged vertex,
  texture-role, binding, sampler, pipeline, lifecycle, logical, protocol,
  persistence, dependency, workflow, release, and deployment boundaries.
- CF076: strict admission of the three ratified clearcoat texture roles;
  linear intensity red and roughness green multiplication with unused channels
  ignored; independent tangent-space coat normal and finite scale; independent
  sampler, coordinate selector, and affine-transform retention; exact six-to-
  nine root collection and role-accounting growth; shared/distinct CPU decode
  accounting; atomic nine-role GPU reservation, eviction, and rehydration;
  bounded generated-tangent coordinate agreement; exact 736-byte uniform
  prefix plus six appended rows in an 832-byte layout; nineteen fixed bindings
  with explicit nine-texture and nine-sampler preflight; neutral fallback,
  directional/point, zero-factor, channel, factor-equivalence, independent-
  normal, scale, and unchanged non-color Vulkan evidence; unchanged vertex,
  sampler table, pipeline, logical, protocol, persistence, dependency,
  workflow, release, and deployment boundaries.
- CF077: strict ratified sheen declaration, exact zero-default finite unit RGB
  and roughness retention, malformed/unused/coexistence/wider-payload
  precedence, and complete validation of both deferred texture infos and root
  resources before proxy classification; selected-base-normal Charlie
  distribution and fitted visibility with a `1e-6` floor, explicit pointwise
  `1 / PI` cap, maximum-channel base attenuation, analytic and midpoint-grid
  no-gain evidence, exact zero-color identity, and clearcoat-above-sheen
  composition; exact 832-byte prefix plus one appended row in an 848-byte
  uniform; directional, point, combined-light, scene-override, no-light,
  emission, and unchanged non-color Vulkan evidence; unchanged vertex,
  texture-role, binding, sampler, pipeline, lifecycle, logical, protocol,
  persistence, dependency, workflow, release, and deployment boundaries.
- CF078: strict admission of the two ratified sheen texture roles; sRGB color
  RGB and linear roughness alpha multiplication with unused channels ignored;
  independent sampler, coordinate selector, and affine-transform retention;
  exact nine-to-eleven root collection and role-accounting growth; shared CPU
  image accounting; atomic eleven-role GPU reservation, eviction, and
  rehydration; exact 848-byte uniform prefix plus four appended rows in a
  912-byte layout; twenty-three fixed bindings with explicit eleven-texture
  and eleven-sampler adapter preflight; neutral fallback, directional/point,
  factor-equivalence, scene-override, patterned selector/transform/sampler,
  and unchanged non-color Vulkan evidence; unchanged vertex, sampler table,
  pipeline, logical, protocol, persistence, dependency, workflow, release,
  and deployment boundaries.
- CF079: strict ratified anisotropy declaration, exact zero-default finite unit
  strength and finite rotation retention, malformed/unused/coexistence/wider-
  payload precedence, and complete validation of the deferred texture info and
  root resources before proxy classification; explicit source or bounded
  base-normal-generated tangent-space requirement; ratified nonzero
  anisotropic GGX distribution and correlated visibility with rotation and an
  exact accepted zero-strength branch; exact 912-byte prefix plus one appended
  row in a 928-byte uniform; directional, point, roughness, rotation,
  handedness, combined-layer, scene-override, no-light, and unchanged non-
  color Vulkan evidence; unchanged vertex, texture-role, binding, sampler,
  pipeline, lifecycle, logical, protocol, persistence, dependency, workflow,
  release, and deployment boundaries.
- CF080: strict admission of the deferred linear anisotropy texture; normalized
  red/green direction, blue strength multiplication, ignored alpha, and
  degenerate-direction zero behavior; independent sampler, coordinate selector,
  and affine-transform retention; exact eleven-to-twelve root collection and
  role-accounting growth; shared CPU-image accounting; atomic twelve-role GPU
  reservation, eviction, and rehydration; exact 928-byte uniform prefix plus
  two appended rows in a 960-byte layout; selector bit 17; twenty-five fixed
  bindings with explicit twelve-texture and twelve-sampler adapter preflight;
  directional/point, scene-override, no-light, and unchanged non-color Vulkan
  evidence; unchanged vertex, sampler table, pipeline, logical, protocol,
  persistence, dependency, workflow, release, and deployment boundaries.
- CF081: exact argument, absent-target, parent-directory, path-redaction, and
  create-new preservation behavior; pure near/far, signed-normal, transparent-
  background, deterministic-palette, valid eight-bit PNG and effective-gamma
  tests; exact schema-version-one manifest fields and same-frame causality; and
  controlled optimized Vulkan creation and decode of all four 64 by 64
  examples with repeat-invocation overwrite rejection.
- CF082: exact argument and pre-GPU target rejection; unchanged canonical
  scenario proof; four same-revision/camera payloads with unique increasing
  frame identities; exact schema-version-one scene, replay, file-causality,
  adapter, and palette roles; valid diagnostic PNGs including the known table
  center color; complete-before-output encoding; create-new preservation and
  repeat rejection; and unchanged engine, renderer, observation, protocol,
  asset, dependency, CI, persistence, release, and deployment boundaries.
- CF083: shared pure diagnostic transformations with byte-identical CLI
  artifacts; exact omission compatibility; four opt-in image kinds across both
  MCP eras; visibility rejection before service creation; a 1 MiB PNG bound
  including the 480 by 270 profile; canonical-resource authority and atomic
  replacement; presentation-failure preservation; and unchanged tool order,
  cancellation, renderer, filesystem, persistence, release, and deployment
  boundaries.

No performance threshold becomes a merge gate until reference hardware, fixture, sampling method, and baseline are versioned.

### PR 86 - CF085: Bounded glTF scene-import identity contract

Outcome: the first post-MVP scene-graph family has one accepted authority,
identity, bounds, lifecycle, and delivery contract before executable behavior
changes.

Gate: the decision must preserve world-owned stable identity, ordinary atomic
patch admission, canonical hash and replay, content-addressed asset lifecycle,
explicit upload, and current positive-transform semantics. Current runtime
support must remain truthfully unsupported until its staged code slices land.

Accepted contract: retain an immutable bounded selected-scene blueprint in the
asset domain, compile one explicit instance purely into ordinary stable world
entities, and apply only through the existing gateway. Require a selected
default scene, validate the complete strict-tree structure, admit positive TRS
and existing one-primitive meshes only, derive node identities from exact
content plus caller instance identity, emit all creates before stable-ordered
reparents, and keep eviction/rehydration independent of logical world state.
Renderer-owned traversal, opaque asset-scene components, matrix decomposition,
signed or zero scale, cameras, skins, animation, node metadata, extensions,
and implicit mutation remain outside the first subset. See
[ADR 0084](../adr/0084-bounded-gltf-scene-import-identity.md).

F01 now proceeds through three independently reviewable implementation slices:

1. decode and retain the bounded selected-scene blueprint without changing
   world or renderer behavior;
2. compile one blueprint instance into an ordinary patch and source-node
   identity map without applying it; and
3. compose explicit local-service application and prove repeated-mesh
   hierarchy rendering, observations, replay, eviction, and rehydration.

## 6. Deferred roadmap

### CF086: Selected-scene blueprint (in review)

The 9 December 2026 portfolio request authorizes F01 slice one. The asset-domain
decoder validates every scene/node, retains only the selected closure, maps
positive TRS, and accounts for immutable blueprint residency. A runnable file
example and regressions cover malformed/unreachable graphs, bounds, proxy
precedence, repeated meshes, eviction and exact rehydration. See
[CF086 evidence](../assets/scene-blueprint.md). The next dependency is the pure
blueprint-to-patch compiler from ADR 0084; no scene application is included here.

The accepted [October 2026 feature horizon](feature-horizon-2026-10.md)
records exactly ten research-backed candidates with examples, use cases,
dependencies, risks, and verification needs. The maintainer authorized the
program on 2026-10-06, but each candidate still becomes its own bounded task
and pull request, follows recorded dependencies and evidence gates, and adds a
consequential ADR before code changes where required.

After the MVP and only with evidence: arbitrary or externally configurable
stdio dimensions, MCP resource
templates, subscriptions, list-change notifications, resource history and
persistence, MCP multi-round-trip results, prompts, tasks, sampling, models,
named-pipe or socket creation,
multiple clients, full-duplex scheduling, process supervision, shared-memory
observation leases, authenticated MCP HTTP or gRPC/QUIC transport, Wasmtime procedures,
KTX2/mesh optimization, advanced culling/batching, model bridge, Gaussian
splat plugin, browser target, fleet orchestration, and high availability. Each
requires a new design decision and approved task rather than silently entering
an MVP PR.
