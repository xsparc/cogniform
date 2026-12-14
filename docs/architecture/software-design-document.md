# Cogniform Software Design Document

Status: architecture baseline derived from supplied research on 2026-08-02. Implementation decisions marked Proposed require task approval.

## 1. Product direction

### 1.1 Purpose

Cogniform is a deterministic, headless-first 3D scene-materialization engine for agent-in-the-loop workloads. Its primary job is not simulation or human editing. It repeatedly turns semantic imagination or explicit operations into revisioned scene state, renders machine-readable observations, and returns feedback that proves which scene revision was observed.

The essential loop is:

```text
agent intent or patch
  -> bounded validation and deterministic compilation
  -> atomic authoritative-world commit
  -> compact render extraction
  -> headless color/geometry/identity observation
  -> revision-linked structured feedback
```

### 1.2 Primary users and jobs

- Agent developers need a typed, inspectable world interface that makes causality and failures explicit.
- Research and simulation teams need reproducible logical scenes, replay logs, and machine-readable render outputs.
- Engine contributors need narrow ownership boundaries, deterministic fixtures, and local/offline validation.
- Operators need bounded queues, observable latency stages, controlled resource usage, and recoverable failures.

### 1.3 MVP success

An unattended client creates a room, table, light, and camera; moves and restyles the table in one atomic patch; receives the committed revision; requests color and entity-ID observations; receives visibility linked to that revision; and replays the accepted log to the same canonical logical hash.

The design prioritizes, in order:

1. correct revision and observation causality;
2. atomic scene mutation and deterministic replay;
3. bounded behavior under overload;
4. command-to-visible-result latency;
5. minimal copies and steady-state allocations;
6. portable baseline rendering;
7. replaceable advanced GPU, IPC, and model features.

### 1.4 MVP non-goals

No full editor, rigid-body physics, skeletal animation, audio, arbitrary native plugins, user shaders, distributed world simulation, sophisticated global illumination, neural renderer, differentiable renderer, or required browser deployment.

## 2. Domain architecture

### 2.1 Ownership model

| Domain | Owns | Must never do |
|---|---|---|
| World | Authoritative ECS, stable IDs, revisions, transactions, hierarchy, transforms, ownership, spatial state | Wait for the GPU; perform blocking network or disk delivery |
| Render | GPU adapter/device/queue, resources, passes, extraction consumption, frame metadata, observations | Infer models; decode assets; deliberate for agents; mutate authoritative world state |
| Service | Protocols, sessions, budgets, idempotency, transport, persistence, encoding, optional model workers | Hold mutable ECS/GPU handles or bypass world transactions |

One authoritative world exists per engine instance. The GPU sees an incremental, immutable extraction packet. Services submit typed commands and consume receipts/feedback. Optional model and encoder processes are sidecars, not frame-loop dependencies.

### 2.2 Initial workspace boundaries

The first workspace should prove boundaries without prematurely creating every eventual module:

| Area | Responsibility | Dependency rule |
|---|---|---|
| `cogniform-protocol` | Stable public value types, patches, receipts, observations, limits, errors | No ECS, GPU, network, or generated transport dependency |
| `cogniform-compilation` | Versioned bounded compiler outcomes, report validation, and canonical JSON | Depends only on protocol and existing serialization; owns no compiler execution, session, service, world, renderer, or I/O |
| `cogniform-observation` | Owned observation payload values, bounded transport-neutral binary envelopes, and pure bounded diagnostic PNG projections | Depends only on protocol, deterministic hashing, and the pinned PNG codec; owns no renderer, service, I/O, session, or shared-memory resource |
| `cogniform-local-transport` | Fixed bounded frames over caller-owned synchronous streams | Depends only on protocol, observation values, deterministic hashing, and standard I/O traits; opens no endpoint and owns no session or service state |
| `cogniform-local-session` | Versioned direction-specific control values and canonical bounded CF039 control bytes | Depends only on compilation values, protocol, and local transport; executes no service work and opens no endpoint |
| `cogniform-local-executor` | Bounded caller-driven session lifecycle, service mapping, and exact correlation ownership | Depends on compilation values, engine, and the protocol/session/transport boundaries; owns one supplied local service but no endpoint, I/O, thread, timer, or runtime loop |
| `cogniform-mcp` | Stable bounded MCP initialization, exact query/imagination/patch/observation tools, one retained canonical observation resource, optional diagnostic image content, and inherited-stream JSON-RPC framing | Depends on compilation, engine, observation, protocol, the exact-pinned official SDK, and minimal async runtime features; owns no domain state, listener, network/auth stack, process launch, or model authority |
| `cogniform-compiler` | Pure seeded primitive imagination normalization | Depends only on compilation values, protocol, and deterministic hashing; owns no world/service state |
| `cogniform-world` | `hecs` implementation, stable-ID index, validation, atomic commit, hierarchy, transforms, queries | Depends on protocol/math; never renderer or service |
| `cogniform-replay` | Canonical event encoding, hash chain, replay and logical scene hashing | Depends on public world snapshots/events, not GPU state |
| `cogniform-renderer` | `wgpu` feature negotiation, headless targets, primitive rendering, and color/depth/normal/ID outputs | Consumes extracted render data; never mutable world access |
| `cogniform-engine` | Bounded channels, domain lifecycle, frame/revision correlation, composition, and complete in-memory restoration | Orchestrates through public interfaces; does not absorb domain state or perform persistence |
| `cogniform-storage` | Explicit create-new and bounded-load adapters for local recovery envelopes and exact-hash asset sources | Depends on public engine recovery values, replay bounds, and asset identities; owns filesystem authority without world, renderer, replay, decode, or upload access |
| `cogniform-cli` | Local sample client, bounded inherited-stdio session, replay, and diagnostic commands | Composes public engine/protocol/renderer interfaces and explicit service adapters such as storage and the local-session executor; owns no reusable domain state |

