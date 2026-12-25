# [H] HyperspaceDB: The Spatial AI Engine

<div align="center">

[![Build Status](https://img.shields.io/github/actions/workflow/status/YARlabs/hyperspace-db/ci.yml?branch=main&style=for-the-badge)](https://github.com/YARlabs/hyperspace-db/actions)
[![Release](https://img.shields.io/github/v/release/YARlabs/hyperspace-db?style=for-the-badge&color=blue)](https://github.com/YARlabs/hyperspace-db/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=for-the-badge)](LICENSE)
[![GitHub Stars](https://img.shields.io/github/stars/YARlabs/hyperspace-db?style=for-the-badge&color=gold)](https://github.com/YARlabs/hyperspace-db/stargazers)
[![Last Commit](https://img.shields.io/github/last-commit/YARlabs/hyperspace-db?style=for-the-badge)](https://github.com/YARlabs/hyperspace-db/commits/main)
[![Contributors](https://img.shields.io/github/contributors/YARlabs/hyperspace-db?style=for-the-badge)](https://github.com/YARlabs/hyperspace-db/graphs/contributors)

[![Rust](https://img.shields.io/badge/Rust-Nightly-orange.svg?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platforms](https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20(ARM64%20%7C%20x86__64)-lightgrey?style=for-the-badge)](Dockerfile)
[![SIMD](https://img.shields.io/badge/SIMD-AVX--512%20%7C%20AVX2%20%7C%20NEON-purple?style=for-the-badge)](BENCHMARK_QUANTIZATION_SWEEP.md)
[![Docker](https://img.shields.io/badge/Docker-Ready-2496ED?style=for-the-badge&logo=docker&logoColor=white)](Dockerfile)
[![SDKs](https://img.shields.io/badge/SDKs-Python%20%7C%20TS%20%7C%20Go%20%7C%20Dart%20%7C%20C%2B%2B%20%7C%20ROS2-00ADD8?style=for-the-badge)](#-sdks-v4x-milestone)
[![MCP](https://img.shields.io/badge/MCP-Supported-10B981?style=for-the-badge)](#-model-context-protocol-mcp)

[![YAR.INK](https://img.shields.io/badge/Docs-YAR.INK-blue?style=for-the-badge)](https://yar.ink/docs/hyperspacedb/what-is-hyperspace)
[![Benchmarks](https://img.shields.io/badge/Benchmarks-YAR.INK-success?style=for-the-badge)](https://yar.ink/docs/hyperspacedb/rag-benchmarks)
[![Security](https://img.shields.io/badge/Security-Policy-red?style=for-the-badge)](SECURITY.md)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen?style=for-the-badge)](CONTRIBUTING.md)
[![Citation](https://img.shields.io/badge/Cite-CITATION.cff-informational?style=for-the-badge)](CITATION.cff)

**v4.3.0** | **The World's First Schema-Driven Spatial AI Engine & Extensible Vector Runtime (`hyperspace-pdk`).**

[Why Spatial AI?](#-why-a-spatial-ai-engine) • [Use Cases](#-use-cases) • [Architecture](#-architecture) • [Benchmarks](#-performance-benchmarks) • [SDKs](#-sdks)

</div>

---

## 🌌 What is HyperspaceDB?

Traditional vector databases were built to search static PDF files for chatbots. **HyperspaceDB is built for Autonomous Agents, Robotics, and Continuous Learning.**

It is the world's first **Spatial AI Engine** — a mathematically advanced memory infrastructure that models information exactly how the physical world and human cognition are structured: as hierarchical, spatial, and dynamic graphs.

By combining **Hyperbolic Geometry (Poincaré & Lorentz models)**, **Lock-Free Concurrency**, and an **Edge-to-Cloud Serverless architecture**, HyperspaceDB allows machines to navigate massive semantic spaces in microseconds, using a fraction of the RAM required by traditional databases.

## 🧠 Why a Spatial AI Engine? (Beyond RAG)

AI is moving from text-in/text-out to autonomous action. Agents need *episodic memory* and *spatial reasoning*. HyperspaceDB provides the primitives to build it:

* **Fractal Knowledge Graphs:** Euclidean vectors fail at hierarchies. Our native Hyperbolic engine compresses massive trees (like codebases or taxonomies) into 64-dimensional spaces, reducing RAM usage by 50x without losing semantic context.
* **Continuous Reconsolidation:** AI agents need to "sleep" and organize memories. With our **Fast Upsert Path**, **CDC Event Streams**, and built-in **Riemannian Math SDK** (Fréchet mean, parallel transport), your agents can continuously shift and prune vectors dynamically.
* **Edge-to-Cloud & Offline-First:** Drones and humanoid robots can't wait for cloud latency. HyperspaceDB runs directly on Edge hardware, using a **Merkle Tree Delta Sync** protocol (`SyncHandshake`, `SyncPull`, `SyncPush`) to asynchronously handshake and sync episodic memory chunks with the Cloud when the network is available.
* **Serverless at Billion-Scale:** HyperspaceDB dynamically unloads idle logic to disk/S3, enabling you to host millions of vectors across thousands of tenants on a single commodity server, acting as the "Neon of Vector Search."

---

## 🚀 Core Pillars (v4.3.0)

<table>
  <tr>
    <td>⚡ <b>Connected Parallel HNSW, Zero-Barrier FlatL0 &amp; NVMe Auto-Tiering (v4.3.0)</b></td>
    <td><b><code>HnswIndex::index_nodes_parallel</code></b> unifies <code>RebuildIndex</code>, <code>Flush Worker</code>, and <code>Semantic Compactor</code> with a 64-node warmup, atomic <code>entry_state</code> CAS promotion, and Layer-0 BFS connectivity repair (always 1 connected component vs 27–100+, +0.7%..+1.1% Recall@10 at <code>ef=32</code>, 6–10× faster chunk flushes). <b>Zero-barrier immutable <code>FlatLayer0Segment</code></b> with L1 next-candidate prefetch reverses the previous −9%..−13% QPS drop into <b>+1.1%..+7.0% QPS</b> over live <code>Layer0Arena</code>, and <code>update_storage</code> invalidates stale flat segments. <b><code>ExactVectorStore</code> NVMe auto-tiering</b> (<code>HS_EXACT_STORE_MODE=auto|mmap|direct</code>) spills exact <code>f32</code> rerank vectors to <code>DirectVectorStore</code> (64 KiB <code>append_batch</code>, thread-local read buffers) when datasets exceed 45% of RAM. <b>Live <code>TriggerReconsolidation</code></b>, <b>metadata key interning</b> (<code>KeyInterner</code>), and an ADSampling rotation cache complete the release.</td>
  </tr>
  <tr>
    <td>🎯 <b>Performance &amp; Recall Audit: Multi-Bit RaBitQ, PQ4 Fast-Scan, Flat Graph &amp; Group Commit (v4.2.5)</b></td>
    <td>New trained quantizers for L2 / cosine — <b>RaBitQ</b> in three widths (1-bit popcount code, 136 B per 1024-D vector; <b>extended 2-bit and 4-bit codes</b> <code>rabitq2</code> / <code>rabitq4</code>, 264 B / 520 B, scored by an int8 <code>SDOT</code> / AVX2 kernel) and <b>PQ4 fast-scan</b> (4-bit PQ with an L1-resident <code>u8</code> lookup table, 128 B). A <b>flat seqlocked Layer-0 adjacency arena</b>, <b>per-query distance-kernel dispatch</b>, multi-line prefetch and the standard <code>1/M</code> level distribution speed up the hot loop. <b>Graph repair after deletes</b> (FreshDiskANN-style, α = 1.2), <b>ACORN-style filtered traversal</b>, adaptive-ef patience, an <b>order-preserving f64 range index</b> (no query-time parsing) and a <b>cold-chunk index cache</b> with manifests fix recall and latency cliffs. Durability gains <b>WAL group commit</b>; the wire format gains compact <code>vector_f32</code> vectors in every SDK. See the 4.2.5 changelog and <a href="BENCHMARK_QUANTIZATION_SWEEP.md">BENCHMARK_QUANTIZATION_SWEEP.md</a>.</td>
  </tr>
  <tr>
    <td>⚡ <b>Zero-Copy Byte SIMD, 8B Packed Heaps &amp; Deep Hyperbolic Precision (v4.2.4)</b></td>
    <td>High-throughput HNSW acceleration featuring <b>8-byte packed candidates</b> (<code>#[repr(C, align(8))]</code>) enabling 1-cycle integer comparisons and 50% smaller Priority Queues; <b>Zero-copy byte-to-byte SIMD distance kernels</b> (<code>&amp;[u8]</code> vs <code>&amp;[u8]</code>) in <code>select_neighbors</code> and <code>prune_connections</code> eliminating up to 256 KB memory copies per node and 3 heap allocations per prune; <b>2-checkpoint ADSampling</b> statistical early-abandon (50% and 75% dims); <b>Fused SQ8 Lorentz integer dot accumulation</b> (<code>sq8_dot_and_qsq</code>) cutting FP FMAs in half and boosting deep hyperbolic radius ($t \approx 25$) Recall@10 from <b>31.5% to 93.5%</b> with <b>2.14× faster build speed</b>; and <b>KAG-Guided HNSW Traversal</b> expanding active CSR knowledge graph edges inside <code>search_layer0</code> to bridge semantic gaps in a single traversal pass.</td>
  </tr>
  <tr>
    <td>🌌 <b>801D Hybrid Hardware SIMD &amp; Stable Hyperbolic Kernels (v4.2.4)</b></td>
    <td>Hardware-accelerated SIMD execution for 801D Hybrid embeddings ($\mathbb{H}^{33} \times \mathbb{R}^{768}$) and <code>AsymmetricHybrid801</code> with <b>Cross-Manifold Early-Abandon</b> (skips 768 Euclidean tail dims if hyperbolic distance exceeds threshold). Delivers <b>8.5× faster index building</b> (161.6 ms) and <b>17.4× higher search QPS</b> (33,249 QPS). Supported by numerically stable Lorentz difference identity $\cosh(d) = 1 + \frac{1}{2}(\|\Delta\mathbf{x}\|^2 - \Delta t^2)$, 4-term Puiseux polynomial $\text{acosh}$, zero-alloc node decoding, and scoped <code>StorageView</code> graph traversals.</td>
  </tr>
  <tr>
    <td>⚡ <b>1.58-Bit Ternary BitNet Quantization &amp; Adaptive Filter (v4.2.3)</b></td>
    <td>Native BitNet <code>{-1, 0, +1}</code> ternary quantization using 2 bits per dimension (16x RAM reduction vs f32, 4x vs int8) with dynamic thresholding $\gamma = 0.7 \cdot \mathbb{E}[|x|]$, SIMD popcount dot-product kernels, and two-pass re-scoring. Paired with <b>Cost-Model Adaptive Filtered Search</b> eliminating the 5–10% selectivity HNSW collapse (15–32× faster queries) through chunked Rayon-parallel filtered scanning with <code>prefetch_l1</code>.</td>
  </tr>
  <tr>
    <td>🚀 <b>Hardware Runtime SIMD &amp; f32 SQ8 Kernels (v4.2.2)</b></td>
    <td>High-throughput SIMD vector distance kernels (<code>sq8_l2_sq</code> and <code>sq8_dot</code>) with dynamic CPU detection (AVX-512, AVX2+FMA, ARM NEON, scalar fallback). Query vectors are quantized to <code>f32</code> once per search, accelerating SQ8 Poincaré, Lorentz, and Euclidean calculations by <b>up to 3.4×</b>. Combined with an <b>Epoch-Based Visited Set Lifecycle</b> (<code>u16</code> generation tokens) that eliminates per-query <code>fill(0)</code> cache flushing overhead on multi-million node indexes.</td>
  </tr>
  <tr>
    <td>💾 <b>Auto-Freezing Flat Layer-0 Navigation (v4.2.2)</b></td>
    <td>Contiguous, strided 64-byte cache-aligned Layer-0 memory layout (<code>FlatLayer0Segment</code>, <code>FlatNodeHeader</code>, <code>AlignedBuffer</code>) automatically frozen during snapshot persistence and reloaded zero-copy. Eliminates pointer chasing and DRAM latency bottlenecks, delivering <b>+26.5% QPS boost</b> and <b>2.3× lower P99 tail latency</b> with <b>100% backward compatibility</b> across existing v4 collections without manual migration.</td>
  </tr>
  <tr>
    <td>🔌 <b>Hyperspace PDK (<code>hyperspace-pdk</code> v4.2.2)</b></td>
    <td><code>pgrx</code>-inspired extension architecture turning HyperspaceDB into an extensible Spatial Runtime. Two plugins are built in: <b><code>hs-embed</code></b> (Zero-Python in-engine Markdown chunker, multi-manifold vectorizer &amp; sequential KAG graph linker) and <b><code>hs-shield</code></b> (Zero-Knowledge <code>O(D log D)</code> FWHT orthogonal projection defending against <code>Vec2Text</code> inversion with 100% distance preservation). Others, such as <b><code>hs-git-ast</code></b> (AST codebase symbol &amp; KAG topology builder for Rust, Python, TypeScript/JS, and Go), install from the Hub. Exposed dynamically in Python, TypeScript, and Rust SDKs via <code>client.ext.&lt;plugin&gt;.&lt;method&gt;(...)</code>.</td>
  </tr>
  <tr>
    <td>📐 <b>Universal 12-Metric SIMD Vector Engine</b></td>
    <td>First-class support for <b>12 distance metrics</b> (<code>l2</code>, <code>cosine</code>, <code>dot</code>, <code>l1</code>, <code>linf</code>, <code>angular</code>, <code>jaccard</code>, <code>hamming</code>, <code>poincare</code>, <code>lorentz</code>, <code>hybrid</code>, <code>wasserstein</code>) backed by hardware-dispatched (AVX-512F, AVX2+FMA, ARM NEON) zero-copy byte-slice kernels and zero-allocation HNSW search hot paths.</td>
  </tr>
  <tr>
    <td>🕸️ <b>Native Vector-Graph (KAG Engine)</b></td>
    <td>Native in-engine topological graph representation (Property CSR with 12-byte packed edges in <code>graph.csr</code>). Replaces fragile dual-database patterns (vector DB + Neo4j) with sub-microsecond BFS traversals across vector search seed nodes, explicit edge linking (<code>link</code>, <code>link_batch</code>, <code>unlink</code>), declarative metadata induction (<code>path_hierarchy</code>, <code>foreign_key</code>, <code>exact_match</code>), and 33D Lorentz Minkowski light-cone causal subsumption.</td>
  </tr>
  <tr>
    <td>⚖️ <b>Tribunal Router (Geometric Hallucination Prevention)</b></td>
    <td>Post-generation geometric verification endpoint (<code>VerifyGeneration</code>) in <code>tribunal.rs</code>. Computes on-the-fly geodesic paths and Lorentz light-cone boundaries between LLM generated answers and source context chunks, producing mathematical <code>trust_score</code> (0.0–1.0) and <code>is_hallucination</code> flag without making any assumptions about underlying vector quantization.</td>
  </tr>
  <tr>
    <td>🗺️ <b>Enterprise Query Planner</b></td>
    <td>Intelligent natural language query optimization and AST execution engine (<code>hyperspace_query_planner</code>). Automatically decomposes user questions into optimized sub-queries, executes parallel vector/geometric retrieval, applies filters and light-cone traversals, and synthesizes enriched context. Available across MCP, LangChain, LlamaIndex, n8n, and Agent Skills.</td>
  </tr>
  <tr>
    <td>⚡ <b>Thread-per-Core Engine</b></td>
    <td>Shared-Nothing architecture inspired by Seastar. Each physical CPU core runs an isolated, lock-free shard partition (<code>ShardedCollection</code>) with deterministic routing (<code>hash(id) % N</code>). Eliminates cross-core cache line bouncing and lock contention, delivering <b>142.5 QPS</b> (C=1) to <b>311.6 QPS</b> (C=10) on 1024D dense search (4.52× faster vs v3) and <b>67,500 vec/s</b> server core ingestion throughput.</td>
  </tr>
  <tr>
    <td>🧬 <b>Out-of-Core SuperKMeans & ADSampling (v4.1.0)</b></td>
    <td>Native, zero-FFI pure Rust implementation of SuperKMeans (<code>hyperspace-clustering</code> v4.1.0). Supports <b>Out-of-Core Streaming K-Means</b> via <code>Dataset</code> and <code>Matrix&lt;'a&gt;</code>, cutting peak RAM by up to <b>1,000×</b> on large datasets (58 MB vs 61.4 GB for 10M vectors). Employs BKT-drop 2-phase splitting (<b>100k vectors clustered in 144.88 ms</b> at ~690,000 vec/s with CV = 0.277), Adaptive Distance Sampling (ADSampling) pruning 90%+ distance checks, and disk-backed Voronoi semantic compaction (<code>SemanticCompactor</code>).</td>
  </tr>
  <tr>
    <td>🌐 <b>Hierarchical Macro-Routing & 21.2B+ Addressing</b></td>
    <td>2-level hierarchical macro-routing in <code>MetaRouter</code> clusters chunk centroids into super-regions, pruning probe evaluations from $O(C)$ to $O(\sqrt{C} + K)$. Universal 64-bit ID addressing (<code>u64</code>) handles 21.2+ Billion vectors globally while preserving 32-bit RAM density inside HNSW graph nodes (<code>local_id: u32</code>).</td>
  </tr>
  <tr>
    <td>💾 <b>Direct I/O Hardware Storage</b></td>
    <td>High-IOPS Direct I/O storage engine (<code>DirectVectorStore</code>) using 4096-byte page alignment and native <code>O_DIRECT</code> (Linux) / <code>F_NOCACHE</code> (macOS). Bypasses OS page cache double-buffering, slashing MRL cascade tail latency (P99) from 33.75 ms to <b>3.14 ms</b> (10.76× lower), boosting MRL throughput to <b>397.1 QPS</b> (6.16× higher) with <b>99.87% Recall@10</b>.</td>
  </tr>
  <tr>
    <td>📐 <b>Spatial AABB Indexing & Hardware Prefetch</b></td>
    <td>Hierarchical 32-vector Axis-Aligned Bounding Box (AABB) pruning discarding <b>95% to 99.9%</b> of candidate vectors before fetching vector memory for <code>InBox</code> and <code>InBall</code> geometric queries, delivering <b>1,774.0 QPS</b> (22.28× higher vs v3) at <b>0.51 ms P50 latency</b>. CPU hardware cache prefetch hints (<code>_mm_prefetch</code> on x86_64, <code>prfm pldl1keep</code> on Apple Silicon/Graviton) hide DRAM latency during HNSW beam traversal.</td>
  </tr>
  <tr>
    <td>🔄 <b>Autonomous Startup Migration & Durability</b></td>
    <td>Auto-migration at startup converting legacy v3 collections to partitioned v4 storage. Enforces strict filtering against live <code>id_map</code> and logs <code>WalEntry::Delete</code> tombstones (OpCode 5), guaranteeing zero resurrected points across restarts and crashes.</td>
  </tr>
  <tr>
    <td>🚀 <b>Hardware Performance Engine (v4.1.0)</b></td>
    <td>Micro-architectural hardware acceleration layer. Features <b>Dynamic Runtime SIMD Dispatch</b> selecting between AVX-512F (16xf32), AVX2+FMA (8xf32), and ARM NEON (4xf32) with unaligned loads and early-exit thresholding; <b>Zero-Copy Inner Distance Kernels</b> (<code>distance_bytes_*</code>) eliminating up to 50,000 heap allocations per second during HNSW graph descent; <b>Linux io_uring Batched Positional I/O</b> for single-syscall NVMe batch gathers; <b>Multi-Socket NUMA-Aware Topology</b> pinning tokio worker threads per socket for first-touch memory bus locality; and a <b>32-Stripe Sharded Payload Index</b> eliminating lock contention.</td>
  </tr>
  <tr>
    <td>⚙️ <b>Reflex-Level Speed</b></td>
    <td>Built on Nightly Rust. Our <b>ArcSwap Lock-Free architecture</b> and <code>f32</code> SIMD intrinsics deliver <b>142.5 QPS</b> (P50 6.98 ms, P99 7.84 ms) on 25k × 1024D dense search at 99.90% Recall@10, and up to <b>1,567 QPS</b> with OPQ/PQ quantization and <b>1,774 QPS</b> on Spatial AABB bounding queries. Full index construction completed in <b>78.54 s</b> (43.45 s faster than v3). See <code>BENCHMARK_V3_VS_V4_REPORT.md</code>.</td>
  </tr>
  <tr>
    <td>🔑 <b>RBAC & Cross-Tenant Sharing</b></td>
    <td>Granular Role-Based Access Control (<b>Admin, ReadWrite, ReadOnly</b>) using transaction-safe <code>redb</code> security storage. Support for namespaced URL collection referencing (<code>owner:name</code> or <code>owner/name</code>) for secure cross-tenant index sharing.</td>
  </tr>
  <tr>
    <td>🕵️‍♂️ <b>Audit Logs & Isolation</b></td>
    <td>High-performance structured JSON audit logging (off, low, medium, high, full levels) streaming to <code>stdout</code> or files. Real-time, tenant-isolated log buffers stream secure log feeds directly to the Web Dashboard.</td>
  </tr>
  <tr>
    <td>🌿 <b>Eco-Monitoring (EcoMonitor)</b></td>
    <td>Telemetry agent tracking carbon footprints of CPU/RAM computations per node. Visualizes ESG sustainability metrics and environmental compliance certification badges inside the dashboard UI.</td>
  </tr>
  <tr>
    <td>⚡ <b>L0 Hot Tier Cache</b></td>
    <td>Transparent two-level vector caching. Combines a thread-safe 64-shard <b>L1 DashMap Cache</b> (~1 µs lookups) with an <b>L2 HNSW Fallback Graph</b> (~100 µs lookups), featuring background TTL invalidation and automatic self-healing graph rebuilds.</td>
  </tr>
  <tr>
    <td>💾 <b>O(1) Payload Indexing</b></td>
    <td>High-throughput O(1) incremental indexing via append-only index write-ahead logging (WAL) in <code>payload_store.rs</code>, eliminating latency spikes and write amplification.</td>
  </tr>
  <tr>
    <td>🔐 <b>Zero-Knowledge Client Encryption & Vec2Text Defense (v4.1.1)</b></td>
    <td>Client-side isometric orthogonal $O(n)$ and Lorentz $SO^+(1, d)$ projections with calibrated anisotropic noise injection ($\sigma \le 0.02$). Neutralizes <i>Vec2Text</i> neural inversion attacks while preserving 100.0% Top-K neighbor recall across all 6 metrics (L2, Cosine, Dot, Lorentz, Poincaré, Hybrid). Raw text and payload attributes encrypted with AES-256-GCM. Surfaced as an <code>ENCRYPTED</code> badge in the Dashboard.</td>
  </tr>
  <tr>
    <td>🧠 <b>Autonomous Cognitive Agent Memory (v4.1.1)</b></td>
    <td>Native sub-4ms episodic memory layer for autonomous agents (Python, TypeScript, MCP). Combines <b>Ebbinghaus Exponential Temporal Decay</b> ($S(t) = S_0 \cdot e^{-\lambda \Delta t}$) integrated directly into vector scoring with zero LLM calls, and autonomous <b>Temporal Superseding</b> (directed <code>SUPERSEDES</code> edges) to instantly obsolete contradictory facts without external graph databases or secondary LLM consolidation passes.</td>
  </tr>
  <tr>
    <td>🤖 <b>Cognitive MCP & Zero-RAM Sidecar</b></td>
    <td>Native Model Context Protocol (MCP) server for IDE agents (Claude, Cursor, Antigravity) with 6 cognitive tools. Zero-RAM Sidecar Payload streaming for LangChain and LlamaIndex to keep RAM lightweight.</td>
  </tr>
  <tr>
    <td>📝 <b>Real-Time WriteBuffer</b></td>
    <td>Zero-latency searchability. Inserts instantly write to an in-memory <b>WriteBuffer</b>; searches execute Rayon-parallelized linear scans on the buffer and merge/deduplicate results with main HNSW results.</td>
  </tr>
  <tr>
    <td>🧭 <b>Schema-Driven Cascade</b></td>
    <td>Native <b>MRL (Matryoshka)</b> support. Set <code>cascade_pipeline[0].cutoff_dimension</code> and (since 4.2.5, single-component L2 / cosine collections) the HNSW graph is built on the re-normalized prefix while full vectors stay in the memory-mapped exact store; every search reranks a candidate pool on the full vector. 100k × 1024-D, cutoff 256: indexing ×1.9, QPS ×1.3–1.5, recall 99.6%.</td>
  </tr>
  <tr>
    <td>🎓 <b>Cognitive Math Engine</b></td>
    <td>First-class HNSW support for Euclidean (L2/Cosine), <b>Poincaré Ball</b>, <b>Lorentz Hyperboloid</b> metrics, and <b>Wasserstein O(N) CFM</b>.
    * **Implicit Graph Engine (v3.1)**: Stop hiding HNSW topology. Expose raw adjacency and navigate via **Lorentz Light-Cones** and **Wave Diffusion** (resonant semantic propagation).
    * **Graph Explorer (v3.1)**: High-performance canvas-based visualization of HNSW topology. Features Poincaré/Euclidean manifold projections, **Momentum Path Tracing**, and **Lyapunov Stability Radar**.
    * **Relativistic Traversal**: Use **Momentum Traversal** (Dirac) to swing through nodes with semantic inertia, predicting trajectories via Koopman extrapolations.
    * **Advanced Geometric Filters**: Native <code>InBall</code>, <code>InBox</code>, and <code>InCone</code> filters in core engine.
Execute spatial K-Means, Fréchet Mean, and Parallel Transport directly in the Native SDK. Evaluate datasets via <b>Gromov's Delta-Hyperbolicity</b>.</td>
  </tr>
  <tr>
    <td>📡 <b>Agentic Workflows</b></td>
    <td>Trigger <b>Memory Reconsolidation</b> via Flow Matching natively to shift paradigms. Connect CDC Streams via <code>subscribe_to_events</code> to trigger secondary models. <b>Hybrid Search (BM25)</b> now supports RRF fusion for state-of-the-art lexical + semantic retrieval.</td>
  </tr>
  <tr>
    <td>🧹 <b>Metadata-Driven Pruning</b></td>
    <td>Agents must forget to stay efficient. Use typed numeric Range Filters (<code>energy < 0.1</code>) inside a Hot Vacuum to automatically prune obsolete memories.</td>
  </tr>
  <tr>
    <td>📦 <b>LSM-Tree Storage</b></td>
    <td>Optimized for high-concurrency writes. Hot <b>MemTables</b> continuously flush into immutable <b>Fractal Segments</b> (<code>chunk_N.hyp</code>), enabling near-instant RAM reclamation and stable performance at billion-scale.</td>
  </tr>
  <tr>
    <td>☁️ <b>S3 Cloud Tiering</b></td>
    <td>Collections that are rarely searched can live in <b>S3</b>, MinIO or R2: the local disk keeps the segments used last, up to a budget, and downloads others when a search needs them. <i>(Unlock via Cargo feature <code>s3-tiering</code> & <code>HS_STORAGE_BACKEND=s3</code>)</i>.</td>
  </tr>
  <tr>
    <td>🔒 <b>Zero-Knowledge ZK-Privacy</b></td>
    <td>Protect sensitive agent memories and database operations. Supports multi-SDK Zero-Knowledge client-side encryption. Vectors are projected, noise-injected, metadata is hashed, and payloads are AES-GCM encrypted <i>before</i> leaving the client, keeping database nodes blind to raw values while preserving distance metrics.</td>
  </tr>
  <tr>
    <td>⛏️ <b>DePIN & Billing Enforcements</b></td>
    <td>Decentralized Vector Network infrastructure. Includes in-process single-binary node execution, continuous storage rental billing (per byte-hour) with automated grace periods/deletion, signed ticket verification (Ed25519) on query time with replay protection, and user-throttling.</td>
  </tr>
</table>

---

## 🕸️ Native Vector-Graph (KAG): Why HyperspaceDB vs The Market?

Traditional vector databases treat documents as isolated points in Euclidean space. In complex regulatory, cybersecurity, aerospace, and medical domains, **pure vector search fails to retrieve 77.9% of structural prerequisites and causal containment steps**.

HyperspaceDB solves this by unifying **HNSW vector indexing** and a **Property Compressed Sparse Row (CSR) Graph** within the same shared-memory address space and L1/L2 cache line.

> [!IMPORTANT]
> ### 🏆 Empirical Proof Across 12 Production Playbook Collections (16,001 Vectors, 18,402 Edges):
> * **Causal Context Completeness:** **100.0% Recall** with KAG vs **22.1%** in Pure Vector Search.
> * **Zero Lost Steps:** Pure vector search misses up to **93.8% of containment steps** (e.g. in SOC MITRE TTPs and SEC capital rules). KAG deterministically captures every prerequisite.
> * **Sub-Millisecond Graph Traversal:** **~5 µs** native CSR bitset traversal at the CPU core, **2.36 ms (p50)** end-to-end over HTTP.
> * **Total Decision Latency:** **3.37 ms (p50)** combining vector entry match + multi-hop graph reachability.

### ⚔️ Comprehensive Competitive Matrix

| Capability / Metric | **HyperspaceDB v4.1 (KAG)** | **Microsoft GraphRAG** | **Frankenstein Stack (Vector + Neo4j + Postgres)** | **Graph DBs with Vectors (Neo4j Vector)** | **Pure Vector DBs (Pinecone / Qdrant)** |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **System Architecture** | **Unified Single-Binary Thread-per-Core LSM** | Python pipeline script on top of Parquet files | 3 separate distributed database clusters | Single JVM cluster with Lucene plugin | Single vector cluster with flat metadata |
| **Edge Storage Format** | **12-byte packed CSR in RAM/SSD (`graph.csr`)** | Parquet text tables & graphs | Neo4j pointer lists + JVM Heap | Lucene inverted lists + JVM Heap | No edges (flat key-value metadata) |
| **Graph Ingestion Cost** | **$0 (Zero LLM token costs)** | $100 – $1,000+ per dataset in LLM prompts | $0 (Manual Cypher ETL scripts) | $0 (Manual Cypher ETL scripts) | N/A (Cannot represent graphs) |
| **Graph Creation Time** | **2 – 15 milliseconds** | Hours to days | Minutes to hours | Minutes to hours | N/A |
| **End-to-End Decision Latency** | **3.37 ms** | 5 – 30+ seconds | 40 – 120 ms (Network hop tax) | 20 – 50 ms | 5 – 15 ms (Isolated vectors only) |
| **Graph Traversal Speed** | **~5 µs** (L1/L2 cache hit) | N/A (LLM community summary) | 15 – 40 ms (Cypher query parser) | 5 – 15 ms | N/A (No topological traversal) |
| **Causal Context Recall** | **100.0% (Complete)** | ~85–95% (LLM non-deterministic) | 100.0% (If manual links exist) | 100.0% (If manual links exist) | **22.1% (Severe 77.9% blind spots)** |
| **Hyperbolic Geometry** | **Native 33D Lorentz & Poincaré Ball** | ❌ None | ❌ None | ❌ None | ❌ None |
| **Real-Time Streaming Writes** | **Instant (LSM WriteBuffer + DynamicGraph)** | ❌ Batch-only (Recomputes Leiden communities) | ⚠️ Complex (Distributed 2PC sync) | ⚠️ Slow vector batch updates | ✅ Fast vector writes |
| **Hardware Memory Footprint** | **~1 MB RAM per 20,000 edges** | High (Pandas/Parquet memory) | Extremely High (JVM + Go + Postgres) | High (JVM Heap + Off-Heap) | Moderate |

---

## ⚡ L0 Hot Tier Caching & WriteBuffer (Real-Time Ingestion)

To maximize read throughput and achieve true real-time ingestion, HyperspaceDB implements a transparent, dual-component memory tier:

```mermaid
graph TD
    Request[Incoming Request] --> Action{Write or Search?}
    
    Action -->|Insert| WB[WriteBuffer in RAM]
    WB --> WAL[WAL Log]
    WB --> IndexQueue[Active Indexing Queue]
    
    Action -->|Search| CacheCheck{L0 Cache Hit?}
    CacheCheck -->|Yes L1/L2 Hit| FastOut[Instant Result ~1 µs - 100 µs]
    CacheCheck -->|No Cache Miss| SearchMerge[Merged Scatter-Gather Search]
    SearchMerge --> HNSWS[HNSW Index search]
    SearchMerge --> WBS[WriteBuffer Rayon Parallel Scan]
    HNSWS --> Deduplicate[Deduplicate by external ID & Re-rank]
    WBS --> Deduplicate
```

### 1. Transparent L0 Hot Tier Cache (`hyperspace-cache`)
The L0 Cache resides directly on the read path, enabling blistering microsecond-level vector retrievals:
* **L1 exact-match Cache**: Uses a 64-shard thread-safe `DashMap` for key-value point lookups. Latency is an imperceptible **~1 µs**.
* **L2 approximate-match Cache**: Uses an in-memory HNSW graph (`instant-distance`) with `ArcSwap` for atomic lock-free reads during background updates. Latency is **~100 µs**.
* **Time-To-Live (TTL)**: Automatic scanning of the `__ttl` metadata field every 100 ms. Expired keys are invalidated, and tombstones are added to L2.
* **Auto-rebuild and Cooldown**: When L2 tombstones exceed **30%**, a self-healing background task rebuilds the L2 graph, protected by a **5-second cooldown** to prevent CPU-rebuild thrashing.
* **Metadata Warmup**: Rebuilding or starting up automatically warmloads key-value metadata from `metadata.forward`, ensuring that payloads are instantly available upon cache hits.

### 2. Real-Time WriteBuffer
A lock-free in-memory buffer ensuring newly inserted vectors are searchable from the very first millisecond:
* **Instant Searchability**: Newly inserted vectors are placed in the WriteBuffer while HNSW graph links are built in the background.
* **Rayon-Parallel Linear Scan**: Queries perform multi-threaded linear scans over the WriteBuffer utilizing AVX2/NEON vector instructions, computing Euclidean/Hyperbolic distances and running complex box/cone region filters in **< 2.0 ms** for up to 50,000 active entries.
* **Deduplicated Merging**: Results from the main HNSW graph and the WriteBuffer are merged, sorted, and deduplicated by external ID to return highly accurate, real-time lists.
* **Snapshot Promotion**: Upon HNSW graph integration, background workers evict indexed entries from the WriteBuffer, keeping the RAM footprint minimal.

### 📊 L0 Cache & Ingestion Performance Results
A rigorous 22-test validation suite confirms the stability and performance of the memory acceleration layer:
* **Cache-Hit Ratio**: Achieves **>98% Recall accuracy** on recurrent L1 lookups, with a zero-copy fast path for de-quantized floats.
* **rebuild_cooldown Verification**: Successfully throttles back-to-back index updates, queuing pending vectors correctly.
* **tombstone_trigger Auto-rebuild**: Automatically resolves up to 5,000 concurrent deletions, reclaiming memory map segments with zero leaks.
* **WriteBuffer linear scan**: Demonstrates Rayon multi-threaded lookup times under **1.8 ms** for bulk vector batches.

## 🤖 Target Use Cases

1.  **Robotics & Autonomous Drones:** On-device semantic memory, Hierarchical SLAM, and offline-first edge synchronization.
2.  **Continuous Learning Systems (AGI):** Frameworks doing Riemannian optimization, memory reconsolidation, and Hausdorff-based graph pruning.
3.  **Enterprise Graph AI:** Merging relational logic with semantic proximity for massive multi-scale data analysis (Code ASTs, Medical Taxonomies).
4.  **High-Load RAG & SaaS:** Traditional search, but significantly cheaper to operate due to Serverless Idle Eviction and multi-tenant isolation.

---

## ⚡ 1 Million Vectors Benchmark (v3.0)
 
We pushed **HyperspaceDB v3.0** to the limit with a **1 Million Vector Dataset**.
The results define a new standard for performance and efficiency.

### 🏆 Hyperbolic Efficiency (Poincaré 64d)
When using the native **Hyperbolic (Poincaré)** metric, HyperspaceDB achieves unparalleled throughput by reducing dimensionality (64d) while preserving semantic structure achievable only with 1024d in Euclidean space.

| Metric | Result | vs Euclidean |
| :--- | :--- | :--- |
| **Throughput** | **156,587 QPS** ⚡ | **8.8x Faster** |
| **P99 Latency** | **2.47 ms** | **3.3x Lower** |
| **Disk Usage** | **687 MB** | **13x Smaller** |

### ⚔️ Euclidean Performance (1024d)
Even in standard Euclidean mode, HyperspaceDB outperforms competitors on standard hardware.

| Database       | Total Time (1M vectors) | Speedup Factor |
| :---           | :---                    | :---           |
| **HyperspaceDB** | **56.4s** ⚡             | **1x** |
| Milvus         | 88.7s                   | 1.6x slower    |
| Qdrant         | 629.4s (10m 29s)        | 11.1x slower   |
| Weaviate       | 2036.3s (33m 56s)       | 36.1x slower   |
 
### 📉 Zero Degradation Architecture
While other databases slow down as data grows, HyperspaceDB maintains consistent throughput.
* **Weaviate** degraded from 738 QPS -> 491 QPS (-33%).
* **Milvus** fluctuated between 6k and 11k QPS.
* **HyperspaceDB** held steady at **~156k QPS** (Hyperbolic) and **~17.8k QPS** (Euclidean).

### 💾 50% Less Disk Usage
Store more, pay less. HyperspaceDB's 1-bit quantization and efficient storage engine require half the disk space of Milvus for the exact same dataset.
 
* **HyperspaceDB:** 9.0 GB (Euclidean) / 0.7 GB (Hyperbolic)
* **Milvus:** 18.5 GB
 
> *Benchmark Config: 1M Vectors, 1024 Dimensions (Euclidean) vs 64 Dimensions (Hyperbolic), Batch Size 1000.*

---

## ⚡ v4.0.0 Grand Benchmark: Thread-per-Core & Direct I/O

HyperspaceDB **v4.0.0** introduces a high-performance **Thread-per-Core (Shared-Nothing)** architecture with **Hardware Direct I/O** (4096-byte DMA alignment with `O_DIRECT`/`F_NOCACHE`), hierarchical **Spatial AABB segment pruning**, and autonomous startup migration.

### 🏆 Empirical VectorDBBench Verification (v3.x vs v4.0.0)

| Scenario / Workload | v3.x Baseline | v4.0.0 Engine | Delta / Improvement | Key Architecture Enabler |
| :--- | :---: | :---: | :---: | :--- |
| **Dense 1024D (100k Vectors)** | 5.7 QPS | **60.7 QPS** | **10.6× faster** | Hardware L1 Prefetching + SIMD f32 unrolling |
| • Tail Latency (P99) | 648.79 ms | **19.91 ms** | **32.6× lower** | 64-bit monotonic VisitedScratch tokens |
| **MRL Cascade 1536D (50k Vectors)** | 3.7 QPS | **81.8 QPS** | **22.3× faster** | Direct I/O NVMe DMA without page cache locks |
| • Tail Latency (P99) | 1,010.30 ms | **14.49 ms** | **69.8× lower** | 64D RAM Head + Page-aligned Direct disk streaming |
| **Spatial Bounded Search (768D, 50k)** | 4.4 QPS | **96.6 QPS** | **22.1× faster** | Hierarchical Spatial AABB segment pruning |
| • InBox Filter P99 Latency | 78.41 ms | **0.66 ms** | **118.8× lower** | >95% non-matching vectors pruned in RAM |
| **Concurrency Saturation (C=100)** | 30,056 ms | **2,678 ms** | **11.2× stability gain**| Eliminated cross-core lock contention (0 ns) |

> 📌 *Detailed comparative data available in [BENCHMARK_V3_VS_V4_REPORT.md](BENCHMARK_V3_VS_V4_REPORT.md) and [BENCHMARK_GRAND_REPORT.md](BENCHMARK_GRAND_REPORT.md).*

---

## 🗜️ Multi-Tier Vector Quantization Suite (v4.2.5)

HyperspaceDB v4.2.5 supports 12 quantization levels, measured on 20,000 unit-normalized 1024D embeddings (cosine, 200 queries after a warm-up pass, M=64, ef_construction=400, ef_search=100 as a floor of the auto-tuned beam, one shard, Apple M4 Pro). Full matrix: [BENCHMARK_QUANTIZATION_SWEEP.md](BENCHMARK_QUANTIZATION_SWEEP.md). QPS here is single-client (1 / latency); for throughput under concurrency use `hs_loadbench` (one shard by default since 4.2.5: `medium` + rerank, 16 clients, 20k → 26.4k QPS, 100k → 14.4k QPS at 99.5–99.6% recall).

| Mode | Key | Bytes / Vec | Compression | Single-Pass Recall@10 | With Rerank | Search QPS | Mean Latency | Primary Use Case |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **Full Precision** | `none` | 4,100 B | **1.0×** | **100.00%** | 100.00% (ef=400) | 1,374 | 0.71 ms | Legal, Medical, Financial ground truth |
| **Scalar SQ8** | `medium` | 1,028 B | **4.0×** | **98.50%** | 100.00% (rerank ×4) | 2,660 | 0.36 ms | Enterprise RAG standard (75% RAM savings) |
| **Block ScalarI4** | `medium_plus` | 772 B | **5.3×** | **87.15%** | 100.00% (rerank ×4) | 1,529 | 0.64 ms | Balanced 4-bit storage, any metric (NEON kernel) |
| **Extended RaBitQ 4-bit *(v4.2.5)*** | `rabitq4` | 520 B | **7.9×** | **86.85%** | 100.00% (rerank ×4) | 2,830 | 0.34 ms | Half of `medium`'s RAM at the same speed; L2 / cosine, auto-calibrated |
| **TurboQuant** | `turbo` | 520 B | **7.9×** | **87.60%** | 100.00% (rerank ×4) | 902 | 1.09 ms | Spherical Lloyd-Max + orthogonal rotation |
| **Extended RaBitQ 2-bit *(v4.2.5)*** | `rabitq2` | 264 B | **15.5×** | **62.50%** | 100.00% (rerank ×4) | 2,718 | 0.35 ms | 2-bit grid code; L2 / cosine, auto-calibrated |
| **Ternary BitNet** | `ternary` | 268 B | **15.3×** | **53.90%** | 100.00% (rerank ×4) | 1,340 | 0.73 ms | BitNet 1.58-bit, any metric |
| **RaBitQ 1-bit *(v4.2.5)*** | `rabitq` | 140 B | **29.3×** | **35.75%** | 99.50% (rerank ×8) | 2,390 | 0.40 ms | Smallest RaBitQ tier; L2 / cosine, auto-calibrated |
| **PQ4 Fast-Scan *(v4.2.5)*** | `pq4` | 132 B | **31.1×** | **35.55%** | 99.70% (rerank ×8) | 1,572 | 0.62 ms | 4-bit PQ with L1 LUT; L2 / cosine, auto-calibrated |
| **Extreme 1-Bit ADC** | `extreme` | 132 B | **31.1×** | **36.00%** | 99.80% (rerank ×8) | 1,831 | 0.53 ms | Edge, robotics (ROS 2), IoT; any metric |
| **Optimized PQ (OPQ-64)** | `opq` | 68 B | **60.3×** | **24.40%** | 96.15% (rerank ×8) | 2,113 | 0.46 ms | Ultra-scale ADC with FWHT rotation |
| **Product Quant (PQ-64)** | `pq` | 68 B | **60.3×** | **24.05%** | 95.75% (rerank ×8) | 2,193 | 0.44 ms | Standard product quantization with ADC |

Rerank rows use `rerank_enabled=true` with the given oversampling factor: the server fetches `top_k × factor` candidates (× 24 more for the coarse `extreme` / `ternary` / `rabitq` / `rabitq2` / `pq4` / `pq` / `opq` codes) and re-scores them against the exact store before returning `top_k`. Trained modes (`rabitq`, `rabitq4`, `rabitq2`, `pq4`, `pq`, `opq`) start with a data-independent default codebook and calibrate themselves online once a shard holds `HS_AUTO_CALIBRATE_MIN` vectors (default 1,024; 4,096 for `pq` / `opq`); `RebuildIndex` also retrains and rebuilds the graph on the trained codes.

---

## 🔒 Security

* **API key**: set `HYPERSPACE_API_KEY` (for example from `openssl rand -hex 32`). It belongs to the administrator. Clients send it as `x-api-key: <key>` or `Authorization: Bearer <key>`, over HTTP and gRPC alike. Changing the variable and restarting rotates the key.
* **Without a key the server listens on `127.0.0.1` only**, because everyone who can reach it is an administrator. `HS_ALLOW_ANONYMOUS=true` lifts this for networks that are protected otherwise.
* **Keys for tenants and roles** (`admin`, `readwrite`, `readonly`):

```bash
# The key is shown once; the server stores its SHA-256 hash
curl -X POST http://localhost:50050/api/admin/keys -H "x-api-key: $HYPERSPACE_API_KEY" \
  -H "content-type: application/json" -d '{"user_id": "alice", "role": "readonly"}'
curl http://localhost:50050/api/admin/keys -H "x-api-key: $HYPERSPACE_API_KEY"
curl -X DELETE http://localhost:50050/api/admin/keys/<id> -H "x-api-key: $HYPERSPACE_API_KEY"
```

* **Tenants**: a key only reaches the collections of its user and those shared with it. An administrator may act for another user with `x-hyperspace-user-id`.
* **Browsers**: cross-origin requests are refused unless the origin is listed in `HS_CORS_ORIGINS`.
* **Plugins** are native code inside the server. Installing one needs the administrator key and a signature from `HS_PLUGIN_TRUSTED_KEYS`; see the [plugin guide](crates/hyperspace-pdk/README.md).

## 🤝 Federated Clustering & P2P Swarm (v3.0)
HyperspaceDB implements two distinct clustering architectures designed for both high availability in the Cloud and dynamic Edge-to-Edge discovery for robotics swarms.

### 1. Leader-Follower Replication
* **Leader**: accepts reads and writes. Start it with `HS_REPLICATION_ALLOWED=true` and an API key.
* **Follower**: a read-only copy. It first receives a snapshot, then every change; after a disconnect it continues where it stopped, or takes a new snapshot if it was away for too long (`HS_REPLICATION_BUFFER_MB` on the leader, default 64).

```bash
HS_LEADER_API_KEY=<administrator key of the leader> \
  hyperspace-server --role follower --leader http://leader:50051
```

* **TLS**: use an `https://` leader address and put its CA certificate into `HS_LEADER_CA`.
* **Limits**: replication is asynchronous, so a follower may be slightly behind. Failover is manual: restart a follower without `--role follower` to make it the leader.

* **Lag**: `hyperspace_replication_lag_changes` and `hyperspace_replication_lag_seconds` in `/metrics` of a follower, `GET /api/cluster/status`, and "Cluster Nodes" in the dashboard.

### 2. Edge-to-Edge Gossip Swarm (Robotics / Local-First)
Designed for robotic swarms without a central Leader. Uses raw UDP multicasting to form a decentralized, self-healing network.
* **Zero-Dependency**: Built on raw `tokio::net::UdpSocket` (no heavy libp2p dependencies).
* **Heartbeats**: Nodes broadcast state via UDP. Disconnected nodes are automatically evicted after a TTL interval.
* **Auto-Discovery**: Discover peers and instantly initiate a Delta Sync handshake to resolve diverging graphs.
* **Enable**: Set `HS_GOSSIP_PEERS` (e.g. `192.168.1.10:7946`) or `HS_GOSSIP_PORT` to join the swarm.

### Data Synchronization (Edge-to-Cloud Delta Sync)
HyperspaceDB uses a **256-bucket Merkle Tree** for efficient data drift detection, ideal for WASM/Edge targets updating offline:

* **Granular Hashing**: Each collection is partitioned into 256 buckets (by vector ID % 256)
* **XOR Rolling Hash**: Each bucket maintains an incremental hash of its vectors
* **Fast Diffing**: Compare bucket hashes to identify which partition is out of sync
* **Bandwidth Optimization**: Sync only affected buckets instead of full collection

#### WASM Sync Example
When your robot or web client comes back online, initiating a Sync is mathematically minimal:

```javascript
// 1. Handshake: Send local 256 bucket hashes
const { diffBuckets } = await client.syncHandshake(collection, localBuckets);

if (diffBuckets.length > 0) {
    // 2. Pull only the modified/missing buckets from Cloud
    const stream = client.syncPull(collection, diffBuckets);
    stream.on('data', (vectorData) => applyLocal(vectorData));
    
    // 3. Push local offline edits back to Cloud
    client.syncPush(localEditsQueue);
}
```

#### Digest API
```bash
# HTTP
GET /api/collections/{name}/digest

# gRPC
rpc GetDigest(DigestRequest) returns (DigestResponse)
```

Response includes:
- `logical_clock`: Lamport timestamp
- `state_hash`: Root hash (XOR of all buckets)
- `buckets`: Array of 256 bucket hashes
- `count`: Total vector count

### Cluster Topology API
View the logic state of the cluster via HTTP:

```bash
# Get Replication State
curl http://localhost:50050/api/cluster/status

# Get Decentralized Swarm Peers (Gossip)
curl http://localhost:50050/api/swarm/peers
```

```json
{
  "gossip_enabled": true,
  "peer_count": 2,
  "peers": [
    {
       "node_id": "e8...0e",
       "role": "Leader",
       "addr": "192.168.1.20:50050",
       "logical_clock": 42,
       "healthy": true
    }
  ]
}
```

### Starting a Cluster
```bash
# Start Leader
./hyperspace-server --port 50051 --role leader

# Start Follower
./hyperspace-server --port 50052 --role follower --leader http://127.0.0.1:50051
```


## 🕸️ WebAssembly (WASM) Support

HyperspaceDB can run directly in the browser via WebAssembly, enabling **Local-First AI** applications with zero network latency.

* **Zero Latency**: Search runs in-memory on the client.
* **Privacy**: Data never leaves the device.
* **Optimized**: Uses `RAMVectorStore` backend for browser environments.

👉 **[Read the WASM Documentation](docs/wasm.md)**

## ⚖️ Heterogeneous Tribunal Framework (Tribunal Router)

HyperspaceDB natively supports the confrontational model of LLM routing (Architect vs. Tribunal) directly on the vector graph.

Using the **Cognitive Math SDK** and the **Graph Traversal API**, the SDK calculates a **Geometric Trust Score** for any LLM claim by verifying the logical path length between concepts in the latent hyperbolic space.

If the geodesic distance (hops) between "Claim A" and "Claim B" on the graph is too large (or disconnected), the Trust Score drops to `0.0` (Hallucination).

```python
from hyperspace.agents import TribunalContext

tribunal = TribunalContext(client, collection_name="knowledge_graph")

# Evaluates structural graph distance between concepts. 
# 1.0 = Truth (Identical), 0.0 = Hallucination (Disconnected)
score = tribunal.evaluate_claim(concept_a_id=12, concept_b_id=45)
```

## 🧠 Hybrid Search (BM25 + RRF)

Combine the power of Hyperbolic Embeddings with advanced BM25 lexical ranking.

```python
# Search for semantic similarity AND keyword match (e.g. "iPhone 15")
results = client.search(
    vector=[0.1]*8, 
    top_k=5, 
    hybrid_query="iPhone 15", 
    hybrid_alpha=0.7,  # 70% vector, 30% lexical
    bm25={
        "method": "bm25plus",
        "language": "english"
    }
)
```

## 📊 Quantization Modes

All quantization is configured per-collection at creation time via `HS_QUANTIZATION_LEVEL`:

| Mode | Value (`quantization`) | Bytes/vec (1024D) | Compression | Supported Metrics | Best for |
|---|---|---|---|---|---|
| **SQ8 Anisotropic** | `medium` / `scalar` | 1,028 B | 4× (vs f32) / 8× (vs f64) | Cosine, L2, Poincaré, Lorentz | General RAG / Best default recall at 1 byte/dim |
| **Block ScalarI4** | `medium_plus` | 772 B | 5.3× | Cosine, L2 | High-throughput services (287 QPS) |
| **TurboQuant 4-bit** | `turbo` | 520 B | 7.9× | Cosine, L2 | Spherical embeddings with Lloyd-Max bias correction |
| **Optimized PQ (OPQ-64)** | `opq` | 68 B | 60.3×–64× | Cosine, L2 (Euclidean tail in Hybrid) | Massive scale with FWHT-rotated ADC table lookups |
| **Product Quant (PQ-64)** | `pq` | 68 B | 60.3×–64× | Cosine, L2 | Standard Subspace Product Quantization ADC |
| **Ternary BitNet 1.58-bit** | `ternary` | 264 B | 15.5× | All metrics | SIMD popcount {-1, 0, +1} codes |
| **Extended RaBitQ 4-bit** *(v4.2.5)* | `rabitq4` / `rabitq_4bit` | 520 B | 7.9× | Cosine, L2 | Grid code with the extended-RaBitQ estimator; ~87% single-pass recall at half of `medium`'s size; needs calibration |
| **Extended RaBitQ 2-bit** *(v4.2.5)* | `rabitq2` / `rabitq_2bit` | 264 B | 15.5× | Cosine, L2 | 2-bit grid code; ~60% single-pass, 100% with rerank; needs calibration |
| **RaBitQ (1-bit + estimator)** *(v4.2.5)* | `rabitq` | 136 B | 30× | Cosine, L2 | 1-bit codes with an unbiased distance estimate; needs calibration |
| **PQ4 Fast-Scan** *(v4.2.5)* | `pq4` / `pq_fastscan` | 128 B | 32× | Cosine, L2 | 4-bit PQ, L1-resident LUT; needs calibration |
| **Binary ADC (1-bit)** | `extreme` / `binary` | 132 B | 31.1× (vs f32) / 62× (vs f64) | Cosine, L2 | RAM-critical edge/robotics deployment |
| **Lorentz SQ8** | automatic | 1,028 B | 4× / 8× | Lorentz metric only | Hyperbolic embeddings with Minkowski time sign preservation |
| **Full Precision** | `none` | 4,100 B | 1× | All metrics | Exact ground truth, medical, legal compliance |

> ⚠️ **Metric Compatibility Notice**:
> - **Cosine & L2**: Compatible with **ALL** quantization modes (`none`, `medium`, `medium_plus`, `turbo`, `ternary`, `rabitq4`, `rabitq2`, `rabitq`, `pq4`, `opq`, `pq`, `extreme`). `rabitq*` / `pq4` requested on Poincaré / Lorentz fall back to `medium`.
> - **Calibration**: trained modes (`rabitq`, `rabitq4`, `rabitq2`, `pq4`, `pq`, `opq`) learn their centroid / codebooks from data. Since 4.2.5 each shard calibrates itself online once it holds `HS_AUTO_CALIBRATE_MIN` vectors (default 1,024; at least 4,096 for `pq` / `opq`, which fit 256 centroids per sub-space) and re-fits after every 8× growth; stored codes are re-encoded in place. **Rebuild Index** (`RebuildIndex` RPC, `POST /api/collections/{name}/rebuild`, dashboard button) additionally rebuilds the graph on the trained codes and gives the best recall. `GET /api/collections/{name}/stats` reports `quantizer_calibrated`.
> - **Poincaré & Lorentz**: Only compatible with `none` and `medium` (Scalar SQ8). Product Quantization (`pq`/`opq`) and 1-bit (`extreme`) assume Euclidean metrics and orthonormal rotations that violate conformal Poincaré boundary conditions ($\|x\| < 1$) and Lorentzian pseudo-Riemannian signature $(-1, +1, \dots, +1)$.
> - **Hybrid (33D Lorentz head + Euclidean tail, any width)**: since 4.2.5 every level keeps the 33-D head as exact `f32` and quantizes only the tail; the distance is $d_H(\text{head})^2 + \|\Delta\text{tail}\|^2$ with the tail term estimated by its code. Measured on 20k × (33 + 768):
>
> | Level requested | Tail code (33 + 768-D) | Bytes | Recall@10 single pass | With rerank ×4 | Latency |
> | :--- | :--- | ---: | :---: | :---: | :---: |
> | `none` | — (f32) | 3,208 | 100% | 100% | 81 µs |
> | `medium` | int8, per-vector scale | 904 | 99.75% (was 97.75%) | 100% | 55 µs (was 77) |
> | `rabitq4`, `turbo`, `medium_plus` | 4-bit extended RaBitQ | 524 | 96.80% (turbo was 62.6%) | 100% | 53 µs |
> | `rabitq2`, `ternary` | 2-bit extended RaBitQ | 332 | 91.70% (ternary was 70.5%) | 100% | 51 µs |
> | `rabitq`, `extreme` | 1-bit RaBitQ | 236 | 83.60% | 100% | 56 µs (was 322) |
> | `pq4`, `pq`, `opq` | PQ4 fast-scan | 228 | 87.30% (pq was 63.4%, 801 B) | 100% | 92 µs |
>
> Before 4.2.5 these codes quantized the head too or only worked at exactly 801 dimensions (`medium` at other widths: 4.2% recall, `extreme`: 0.1%). Collections created earlier keep their layout (no `hybrid_codes.v2` marker).

The default `scalar` mode uses a **ScaNN-inspired anisotropic loss** $L = \|e_\parallel\|^2 + t_w \cdot \|e_\perp\|^2$ ($t_w=10$), which penalizes directional error more than magnitude error, improving Recall@10 by **+5.3% (Cosine)** and **+3.8% (L2)** versus isotropic SQ8.

---

Each geometry has its own independent backend, now featuring **native support for Qwen3-Embedding (0.6B)** and **YAR v5** models:

| Provider | Description | Recommended For |
|---|---|---|
| **Local ONNX** | Any `.onnx` model from disk | Air-gapped / Edge |
| **HuggingFace** | Auto-download, cache, and chunk | High accuracy / Long context |
| **Remote API** | Mistral / OpenAI / Cohere / Voyage | Cloud API offload |

Example — Config for **Qwen3 (1024d)** and **YAR v5 (128d)**:
```env
HYPERSPACE_EMBED=true

# Cosine via Qwen3 (HuggingFace)
HS_EMBED_COSINE_PROVIDER=huggingface
HS_EMBED_COSINE_HF_MODEL_ID=onnx-community/Qwen3-Embedding-0.6B-ONNX
HS_EMBED_COSINE_DIM=1024
HS_EMBED_COSINE_CHUNK_SIZE=4096   # 32K context window

# Poincaré via YAR Labs v5
HS_EMBED_POINCARE_PROVIDER=huggingface
HS_EMBED_POINCARE_HF_MODEL_ID=YARlabs/v5_Embedding_0.5B
HS_EMBED_POINCARE_DIM=128
```

Direct Search from SDK:
```python
# Server-side text-to-vector search (v3.0.1)
results = client.search_text("Find similar robotics docs", top_k=5)
```

For details see [embeddings.md](docs/book/src/embeddings.md).

---

## 📉 Binary Quantization (1-bit)

Use `Binary` quantization mode to compress vectors by **32x-64x** (vs f32/f64).
Ideal for large-scale datasets where memory is the bottleneck.

---

## 🛠 Architecture

HyperspaceDB strictly follows a **Command-Query Separation (CQS)** pattern:

```mermaid
graph TD
    Client["Client (gRPC)"] -->|Insert| S["Server Service"]
    Client -->|Search| S
    
    subgraph Persistence_Layer ["Persistence Layer"]
        S -->|"1. Append"| WAL["Write-Ahead Log"]
        S -->|"2. Append"| VS["Vector Store (mmap)"]
    end
    
    subgraph Indexing_Layer ["Indexing Layer"]
        S -->|"3. Send ID"| Q["Async Queue"]
        Q -->|Pop| W["Indexer Worker"]
        W -->|Update| HNSW["HNSW Graph (RAM)"]
    end
```

1. **Transport**: gRPC/Tonic server accepts requests (Insert/Search).
2. **Persistence**: Data is immediately persisted to **WAL** and segmented **Mmap storage**.
3. **Indexing**: A background worker updates the HNSW graph asynchronously.
4. **Recovery**: Graph snapshots (via `rkyv` zero-copy) ensure near-instant restarts.

👉 *For deep dive, read [ARCHITECTURE.md*](ARCHITECTURE.md)

---
 
 ## 🛠 Operations & Maintenance
 
 ### Queue Monitoring
 Check ingestion backlog via API or collections stats:
 ```json
 {
   "count": 150000,
   "indexing_queue": 45  // Items pending index insertion
 }
 ```
 
 ### Rebuild Index (Defragmentation)
 Trigger a graph rebuild to optimize layout and remove deleted nodes:
 ```bash
 curl -X POST http://localhost:50050/api/collections/my_col/rebuild
 ```
 
 ### Memory Management (Jemalloc)
 HyperspaceDB uses **Jemalloc** for efficient memory allocation. You can tune its behavior via the `MALLOC_CONF` environment variable:

 * **Low RAM (Aggressive Release)**: `MALLOC_CONF=background_thread:true,dirty_decay_ms:0,muzzy_decay_ms:0` - Releases unused memory immediately to OS. Increases CPU usage slightly.
 * **Balanced (Default)**: `MALLOC_CONF=background_thread:true,dirty_decay_ms:5000,muzzy_decay_ms:5000` - Keeps some memory for reuse, balanced performance.

 To create a manual memory vacuum request (e.g., after large deletions):
 ```bash
 curl -X POST http://localhost:50050/api/admin/vacuum
 ```
 
 ---

## 💻 System Requirements

HyperspaceDB is designed to run efficiently on commodity hardware, but specific instruction sets are required for hardware acceleration.

### CPU (Critical)

* **Architecture**: x86-64 or ARM64.
* **Instructions**:
* **x86-64**: Must support **AVX2** (Intel Haswell 2013+ or AMD Zen 2017+).
* **ARM64**: Must support **NEON** (Standard on Apple Silicon M1/M2/M3 and AWS Graviton).
* *Note: The database will crash or fail to compile on CPUs without SIMD support.*

### Storage (I/O)

* **Disk Type**: **SSD / NVMe** is highly recommended.
* HyperspaceDB uses `mmap` for random access. Spinning HDDs (mechanical drives) will severely degrade search latency due to seek times.

### Memory (RAM)

* **Minimum**: 512 MB.
* **Recommended**: Enough RAM to cache the "hot" part of your dataset.
* Thanks to **ScalarI8 quantization**, 1 Million vectors (8-dim) take only ~12 MB of disk space. Even large datasets fit easily into RAM.
* If the dataset exceeds RAM, the OS will swap pages to disk (performance will depend on SSD speed).

### Operating System

* **Linux**: Kernel 5.10+ recommended (for efficient memory mapping).
* **macOS**: 12.0+ (fully supported).
* **Windows**: Supported via WSL2 (native Windows build is experimental).

---

## 🏃 Quick Start

### 1. Build and Start Server

You need `just` and `rustup`. The compiler version is pinned in `rust-toolchain.toml` and installs itself.

```bash
# Build release binary
cargo build --release

# Run server (Default HTTP port: 50050)
./target/release/hyperspace-server

# Or with custom ports
./target/release/hyperspace-server --port 50051 --http-port 50050
```

### 2. Access Web Dashboard

The built-in **React Dashboard** provides real-time monitoring and management:

```
http://localhost:50050
```

**Dashboard Features:**
- 📊 **System Overview**: Real-time metrics (RAM, CPU, vector count)
- 🗂️ **Collections Manager**: Create, delete, and inspect collections
- �️ **Cluster Nodes**: Visualize node topology and replication status
- �🔍 **Data Explorer**: View recent vectors and test search queries
- ⚙️ **Settings**: Integration snippets (Python, cURL) and live logs
- 📈 **Graph Explorer**: Visualize HNSW graph structure, Poincaré manifolds, and agent momentum trajectories in real-time.

**Authentication:**
If `HYPERSPACE_API_KEY` is set, you'll be prompted to enter it on first visit. The key is stored in `localStorage` for subsequent sessions.

**Build Dashboard from Source:**
```bash
cd dashboard
npm install
npm run build
# Assets are embedded in Rust binary via rust-embed
```


### 3. Launch TUI Monitor

Open a new terminal to monitor the database:

```bash
./target/release/hyperspace-cli

```

### 3. Use Python SDK

```bash
pip install hyperspacedb==3.1.2
```

```python
from hyperspace import HyperspaceClient

# Connect to local instance
client = HyperspaceClient()

# Create an MRL collection: the graph indexes the first 256 of 1024 dimensions
# (L2 / cosine), every search reranks the candidates on the full vector.
client.create_collection(
    name="world_model",
    schema={
        "components": [
            {"name": "primary", "metric": "cosine", "full_dimension": 1024, "weight": 1.0}
        ],
        "cascade_pipeline": [
            {"component_name": "primary", "cutoff_dimension": 256, "store_in_ram": True, "rerank_top_k": 100}
        ]
    }
)

# Insert text document (you can provide your own embeddings)
client.insert(id=1, collection="world_model", document="Hyperspace is autonomous.")

# Search 
results = client.search(query_text="autonomous engine", top_k=5)
print(results)
```

## 🏘️ Collections Management

HyperspaceDB v1.1+ supports **Multi-Tenancy** via Collections. Each collection is an independent vector index with its own dimension and metric.

### Via Web Dashboard

Access the dashboard at `http://localhost:50050`:

1. **Create Collection**: Enter name, select dimension (8D, 768D, 1024D, 1536D), click Create
2. **View Collections**: See all active collections with their stats
3. **Delete Collection**: Remove collections you no longer need

### Via gRPC/SDK

```python
from hyperspace import HyperspaceClient

client = HyperspaceClient()

# Create a new collection with Schema
client.create_collection(
    name="my_vectors", 
    schema={
        "components": [
            {"name": "main", "metric": "cosine", "full_dimension": 1536}
        ]
    }
)

# Insert into specific collection
client.insert(id=1, document="...", collection="my_vectors")

# Search in specific collection
results = client.search(query_text="...", collection="my_vectors", top_k=5)

# List all collections
collections = client.list_collections()

# Delete a collection
client.delete_collection("my_vectors")
```

**Note**: If no collection is specified, operations default to the `"default"` collection.

## 🏙️ SaaS & Multi-Tenancy (v2.0)

HyperspaceDB is built for SaaS. Isolate thousands of users on a single node.

### 1. User Isolation
Data is logically separated by `user_id`. Each user sees only their own collections.

**How to use:**
Pass the `x-hyperspace-user-id` header in your requests.

```bash
curl -H "x-hyperspace-user-id: tenant_123" http://localhost:50050/api/collections
```

### 2. Billing API
Admins can query usage statistics for all tenants:

```bash
curl -H "x-hyperspace-user-id: admin" http://localhost:50050/api/admin/usage
```

## ⚙️ Configuration & Presets

HyperspaceDB v1.2 introduces flexible configuration presets to support both **Scientific** (Hyperbolic) and **Classic** (Euclidean) use cases.

Configure these via `.env` file or environment variables:

| Variable | Description | Supported Values | Default |
| :--- | :--- | :--- | :--- |
| `HS_QUANTIZATION_LEVEL` | Default quantization for new collections | `none`, `medium`/`scalar`, `medium_plus`, `turbo`, `ternary`, `extreme`/`binary`, `rabitq`, `rabitq4`, `rabitq2`, `pq4`, `pq`, `opq` | `scalar` |
| `HS_HNSW_M` / `HS_HNSW_EF_CONSTRUCT` / `HS_HNSW_EF_SEARCH` | HNSW degree / build beam / default search beam (a request's `ef_search` overrides it) | Integers | `16` / `100` / `100` |
| `HS_MAX_EF_SEARCH` | Upper bound on a per-request `ef_search` (DoS guard) | Integer | `4096` |
| `HS_FLAT_SCAN` | Exact sequential scan for shards with ≤ `ef · 2M` live nodes (`auto`), never (`off`), or below a node count | `auto` / `off` / Integer | `auto` |
| `HS_SHARDS` | Shard count of new collections (`auto`: one per `HS_SHARD_TARGET_VECTORS` of the expected size, one without a size hint) | `auto` / Integer | `auto` |
| `HS_SHARD_TARGET_VECTORS` | Vectors per shard targeted by `auto`; the expected size comes from `x-expected-vectors` (gRPC metadata) or `expected_vectors` (HTTP create) | Integer | `2000000` |
| `HS_AUTO_EF` / `HS_AUTO_EF_TARGET` | Measure the default `ef_search` from graph recall as the collection grows (the configured value stays a floor) / recall target | `true` / `false`, Float | `true` / `0.99` |
| `HS_REBUILD_M` / `HS_REBUILD_EF_CONSTRUCT` | Graph degree / build beam used by `RebuildIndex` | Integers | collection `M` / `max(ef_construction, 200)` |
| `HS_RERANK_ENABLED` | Exact rerank of quantized candidates (scatter-gather reranks the merged candidates once; full precision skips it) | `true` / `false` | `true` |
| `HS_RERANK_OVERSAMPLE` | Candidates reranked per result (`top_k × N`) | Integer | `4` |
| `HS_RERANK_DEFER` | Rerank once after the shard merge (`true`) or inside every shard (`false`, pre-4.2.5 behavior) | `true` / `false` | `true` |
| `HS_RAW_CACHE_MB` | Optional heap copy of exact vectors for rerank / calibration, per collection. The memory-mapped exact store (`exact_f32/`, 4.2.5+) already serves them; vectors written by older versions are read from the payload store until `RebuildIndex` | Integer (MB) | `0` |
| `HS_AUTO_CALIBRATE_MIN` | Vectors per shard before `rabitq` / `rabitq4` / `rabitq2` / `pq4` / `pq` / `opq` calibrate online (`pq` / `opq` need ≥ 4,096); `0` = only via `RebuildIndex` | Integer | `1024` |
| `HS_MRL_INDEX` | MRL collections (`cascade_pipeline[0].cutoff_dimension`, single-component L2 / cosine) index the vector prefix and rerank on the full vector; `0` keeps full-dimension indexes for new collections (existing ones keep their layout, recorded in `mrl_index.dim`) | `1` / `0` | `1` |
| `HS_PORT` / `HS_HTTP_PORT` | gRPC / HTTP listen ports (`--port` / `--http-port` win) | Integers | `50051` / `50050` |
| `HS_HNSW_ALPHA` | Vamana α for neighbor selection (> 1 keeps longer edges) | Float ≥ 1.0 | `1.0` |
| `HS_FILTER_ACORN` | ACORN 2-hop traversal for selective filters | `true` / `false` | `true` |
| `HS_FILTER_BRUTEFORCE_THRESHOLD` | Filter size below which a SIMD scan replaces HNSW | Integer | adaptive |
| `HS_SEARCH_PATIENCE` | Adaptive ef: stop after N non-improving expansions | Integer (`0` = off) | `0` |
| `HS_REPAIR_DELETE_THRESHOLD` | Deletes that trigger automatic graph repair | Integer | `max(256, 5% of nodes)` |
| `HS_CHUNK_CACHE_SIZE` | Loaded cold chunks kept in memory (LRU) | Integer | `64` |
| `HS_STORAGE_FLOAT32` | f32 storage for unquantized collections | `1` / `0` | `1` |
| `HS_MMAP_WILLNEED` / `HS_MMAP_HUGEPAGES` | Pre-fault stores / transparent huge pages (Linux) | `true` / `false` | `false` |
| `HYPERSPACE_API_KEY` | Administrator key; without one the server listens on `127.0.0.1` only | String | unset |
| `HS_BIND_ADDR` / `HS_ALLOW_ANONYMOUS` | Listen address / allow other hosts without a key | IP / `true`, `false` | `0.0.0.0` with a key / `false` |
| `HS_CORS_ORIGINS` | Origins whose pages may call the HTTP API | Comma separated, or `*` | none |
| `HS_PLUGIN_TRUSTED_KEYS` / `HS_PLUGIN_ALLOW_UNSIGNED` | Ed25519 public keys accepted for plugin packages / skip the check (development) | Hex, comma separated / `true`, `false` | none / `false` |
| `HS_REPLICATION_ALLOWED` / `HS_REPLICATION_BUFFER_MB` | Let followers connect / changes kept for reconnecting followers | `true`, `false` / MB | `false` / `64` |
| `HS_LEADER_API_KEY` / `HS_LEADER_CA` | Follower: administrator key and CA certificate of the leader | String / path | unset |
| `HS_SEAL_MIN_VECTORS` | Smallest in-memory part worth sealing into a chunk | Integer | `10000` |
| `HS_CHUNK_PROBE_K` | Sealed chunks searched per query, nearest first; `0` = all. Lower values trade recall for speed | Integer | `0` |
| `HS_HTTP_MAX_BODY_MB` | Largest HTTP request body | Integer (MB) | `64` |
| `HS_UPGRADE_BACKUP` | Copy the data before a new version converts it | `true`, `false` | `true` |
| `HS_IDLE_TIMEOUT_SEC` | Unload collections after this idle time; `0` = never | Seconds | `3600` |
| `RUST_LOG` | Log filter, written to stderr | e.g. `info`, `debug` | `info` |
| `HYPERSPACE_WAL_SYNC_MODE` | WAL durability. All modes survive a crash of the process; only `strict` guarantees acknowledged writes after a power loss (`strict` = group commit, `batch` = background fsync) | `strict`, `batch`, `async` | `async` |
| `HS_SIMD` | Force SIMD backend | `scalar`, `avx2`, `avx512`, `neon` | auto |
| `HS_DIRECT_IO` | Enable Direct I/O (`O_DIRECT` / `F_NOCACHE`) | `1` (true), `0` (false) | `1` |

> [!IMPORTANT]
> Since v3.1.0, `HS_DIMENSION` and `HS_METRIC` are deprecated. Use **CollectionSchema** via SDK or CLI for granular control.

### 💾 Backups

`POST /api/admin/backups` or "Back up now" in the dashboard copies everything while the server runs.
One collection can be restored beside the existing ones from the dashboard or with
`POST /api/admin/backups/{name}/restore`; `hyperspace-server data restore <name>` replaces all data
while the server is stopped.

| Variable | Description | Default |
|---|---|---|
| `HS_BACKUP_DIR` | Where backups go. Use another disk to survive the loss of this one | `.backups` in the data directory |
| `HS_BACKUP_INTERVAL_HOURS` / `HS_BACKUP_KEEP` | Make one every so many hours / how many to keep | off / `7` |
| `HS_BACKUP_KEY` | Encrypts backups with AES-256-GCM: 64 hexadecimal digits (`openssl rand -hex 32`) | off |

The data directory itself is not encrypted by the server: put it on an encrypted volume (LUKS, or the
encrypted disks of your cloud provider).

### 🔄 Upgrading

Start the new version with the same data directory; data of 3.x and 4.x is converted at the first
start. Read "Breaking changes" in the [changelog](CHANGELOG.md) first: most notably, without
`HYPERSPACE_API_KEY` the server only listens on `127.0.0.1`.

1. Stop the old server and check that the disk has room for a second copy of the data.
2. Start the new version. It copies the data to `<HS_DATA_DIR>/.before-4.3.0`, then converts it. This
   can take minutes on large collections; `/health` answers when it is done. If the process is
   stopped halfway, the next start continues. The copy is never overwritten.
3. Check your data, then delete `.before-4.3.0` to free the space.

To go back, stop the server and run this with the same environment, then start the old version:

```bash
hyperspace-server data rollback
```

It restores the copy. What was written since stays in `.after-4.3.0-<time>`.
`hyperspace-server data status` and the "Storage" tab of the dashboard show the format and the copy.

* **3.x** data is looked up in `HS_LEGACY_V3_DIR` (default `data`, or `HS_DATA_DIR` if that is set) and
  converted into `HS_DATA_DIR` (default `data_v4`). The originals move to
  `legacy_v3_migrated/`. Points deleted in 3.x may reappear, because 3.x did not store deletes.
* **Collections made without a key** move to the administrator, so they stay in view once a key is set.
  With `HS_STORAGE_BACKEND=s3` they are not moved; address them as `anonymous/<collection>`.
* **Replication**: upgrade the leader and the followers together.
* `HS_UPGRADE_BACKUP=false` skips the copy. There is no way back then, except your own backup.

### 🎯 Supported Presets

**1. Classic RAG (Default)**
Optimized for standard embeddings from OpenAI, Cohere, Voyage, etc.
* **Metric**: `cosine` (Cosine Similarity) - recommended for OpenAI/BGE embeddings
* **Dimensions**: `1024`, `1536`, `2048`
* **Note**: `cosine` mode automatically normalizes vectors on insert/search (with zero-copy fast path for already normalized vectors) and uses HNSW-friendly squared L2 ranking internally. For magnitude-sensitive workloads, use `l2` with `HS_QUANTIZATION_LEVEL=none`.

**2. Scientific / Hyperbolic**
Optimized for hierarchical data, graph embeddings, and low-dimensional efficiency.
* **Metric**: `poincare`
* **Dimensions**: `16`, `32`, `64`, `128` (Common: 64)
* **Requirement**: Input vectors must strictly satisfy `||x|| < 1.0` (Poincaré ball constraint). Server will reject invalid vectors.

---


## 📊 Best Practices

HyperspaceDB follows the microservices philosophy: One Index per Instance. To manage multiple datasets, we recommend deploying separate Docker containers or using Metadata Filtering for logical separation within a single index.

### 1. Vector Dimensionality

* **Recommendation**: Choose dimensions matching your embedding model.
* **Support**: Native support for **1024** (BGE-M3), **1536** (OpenAI), **768** (BERT), and **8** (Hyperbolic).
* **Reason**: HyperspaceDB now uses Const Generics to optimize for specific dimensions at compile time.

### 2. Quantization Strategy

* **Mode**: Use `Binary` quantization for maximum memory savings.
* **Trade-off**: `Binary` mode reduces precision but compresses vectors by **32x-64x** compared to floating-point.
* **When to use**: Large-scale datasets where memory is the bottleneck.

### 3. Indexing Parameters

* **`ef_construction`**: Controls index build time vs. search quality. Higher values = better recall but slower indexing.
* **`ef_search`**: Controls search time vs. recall. Higher values = better recall but slower search.
* **Tuning**: Adjust via gRPC without restarting the server.

### 4. Hybrid Search

* **Enable**: Use `hybrid_query` parameter in search requests.
* **Tuning**: Adjust `hybrid_alpha` (0.0 to 1.0) to balance semantic similarity and keyword matching.

---

## ⚡ RAG Performance Benchmarks (v3.1)

We conducted a rigorous evaluation of **HyperspaceDB v3.1** against popular vector databases (**Qdrant, ChromaDB, Milvus, Weaviate**) across 15 distinct RAGBench datasets (ranging from 1,000 to 100,000 documents). 

The results highlight HyperspaceDB's **Lock-Free ArcSwap Architecture** and optimized cache layers.

### 📋 Benchmark: HYBRID Search (Lexical BM25 + Semantic)
*Evaluating retrieval accuracy (Recall@10, Context Precision) and throughput (QPS, Latency) averaged across 15 domains.*

#### 📊 Index Size: 1,000 Documents (HYBRID 1000x100)
| Database | Ingest QPS | Search QPS | Latency p50 | Latency p99 | RAM Usage | Disk Usage | CPU Usage | Recall@10 | Context Precision |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **HyperspaceDB** | **55,722** 🚀 | **1,374.73** ⚡ | **0.62 ms** | **1.93 ms** | **407.5 MB** | **91.80 MB** | **8.0%** | 64.47% | 54.60% |
| ChromaDB | 1,547 | 218.27 | 4.76 ms | 8.86 ms | 2,132.0 MB | 573.75 MB | 19.4% | 65.25% | 54.07% |
| Milvus | 495 | 240.80 | 4.18 ms | 8.87 ms | 970.9 MB | 524.86 MB | 19.8% | 65.28% | 54.15% |
| Qdrant | 6,801 | 204.27 | 7.69 ms | 12.61 ms | 390.0 MB | 5.58 MB | 22.5% | 65.28% | 54.12% |
| Weaviate | 588 | 465.67 | 2.22 ms | 6.38 ms | 468.6 MB | 20.32 MB | 55.2% | 63.63% | 51.49% |

#### 📊 Index Size: 100,000 Documents (HYBRID 100000x1000)
| Database | Ingest QPS | Search QPS | Latency p50 | Latency p99 | RAM Usage | Disk Usage | CPU Usage | Recall@10 | Context Precision |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **HyperspaceDB** | **52,572** 🚀 | **1,375.53** ⚡ | **0.74 ms** | **1.70 ms** | **1,089.3 MB** | **100.13 MB** | **11.9%** | 55.33% | 51.29% |
| ChromaDB | 1,455 | 196.93 | 5.67 ms | 9.06 ms | 2,448.0 MB | 677.44 MB | 31.0% | 55.13% | 50.97% |
| Milvus | 2,269 | 191.13 | 5.78 ms | 9.17 ms | 1,161.8 MB | 857.11 MB | 34.0% | 55.15% | 51.01% |
| Qdrant | 7,023 | 193.20 | 8.45 ms | 12.50 ms | 409.2 MB | 16.48 MB | 37.1% | 55.25% | 51.03% |
| Weaviate | 1,455 | 482.93 | 2.37 ms | 5.78 ms | 482.7 MB | 40.92 MB | 132.0% | 53.83% | 49.15% |

---

### 🏆 Concurrency & Stress Testing
*Measured on the CovidQA dataset under concurrent search queries.*

#### 👥 100 Parallel Clients
| Database | QPS | Latency Avg | p50 | p99 | Max RAM |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **HyperspaceDB (L2 Cache ON)** | **3,706.53** 🚀 | **3.28 ms** | **2.79 ms** | **9.27 ms** | **72.0 MB** |
| ChromaDB | 422.46 | 185.99 ms | 165.14 ms | 414.39 ms | 3,026.9 MB |
| Milvus | 879.17 | 91.39 ms | 91.54 ms | 165.00 ms | 1,880.1 MB |
| Weaviate | 631.17 | 130.10 ms | 120.42 ms | 269.45 ms | 843.4 MB |

#### 👥 1,000 Parallel Clients
| Database | QPS | Latency Avg | p50 | p99 | Max RAM |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **HyperspaceDB (L2 Cache ON)** | **5,261.26** 🚀 | **5.63 ms** | **4.50 ms** | **21.48 ms** | **72.0 MB** |
| ChromaDB | 386.57 | 2,014.16 ms | 1,793.00 ms | 4,897.77 ms | 3,026.9 MB |
| Milvus | 648.27 | 1,201.19 ms | 1,198.67 ms | 2,729.93 ms | 3,708.9 MB |
| Weaviate | 597.78 | 1,414.36 ms | 1,322.76 ms | 3,038.84 ms | 2,174.0 MB |

---

### 📉 Why is HyperspaceDB so fast?
1.  **Lock-Free Architecture**: Readers never block readers using `ArcSwap` and lock-free atomic references.
2.  **L0 Two-Level Caching**: Sharded L1 DashMap (~1 µs lookups) coupled with a background-rebuilt L2 HNSW fallback graph (~100 µs lookups).
3.  **Anisotropic Quantization**: Custom ScaNN-inspired scalar I8 loss quantization maintains high Recall while saving 8x RAM.
4.  **Zero-Copy Serialization**: Fast memory mapping (`mmap`) of segment files ensures immediate startup recovery without parsing overhead.

> *RAG Benchmarks Hardware Config: Apple M4 Pro (64GB RAM), NVMe SSD storage.*

---

## 🐳 Deployment

### Official Docker Images

| Image | Architectures | Download | Use it for |
| :--- | :---: | ---: | :--- |
| `glukhota/hyperspace-db:latest` | `amd64`, `arm64` | ~50 MB | Most cases. Embeddings through an API (OpenAI, Cohere, Voyage and others) work too |
| `glukhota/hyperspace-db:latest-embed` | `amd64`, `arm64` | ~60 MB, plus the model at the first start | Embedding models that run on the server |
| `glukhota/hyperspace-db:latest-saas` | `amd64` | ~50 MB | S3 or Cloudflare R2 as storage for rarely used data |

The `amd64` images need a CPU with AVX2 and FMA (2013 or later).

### Quick Start

```bash
docker run -d \
  --name hyperspace \
  -p 50050:50050 \
  -p 50051:50051 \
  -e HYPERSPACE_API_KEY=your_api_key \
  -v hyperspace_data:/app/data \
  glukhota/hyperspace-db:latest
```

The dashboard and the HTTP API are at `http://localhost:50050`, gRPC is at `localhost:50051`. Choose a long random key: `openssl rand -hex 32`. Without a key the server only accepts connections from inside the container.

To add plugins, mount a directory with `-v $(pwd)/plugins:/app/plugins`.

### Docker Compose

```bash
HYPERSPACE_API_KEY=your_api_key docker compose up -d
```

### Coming from Another Database

[`dashboard/service`](dashboard/service/README.md) copies collections from Qdrant, Chroma, Pinecone, Weaviate, Milvus or another HyperspaceDB. It only needs Node.js.

---

## 🔒 Security

These controls help you meet requirements such as SOC 2 or ISO 27001. The software itself is not certified, and data on disk is not encrypted: use an encrypted disk.

*   **Mutual TLS (mTLS)**: Built-in TLS and client verification support for both gRPC (port `50051`) and HTTP Dashboard/API (port `50050`). Configure via `.env`:
    *   `HS_TLS_CERT=/path/to/server.crt`
    *   `HS_TLS_KEY=/path/to/server.key`
    *   `HS_TLS_CA=/path/to/ca.crt` (enables mutual TLS verification)
*   **Role-Based Access Control (RBAC)**: Fine-grained user role permissions (`Admin`, `ReadWrite`, `ReadOnly`) managed via transaction-safe `redb` database.
*   **Cross-Tenant Collection Sharing**: Securely share collections between tenants with read-only/read-write privileges using Namespaced URI references (`owner/collection_name`).
*   **Structured Audit Logs**: Structured JSON audit logging (`HS_AUDIT_LOG_LEVEL=full`) written to stdout or a file, with tenant-isolated logs streamed securely to authenticated users.

> [!TIP]
> For SOC 2 compliance, we recommend deploying HyperspaceDB on **LUKS-encrypted drives** or encrypted cloud block volumes within **isolated Virtual Private Clouds (VPC)**.

---

## 🔌 AI Integrations

HyperspaceDB is ready for the modern AI stack with official high-level integrations:

| Integration | Language | Status | Install |
| --- | --- | --- | --- |
| 🧠 **Hyperspace Memory (Mem0 Drop-In)** | Python | ✅ v4 | [pip install hyperspace-memory](https://pypi.org/project/hyperspace-memory/) |
| 🧠 **Hyperspace Memory (Mem0 Drop-In)** | TS/JS | ✅ v4 | [npm install hyperspace-memory](https://www.npmjs.com/package/hyperspace-memory) |
| 🦜 **LangChain** | Python | ✅ v4 | [pip install langchain-hyperspace](https://pypi.org/project/langchain-hyperspace/) |
| 🦜 **LangChain** | TS/JS | ✅ v4 | [npm install langchain-hyperspace](https://www.npmjs.com/package/langchain-hyperspace) |
| 🦙 **LlamaIndex** | Python | ✅ v4 | [pip install llama-index-vector-stores-hyperspace](https://pypi.org/project/llama-index-vector-stores-hyperspace/) |
| 🦙 **LlamaIndex** | TS/JS | ✅ v4 | [npm install llamaindex-hyperspace](https://www.npmjs.com/package/llamaindex-hyperspace) |
| 🔗 **n8n** | No-Code | ✅ v4 | [Community Node: n8n-nodes-hyperspacedb](https://www.npmjs.com/package/n8n-nodes-hyperspacedb) |
| 🤖 **AI Agent Skills** | Any | ✅ v4 | [npm install hyperspacedb-skills](https://www.npmjs.com/package/hyperspacedb-skills) |

---

## 🛠️ Model Context Protocol (MCP)

Connect HyperspaceDB directly to **Claude Desktop**, **Cursor**, **Windsurf**, **Antigravity**, or any MCP-compliant agent to give them persistent cognitive spatial memory.

### 🧠 1. Zero-Code Cognitive Agent Memory (`mcp-hyperspace-memory`)

Drop-in cognitive agent memory server with **8 specialized memory tools** (`memory_remember`, `memory_recall`, `memory_forget`, `memory_update`, `memory_list_sessions`, `memory_explore_hierarchy`, `memory_consolidate`, `memory_verify_claim`):

```bash
# Start Memory MCP server via npx
npx mcp-hyperspace-memory@latest
```

#### Option A: Managed Cloud Memory (Zero Infrastructure)
```json
{
  "mcpServers": {
    "hyperspace-memory": {
      "command": "npx",
      "args": ["-y", "mcp-hyperspace-memory@latest"],
      "env": {
        "HYPERSPACE_API_KEY": "sk_YOUR_YAR_API_KEY",
        "MEMORY_COLLECTION": "agent_memory"
      }
    }
  }
}
```

#### Option B: Local DB Instance + Cloud v5 Embedding API Key (Default Auth)
Run `glukhota/hyperspace-db:latest` locally on your machine. Your vector graph and memory payloads stay 100% private on `localhost`, while text is vectorized via the state-of-the-art continuous `v5_Embedding_801` model in the cloud:

```json
{
  "mcpServers": {
    "hyperspace-memory": {
      "command": "npx",
      "args": ["-y", "mcp-hyperspace-memory@latest"],
      "env": {
        "HYPERSPACE_HOST": "localhost:50051",
        "HYPERSPACE_API_KEY": "sk_YOUR_YAR_API_KEY",
        "MEMORY_COLLECTION": "agent_memory"
      }
    }
  }
}
```

#### Option C: Local DB with Custom Password + Cloud v5 Embedding API Key (Two Keys)
If your local `.env` has a custom security password (`HYPERSPACE_API_KEY=my_local_secret`), provide **two separate keys**:
```json
{
  "mcpServers": {
    "hyperspace-memory": {
      "command": "npx",
      "args": ["-y", "mcp-hyperspace-memory@latest"],
      "env": {
        "HYPERSPACE_HOST": "localhost:50051",
        "HYPERSPACE_API_KEY": "my_local_secret",
        "YAR_API_KEY": "sk_YOUR_YAR_API_KEY",
        "MEMORY_COLLECTION": "agent_memory"
      }
    }
  }
}
```
* `HYPERSPACE_API_KEY`: Authenticates to local gRPC database (`localhost:50051`).
* `YAR_API_KEY` (or legacy `CDE_API_KEY`): Authenticates to cloud `https://the.yar.ink/v1/embeddings` (`v5_Embedding_801`).
*(Get your `sk_` API key at [yar.ink/dashboard](https://yar.ink/dashboard))*.

### ⚡ 2. Full Vector Database & Graph MCP Server (`mcp-hyperspacedb`)

Complete database administration, graph traversal, and cognitive analytics:

```bash
# Start Full Database MCP server via npx
npx mcp-hyperspacedb@latest
```

**Available Tools (30+):**
* `hyperspace_search_text` / `hyperspace_search_wasserstein`: Semantic & Optimal Transport search.
* `hyperspace_insert_text` / `hyperspace_delete_points` / `hyperspace_get_points`: Data CRUD.
* `hyperspace_create_collection` / `hyperspace_delete_collection`: Collection management.
* `hyperspace_graph_traverse` / `hyperspace_explore_graph` / `hyperspace_get_neighbors`: Graph navigation.
* `hyperspace_get_subsumption_tree` / `hyperspace_get_concept_parents`: Hierarchy traversal.
* `hyperspace_analyze_thought_stability` / `hyperspace_predict_momentum` / `hyperspace_get_trust_score`: Cognitive AI.
* `hyperspace_verify_generation`: Tribunal geometric hallucination verification.
* `hyperspace_query_planner`: Natural-language sub-query decomposition and planned retrieval.
* `hyperspace_analyze_geometry`: Gromov Delta → metric recommendation (`cosine`/`l2`/`lorentz`/`poincare`/`hybrid`).
* `hyperspace_rebuild_index` / `hyperspace_vacuum` / `hyperspace_cache_*`: System maintenance.

---

## 📦 SDKs (v4.x Milestone)

Official 1st-party drivers with full **Functional Parity**, Tribunal Verification (`verify_generation`), Delta Sync, and Cognitive Math:

| Language | Path | Status |
| --- | --- | --- |
| 🐍 **Python** | [pip install hyperspacedb](https://pypi.org/project/hyperspacedb/) | ✅ v4.3.0 |
| 🦀 **Rust** | [cargo add hyperspace-sdk](https://crates.io/crates/hyperspace-sdk) | ✅ v4.3.0 |
| 🦕 **TypeScript/JS** | [npm install hyperspace-sdk-ts](https://www.npmjs.com/package/hyperspace-sdk-ts) | ✅ v4.3.0 |
| 🕸️ **WebAssembly** | `crates/hyperspace-wasm` | ✅ v4.3.0 |
| 🎯 **Dart/Flutter** | [hyperspacedb: ^4.3.0](https://pub.dev/packages/hyperspacedb) | ✅ v4.3.0 |
| 🐹 **Go** | `go get github.com/YARlabs/hyperspace-db/sdks/go/v4` | ✅ v4.3.0 |
| 🤖 **ROS2 / C++** | `sdks/ros2`, `sdks/cpp` | ✅ v4.3.0 |
| 🧠 **AI Agent Skills** | [npm install hyperspacedb-skills](https://www.npmjs.com/package/hyperspacedb-skills) | ✅ v4.3.0 |

> 🧠 **AI Agent Skills** (`hyperspacedb-skills`) are structured `SKILL.md` files that teach Cursor, Claude Code, Windsurf, Antigravity, and custom agents how to correctly use HyperspaceDB — covering core CRUD, graph traversal, cognitive AI (Lyapunov/Koopman), Tribunal verification, query planning, DePIN node economics, and the full 30+ MCP tool reference. Install once, all your agents understand HyperspaceDB automatically.

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

**Copyright © 2026 YARlabs**