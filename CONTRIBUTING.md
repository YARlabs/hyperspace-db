# Contributing to HyperspaceDB

By submitting contributions to HyperspaceDB, you agree that your contributions will be licensed under the project's MIT License.

## 🛠 Development Setup

1.  **Toolchain**: `rust-toolchain.toml` pins the nightly compiler; `rustup` installs it on the first build:
    ```bash
    rustup toolchain install
    ```
2.  **Helpers**: We use `just` for task management:
    ```bash
    cargo install just
    ```
3.  **Build**:
    ```bash
    just build
    ```

4.  **Python SDK**:
    ```bash
    cd sdks/python
    python3 -m venv venv
    source venv/bin/activate
    pip install grpcio-tools grpcio protobuf
    ./generate_protos.sh
    ```

5.  **TypeScript SDK**:
    ```bash
    cd sdks/ts
    npm install
    npm run build
    ```

## 🧪 Testing

We value stability and reproducibility. Please ensure all tests and benchmarks compile and pass across the full workspace before submitting a PR:
```bash
# Verify workspace compilation
cargo check --workspace

# Run all workspace unit and integration tests
cargo test --workspace

# Crash recovery: kills a writer at random moments. Run it after any storage change
cargo test -p hyperspace-server --test crash_recovery

# Known vulnerabilities in dependencies (accepted ones are listed in deny.toml)
cargo deny check advisories

# Run tests in release profile (matches production release pipeline)
cargo test --workspace --release

# Validate that performance benchmarks compile cleanly
cargo bench --bench graph_vs_dual --no-run

# Verify v4.3.0 parallel build connectivity, FlatLayer0 immutability, and update_storage invalidation
cargo test -p hyperspace-index --test parallel_build_and_flat_l0_test
```

## 📜 Code Style & Lints

We adhere strictly to zero-warning standards across the entire workspace:
```bash
# Check formatting
cargo fmt --all -- --check

# Strict Clippy validation for all crates, targets, and features
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Pedantic Clippy validation on test suites
cargo clippy --tests --workspace -- -W clippy::pedantic
```

To auto-format changes:
```bash
cargo fmt --all
```

## 📐 Adding New Metrics

To implement a new metric:
1.  Implement `Metric<N>` trait in `crates/hyperspace-core/src/lib.rs`.
2.  Implement `distance`, `validate`, and quantized distance methods (`distance_quantized`, `distance_binary`).
3.  Register alias and instantiation logic in `crates/hyperspace-server/src/manager.rs`.
4.  Add unit/integration tests in `crates/hyperspace-core/src/tests.rs` and related crates.

## 🧠 Cognitive SDK Development

If you are contributing to the **Cognitive Math SDK** or the **Heterogeneous Tribunal Framework**:
1. Add core math to `crates/hyperspace-sdk/src/math.rs` in Rust.
2. Mirror the functionality to Python (`sdks/python/hyperspace/math.py`) and TypeScript (`sdks/ts/src/math.ts`).
3. If adding a new multi-agent evaluation metric (e.g. `evaluate_claim` for the Tribunal Router), ensure it leverages the Graph Traversal API efficiently and is added symmetrically across the `agents` module in all SDKs.

## 🕸️ Contributing to the Native Vector-Graph (KAG) Subsystem

If you are extending the **Native Vector-Graph (KAG)** engine:
1. **Core Data Structures** (`crates/hyperspace-core/src/graph.rs`):
   - `CompactEdge`: 12-byte packed edge structure (`target_node: u32`, `relation: u16`, `weight: f32`). Always maintain 12-byte struct alignment.
   - `DynamicGraph`: Fine-grained concurrent adjacency list used for ingestion and dynamic edge updates.
   - `CsrGraph`: Static, read-optimized Compressed Sparse Row layout for contiguous L1/L2 cache prefetching and sub-microsecond reachability queries.