CF006 establishes the semantic compiler as a separate pure crate while its
offline gateway remains in the engine composition boundary. CF018 establishes
recovery-file persistence as a separate service-domain adapter, CF019 adds
separate exact-hash asset-source files without creating a catalog, CF032
allows the CLI composition root to invoke that adapter and the engine's exact
CPU restoration preflight for offline diagnostics, and CF033 adds a versioned
machine-readable recovery view at that CLI boundary without moving encoding
into the engine. CF034 similarly adds a versioned view over the existing
controlled CPU measurement at the CLI boundary, with no engine or protocol
encoding. CF035 adds the same boundary-preserving machine-readable option to
the successful canonical scenario proof while retaining its default human
report. CF036 lets the CLI invoke the existing bounded exact-hash asset load as
a read-only aggregate diagnostic without moving filesystem authority or asset
bytes into the engine. CF037 adds a CLI-private schema-version-one view over
that verified result while preserving the exact human report and storage
boundary. CF038 establishes a separate payload-codec boundary that binds fixed
binary bulk values to canonical observation metadata without selecting a
transport, listener, session, or storage policy. CF039 adds a header-first
local stream adapter over caller-owned I/O so declared control, bulk, and total
lengths reject before body allocation while leaving endpoint and session
ownership unresolved. CF040 adds the separate in-memory session-schema boundary
for one patch/query/observation loop, with outer-only correlation and no
executor or endpoint ownership. CF041 adds a separate caller-driven executor
that owns one local service, intersects peer/local/service limits, advances one
command and one observation poll per explicit call, and releases each live
correlation exactly once without acquiring endpoint or scheduling authority.
CF042 composes those accepted boundaries only in the CLI: `serve-stdio` owns one
inherited redirected stdin/stdout pair, one fixed 64x64 local service, a
half-duplex driver, a 2 ms completion-poll cadence, and a 15-second deadline for
each live operation. It creates no listener or child process and does not move
I/O, scheduling, or endpoint authority into the reusable crates.
CF043 extracts compiler outcome values into `cogniform-compilation`, adds an
exact bounded schema-version-one LF JSON contract, and preserves compiler
re-exports. It changes no compiler normalization or gateway behavior and gives
no session or transport layer compiler-execution authority.
CF044 adds local-session schema version two with explicit compilation-limit
negotiation, semantic submission, deterministic completion, and exact retained
replay. Effective result bounds are installed in the service compiler before
semantic admission so over-limit compilation cannot apply a patch. Version-one
bytes remain fixed; the executor maps both command kinds through the existing gateway and the stdio loop remains generic and
half-duplex.
CF045 adds an independent `cogniform-mcp` adapter over the already-proven
engine query and imagination semantics. It locks stable MCP 2025-11-25,
preflights newline bytes and outer nesting before decode/write, lazily creates
one fixed local service, serializes calls, and exposes exactly query plus
semantic submission. It does not depend on or alter the binary local-session
crates and adds no HTTP, socket, authentication, model, or multi-client
authority.
CF046 appends one direct bounded patch translation to that adapter. Complete
`ScenePatch` values are validated before lazy service creation, admitted only
through `LocalService`, processed at most once when newly queued, and checked
against the exact returned receipt. This exposes existing atomic world
semantics, including camera creation, without changing the compiler, engine,
transport, dependency graph, or trust boundary. CF047 appends one
exact-revision observation request, reuses the existing `COGOBS01` codec, and
retains only the latest fully completed payload as an explicitly read MCP
binary resource. Its transport backpressures peer input at one request through
complete response flush so SDK handler tasks and bulk response buffers remain
bounded. The adapter adds no resource template, subscription,
notification, history, persistence, or new authority.
CF048 refreshes only the isolated implementation dependency to exact-pinned
official `rmcp` 3.1.2. The adapter still supports only MCP 2025-11-25: its
handler advertises that singleton version and no extensions, rejects
`server/discover`, Tasks, and per-request 2026 selection, and emits no 2026 `resultType`
field. The SDK change adds no endpoint, model, mutation, or lifecycle authority.
CF049 closes the remaining MCP discovery-contract gap without changing tool
execution. Query and imagination now advertise mutually exclusive closed
success/error output schemas whose error vocabularies match every stable
runtime outcome. Initialization also carries one exact 508-byte workflow
instruction that establishes the fresh revision, retry, camera/resource,
serialization, and loss-of-trust rules for an agent client.
CF053 narrows ADR 0047's response-flush admission rule without enabling
concurrent tool execution. One active request may decode one bounded pending
message; only an exact matching cancellation before response writing reaches
the RMCP token immediately. It suppresses that response, prevents later
dispatch, and terminates the child after bounded cleanup. Observation polling
uses cooperative Tokio waits, poisons the service on cancellation, and retains
the prior completed resource until teardown. Missing, mismatched, pending-
blocked, or post-write cancellation remains late. The exact 2025 tool/resource
contract, dependency graph, and authority boundary do not change.
CF054 activates exact MCP 2026-07-28 discovery and self-contained requests
beside that unchanged legacy contract. A bounded opening preflight preserves
identified legacy rejection bytes before `rmcp::serve_server`; a service
wrapper pins one connection era, validates every modern request, restricts the
modern method set to discovery plus existing tool/resource calls, and adds
complete result, server-identity, and zero-lifetime private-cache roles. It
does not add a tool, resource, extension, Task, dependency, endpoint, client,
or runtime authority.
CF064 extends only the CLI composition policy for both inherited-stream roots.
Omission retains CF042/CF045's exact 64x64 service; otherwise one exact
launch-time name selects immutable 256x256 or 480x270 constructor dimensions.
The three-entry allowlist rejects every other argument before stream, runtime,
adapter, or service effects. It adds no per-request or protocol authority, and
the widest current EntityId envelope remains within the existing runtime,
binary bulk, and MCP output bounds.
CF081 adds one separate CLI diagnostic over the renderer's public reference-
scene API. It renders one fixed 64x64 frame and converts its color, depth,
world-space normal, and stable-identity outputs into create-new PNG examples
plus a versioned causal manifest. The files are local diagnostic derivatives,
not observation payloads or conformance formats, and the command adds no
reusable renderer state, external asset, network, upload, protocol, or render
semantics.
CF082 adds a separate CLI diagnostic over the existing canonical scenario and
local-service observation API. It runs the unchanged room/table/light/camera
flow to revision two, then obtains four sequential color, depth, normal, and
entity-ID observations for that exact revision and camera. Its create-new
schema-version-one manifest records causality per file plus canonical IDs and
matching replay hashes; it adds no engine, renderer, observation, protocol,
asset, persistence, dependency, or endpoint behavior.
CF083 reuses those exact diagnostic transformations inside the transport-
neutral observation boundary and lets an MCP caller opt into one bounded PNG
`ImageContent` beside the existing canonical observation resource. Omission
preserves the prior result exactly. Color, depth, normal, and entity-ID are
supported; visibility has no image projection and rejects before service
creation. The image is explicitly diagnostic and never replaces the exact
`COGOBS01` payload.
CF050 adds a separate standard-library-only release-preparation boundary. It
accepts only a clean `HEAD` exactly named by a direct annotated tag, creates one
bounded uncompressed Git tar and exact SHA-256 sidecar outside repository state,
and reopens the asset to prove its sole commit PAX value, canonical tar
structure, exact Git inventory/blob identities, fixed metadata, mandatory
offline source content, and public-safe actual bytes. It creates no tag, changes
no version, opens no network connection, and publishes nothing.
CF051 gives that unpublished source candidate one coherent package identity.
All sixteen workspace members inherit `0.1.0-rc.1`, remain non-publishable,
and expose fifteen shared exact path-bound crate requirements inherited by
member-local edges. A bounded standard-library-only policy check makes manifest and
lock drift a normal quality failure. This changes no runtime authority and
creates no tag, archive, upload, supported API line, or publication.
CF052 closes the remaining design-policy gap without performing a release. A
future source candidate must use GitHub release immutability, draft-first
assembly, exactly the project-owned tar and SHA-256 sidecar, and distinct
repository-setting, tag, archive, draft, upload, and publication approvals.
Consumers verify the release attestation, each asset, and the sidecar-to-tar
digest before use. Only the latest published candidate is eligible for security
fixes, with support ending on replacement or withdrawal and fixes delivered by
a new immutable candidate rather than mutation.
Spatial acceleration, shared memory, remote transport, Wasm, and model bridge become
separate crates only when their milestone establishes an independent contract
or dependency footprint.

### 2.3 Dependency direction

```text
protocol <- compilation <- compiler
              ^
              |
        local session

protocol <- world <- replay
    ^
    +---- observation
    ^
    +---- local transport <- local session
    ^
    +---- render extraction -> renderer
    ^                              |
    +---------- engine ------------+
                   ^       ^
                   |       |
                   |     storage
                   |       ^
                   +--- CLI

local transport <- local session <- local executor -> engine
CLI -> local executor
CLI -> MCP adapter -> engine
CLI -> renderer (fixed reference diagnostic)
```

The diagram shows allowed information flow, not permission to create circular Cargo dependencies. Shared render DTOs belong in a dependency-neutral boundary rather than making world depend on renderer.

The compiler, compilation-result codec, observation codec, local transport
frame, and local-session schema each depend only on
narrow public values and deterministic hashing. Engine may orchestrate
compiler, world, renderer, observation coding, and replay through their public
interfaces; none of those narrow adapters reads mutable world or renderer
state. Local transport receives only caller-owned standard I/O values and does
not create an endpoint. The local executor composes the schema with engine
service APIs while leaving both narrower crates unaware of each other; its
caller explicitly drives every transition. The CLI's fixed-profile stdio
composition owns the inherited stream, scheduling, flush, and shutdown policy
while depending on those existing boundaries; it creates no reverse
dependency. The MCP adapter separately owns only bounded newline JSON-RPC,
stable initialization, typed translation, and one serialized lazy service; the
engine remains unaware of MCP and the adapter opens no listener or child
process. Storage depends on the public
recovery and asset identities it persists. The CLI may compose engine and
storage but must not move filesystem authority into the engine. Its fixed
rendered-example diagnostic may also compose the renderer's public reference
frame directly, then discard the command-local renderer after create-new output.

## 3. Core contracts and invariants

### 3.1 Identity and revisions

