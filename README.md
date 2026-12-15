# Cogniform

Cogniform is a deterministic, headless-first 3D scene-materialization engine in
Rust. It is being built to turn bounded agent intent into atomic revisioned
worlds, render machine-readable observations, and link feedback to the exact
scene revision that produced it.

[Portfolio case study: architecture, evidence and current limitations](https://louijiecompo.com/work/cogniform/).

> [!IMPORTANT]
> Cogniform is an early core, not a complete service or general-purpose 3D
> engine. Public contracts, the atomic authoritative world, deterministic
> hierarchy/hash/replay, compact render extraction, outward-wound headless
> cuboid, centered-plane, fixed-sphere, and independently bounded
> directional/point direct metallic-roughness rendering, and revision-linked
> color/depth/entity-ID/visibility plus
> quantized world-space normal observations are implemented, including flat
> winding fallback and bounded imported vertex normals. Owned observation
> payloads also have an opt-in bounded version-one binary envelope that binds
> them to canonical causal metadata for transport adapters. It detects
> corruption but supplies no authentication or encryption. A separate bounded
> local-frame codec reads a fixed header and enforces control, bulk, and total
> limits before buffering caller-owned stream bodies; it opens no process,
> pipe, listener, or session and performs no automatic delivery. Separate
> bounded session-schema and caller-driven executor crates add exact
> hello/patch/query/observation/close correlation without endpoint authority.
> Schema version two now also carries bounded semantic imagination,
> deterministic compilation outcomes, optional applied receipts, and exact retained
> replay while version-one bytes remain fixed.
> The CLI now composes those boundaries as one bounded-profile, half-duplex
> `serve-stdio` child-process command over inherited redirected streams, with
> negotiated limits, per-frame flush, capped polling, and stable redacted
> failures. It creates no pipe, listener, daemon, or remote security boundary.
> A separate `serve-mcp-stdio` command now exposes the already-bounded exact
> query, semantic imagination/replay, direct atomic patch, and exact-revision
> observation semantics as exactly four tools through byte-compatible MCP
> 2025-11-25 sessions or self-contained MCP 2026-07-28 requests. One
> successful canonical observation envelope is retained as the sole explicit
> binary resource. Its custom newline transport
> bounds input and output bytes
> plus outer nesting before decode or first write, admits one active request
> plus at most one decoded pending message, and lets only an exact matching
> pre-response cancellation bypass response-flush backpressure. Cancellation
> suppresses that response and terminates the child without later dispatch;
> observation polling cooperates while preserving the prior completed
> resource. Both inherited-stream commands accept only an optional immutable
> launch profile from `default-local-64x64`, `local-256x256`, or
> `local-480x270`; omission preserves the 64x64 default. The adapter creates the selected local
> service lazily, serializes calls, and adds no HTTP, socket, OAuth, model,
> prompt, resource-template, subscription, history, task, or remote-security
> surface.
> Its official SDK is exact-pinned at `rmcp` 3.1.2. Modern discovery advertises
> only `2026-07-28`, tools, and resources; legacy bytes remain fixed. The
> adapter advertises no extensions or Tasks and adds no newer method authority.
> A bounded
> in-process gateway, exact logical queries, and a
> deterministic primitive imagination compiler are also available. Compiler
> outcomes now live in a separate bounded schema-version-one value crate with
> exact canonical LF JSON, explicit report limits, ordered explanations, and
> strict compiled-versus-unresolved invariants; the version-two local session
> validates and carries those values without moving compiler execution into the
> schema crate. The current
> asset baseline adds content-addressed GLB geometry with optional finite vertex
> normals, optional finite primary and consecutive secondary coordinate sets,
> optional source or
> bounded generated default MikkTSpace tangents, one bounded primary linear
> vertex-color set, and unit-bounded numeric metallic-roughness materials, plus bounded
> embedded PNG base-color, linear packed metallic-roughness, tangent-space
> normal, and sRGB emissive roles plus bounded core emissive RGB. Exact caller-driven
> CPU decode and explicit role-separated GPU upload remain separate; sampled
> sRGB base color multiplies the imported factor, while a linear normal map can
> perturb direct lighting without changing geometric-normal observations,
> while metallic-roughness green/blue multiply the numeric direct-light
> factors and emissive texture RGB plus optional finite non-negative ratified
> emissive strength multiply the numeric emission before it
> adds to the bounded surface result when the entity
> has no explicit scene material. Optional ratified material IOR now replaces
> only the imported direct dielectric Fresnel base through an exact zero-or-at-
> least-one finite value and deterministic bounded derivation. Optional
> ratified material specular strength and unbounded non-negative RGB factors
> then scale and tint the imported dielectric direct response. Their bounded
> extension textures independently multiply linear strength alpha and sRGB-
> decoded color RGB; the other channels are ignored. Optional ratified
> material clearcoat factor and roughness then add a bounded fixed-IOR white
> GGX direct-light layer over that complete response. Linear intensity red and
> roughness green multiply the numeric values, while an independently scaled
> tangent-space normal affects only the coat. Omission keeps the geometric coat
> normal, and factor zero preserves the exact prior path. Optional ratified
> sheen RGB and roughness add a bounded Charlie-shaped colored direct-light
> lobe below clearcoat. sRGB sheen-color RGB and linear sheen-roughness alpha
> multiply those factors independently. A conservative pointwise cap and
> maximum-channel base attenuation guarantee no gain without a lookup
> resource; zero color, no-light output, emission, and scene overrides preserve
> the prior path. Optional ratified anisotropy strength and rotation then
> reshape only the imported base specular lobe through a retained tangent
> basis and anisotropic GGX direct response. Exact zero strength preserves the
> prior isotropic output. Its bounded linear texture maps red/green into a
> normalized tangent-space direction, multiplies strength by blue, and ignores
> alpha through a fixed twelfth role; a degenerate direction disables
> anisotropy for that fragment. Refraction,
> transmission, and volume remain excluded.
> Imported core glTF materials now apply
> deterministic OPAQUE or cutoff-based MASK coverage; blending and sorting
> remain excluded. Imported materials now follow the glTF single-sided
> default, while explicit `doubleSided: true` uses bounded two-sided lighting
> and face-oriented normal observations. An explicit scene material retains
> its existing alpha and unculled face semantics. Strictly declared exact
> `KHR_materials_unlit` materials preserve sampled base color independently of
> direct lights while retaining the same bounded fallback-resource lifecycle.
> All twelve imported texture roles now retain strict core glTF nearest/linear
> filtering and repeat/mirrored/clamp S/T wrapping independently, backed by a
> fixed renderer-owned sampler table and a documented one-mip fallback.
> Ratified `KHR_texture_transform` offset, rotation, and scale now apply
> independently to those same twelve roles under strict finite validation and
> one fixed prefix-compatible draw uniform. Each role selects coordinate set
> zero or one, with the extension selector overriding the core selector.
> Generated normal-map tangents use the sole selected transformed normal
> coordinates; dual base/coat normal roles must agree when generation is
> required, while retained coordinates and explicit tangents remain unchanged.
> Core normalized integer coordinates and a bounded declared
> `KHR_mesh_quantization` POSITION/NORMAL/TANGENT/TEXCOORD_n matrix now decode
> into one fixed 72-byte CPU/GPU vertex ABI whose accepted 64-byte prefix is
> unchanged. Quantized positions require
> exact raw bounds; node dequantization and packed GPU residency remain outside
> the supported subset.
> Primary vertex RGBA multiplies the imported base-color factor and optional
> sampled base color; omission is white and an explicit scene material disables
> the imported color with the rest of the imported material.
> The baseline also includes pure seeded cuboid-grid procedures. The local
> service now owns that bounded asset lifecycle, requires exact-hash
> rehydration after recovery, can explicitly evict all CPU/GPU state for one
> content hash without changing its logical references, and executes supported
> pure procedures through the ordinary patch admission and replay path.
> Aggregate status now reports optional monotonic oldest-pending age for
> commands, observations, imports, and uploads without exposing payloads or
> creating background telemetry. A bounded
> local typed service and CLI now run the canonical unattended MVP flow,
> verify replay to the same logical hash, and restore a fresh service from a
> complete caller-owned in-memory recovery point. That point has a deterministic
> bounded envelope for portable corruption detection. An explicit storage
> adapter can create a new immutable local recovery file and load it within the
> same bound. The CLI can inspect one such file read-only through the complete
> CPU restoration preflight, reporting only aggregate revision/frame/count/hash
> evidence without selecting a GPU or exposing the path or replay payload. It
> can separately retain one exact-hash asset source in another
> immutable bounded file so a caller can explicitly rehydrate a restored
> logical reference. Neither adapter claims encryption, authentication,
> automatic startup/rehydration, a recovery-to-asset catalog, or crash-atomic
> directory updates. A caller can also capture an
> exact retained revision as a fresh-service historical fork without mutating
> the source or reusing a frame identity issued before capture. A quiescent
> local service can also revert in place by constructing that exact historical
> replacement before swap; queued work blocks the operation and asset residency
> is explicitly cleared. Automatic rollback, snapshot retention, cross-branch
> frame coordination, remote transport, and release packaging have not landed
> yet.
> The current
> hardening baseline adds a
> threat model, fault/recovery matrix, controlled compatibility and performance
> evidence, and a source-first release-candidate checklist. A bounded local
> source-candidate tool can now prepare and independently verify one exact
> annotated-tag tar plus SHA-256 sidecar without extraction, tag creation,
> network access, upload, or publication. No release has been published.

## Architecture

The workspace keeps exclusive ownership boundaries as their runtime
implementations arrive:

| Package | Intended responsibility |
|---|---|
| `cogniform-protocol` | Backend-neutral IDs, patches, receipts, limits, and observations |
| `cogniform-observation` | Owned payload values plus bounded transport-neutral binary encoding and causal integrity binding |
| `cogniform-local-transport` | Fixed bounded framing over caller-owned synchronous streams without endpoint or session authority |
| `cogniform-local-session` | Canonical direction-specific local patch/imagination/query/observation control messages without service execution or endpoint authority |
| `cogniform-local-executor` | Bounded caller-driven session lifecycle, service mapping, and exact correlation release without endpoint or runtime-loop authority |
| `cogniform-mcp` | Bounded stable MCP stdio query/imagination/patch/observation translation and one retained canonical observation resource over one lazy serialized local service |
| `cogniform-compilation` | Versioned bounded transport-neutral compiler outcomes and canonical JSON without execution or I/O |
| `cogniform-compiler` | Pure seeded primitive imagination compilation and explanations |
| `cogniform-assets` | Content-addressed GLB admission, strict bounded geometry/normal/tangent generation/coordinate/texture-transform/material/emissive-strength/IOR/specular/clearcoat/sheen/anisotropy/embedded-PNG decoding, immutable twelve-role-textured upload jobs, and explicit CPU-state eviction |
| `cogniform-procedural` | Pure seeded built-in procedures that emit ordinary scene patches |
| `cogniform-world` | Authoritative world state and transactional mutation |
| `cogniform-replay` | Canonical events, integrity, logical hashing, and replay |
| `cogniform-renderer` | Headless GPU ownership and color/depth/normal/identity outputs |
| `cogniform-engine` | Bounded orchestration and revision/frame correlation |
| `cogniform-storage` | Explicit create-new and bounded-load recovery and exact-hash asset-source files |
| `cogniform-cli` | Local sample, diagnostics, fixed binary-session stdio, and bounded MCP stdio composition root |

See the [software design document](docs/architecture/software-design-document.md),
[implementation plan](docs/roadmap/development-implementation-plan.md), and
[architecture decisions](docs/adr/README.md) for the authoritative direction.
The accepted [October 2026 feature horizon](docs/roadmap/feature-horizon-2026-10.md)
orders ten post-MVP feature families. Its first prerequisite,
[ADR 0084](docs/adr/0084-bounded-gltf-scene-import-identity.md), defines a
staged default-scene import contract. The asset store now retains a bounded
[selected-scene blueprint](docs/assets/scene-blueprint.md); compilation into
ordinary world entities and service application remain subsequent slices.
The [source release-candidate checklist](docs/release/release-candidate.md)
documents the separately gated tag, local archive preparation/verification,
and publication sequence. The
[release integrity and support policy](docs/release/support.md) defines the
future immutable two-asset release, exact consumer checks, and latest-
candidate-only security-update lifetime without claiming a release exists.
The [core contract guide](docs/protocol/core-contracts.md) documents the current
schema and validation boundary. The
[determinism and replay guide](docs/architecture/determinism-and-replay.md)
documents hierarchy, transform, hash, and recovery behavior. The
[recovery-file guide](docs/persistence/recovery-files.md) documents explicit
local persistence, bounds, failure cleanup, and path/durability limitations. The
[asset-file guide](docs/persistence/asset-files.md) documents separate
exact-hash source persistence and caller-driven rehydration. The
[headless renderer guide](docs/renderer/headless-reference-scene.md) documents
the current offscreen targets, built-in cuboid/plane/sphere geometry, bounded
directional and point direct material lighting, backend boundary, probes, and
limitations. The
[extraction and observation guide](docs/renderer/incremental-extraction-and-observations.md)
documents sparse world updates, frame causality, pressure behavior, and owned
machine-readable payloads. The
[observation-payload envelope guide](docs/protocol/observation-payload-envelope.md)
specifies the opt-in binary layout, bounds, integrity limits, and future
transport responsibilities. The
[local stream-framing guide](docs/protocol/local-stream-framing.md) specifies
the header-first pre-buffer bound, exact frame layout, synchronous I/O
behavior, and deferred endpoint responsibilities. The
[local-session message guide](docs/protocol/local-session-messages.md)
specifies canonical client/server control variants, outer-only correlation,
version-two compilation limits and imagination roles, exact-revision
observation admission, and effective bounds. The
[local-session executor guide](docs/protocol/local-session-executor.md)
specifies hello sequencing, service mapping, deterministic advancement, exact
terminal correlation, and bounded observation delivery without endpoint
authority. The [local stdio-session guide](docs/protocol/local-stdio-session.md)
specifies the CLI-owned pipe-only endpoint, negotiated frame policy,
half-duplex completion, flushing, deadlines, EOF, and failure behavior. The
[local gateway guide](docs/protocol/local-gateway-and-imagination.md) documents
command admission, idempotency, deterministic compilation, and logical queries.
The [compilation-result guide](docs/protocol/compilation-results.md) specifies
the transport-neutral schema, limits, canonical encoding, entry roles,
ordering, and outcome invariants without adding a session or endpoint.
The [MCP stdio guide](docs/protocol/mcp-stdio-adapter.md) specifies the exact
version, four-tool and one-resource surface, byte/nesting and in-flight bounds,
closed success/error discovery schemas, bounded workflow instructions, lazy
service lifecycle, redacted failures, and unsupported remote features.
The [GLB asset guide](docs/assets/glb-subset.md) documents exact source
admission, the approved format subset, lifecycle and explicit eviction,
capacity limits, proxy policy, texture sampling contract, and controlled GPU
validation. The
[local service guide](docs/protocol/local-service.md) documents the in-process
composition boundary and known limitations, while the
[canonical scenario guide](docs/getting-started/canonical-scenario.md) provides
the unattended MVP command and expected evidence. The
[rendered observation example](docs/getting-started/rendered-observation-example.md)
shows how one headless frame becomes color, depth, world-space-normal, and
stable-identity PNG diagnostics and explains practical uses for each. The
[validation baseline](docs/operations/validation-baseline.md),
[failure and recovery guide](docs/operations/failure-and-recovery.md),
[MVP threat model](docs/threat-model/mvp.md), and
[release-candidate checklist](docs/release/release-candidate.md) state the
validated profile, residual risks, and release limits.

## Build and test

Install [rustup](https://rustup.rs/). The checked-in toolchain file selects the
exact Rust version and components:

```text
cargo build --workspace --locked --offline
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-features --locked --offline
cargo doc --workspace --no-deps --all-features --locked --offline
```

Dependency sources are checked into `vendor/`, so these commands need no
external service after the pinned toolchain is installed. On a supported
headless DX12 or Vulkan adapter, run the canonical local scenario with:

```text
cargo run -p cogniform-cli --locked --offline -- scenario
```

The command opens no window and performs no network call. It verifies the room,
table, light, camera, atomic update, exact query, color/entity-ID/visibility
causality, and replay hash contract before returning success.

Scripts can request the same completed scenario proof as compact versioned
JSON:

```text
cargo run -p cogniform-cli --locked --offline -- scenario --json
```

Consumers must require `schema_version` 1 and `scenario`
`canonical-mvp-v1`. The adapter summary and run evidence can fingerprint or
correlate the local host, so the report is opt-in and must not be uploaded or
published by default. See the
[canonical scenario guide](docs/getting-started/canonical-scenario.md).

To see concrete graphics from the headless renderer, choose a destination that
does not exist:

```text
cargo run --release -p cogniform-cli --locked --offline -- render-example ./target/cogniform-render-example
```

The command renders the fixed 64x64 reference cube once and creates
`color.png`, `depth.png`, `normals.png`, `identity.png`, and
`manifest.json`. Typical uses include visual material and camera checks,
occlusion/depth debugging, surface-orientation debugging, instance
segmentation, and agent-visible entity grounding. These PNGs are diagnostic
views rather than protocol payloads or cross-adapter screenshot baselines, and
the command refuses to overwrite an existing path. See the
[rendered observation example](docs/getting-started/rendered-observation-example.md)
for interpretation and privacy limits.

To inspect graphics from the actual canonical room/table/light/camera service
workflow, choose another absent destination:

```text
cargo run --release -p cogniform-cli --locked --offline -- render-scenario ./target/cogniform-scenario-render
```

This command completes the existing revision-two scenario, then creates the
same four diagnostic PNG roles from four sequential exact-revision
observations. Its manifest records a distinct observation and frame ID for
each file, the shared camera/revision, canonical entity IDs, and matching live
and replayed logical hashes. Use it for transactional appearance checks,
lighting-versus-geometry debugging, visible-entity grounding, segmentation,
and revision-linked triage. It accepts no external scene or asset and refuses
to overwrite an existing path. See the
[canonical scenario graphics guide](docs/getting-started/canonical-scenario.md#inspect-the-rendered-graphics).

For a local agent loop, a parent process can launch the exact child command
`cogniform-cli serve-stdio` with both stdin and stdout piped. Do not run it
interactively or treat stdout as text: stdout contains only binary CF039 frames,
and the command rejects terminal stdin or stdout before adapter creation. It
defaults to `default-local-64x64`; a trusted parent may instead append
`--profile local-256x256` or `--profile local-480x270`. The selected profile is
immutable for the child lifetime. The command reads no next request until the
current correlation is terminal, polls at a capped 2 millisecond interval, and
applies a fixed 15 second live-operation deadline. The parent owns process and
pipe creation, identity, authorization, confidentiality, freshness, and
supervision. See the [stdio quickstart](docs/getting-started/local-stdio-session.md)
and [protocol contract](docs/protocol/local-stdio-session.md).

The controlled GPU-backed child proof is opt-in:

```text
cargo test --release -p cogniform-cli --test stdio_session --all-features --locked --offline -- --ignored
```

For an MCP parent, launch `cogniform-cli serve-mcp-stdio` with both standard
streams piped. The same optional named profile grammar applies before protocol
startup. Use exact `2025-11-25` initialization or exact `2026-07-28`
discovery/self-contained request metadata. Stdout contains only newline-
delimited MCP JSON-RPC. The parent owns child supervision, identity,
authorization, confidentiality, freshness, and rate policy. See the
[MCP quickstart](docs/getting-started/mcp-stdio-adapter.md). Observation calls
may opt into a bounded diagnostic PNG for color, depth, normal, or entity-ID
inspection while retaining the exact canonical resource. Its controlled
legacy and modern query/application/replay/observation-resource child proofs
are:

```text
cargo test --release -p cogniform-cli --test mcp_stdio --all-features --locked --offline -- --ignored
```

To inspect one immutable recovery file without selecting a GPU adapter:

```text
cargo run -p cogniform-cli --locked --offline -- inspect-recovery state/checkpoint-0001.cnfr
```

This read-only diagnostic uses the fixed `default-local-64x64` profile and
prints only aggregate replay/revision/frame/hash evidence. A pass does not prove
writer authenticity, freshness, asset residency, or GPU/service readiness; see
the [recovery-file guide](docs/persistence/recovery-files.md).

Scripts can request the compact versioned report without changing the default
human output:

```text
cargo run -p cogniform-cli --locked --offline -- inspect-recovery --json state/checkpoint-0001.cnfr
```

Consumers must require `schema_version` 1. The JSON still contains potentially
sensitive aggregate hashes and counts; failures write no partial JSON to
stdout.

To verify one caller-mapped immutable asset source against its expected hash
without decoding it or selecting a GPU adapter:

```text
cargo run -p cogniform-cli --locked --offline -- inspect-asset [--json] <content-hash> assets/triangle.glb
```

The command reports only the verified lowercase hash and bounded source byte
count. Paths and payloads remain redacted and the file is not modified. A pass
does not prove format validity, renderability, writer authenticity, freshness,
or association with a recovery point; see the
[asset-file guide](docs/persistence/asset-files.md).
Without `--json`, the three-line human report is unchanged. JSON is one compact
line with CLI `schema_version` 1, `content_hash`, and `source_bytes`; consumers
must require version 1. Failures write no partial JSON to stdout.

The controlled CPU fixture is informational and should be run in the optimized
profile:

```text
cargo run --release -p cogniform-cli --locked --offline -- measure-world
```

Scripts can request the same completed measurement as compact versioned JSON:

```text
cargo run --release -p cogniform-cli --locked --offline -- measure-world --json
```

Consumers must require `schema_version` 1 and `unit` `nanoseconds`. The report
declares `informational_only: true`; it is not a release or merge threshold and
its timing values can reveal characteristics of the local host or process.

See [CHANGELOG.md](CHANGELOG.md) and the
[`0.1.0-rc.1` candidate notes](docs/release/0.1.0-rc.1.md) for the unreleased
capability and limitation summary. The workspace identifies the unpublished
source candidate as `0.1.0-rc.1`; all packages retain `publish = false`, and
enabling release immutability, creating a tag, preparing an archive, creating a
draft, uploading assets, and publishing each require separate explicit
maintainer action.

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md), the
[dependency policy](docs/dependency-policy.md), and
[SECURITY.md](SECURITY.md) before proposing changes. Participation is governed
by the [Code of Conduct](CODE_OF_CONDUCT.md), and project decisions follow
[GOVERNANCE.md](GOVERNANCE.md).

Cogniform is licensed under [Apache-2.0](LICENSE).