2. **Adding Metadata Induction Rules**:
   - New declarative rules belong in `GraphEngine::induce_from_metadata` in `crates/hyperspace-core/src/graph.rs`.
   - Ensure rules are bidirectional when symmetric, and respect fanout bounds (e.g. max 16 clique neighbors for `exact_match`) to avoid quadratic edge explosions.
3. **Thread-Per-Core Integration** (`crates/hyperspace-server/src/sharded_engine.rs`):
   - Every `ShardedCollection<M>` maintains an `Arc<GraphEngine>`.
   - Always translate user 32-bit hash IDs through `self.to_graph_id(user_id)` and `self.to_user_id(graph_id)` (`DashMap<u32, u32>`) to ensure dense $0 \dots N$ CSR arrays without allocating gigabytes of empty row offsets.
   - Changes must persist to `graph_id_map.json` and `graph.csr` upon collection flush.
4. **Validation**:
   - Run graph unit tests: `cargo test -p hyperspace-core --lib graph`
   - Run empirical benchmark: `python3 benchmarks/run_all_collections_kag_benchmark.py --rounds 10`

## ⚡ Hardware Acceleration & SIMD Development

If you are contributing to low-level mathematical kernels or storage acceleration:
1. **Dynamic SIMD Kernels (`crates/hyperspace-core/src/simd.rs`)**:
   - Explicit target features: Use `#[target_feature(enable = "avx512f")]`, `#[target_feature(enable = "avx2,fma")]`, and `#[target_feature(enable = "neon")]`.
   - Never assume pointer alignment: always use unaligned vector loads (`_mm512_loadu_ps`, `_mm256_loadu_ps`, `vld1q_f32`) so distance kernels can run directly over unaligned slices of memory-mapped or RAM storage.
   - Dual/Quad accumulators: Unroll loops by at least 2 to 4 vector registers to break latency chains and maximize instruction-level parallelism (FMA pipelining).
   - Zero-padded 16-element alignment: For dimensions that are not naturally multiples of 16 (such as 33D Lorentz or 801D Hybrid), treat spatial blocks as 16-aligned segments (e.g. 32 spatial coordinates = $2 \times 16$ floats) to achieve zero scalar loop remainder.
   - Cross-manifold early abandon: For hybrid manifolds, test threshold bounds immediately after the primary subspace (e.g. hyperbolic head) before computing secondary coordinate spaces (e.g. Euclidean tail).
   - Numerically stable hyperbolic forms: Always use displacement-scaled difference forms ($\cosh(d) = 1 + \frac{1}{2}(\|\Delta\mathbf{x}\|^2 - \Delta t^2)$) instead of naive Minkowski subtraction ($t_u t_v - \mathbf{x}_u \cdot \mathbf{x}_v$) to eliminate catastrophic floating-point cancellation when $t \gg 1$.
   - Series approximations: Use branchless polynomial or Puiseux expansions (e.g. `acosh_from_cosh`) for small arguments $x < 0.0625$ to eliminate transcendental function calls (`ln_1p`, `acosh`) from hot traversal paths.
   - Zero-copy byte-to-byte SIMD kernels: Implement direct `(&[u8], &[u8])` distance functions (`l2_sq_pair_dispatch`, `lorentz_f32_bytes_pair_thresh`, `hybrid_f32_bytes_pair`, `sq8_lorentz_bytes_pair`) so HNSW heuristic pruning (`select_neighbors`, `prune_connections`) can evaluate vector candidates directly from `StorageView` without unpacking into `Vec<f32>` or intermediate `memcpy`s.
   - 2-checkpoint ADSampling: For high-dimensional spaces, use at most 2 checkpoints (50% and 75% of dimension) with precomputed constant slack bounds (`0.65 * t` and `0.92 * t`), avoiding per-64-float reductions and runtime `sqrt` calls.
   - Fused SQ8 integer dot accumulation: Use fused integer pipelines (`vmull_s8` + `vmlal_s8` + `vpadalq_s16`) for combined dot product and squared-norm calculations (`sq8_dot_and_qsq`), cutting FP FMA ops in half and scaling once at the end.
   - 8-byte packed candidates: Always pack priority queue elements as `#[repr(C, align(8))] Candidate { id: u32, distance: f32 }`, leveraging `as_u64()` transmutation on little-endian CPUs to turn heap comparisons into single 1-cycle integer instructions while halving queue memory.
   - Support `HS_SIMD` override: All dispatch logic must respect `detect()` and runtime override for A/B testing (`HS_SIMD=scalar|avx2|avx512|neon`).