- `StableEntityId` is an opaque 128-bit external identifier and is never a raw `hecs::Entity`.
- `SceneRevision` is a monotonically increasing 64-bit value.
- `FrameId` identifies a produced frame; frame metadata includes the latest fully extracted scene revision.
- Internal ECS handles may be reused without changing external identity semantics.
- A stable-ID index is updated only as part of an accepted transaction.

### 3.2 Scene patches

`ScenePatch` contains schema version, transaction ID, idempotency key, base revision, conflict policy, ordered operations, and declared limits. Initial operations cover create, delete, set/remove component, and reparent. Asset references are ordinary components, and built-in procedures remain pure bounded producers of ordinary patches rather than privileged mutation operations. Observation policy arrives through a separate versioned contract.

Atomic apply follows this contract:

1. reject encoded input beyond configured byte and collection limits;
2. require a supported schema and an acceptable base revision;
3. canonicalize operation order only where the public contract declares order irrelevant;
4. preflight IDs, generations, ownership, hierarchy cycles/depth, component validity, assets, and budgets;
5. build a commit plan without mutating the authoritative world;
6. apply the complete plan and update indexes/generations;
7. increment the scene revision exactly once and persist the accepted canonical event;
8. return a receipt with previous/new revision, operation count, diagnostics, timing, and estimated visible frame.

A failed atomic patch preserves revision, entity state, indexes, and logical hash. Repeating an accepted idempotency key returns the recorded receipt and does not create another revision. Empty patches are rejected rather than manufacturing revisions.

#### 3.2.1 Compilation results

Deterministic compilation returns one schema-version-one transport-neutral
value containing the source imagination identity, exact immutable scene
revision, optional normalized patch, ordered decisions, and ordered unresolved
constraints. A valid value represents exactly one of two outcomes: compiled
means one patch and no unresolved entry; unresolved means no patch and at least
one issue. A nested patch uses the same schema and exact base revision.

The dependency-neutral compilation crate owns stable snake-case decision and
unresolved codes, code-specific optional-field roles, strict collection order
and uniqueness, independent non-zero result limits, aggregate patch/report
text and logical-byte accounting, and compact canonical JSON followed by one
LF. Decoding enforces bytes and nesting before allocation and requires bounded
re-encoding to equal the complete input. It performs no compilation,
execution, mutation, I/O, endpoint work, or model call. The compiler constructs
and validates this value and re-exports the moved public names.

### 3.3 Hierarchy and transforms

Hierarchy is layered over the flat ECS using explicit parent/child relations. Validation rejects cycles and enforces a configured maximum depth. Transform propagation uses stable parent-before-child order and generation tracking so work is proportional to changed branches. `LocalTransform` is authoritative input; `WorldTransform` is cached derived state.

### 3.4 Determinism and hashing

| Tier | Contract |
|---|---|
| Replay deterministic | Same accepted events, build, asset/config hashes, platform class, and seeds produce identical logical state hashes |
| Visual stable | Color/depth/normal output remains within declared numeric or perceptual tolerances |
| Bitwise strict | Selected CPU/output paths match bit-for-bit on a controlled configuration |

The MVP guarantees replay determinism. Canonical hashing sorts entities by stable ID and components by versioned type key, excludes transient handles/timing/GPU resources, defines endianness, and normalizes unsupported floating-point values. Randomized map iteration and implicit entropy are prohibited in hashed or compiled output. Agent/model output is recorded as external input; its production is not claimed deterministic.

Complete engine recovery state can be represented as one bounded, versioned
envelope containing the portable replay stream and next unreserved frame
identity. Its deterministic SHA-256 digest detects corruption before payload
allocation, but does not provide authenticity or confidentiality. Complete
replay and frame validation remain mandatory before restoration.

An opt-in storage adapter may persist the complete envelope to one new local
regular file. Encoding and bounds validation happen before filesystem mutation;
loading is bounded before allocation and returns only a complete digest-valid
envelope. The adapter never overwrites, selects, rotates, authenticates, or
automatically restores a file. Caller-owned path permissions, confidentiality,
directory durability, retention, and freshness remain outside the engine.

The same adapter boundary may separately retain the exact source bytes for one
known content hash. Size and identity validate before create-new I/O; bounded
load returns no bytes until the complete file matches the caller-supplied hash.
Recovery-to-asset association, path discovery, retention, and explicit
load/import/upload scheduling remain caller-owned rather than becoming a
second recovery format or hidden service lifecycle.
The CLI may verify one explicitly mapped asset file through that same bounded
load and report only its expected hash and byte count. This inspection neither
discovers content nor proves format safety and never schedules decode, service,
or GPU work.

Any retained exact revision can also be represented as a complete standalone
replay prefix and restored into a separate fresh service. The point carries the
source renderer's current next unreserved frame identity so logical history may
branch without reusing an identity issued before capture. Capturing a
historical point does not mutate the source; concurrent branches advance
independent frame counters. A quiescent local service may use the same point to
build a fully restored replacement and assign it only after successful
initialization; automatic rollback and cross-branch coordination remain
separate lifecycle concerns.

### 3.5 Backpressure

Every queued command declares one of:

- `MustApply`: ordered durable work; admission fails explicitly when capacity is unavailable.
- `LatestWins(key)`: a new uncommitted value supersedes an older one for the same key.
- `BestEffort`: may be dropped under configured pressure.

Queues have fixed or configuration-bounded capacity, observable depth/age/drop
counters, and no hidden unbounded spill. Durable work receives typed
backpressure; replaceable observations use latest-value behavior. The local
service reports optional monotonic oldest-pending age in saturating
microseconds for commands, outstanding observations, asset imports, and
renderer uploads. Empty lifecycles report no age. Duplicate or already-known
work preserves the original admission age, `LatestWins` replacement resets its
age, and rejected or dropped work does not alter retained age.

### 3.6 Observation causality

Every feedback envelope includes scene revision, frame ID, camera ID when relevant, observation timestamp, production latency, quality level, and staleness. An observation never claims a newer revision than its render input. Readback, encoding, delivery, and optional inference are asynchronous and may complete later while retaining source causality.

Owned color, depth, normal, entity-ID, and visibility payloads stay separate
from canonical causal metadata. An explicit versioned binary codec binds the
metadata's exact canonical JSON to a fixed-layout payload under independent
envelope and visibility-entry bounds. Encoding is caller-invoked after local
delivery; it does not enter the render worker, persist data, or create a
transport. Its SHA-256 digest detects corruption but does not authenticate,
authorize, encrypt, or establish freshness.

The observation boundary may also derive a complete in-memory diagnostic PNG
for color, depth, normal, or entity-ID payloads using the documented CF081
visualization rules. The derivative has its own 1 MiB encoded bound and uses
fallible allocation. It is not canonical, lossless for numeric values, or an
identity authority; `COGOBS01` metadata and payload bytes remain authoritative.
Visibility has no PNG projection.

An optional versioned local frame places either schema-owned control bytes or
canonical observation metadata plus its payload envelope behind one fixed
header. A synchronous reader validates the header and every declared outer
limit before body allocation. This is framing over caller-owned I/O, not a
session, subscription, service scheduler, or secure remote endpoint.

The separate local-session schema assigns canonical LF-terminated meaning to
control bytes for hello/limits, patch admission and completion, version-two
imagination admission and bounded compilation completion, exact-revision query
and observation work, stable redacted failures, and closure. Client and
server roots are direction-specific, and the outer frame value is the only
correlation identity. `ObservationRequest` names its exact expected revision;
schema and revision reject before capacity reservation or renderer submission,
and completion verifies the rendered source again. The schema codec executes
no operation and owns no lifecycle or I/O.

The separate local-session executor requires exactly one hello and intersects
peer receive, local frame, and service runtime limits before work. Version two
also intersects explicit compilation-result limits. It owns bounded ordered
typed command and observation correlation maps, maps every gateway
admission to an exact live or terminal outcome, advances at most one command
and polls at most one observation completion per explicit call, emits pending
at most once per observation, and returns no more than two validated frames.
Quiescent close is explicit and post-close input cannot reach the service. The
executor creates no endpoint, runtime loop, thread, timer, retry, deadline, or
authorization boundary.

The CLI's `serve-stdio` command supplies that missing local runtime policy for
one deliberately narrow named profile. It validates exact arguments and redirected
standard streams before adapter selection, treats only immediate frame-boundary
EOF as a clean no-op, negotiates hello limits before subsequent frames, flushes
each server frame, and drives every admitted patch, imagination, or observation to a terminal
result before reading again. Repeated completion polling has a fixed 2 ms
cadence and 15-second total deadline, but synchronous read, write, flush,
service initialization, and executor calls are not preempted. A failure may
leave a physical output prefix and never triggers whole-frame retry or stream
resynchronization.

## 4. Rendering and assets

### 4.1 Renderer baseline

Use `wgpu` with built-in WGSL and negotiated adapter features/limits. The baseline is a small forward renderer with primitive meshes, camera, depth, color, entity-ID, and quantized world-space normal output. Position-only triangles remain flat; approved imported vertex normals and primary vertex colors are inverse-transformed or linearly interpolated as appropriate. Headless mode renders to textures without constructing a visible window. Optional `winit` integration is isolated from the headless core.

Built-in cuboids, centered unit XY planes, and centered unit-diameter spheres
use immutable expanded position-plus-normal-plus-primary-coordinate-plus-
fallback-tangent-plus-white-color-plus-zero-secondary-coordinate buffers.
A cuboid is a centered unit box with 12 outward counter-clockwise triangles,
36 expanded vertices, exact axis-aligned exterior normals, and zero
coordinates in one fixed 2,592-byte payload. Plane triangles wind
counter-clockwise toward positive Z, remain at local Z = 0, and apply all
positive XYZ dimensions through the model transform; X/Y set visible extents
while Z participates in normal transformation without creating thickness.
The sphere has a positive-Z polar axis, fixed 16-sector by 8-band topology,
outward counter-clockwise triangles, and unit radial normals. Its XYZ
dimensions are bounding diameters. The fixed 672-vertex sphere payload is
48,384 bytes and is generated once at renderer initialization; no frame
performs tessellation. The plane payload is 432 bytes. All built-ins use exact
zero primary and secondary coordinates, a disabled `[1, 0, 0, 1]` tangent,
and white vertex color.
A missing asset uses its exact explicit built-in fallback, and a resident
asset retains precedence.

The baseline shades materials with independently bounded sets of up to four
directional and four point definitions in stable entity-ID order. Local
negative Z is the directional emission axis, so transformed positive Z points
from the surface toward that source. A point source uses its extracted world
translation and capped inverse-square attenuation
`min(intensity / max(distance_squared, 1e-6), 1)`; exact source/fragment
coincidence and finite-input f32 squared-distance overflow contribute zero.
Active definitions use one bounded direct Cook-Torrance metallic-roughness
response: GGX distribution, Schlick-GGX Smith visibility, Schlick Fresnel,
default dielectric normal reflectance `0.04` with optional bounded imported
IOR-derived and ratified specular-strength/color composition, a metallic base-
color reflectance blend,
and an energy-conserving Lambert diffuse split. Perceptual roughness has a
`0.05` distribution floor for numerical safety. Contributions and their sum
are clamped in linear color space, and alpha remains unchanged.
Zero-intensity definitions count toward their kind's capacity but are inactive.
Only a scene with no active definition of either kind bypasses lighting and
preserves exact base RGBA. A resident GLB mesh supplies its imported base
color, optional base-color, metallic-roughness, and tangent-space normal
textures, an optional emissive texture, metallic, roughness, normal scale, and
core unit-bounded emissive RGB plus an optional finite non-negative ratified
emissive-strength multiplier
when the entity has no explicit material. The shader samples base color as
`Rgba8UnormSrgb`, samples emissive as `Rgba8UnormSrgb`, samples the data roles
as linear `Rgba8Unorm`. Each role retains one bounded core glTF sampler
descriptor independently. Omitted fields use linear/repeat compatibility;
nearest-family mip modes select nearest and linear-family mip modes select
linear because only one image level is retained. The renderer indexes one
fixed initialization-owned 36-sampler table and never allocates a per-asset
sampler or cache entry.
Sampled base RGBA multiplies the numeric base-color factor and interpolated
primary linear vertex RGBA before either shading path. Omitted imported color
is white. Imported `OPAQUE` coverage ignores that multiplied alpha and
emits alpha one. Imported `MASK` coverage discards a fragment when the
multiplied alpha is below its finite non-negative cutoff (default `0.5`),
before any color, depth, identity, or normal output; equality survives and
emits alpha one. An explicit scene material disables imported coverage and
retains its existing alpha. `BLEND` remains unsupported. Imported materials
default to single-sided rendering: omitted or false `doubleSided` selects a
fixed CCW back-cull pipeline. Explicit true selects a fixed shared-layout
unculled pipeline and reverses both completed geometric and tangent-mapped
shaded normals on back faces before observation and lighting. Built-ins,
authored primitive fallbacks, and explicit scene materials remain unculled
without imported face correction. Pipeline selection is per draw in stable
order; the renderer owns exactly these two fixed instances and no asset-keyed
pipeline cache. A material may select the ratified `KHR_materials_unlit`
extension only through consistent non-empty unique top-level declarations,
declared actual extension members, and an exact empty material marker. That
selected imported path emits only sampled
base color multiplied by its numeric factor, independently of active direct
lights. Normal, metallic-roughness, and emissive fallback values and textures
remain strictly validated and lifecycle-accounted but visually inert. An
explicit scene material disables the imported unlit selection. The
same material may not also carry the supported
`KHR_materials_emissive_strength` extension. That extension requires the same
strict declaration contract, retains optional finite non-negative
`emissiveStrength` with an exact one default, and validates its supported field
before a wider payload can become unsupported. A material may also select
ratified `KHR_materials_ior` through that declaration contract. Its optional
finite f32 value defaults to `1.5` and must be exact zero or at least one; zero
maps to angle-independent dielectric reflectance one, while other values use
f64 `((ior - 1) / (ior + 1))^2` derivation before a finite unit-f32 result is
retained. IOR may not coexist with unlit or
`KHR_materials_pbrSpecularGlossiness`, and its supported field is validated
before wider-payload classification. Only selected imported metallic-
roughness direct lighting uses retained IOR. A material may additionally select
ratified `KHR_materials_specular`. Its optional finite unit strength defaults
to one and its exact three-channel finite non-negative color defaults to
`[1,1,1]` without an upper bound. It may not coexist with unlit or legacy
specular-glossiness. Linear `specularTexture` alpha multiplies strength and
sRGB-decoded `specularColorTexture` RGB multiplies color; strength RGB and
color alpha are ignored. Each role follows the same bounded embedded-PNG,
sampler, coordinate-set, and texture-transform contract as existing textures.
Dielectric F0 clamps `IOR_F0 * color` per channel before strength
multiplication, f90 equals strength, RGB Schlick drives the lobe, and the
maximum dielectric Fresnel channel controls scalar diffuse energy. Omission,
explicit scene materials, built-ins, missing-asset fallbacks, and proxies
preserve exact dielectric `0.04` and neutral specular factors. A declared
ratified `KHR_materials_clearcoat` object may retain finite unit
`clearcoatFactor` and `clearcoatRoughnessFactor`, both with exact zero defaults.
The fixed independent coat uses IOR `1.5`, white GGX, the geometric normal, and
a Schlick weight from the absolute view-normal cosine. For each active direct
light it attenuates the complete base response and adds the coat lobe; the same
view weight attenuates the no-light compatibility response and emission exactly
once. Factor zero preserves the complete prior path. Linear clearcoat-texture
red multiplies factor, linear roughness-texture green multiplies coat
roughness, and a separately scaled tangent-space coat-normal texture replaces
only the coat normal. Other intensity/roughness channels and coat-normal alpha
are ignored. A missing coat normal remains geometric even when the base normal
is mapped. Unlit, explicit scene
materials, built-ins, fallbacks, proxies, and legacy specular-glossiness do not
gain coat authority. A declared ratified `KHR_materials_sheen` object may
retain exact three-channel finite unit `sheenColorFactor`, default `[0,0,0]`,
and finite unit `sheenRoughnessFactor`, default zero. Direct directional and
point lighting use the selected base shading normal, Khronos Charlie
distribution, fitted visibility, and a `1e-6` roughness floor. The scalar
sheen BRDF is capped pointwise at `1 / PI` before color multiplication; the
complete base response is scaled by `1 - max(sheenColor)` before the colored
lobe is added. This conservative bound deliberately differs from the non-
normative sample renderer and avoids a directional-albedo lookup resource.
Exact zero color preserves the prior path. Clearcoat is applied above the
completed base-plus-sheen response. No-light compatibility, emission, unlit,
scene overrides, built-ins, fallbacks, and proxies gain no sheen effect.
Optional sheen-color sRGB RGB and sheen-roughness linear alpha multiply the
retained numeric factors; color alpha and roughness RGB are ignored. The
declared ratified `KHR_materials_anisotropy` object may retain finite unit
`anisotropyStrength`, default zero, and finite-radian `anisotropyRotation`,
default zero. A selected primitive requires source normal plus tangent or the
existing bounded base normal-texture tangent-generation path. For nonzero
strength, the rotated tangent basis drives the ratified anisotropic GGX
distribution and correlated visibility for direct directional and point
lighting. Its optional linear texture maps red/green into a normalized tangent-
space direction, composes that direction with retained rotation, multiplies
strength by blue, and ignores alpha. A degenerate mapped direction disables
anisotropy for that fragment. Exact zero effective strength takes the accepted isotropic branch. Anisotropy
affects only the base specular lobe; diffuse, IOR/specular, sheen, clearcoat,
emission, no-light, unlit, scene overrides, fallbacks, and observations remain
unchanged.
The
metallic-roughness green and blue channels multiply numeric
roughness and metallic only inside direct lighting; red and alpha are ignored.
A source or bounded generated-tangent TBN perturbs only direct-light response.
Each of the twelve texture roles independently selects `TEXCOORD_0` or
`TEXCOORD_1` and applies its retained finite `KHR_texture_transform` affine
rows. The extension selector overrides the core texture-info selector.
Generated tangents use the sole selected transformed normal-role coordinates.
When base and coat normal roles both need generated tangents, their effective
selector and transform must match exactly or the material is bounded
unsupported. Explicit tangents permit independent retained coordinates.
Emissive texture RGB
is decoded from sRGB, multiplied by the numeric linear emissive factor and
retained strength, then added
after the ordinary metallic-roughness response, and clamped to one without
changing alpha; texture alpha is ignored. Untextured draws use sRGB white
base-color/emissive/specular-color/sheen-color, linear white metallic-
roughness/specular-strength/clearcoat/clearcoat-roughness/sheen-roughness, and
neutral-normal fallbacks. A scene
`MaterialComponent` overrides the whole imported material, disables all twelve
imported texture roles, and
selects zero imported emission.
A built-in or material-free
asset without a scene material uses its existing fallback color with neutral
dielectric parameters `metallic = 0`, `roughness = 0.8`. Cross-surface
emission, ambient, image-based lighting,
shadows, spot lights, configurable point range/radius,
other material texture roles, blending, sorting, HDR, and tone mapping are outside this baseline. A
fixed 960-byte per-draw uniform preserves the complete prior 928-byte prefix,
which preserves the complete prior 912-byte prefix,
which preserves the complete 848-byte prefix,
which preserves the complete 832-byte, 736-byte, 720-byte, 656-byte, 640-byte, 624-byte,
496-byte, and 480-byte model,
view-projection, material-color, identity, directional, point-light,
camera-position, and metallic/roughness/normal-scale/material-flag prefix and
uses the prior camera-position padding lane for emissive strength, appends one
emissive slot whose padding lane carries the imported mask cutoff,
then appends eight padded affine rows in base-color, normal,
metallic-roughness, and emissive order. One optical row carries dielectric F0
followed by three exact-zero padding lanes, and one factor row carries specular
color RGB followed by strength. Four final padded affine rows carry strength
then color texture transforms. One factor row carries clearcoat factor and
roughness followed by two exact-zero padding lanes. Six final padded affine
rows carry clearcoat intensity, roughness, and normal transforms; the coat-
normal padding lanes carry finite scale and role presence. One factor row
carries sheen color RGB and roughness. Four final padded affine rows carry
sheen-color then sheen-roughness transforms. Selector bits 12 through 14
choose secondary coordinates for the three coat roles; bits 15 and 16 choose
secondary coordinates for the two sheen roles. One factor row carries
anisotropy strength, rotation cosine, rotation sine, and exact-zero padding.
Two final padded affine rows carry the anisotropy transform; selector bit 17
chooses secondary coordinates and the first row's padding lane records role
presence.
A fifth definition
of either kind, a degenerate active direction, an active point position, or a
selected camera position outside finite GPU-f32 range fails before GPU
submission.