2. **Zero-Allocation Scoped Storage Views (`crates/hyperspace-store/src/mmap_impl.rs`)**:
   - Hold a single `StorageView` across inner traversal loops (`select_neighbors`, `prune_connections`, zoom-in) rather than calling atomic `segments.load()` per candidate.
   - Provide zero-alloc direct decoding in `load_node_coords_f32` into caller-provided scratch buffers (`out: &mut Vec<f32>`).
3. **Batched Positional I/O (`crates/hyperspace-store/src/uring_io.rs`)**:
   - The `io-uring` feature is Linux-only. All callers must use `read_batch_at` or `read_raw_batch_at` with zero-cost fallback to `pread` on other platforms.
   - Buffer lifetimes: Memory passed to submission rings must remain valid until completions are reaped (`submit_and_wait`).
3. **Multi-Socket NUMA Placement (`crates/hyperspace-server/src/numa.rs`)**:
   - Always filter detected socket CPU lists against the active process affinity set (`sched_getaffinity`) to respect container cpusets and `taskset`.
   - Thread placement must be configurable via `HS_NUMA=0`.

## 📊 Adding Quantization Modes

To implement a new quantization mode:
1. Add a variant to `QuantizationMode` enum in `crates/hyperspace-core/src/lib.rs`.
2. Implement encoder in `crates/hyperspace-core/src/vector.rs` (see `QuantizedHyperVector::from_float()` for the SQ8 Anisotropic reference — it uses coordinate-descent refinement with an anisotropic loss $L = \|e_\parallel\|^2 + t_w \cdot \|e_\perp\|^2$).
3. Implement a corresponding zero-copy `distance_bytes_*` method on raw byte slices to avoid heap allocations in the HNSW beam traversal loop.
4. Wire the new variant in `CollectionMetadata::quantization_mode()` in `crates/hyperspace-server/src/manager.rs`.
5. Update `HS_QUANTIZATION_LEVEL` docs in `docs/book/src/quantization.md`.

## 🔌 Creating and Contributing PDK Plugins (`hyperspace-pdk` v4.2.0)

HyperspaceDB extensions follow a `pgrx`-inspired development lifecycle using the Plugin Development Kit (`hyperspace-pdk`).

### 1. Project Layout
External plugins live in standalone crates under `plugins/<plugin-name>/`:
```text
plugins/
├── plugins.toml                # Global catalog and default enable list
├── libhs_git_ast.so            # Compiled shared object (auto-loaded)
└── hs-my-plugin/
    ├── Cargo.toml
    ├── plugin.toml             # Manifest declaration
    └── src/
        └── lib.rs
```

### 2. Configuring `Cargo.toml`
External plugins must compile as `cdylib` and depend on `hyperspace-pdk`:
```toml
[package]
name = "hs-my-plugin"
version = "0.1.0"
edition = "2021"

[lib]
name = "hs_my_plugin"
crate-type = ["cdylib", "rlib"]

[dependencies]
hyperspace-pdk = { path = "../../crates/hyperspace-pdk" }
hyperspace-core = { path = "../../crates/hyperspace-core" }
async-trait = "0.1"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

### 3. Declaring `plugin.toml`
Create `plugins/hs-my-plugin/plugin.toml`:
```toml
name = "my_plugin"
version = "0.1.0"
api_version = 40200
library = "hs_my_plugin"
author = "Your Name <you@example.com>"
description = "Custom vector enrichment and domain procedures"
default_enabled = true
```

### 4. Implementing the Plugin
In `plugins/hs-my-plugin/src/lib.rs`:
```rust
use hyperspace_pdk::prelude::*;