The fixed imported-material bind group contains twelve texture views and twelve
samplers in twenty-five total entries. Adapter preflight requires at least
twelve sampled textures, twelve samplers per shader stage, and twenty-five bindings per group,
six vertex attributes, and a 72-byte vertex-buffer stride, so an insufficient
adapter fails as structured `UnsupportedCapabilities` before pipeline
construction.

Feature tiers are capability-based:

- Baseline: downlevel/WebGPU-compatible limits, normal bind groups, CPU culling.
- Modern: storage buffers, indirect drawing, compute culling, larger arrays.
- Advanced native: timestamps, multi-draw or subgroup/compression features where proven.
- Browser: experimental with lower budgets and asynchronous APIs.

GPU layouts are explicit and asserted. `bytemuck::Pod` is used only for types with reviewed padding and validity invariants. Readback uses pooled buffers and never blocks render submission for encoding or consumers.

### 4.2 Assets

Runtime assets are immutable and addressed by cryptographic content hash. The
MVP accepts primitives first, then a bounded glTF/GLB subset with finite
positions, optional same-count finite vertex normals, optional consecutive
same-count finite `TEXCOORD_0` and `TEXCOORD_1`, optional same-count finite non-zero `TANGENT`
`VEC4` with exact handedness, one bounded numeric metallic-roughness material
and optional same-count primary linear `COLOR_0` as f32 or normalized unsigned
byte/unsigned short `VEC3`/`VEC4`,
with at most sixteen attribute semantics per primitive,
plus an optional three-channel unit-bounded core emissive factor, optional
finite non-negative ratified emissive strength, and bounded
OPAQUE/MASK alpha coverage plus a strict optional boolean `doubleSided` per
mesh material. The ratified `KHR_materials_emissive_strength`,
`KHR_materials_ior`, `KHR_materials_specular`, `KHR_materials_clearcoat`,
`KHR_materials_sheen`, `KHR_materials_anisotropy`,
`KHR_materials_unlit`,
`KHR_texture_transform`, and `KHR_mesh_quantization`
extensions are the sole
supported extensions. Mesh quantization admits only the declared integer
POSITION/NORMAL/TANGENT/TEXCOORD_n matrix, requires extension-only accessors to
name the extension as required, validates raw accessor extrema and complete
bounded sources, and immediately expands through the fixed f32 vertex ABI;
node dequantization transforms remain excluded. Core normalized unsigned-byte
and unsigned-short coordinate sets do not require the extension. Unlit
retains one typed shading model only after strict declaration,
selected/unused material, and fallback-resource validation. Emissive strength
defaults to one, is retained for selected and unused materials, and is
mutually exclusive with the supported unlit marker. Material IOR, specular,
clearcoat, sheen, and anisotropy objects retain their bounded numeric fields after strict
declaration and coexistence checks. Clearcoat factor and roughness have exact
zero defaults; all three clearcoat texture infos and their root resources are
validated and retained with their ratified channel semantics. Sheen color and
roughness have exact zero defaults; both sheen texture infos and their root
resources are validated and retained with their ratified color-space and
channel semantics. Anisotropy strength and rotation have exact zero defaults;
its optional linear texture retains normalized red/green direction, blue
strength, ignored alpha, independent sampling authority, and a degenerate-
direction zero guard after complete validation. Anisotropy requires source
normal plus tangent or base-normal tangent generation. Texture transform retains
finite offset, rotation, and scale with exact defaults and Khronos
translation-rotation-scale order for the twelve texture-info roles.
Each role retains effective selector zero or one, with extension `texCoord`
overriding core `texCoord`, and requires the selected set on the primitive. The subset also retains
one shared embedded PNG per base-color, metallic-roughness, normal, emissive,
specular-strength, specular-color, clearcoat-intensity, clearcoat-roughness,
clearcoat-normal, sheen-color, sheen-roughness, or anisotropy role. The image subset
is static non-interlaced 8-bit RGB/RGBA, decoded under dimension, pixel,
retained-byte, decoder-working-byte, per-asset, and aggregate CPU limits into
at most twelve immutable RGBA8 role values; a source shared by roles counts once
on CPU. Decoders verify declared and decoded sizes before allocation; expanded
upload vertices always reserve exactly 72 bytes: the accepted 64-byte position,
unit-normal, primary-coordinate, unit-tangent-plus-handedness, and unit-RGBA-
color prefix followed by the secondary coordinate. Missing
non-normal-map tangents use a fixed disabled fallback and missing colors use
white. For a normal-textured primitive, absent source tangents are generated
per expanded corner through exact-pinned corrected MikkTSpace after complete
source and material validation. Absent source normals use the existing flat
normal and cause any validated source tangent to be overwritten. Two checked
pre-library guards cap the sum of cubed exact welded-key multiplicities at
268,435,456 and nine times degenerate-face count times good-face count at
16,777,216. Missing or unsuitable generated output rejects before immutable
adoption. Generated tangent work keys and MikkTSpace input use the sole
selected transformed normal-role coordinates. Base and coat normal roles must
select the same effective coordinate stream when source tangents are absent;
otherwise admission is bounded unsupported. Both stored coordinates and
explicit source tangents stay unchanged. Every active role's affine evaluation is
checked over all expanded coordinates; a non-finite product or sum rejects
before immutable adoption. The local service
owns bounded CPU asset state and explicitly forwards immutable upload jobs into
renderer-owned mesh and unique content-hash-and-role texture residency; neither patches nor frames
perform implicit asset work. A caller may explicitly evict every CPU record,
queued source, decoded mesh/texture, pending upload, resident mesh, and shared
GPU role texture for one content hash while leaving logical world references,
revision, replay, hash, and frame identity unchanged. Unrelated queues retain
their order; GPU destruction may complete after already-submitted work.
Recovery preserves logical content references but starts CPU and GPU asset
state empty, so callers must rehydrate exact matching bytes before dependent
rendering resumes. An opt-in storage adapter can retain
one exact source in a separate immutable bounded file, but it neither maps that
file to recovery state nor decodes, imports, uploads, or schedules the source.
Unknown or wider extension payloads, including texture-coordinate selectors
above one or future transform properties, and valid out-of-subset image features
produce structured diagnostics or approved proxies; malformed declaration,
unlit or texture-transform marker, normal, tangent, declared or selected texture-coordinate, primary-color, material, image, or over-
limit data cannot proxy.
Aggregate asset status includes optional monotonic oldest-import and
oldest-upload ages without exposing source bytes, mesh keys, texture content,
or backend handles. Processing and explicit eviction remove matching age state
with the existing queue entry.

The accepted post-MVP scene-import direction keeps authored hierarchy inside
these same boundaries. The CF086 bounded decoder retains one immutable selected
default-scene blueprint beside decoded meshes, with exact blueprint bytes
included in per-asset and aggregate CPU residency. The assets crate exposes
that immutable value; a pure `cogniform-procedural` compiler converts one
caller-namespaced instance into ordinary `Create` and `Reparent` operations
without world, renderer, I/O, time, or entropy access. The engine later
composes lookup, compilation, and ordinary gateway admission without owning
graph or identity semantics.
Every reachable source node receives a deterministic stable world identity;
nodes that reuse one mesh share the existing content-hash-and-mesh key without
sharing entity identity. The first subset requires a selected default scene,
validates the complete strict-tree collection under explicit scene, node,
depth, and instance limits, and maps only finite translation, finite non-zero
rotation, and strictly positive finite scale. Renderer-owned virtual nodes,
opaque asset-scene world components, node matrices, signed or zero scale,
cameras, skins, animation, node metadata, and implicit apply/upload remain
excluded. Ordinary patch preflight, logical hashing, replay, extraction,
eviction, and exact-hash rehydration remain authoritative. See
[ADR 0084](../adr/0084-bounded-gltf-scene-import-identity.md). The current
runtime exposes the immutable selected-scene blueprint; pure patch compilation
and local-service application remain subsequent slices. See the
[CF086 evidence and limits](../assets/scene-blueprint.md).

Built-in procedures are pure synchronous preparation functions. The local
service executes a supported typed request under active runtime limits and
admits its canonical output through the existing patch gateway. Procedure
requests have no world, renderer, I/O, time, or entropy authority; only the
accepted output patch and receipt enter replay. Consequently procedure output
inherits ordinary atomicity, delivery, idempotency, extraction, and recovery
semantics without creating a second mutation path.

USD remains an offline authoring boundary. KTX2, mesh optimization, spatial acceleration, and shared-memory delivery are later measured additions rather than foundation dependencies.

## 5. Security and reliability

All agent data, labels, assets, procedures, and transport messages are untrusted. The security baseline includes:

- pre-decode byte caps, bounded collections/nesting, entity/operation/pixel quotas;
- strict asset decoded-size, vertex/index, texture, generated-tangent work,
  and GPU-residency limits;
- explicit content-hash-wide asset reclamation with exact released-resource
  accounting and no hidden retry or pressure policy;
- no arbitrary native shaders or plugins;
- stable ownership scopes and expected generation/revision checks;
- scene text treated as data with provenance, never privileged instructions;
- zero or reinitialize recycled observation buffers before crossing trust scopes;
- validate exact observation kind, count, canonical value layout, envelope
  length, and metadata-bound integrity before allocating decoded payload
  vectors; require transports to cap frames before buffering;
- validate each completed compiler result against its schema version, complete
  result bounds, nested patch bounds, field roles, canonical order, unique
  keys, outcome shape, canonical encoded bytes/nesting, and source revision
  before return; CF044 installs the negotiated local-session bounds into the
  compiler before semantic work, and later adapters must repeat validation
  under their own declared limits;
- read local frame headers into fixed storage and reject invalid correlation,
  section layout, arithmetic, and independent control/bulk/total bounds before
  declared body allocation; retain only stable I/O categories on failure;
- append-only replay integrity, bounded integrity-checked recovery envelopes,
  create-new bounded recovery and exact-hash asset-source files with
  path-redacted failures, and secret-free canonical events;
- optional Wasm/model execution isolated behind explicit capability and resource limits.

Failure behavior is controlled: invalid requests do not mutate state; device
loss terminates the affected instance cleanly; lower-level replay inspection
stops at the last verified entry; complete service restoration rejects any
invalid tail before GPU initialization; optional observers/models degrade
without affecting world or render correctness.

## 6. Performance and observability

Measure latency as separate spans: decode, validate, compile, patch validate,
patch commit, transform propagate, render extract, upload, asset eviction,
encode, GPU frame, observation copy, feedback enqueue, and delivery. Relevant
spans carry request, transaction, revision, frame, and agent identifiers with
bounded cardinality. The current caller-driven service implements only
on-demand aggregate oldest-pending age for its four bounded work lifecycles.
Those values use a monotonic process-local clock, are sampled only by status or
debug inspection, and never enter durable or causal identity. Active-operation
spans, exporters, logging, alerts, and production thresholds remain deferred.

The controlled `world-create-empty-v1` fixture also has an opt-in CLI
schema-version-one JSON view. It reports fixed fixture/profile/sample metadata
and integer nanosecond distributions, declares `informational_only: true`, and
includes no hardware identity or upload behavior. The default human report is
unchanged. This view does not establish a performance threshold or replace a
dated controlled baseline.

The canonical `canonical-mvp-v1` scenario has a separate opt-in CLI
schema-version-one JSON proof. It identifies the fixed 64x64 profile, selected
backend-neutral adapter, successful revision/query/observation evidence, stable
IDs, pixel probe, and matching live/replayed hashes. Serialization finishes
only after the complete scenario succeeds. The default human report remains
unchanged; there is no automatic upload, exporter, or background collection.