#[derive(Default)]
pub struct MyPlugin;

#[async_trait]
impl HsPlugin for MyPlugin {
    fn manifest(&self) -> PluginManifest {
        hs_plugin_manifest!(
            name: "my_plugin",
            version: "0.1.0",
            author: "Your Name",
            description: "Custom vector enrichment and domain procedures",
            hooks: [HookStage::BeforeInsert],
            procedures: [
                ProcedureSchema {
                    name: "enrich".to_string(),
                    description: "Enrich text and metadata".to_string(),
                    requires_collection: false,
                    input_schema: serde_json::json!({
                        "type": "object",
                        "required": ["input"],
                        "properties": { "input": { "type": "string" } }
                    }),
                    output_schema: serde_json::json!({
                        "type": "object",
                        "properties": { "output": { "type": "string" } }
                    }),
                }
            ]
        )
    }

    async fn before_insert(
        &self,
        _collection: &str,
        _metric: &str,
        _dimension: usize,
        points: &mut Vec<InsertPoint>,
    ) -> Result<(), String> {
        for pt in points.iter_mut() {
            pt.metadata.insert("enriched_by".to_string(), "my_plugin".to_string());
        }
        Ok(())
    }

    async fn call_procedure(
        &self,
        method: &str,
        args: serde_json::Value,
        _ctx: &EngineContext,
    ) -> Result<serde_json::Value, String> {
        match method {
            "enrich" => {
                let input = args.get("input").and_then(|v| v.as_str()).unwrap_or_default();
                Ok(serde_json::json!({ "output": format!("Enriched: {}", input) }))
            }
            other => Err(format!("Unknown procedure: {other}")),
        }
    }
}