The `headless-reference-v1` rendered example has one CLI schema-version-one
manifest joining four diagnostic PNGs to their fixed dimensions, adapter, and
frame/revision/camera/extraction causality. The display transformations are
documented and deterministic for one completed frame, but they are not numeric
observation envelopes or cross-adapter screenshot baselines. Output is
create-new and local; adapter identity can fingerprint the host and no upload
is automatic.

The `canonical-mvp-render-v1` diagnostic has a separate CLI schema-version-one
manifest. It joins the canonical revision-two entity identities and matching
live/replayed logical hashes to four image observations. Because the service
produces one requested payload per render, each file retains its own
observation and strictly increasing frame ID while all four require the same
camera and scene revision. The PNG transformations and local create-new limits
match the fixed rendered example; this is not a same-frame, numeric,
conformance, or release format.

Research targets such as 60 Hz, 3 ms p95 CPU engine work, 8 ms p95 GPU time, 8 ms for 1,000 simple operations, 30 ms for 10,000 operations, one-frame commit-to-visibility, and near-zero hot-path allocations are hypotheses until reference hardware and fixtures are recorded. Correctness gates land before performance gates; thresholds cannot be silently weakened.

## 7. External interfaces

The public surface stays small: apply imagination, apply a supported built-in
procedure through an ordinary patch, apply patch, query scene,
request observation, subscribe to bounded feedback, explain compilation,
explicitly encode or decode one bounded schema-version-one compilation result,
explicitly encode or decode one bounded metadata-bound observation payload,
explicitly frame schema-owned control bytes or complete observations over a
caller-owned synchronous local stream,
explicitly encode or decode one bounded direction-specific local-session
control message without executing it, including version-two imagination and
compilation-result roles,
execute one bounded caller-driven local session over an owned service without
opening an endpoint or starting an automatic loop,
serve one bounded inherited-stdio MCP connection as either an exact 2025-11-25
session or exact self-contained 2026-07-28 requests, with exact-revision query,
semantic imagination, direct atomic patch, and bounded observation tools plus
one latest-value canonical observation resource,
capture complete or exact-revision local recovery state, restore it into a
fresh service, explicitly persist/load one immutable local recovery file or
one independent exact-hash asset-source file, inspect one recovery file through
the complete CPU restoration preflight without GPU initialization and emit an
optional versioned CLI JSON report, inspect one asset-source file through its
bounded exact-hash load without decoding or GPU initialization and emit an
optional versioned CLI JSON report, run the
controlled CPU measurement with an
optional versioned CLI JSON report, run the canonical unattended scenario with
an optional versioned CLI JSON proof, render one fixed reference frame into a
create-new local diagnostic PNG/manifest set, render four separately causal
canonical-scenario observations into another create-new diagnostic set,
revert live recorded state,
resolve assets, and explicitly evict one content hash from CPU/GPU residency.
Initial implementation can use in-process Rust types and canonical JSON
fixtures. CF045 supplies the first narrow MCP stdio adapter after the core
semantics were tested, CF046 adds only the existing bounded patch contract,
CF047 composes one bounded observation request with one retained resource, and
CF048 refreshes its SDK while keeping the accepted 2025 wire and lifecycle
fixed. CF049 makes every tool's discovery output schema conform to its actual
structured results and adds bounded workflow instructions. CF054 activates
only the SDK's exact 2026-07-28 discovery/per-request lifecycle while retaining
the same surface, bounds, and authority. CF064 adds only three immutable CLI
launch profiles shared by both stdio roots; omission remains 64x64 and no
profile field enters either protocol.
CF081 adds only the fixed `render-example` CLI diagnostic; no file shape enters
the engine, renderer, observation, local-session, or MCP public contracts.
CF082 adds only the service-backed `render-scenario` CLI diagnostic and reuses
the existing canonical scenario and observation calls; no new file shape
enters those reusable contracts.
CF083 adds only an optional `presentation: "png"` field to the existing MCP
observation call. It returns diagnostic image content beside the unchanged
latest canonical resource and does not add a tool, resource type, renderer
behavior, file output, or remote authority.
Protobuf/gRPC, MCP HTTP/authentication, resource templates, subscriptions,
notifications, history, model features, local shared memory, and QUIC remain
separate future adapters.

Public schemas always declare version, maximum encoded/decoded size, collection/string/nesting limits, unknown-field behavior, and asset references separate from bulk bytes.

## 8. Delivery and CI constraints

The repository remains Apache-2.0. Pull requests are small, dependency ordered, locally verifiable, and avoid public APIs whose invariants are not yet tested.

Default pull-request CI uses one standard Linux runner and one quality job: workflow validation, formatting, Clippy with warnings denied, workspace tests, and docs. It has an explicit timeout, cancels superseded runs, performs no paid/external calls, and uploads no routine artifacts. Cross-platform builds, GPU validation, fuzzing, performance runs, and release packaging are separate risk-triggered or manual workflows. Paid larger runners are prohibited by policy; GPU work requires an explicitly configured self-hosted runner.

## 9. MVP acceptance matrix