// Export dynamic C-ABI symbols
hs_export_plugin!(MyPlugin);
```

### 5. Compiling and Installing
Compile the plugin in release mode:
```bash
cargo build --release -p hs-my-plugin
cp target/release/libhs_my_plugin.* plugins/
```
Start the server with `HYPERSPACE_PLUGINS_DIR=./plugins` or trigger a hot reload via `POST /v1/extensions/reload` without restarting!

## 🤖 Adding Embedding Providers & Built-in PDK Extensions

In HyperspaceDB v4.2.0, the embedding engine is unified inside the **`hs-embed`** PDK plugin (`crates/hyperspace-pdk/src/embed.rs`).
* To add new remote embedding APIs or model architectures, extend `crates/hyperspace-pdk/src/embed.rs`:
  1. Add a variant to `ApiProvider` and `RemoteVectorizer::vectorize` for remote APIs.
  2. Implement any custom manifold normalization logic in `OnnxVectorizer::normalize` or `embed_for_manifold`.
  3. Gate heavy ONNX runtime dependencies behind the `hyperspace-pdk/onnx` cargo feature.
  4. Run `cargo test -p hyperspace-pdk` to verify unit and regression suites.

## 🔐 Zero-Knowledge Encryption & Client SDK Guidelines

If you are contributing to SDK cryptographic features or cognitive memory integrations:
1. **Mathematical Invariance**:
   - For Euclidean and Cosine spaces, only use orthogonal transformations $O(n)$ ($Q^T Q = I$) generated deterministically from the user's master key via seeded QR decomposition.
   - For hyperbolic manifolds, use Lorentz transformations $SO^+(1, d)$ satisfying $L^T \eta L = \eta$ where $\eta = \text{diag}(-1, 1, \dots, 1)$. Never apply naive orthogonal rotations to hyperbolic coordinates as this violates the Minkowski pseudo-norm.
2. **Deterministic Seed Derivation**:
   - Always derive matrix seeds via HKDF-SHA256 from the master secret (`master_key`) and salt (`salt` or collection name). Never rely on non-cryptographic RNGs.
3. **Zero Knowledge Guarantee**:
   - The server engine must **never** receive raw unencrypted vectors or AES encryption keys.
   - Plaintext metadata chunks must be encrypted client-side via authenticated AES-256-GCM before transport.
   - Collections with encrypted vectors/payloads must set `encrypted: true` in `CollectionSchema` to enable dashboard security badges and audit logs.
4. **Autonomous Memory Integrations**:
   - When contributing to `hyperspace-memory-*` or MCP tools, Ebbinghaus temporal decay ($S(t) = S_0 \cdot \exp(-\lambda \Delta t)$) and knowledge superseding (`SUPERSEDES` graph edges) must execute autonomously without calling external LLMs, ensuring sub-5ms operational latency.

## 🚀 Future Roadmap

We focus on building the **Universal Spatial Memory** for AI Agents.

### Phase 1: Ecosystem & Ubiquity (v1.x)
*The goal: Run everywhere RuVector runs, but faster and with better math.*

* **v1.1**: ✅ **Multi-Tenancy (Collections)**. Support for named Collections within a single instance. *Completed.*
* **v1.2**: ✅ **Web Dashboard & Euclidean Support**. Full management UI, L2 Metric support, and Presets. *Completed.*
* **v1.3**: ✅ **Universal TypeScript SDK**. Native bindings for Node.js, Deno, and Bun. *Completed.*
* **v1.4**: ✅ **WASM Core ("Edge Memory")**. Compiling `hyperspace-core` to WebAssembly to run directly in the browser (Local-First AI). Zero latency, zero network calls. *Core implementation ready.*

### Phase 2: Scale & Structure (v2.x)
*The goal: Serverless Economy and Cloud-Native Architecture.*

* **v2.0**: ✅ **Serverless Core**. Idle unloading, cold start, multi-tenancy, and Jemalloc tuning. *Completed.*
* **v2.1**: ✅ **Data-Plane Throughput Upgrade**. Batch search API, Lorentz metric integration, SDK/doc refresh. *Completed.*
* **v2.2**: ✅ **Hyperbolic Graph Traversal API** (planned). Graph-native traversal endpoints and neighborhood/cluster primitives (not fully implemented yet). *Completed.*
* **v2.3**: **Storage Tiering (S3/Blob)**. Automatic backup of idle collections to object storage.


### Phase 3: Collective Intelligence (v3.x)
*The goal: Beyond storage. The "Digital Thalamus" realization.*

* **v3.0-alpha.1**: ✅ **Federated Swarm Protocol & Graph Diagnostics**. Connecting independent HyperspaceDB instances into a decentralized knowledge graph. Allows agents to "share memories" without centralized servers. Also added AI Sleep Mode / Memory Reconsolidation. *Completed.*
* **v3.0-alpha.2**: ✅ **Multi-Geometry Benchmark & SDK Sync**. Graph Diagnostics in SDK, Multi-Geometry Search API, Wasserstein metric (native O(N) 1D), dependency pruning. *Completed.*
* **v3.0-alpha.3**: ✅ **Anisotropic SQ8 & Per-Geometry Embedding System**. ScaNN-inspired coordinate-descent quantization for Cosine/L2 (+5.3% / +3.8% Recall@10). Full embedding service with Local ONNX, HuggingFace Hub, and 6 remote API providers. Documentation overhaul. *Completed.*
* **v3.1.0**: ✅ **Schema-Driven Cascade & MRL**. Transition to `CollectionSchema` for multi-vector support. Native Matryoshka (MRL) cascading for RAM-optimized sub-millisecond search. *Completed.*
* **v3.1.2**: ✅ **DePIN Infrastructure & Zero-Knowledge Privacy**. Unified `hyperspace-miner` node, signed ticket validation, per-byte storage billing, and client-side ZK-encryption. *Completed.*
* **v3.1.3**: ✅ **AsymmetricHybrid801 Quantization & Cognitive MCP**. hardware resource telemetry (`sysinfo`), Zero-RAM Sidecar Payload integration for LangChain/LlamaIndex, and 6 standardized Cognitive Skills tools. *Completed.*

### Phase 4: Thread-per-Core, Hardware Direct I/O & Micro-Architecture Acceleration (v4.x)
*The goal: Reflex-Level Speed, Zero Lock Contention, and Hardware NVMe/SIMD Alignment.*

* **v4.0.0**: ✅ **Thread-per-Core Shared-Nothing Sharding & Direct I/O**. *Completed.*
  - `ShardedCollection` eliminating cross-core lock contention (0 ns lock contention).
  - `DirectVectorStore` hardware page-aligned DMA (`O_DIRECT` / `fcntl F_NOCACHE`), reducing NVMe jitter to < 0.35 ms and MRL cascade tail latency (P99) to 3.14 ms.
  - Hierarchical Spatial AABB index with 95–99.9% candidate pruning (1,774 QPS).
  - Autonomous zero-downtime startup migration engine (`data/` -> `data_v4/`).
  - Production Product Quantization (`hyperspace-core::pq`) with OPQ and RaBitQ 1-bit ADC.
  - Server core ingest rate of 67,500 vec/s and index construction in 78.54 s.
* **v4.1.0**: ✅ **Native Vector-Graph (KAG) Engine & Declarative Induction**. *Completed.*
  - Internalized Property CSR Graph (`DynamicGraph`, 12-byte `CompactEdge`) eliminating dual-database patterns.
  - Explicit edge linking (`link`, `link_batch`, `unlink`) and declarative metadata induction (`path_hierarchy`, `foreign_key`, `exact_match`).
  - Minkowski Light-Cone causal subsumption projection for 33D Lorentz hyperbolic manifolds.
  - Out-of-Core SuperKMeans Streaming Clustering cutting peak memory by 1,000× (58 MB on 10M vectors).
  - Specialized Domain Cognitive SDKs (`chemSDK`, `bioSDK`, `secSDK`, `legalSDK`, `ontoSDK`, `finSDK`).
* **v4.1.0 (Performance Engine)**: ✅ **Hardware-Level Micro-Architecture Scaling**. *Completed.*
  - Dynamic Runtime SIMD Dispatch (AVX-512F / AVX2+FMA / ARM NEON / Scalar).
  - Zero-Copy Inner Search Traversal kernels (`distance_bytes_*`) eliminating heap allocations in HNSW beam descent.
  - 32-Stripe Sharded Payload Storage Index (`ShardedPayloadIndex`) with Linux `io_uring` batched reads.
  - Multi-Socket NUMA-Aware Topology & Core Affinity pinning.
  - Hoisted PQ lookup tables and bounded candidate heaps.
* **v4.1.2**: ✅ **Zero-Knowledge Client Encryption, Vec2Text Defense & Autonomous Agent Cognitive Memory**. *Completed.*
  - Client-Side Isometric Orthogonal $O(n)$ and Lorentz $SO^+(1, d)$ Projections with 100% mathematical recall preservation.
  - Anisotropic noise perturbation suppressing Vec2Text inversion similarity from $0.984$ to $0.038$.
  - End-to-end AES-256-GCM chunk payload encryption and per-collection `encrypted` schema flag.
  - Autonomous Ebbinghaus exponential decay $S(t) = S_0 \cdot \exp(-\lambda \Delta t)$ and temporal superseding via vector-graph edges (<4ms latency, 0 LLM calls).

Join us in pushing the boundaries of hyperbolic vector search!