| Capability | Acceptance evidence |
|---|---|
| Stable identity | Entity deletion/reuse and serialization never expose/reassign an ECS handle as external identity |
| Atomic transaction | Any invalid operation rejects the complete patch and preserves prior revision/hash |
| Idempotency | Repeated key returns the same receipt without duplicate mutation |
| Compilation result contract | Exact compiled and unresolved schema-version-one LF fixtures round-trip under explicit encoded, nesting, logical, text, decision, unresolved, and nested-patch bounds; noncanonical bytes, unsupported/unknown fields or codes, invalid roles/order/duplicates/outcomes/revisions, and substitutions reject; compiler normalization and patch bytes remain unchanged while moved public names retain source-path re-exports |
| Local imagination session | Exact version-one bytes remain fixed; version-two hello negotiates and pre-installs compilation bounds, semantic submission returns every admission plus exact compiled/unresolved completion and replay, submitted identity/revision roles are bound, mixed command supersession preserves FIFO position, and no over-limit or replay path duplicates compilation or mutation |
| Hierarchy | Cycles/depth violations reject atomically; propagation order is stable |
| Replay | Repeating accepted canonical events yields the exact logical hash |
| Restoration | A bounded integrity-checked recovery envelope round-trips exact replay/frame state; the decoded complete point restores logical/replay state and continues frame/revision causality in a fresh service |
| Historical fork | An exact retained revision restores into a fresh service without source mutation or reuse of a frame issued before capture, then continues query/observe/append causality |
| Live revert | A quiescent service builds and validates an exact historical replacement before swap, preserves the source frame frontier, clears named transient/asset state, and continues retained idempotency and ordinary branch append |
| Recovery file | A new immutable local file stores one complete bounded envelope without overwrite; bounded load rejects non-files, growth, corruption, truncation, extension, and over-limit input before restoration |
| Recovery inspection | One explicit CLI path is loaded read-only and passes the same configuration, complete-replay, authoritative-world, logical-hash, and frame-frontier preflight as restoration without adapter selection; default human output is unchanged and optional deterministic schema-v1 JSON remains aggregate and path/payload redacted |
| Controlled measurement | The fixed CPU world fixture retains its human report and emits optional fixed-layout schema-v1 integer-nanosecond distributions that are explicitly informational only and written only after measurement completes |
| Canonical scenario report | The fixed 64x64 end-to-end scenario retains its 19-line human report and emits optional fixed-layout schema-v1 adapter, revision, observation, identity, pixel, and replay evidence only after the scenario succeeds |
| Rendered observation example | One fixed 64x64 reference frame creates color/depth/normal/stable-identity PNG diagnostics and one schema-v1 causal manifest only in an absent directory; valid shapes, conversion endpoints, exact identity mapping, path-redacted preflight, and overwrite refusal are tested |
| Asset source file | A new immutable local file stores one bounded exact-hash source without overwrite; bounded load rejects non-files, growth, substitution, truncation, extension, and over-limit input before explicit rehydration |
| Asset source inspection | One explicit expected hash and CLI path pass the existing bounded regular-file load; the exact human report and optional fixed-layout schema-v1 JSON expose only hash and byte count after success, mutate no file or service, and perform no format decode or GPU work |
| Headless render | Outward-wound reference cuboid plus extracted plane, sphere, and bounded direct metallic-roughness directional/point-lit scenes render without a visible window |
| Machine outputs | Entity-ID probes are exact; exact no-active-light and imported-unlit color plus tolerant direct-material color/depth and quantized outward built-in, source-wound asset, or imported-smooth world-space normals meet declared tolerance |
| Causality | Receipt, extracted revision, rendered frame, observation, and visibility metadata agree |
| Observation payload envelope | All five payload kinds round-trip fixed version-one layouts; bounds, canonical values, metadata substitution, truncation, extension, and every-byte corruption reject before decoded output is returned |
| Local stream framing | Fixed version-one control and observation frames round-trip under short/interrupted I/O; header limits reject before body reads, clean EOF differs from truncation, back-to-back boundaries survive, and malformed/corrupted/substituted input returns no frame |
| Local-session messages | Every schema-version-one client/server variant round-trips exact LF bytes; direction, version, unknown fields, noncanonical bytes, nesting, substitutions, nested values, receipt roles, frame kind, and effective limits fail closed before returning a message |
| Local-session executor | One caller-driven service session negotiates field-wise limits, preserves exact patch/observation correlations through deterministic bounded advancement, emits stable failures, and closes only when quiescent |
| Local stdio session | Exact arguments and redirected streams are checked before adapter selection; immediate EOF is a clean no-op, while complete-session EOF, truncation, corruption, service/executor failure, deadline, write, and flush failures terminate with stable redacted diagnostics and no whole-frame retry |
| MCP stdio adapter | Exact byte-compatible 2025-11-25 initialization or self-contained 2026-07-28 discovery/direct requests; one pinned connection era; exact per-request modern protocol/capability validation; no advertised extensions or Tasks; exact 508-byte workflow instructions; complete modern result/server-identity/zero-lifetime private-cache roles with legacy omission; exact deterministic query/imagination/patch/observation metadata with closed mutually exclusive success/error schemas and complete stable error vocabularies; incremental input and encode-before-output bounds; one active request plus one decoded pending message; exact matching pre-response cancellation with response suppression and terminal no-later-dispatch semantics; response-through-flush treatment of wrong/missing/late cancellation; cooperative observation polling with prior-resource preservation; lazy serialized service access; exact query/application/replay/observation roles; direct atomic camera-capable patch application; one latest-value canonical binary resource with exact-URI read and atomic replacement; optional independently bounded diagnostic PNG content for four image observation kinds with omission compatibility, visibility rejection, and prior-resource preservation; stdout purity, EOF, invalid-direction, mixed-era, and redacted transport failure behavior pass through official-SDK, raw-wire, and legacy/modern controlled CLI child tests |
| Source candidate | One clean direct annotated-tag commit repeatedly produces the same bounded uncompressed tar under the recorded Git implementation and one exact SHA-256 sidecar; independent raw verification proves stable tag/HEAD identities, the sole commit PAX value, canonical termination, exact portable inventory/blob/mode/owner/time roles, mandatory offline source content, public-safe actual bytes, and fail-closed cleanup without extraction or publication |
| Package candidate identity | Every explicit workspace member inherits `0.1.0-rc.1` and remains non-publishable; every local crate edge has one exact path-bound shared requirement; every first-party lock entry is source-less at that version; disposable drift cases and the live inventory pass without network access |
| Release integrity and support | The future prerelease contract requires release immutability, draft-first exact two-asset assembly, six separately authorized live gates, release and per-asset attestation checks, independent SHA-256 verification, and a latest-candidate-only support lifetime without claiming that a release exists |
| Overload | Queue capacity stays bounded and each delivery semantic behaves as documented |
| Pending-work age | Empty command/observation/import/upload lifecycles report no age; admitted work reports deterministic monotonic oldest age, and replacement, duplicate, rejection, processing, eviction, error, and delivery preserve exact lifecycle semantics without entering durable state |
| Asset safety | Hash mismatch, oversized geometry/image decode, malformed PNG, malformed source tangent, exceeded generated-tangent work, unsuitable generated output, sampler or texture-role failure, and unsupported features fail with structured diagnostics |
| Asset resolution | The local service explicitly imports and uploads bounded content-addressed meshes and role-separated textures; recovered logical references remain unavailable until exact-hash rehydration without another world mutation |
| Asset eviction | One explicit content-hash operation releases exact queued/CPU/upload/GPU mesh and shared-texture capacity while preserving unrelated order, logical references, revision, replay, hash, frame frontier, and later exact-hash rehydration |
| Procedure composition | The local service produces deterministic stable IDs, queues an ordinary generated patch without immediate mutation, and preserves query/replay/hash/idempotency behavior across restoration |
| End to end | Canonical room/table/light/camera scenario passes unattended and its human and schema-v1 JSON modes prove the same causal result |

## 10. Open decisions

CF009 resolves the initial candidate packaging and validation profile in
[ADR 0010](../adr/0010-source-first-release-profile.md): source-first, no
publication during implementation, and one controlled Windows/Vulkan runtime
entry with Ubuntu CPU build/test evidence. CF050 implements the bounded local
archive preparation and verification prerequisite in
[ADR 0050](../adr/0050-deterministic-source-candidate-archive.md), and CF051
sets the still-unpublished non-publishable workspace candidate identity under
[ADR 0051](../adr/0051-version-source-candidate-without-publication.md). CF052
defines immutable draft-first publication, consumer verification, and the
latest-candidate support lifetime in
[ADR 0052](../adr/0052-immutable-source-release-and-support-contract.md).
Repository-setting mutation, annotated tagging, real archive generation,
draft creation, upload, and publication remain separately approved. Wider
GPU/driver support, prebuilt
artifacts, additional material texture roles or the remaining visual-quality surface, remote
protocol/authentication, configurable or multi-client endpoint lifecycle, tenancy, durable or multi-value observation retention, automatic startup,
recovery-to-asset catalogs and automatic rehydration, mutable/persistent
snapshot registries, crash-atomic latest pointers, automatic
device recreation, in-place revert automation and branch coordination, log
rotation, recovery-inspection profile selection, broader diagnostic schemas,
including schemas beyond the versioned recovery, controlled-measurement,
canonical-scenario, asset-source-inspection, rendered-example, and canonical-
scenario-rendered-bundle CLI reports, and model policy remain
explicitly open.
Defaults in the roadmap are
planning assumptions, not production commitments.

## 11. Verified foundation references

- `wgpu` 30.0.0: <https://docs.rs/crate/wgpu/latest>
- `winit` 0.30.13: <https://docs.rs/crate/winit/latest>
- `hecs` 0.11.1: <https://docs.rs/crate/hecs/latest>
- `glam` 0.33.2: <https://docs.rs/crate/glam/latest>
- Rust 2024 edition: <https://doc.rust-lang.org/edition-guide/rust-2024/index.html>
- GitHub Actions billing and standard-runner policy: <https://docs.github.com/en/billing/concepts/product-billing/github-actions>
- GitHub immutable-release and consumer-verification contracts:
  <https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases>
  and
  <https://docs.github.com/en/code-security/how-tos/secure-your-supply-chain/secure-your-dependencies/verify-release-integrity>
- OpenSSF OSPS Baseline 2026.02.19 release-integrity and support controls:
  <https://baseline.openssf.org/versions/2026-02-19>
- glTF 2.0.1 default tangent generation guidance:
  <https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html>
- `bevy_mikktspace` 1.0.0:
  <https://github.com/bevyengine/bevy_mikktspace>

## Aggregate texture residency regression

Run `cargo test -p cogniform-assets --locked --offline textured_glbs_recover`.
Two GLBs each retain 216 geometry bytes and 16 RGBA bytes. Both fit a 464-byte
store. With a 463-byte limit the second import is rejected, its pending bytes
are released, and the first upload remains readable. Evict the rejected record
and the resident asset before retrying. An upload snapshot held by the caller
retains its original pixels after eviction. Store occupancy therefore measures
store-owned data only. The test covers both queue orders and returns occupancy
to zero. It needs no renderer or external files.
