# HyperspaceDB Architecture Guide

HyperspaceDB is a specialized, high-performance spatial AI and vector database designed for high-throughput hyperbolic and Euclidean embedding search. This document details its internal architecture, command-query separation, storage engine, real-time caching, WriteBuffer protocols, and federated synchronization algorithms.

---

## 🏗 System Overview

The system strictly follows a **Command-Query Separation (CQS)** pattern, optimized for write-heavy continuous ingestion and low-latency search workflows.

```mermaid
graph TB
    subgraph "Client Layer"
        PY[Python SDK]
        TS[TypeScript SDK]
        GO[Go SDK]
        CPP[C++ SDK]
        DART[Dart SDK]
        ROS2[ROS2 Node]
    end
    
    subgraph "API Layer"
        GRPC[gRPC Server<br/>Tonic]
        REST[REST API Server<br/>Axum]
    end
    
    subgraph "Real-Time Ingestion Tier"
        WB[WriteBuffer<br/>DashMap RAM]
        WAL[Write-Ahead Log<br/>Segmented]
        CACHE[L0 Hot Tier Cache<br/>L1 DashMap / L2 HNSW]
    end
    
    subgraph "Core Engine (LSM-Tree + Cascade)"
        MEM[MemTable<br/>Active HNSW]
        GRAPH[Native Property CSR Graph<br/>DynamicGraph / graph.csr]
        CHUNK[Immutable Chunks<br/>SSTables]
        ROUTER[Meta-Router<br/>IVF Centroids]
        CASCADE[Cascade Pipeline<br/>MRL Truncation]
        BACKEND[Chunk Backend<br/>Local/S3]
        QUANT[Quantization<br/>Anisotropic SQ8/Binary]
    end
    
    subgraph "Storage Layer"
        FLUSH[Flush Worker]
        SNAP[Snapshots<br/>rkyv mmap]
        S3[(S3 / Cloud Storage)]
    end
    
    subgraph "Replication & Anti-Entropy"
        MERKLE[256-Bucket Merkle Tree]
        GOSSIP[Gossip Swarm<br/>UDP socket]
    end

    subgraph "Visualization (Phase 4)"
        DASH[React Dashboard]
        DASH -->|/api/graph/explore| REST
        DASH -->|Canvas| POINCARE[Poincaré Disk]
        DASH -->|Canvas| MOMENTUM[Momentum HUD]
    end
    
    PY --> GRPC
    TS --> GRPC
    GO --> GRPC
    CPP --> GRPC
    DART --> GRPC
    ROS2 --> GRPC
    
    GRPC --> WB
    GRPC --> WAL
    REST --> CACHE
    
    WB --> MEM
    WB --> GRAPH
    WAL -.-> FLUSH
    FLUSH --> CHUNK
    GRAPH -.-> SNAP
    CHUNK --> BACKEND
    BACKEND --> S3
    
    style S3 fill:#f9f,stroke:#333,stroke-width:2px
    style ROUTER fill:#9f9,stroke:#333,stroke-width:2px
    style MEM fill:#99f,stroke:#333,stroke-width:2px
    style GRAPH fill:#ff9,stroke:#333,stroke-width:2px
```

### Data Flow: Ingestion & WriteBuffer Path

```mermaid
sequenceDiagram
    participant Client
    participant gRPC / Axum
    participant WAL
    participant WriteBuffer
    participant IndexQueue
    participant MemTable (HNSW)
    
    Client->>gRPC / Axum: insert(vector, metadata)
    gRPC / Axum->>WAL: append(operation)
    WAL-->>gRPC / Axum: persisted
    gRPC / Axum->>WriteBuffer: insert(internal_id, user_id, vector, metadata)
    gRPC / Axum->>IndexQueue: dispatch_to_indexer(internal_id)
    gRPC / Axum-->>Client: success (Reflex Ingest OK)
    
    Note over IndexQueue, MemTable (HNSW): Asynchronous Indexing Task
    IndexQueue->>MemTable (HNSW): build_links_for_node(internal_id)
    MemTable (HNSW)-->>WriteBuffer: remove(internal_id) (Snapshot Promotion)
```

### Data Flow: Schema-Driven Cascade Search (MRL)

```mermaid
sequenceDiagram
    participant Client
    participant QueryEngine
    participant L0 Cache (RAM)
    participant WriteBuffer (RAM)
    participant MemTable (HNSW)
    participant Disk SST (Mmap)
    
    Client->>QueryEngine: search(query_vector, k, filters)
    QueryEngine->>L0 Cache (RAM): check_exact_match()
    alt L0 Cache Hit
        L0 Cache (RAM)-->>Client: returns top-k
    else L0 Cache Miss
        QueryEngine->>WriteBuffer (RAM): scan_linear_parallel(filters)
        QueryEngine->>MemTable (HNSW): traverse_hnsw(truncated_32d)
        QueryEngine->>Disk SST (Mmap): rerank_full_128d(candidates)
        QueryEngine->>QueryEngine: merge_and_deduplicate()
        QueryEngine-->>Client: returns final top-k
    end
```

---

## 🌌 Cosmological Architecture (The Design Philosophy)

HyperspaceDB relies on principles from modern cosmology to execute vector search dynamically. The database maps semantic dispersion to real physical properties:

1. **Multi-Geometric Routing (The Hubble Tension):**
   Upper layers of the HNSW graph utilize the **Klein projective model**, routing queries via cheap Euclidean chord distances (SIMD-optimized), while the bottom exact-search layer converts metrics back to the **Lorentz hyperboloid** for maximum-precision ranking.
2. **Anisotropic Quantization (The Axis of Evil):**
   Semantic vectors are concentrated along principal components (not cleanly isotropic). Our engine applies a weighted Vector Quantization function ($L \approx ||x||^2 ||e_{||}||^2 + h(x) ||e_{\perp}||^2$) to penalize unaligned orthogonal semantic shifts.
3. **Zonal Quantization (The MOND Hypothesis):**
   At the core of the hyperbolic disk, nodes correspond to broad semantic clusters requiring fewer bits of precision (`i8`/`f16`). Nearing the Euclidean horizon ($||x|| \to 1$), exact relationships demand extreme mapping in pure `f64`.
4. **Density Pruning (The $S_8$ Void Tension):**
   Akin to cosmic voids and clustered galaxies, HyperspaceDB performs Density-based Graph Pruning. Outlying vectors inherit restricted edge mappings, reducing RAM.
5. **Memory Reconsolidation (AI Sleep Mode):**
   Continuous Riemannian SGD (`MemoryReconsolidator`) pulls up to 512 nearest vectors towards a target attractor via `TriggerReconsolidation` (`Collection::reconsolidate`, supporting `poincare`, `cosine`, `lorentz`, and `l2`), updates `ExactVectorStore`, invalidates stale flat Layer-0 copies, and relinks affected nodes while preserving metadata.
6. **Relativistic Traversal (Dirac & Momentum):**
   Implicit edges in the graph are navigated using **Momentum Traversal**. Instead of greedy steps, the engine uses **Koopman Extrapolations** (SDK) to predict the next node in the semantic trajectory, simulating inertia in the latent space.
7. **Cross-Feature Matching (Wasserstein-1):**
   Instead of $O(N^3)$ generic OT, we execute an ultra-fast $O(N)$ 1D L1-CDF algorithm to compare distributions along feature axes directly inside the metric dispatch.
8. **Cascading Funnel (The MRL Horiz    To avoid the "Curse of Dimensionality" in RAM, HyperspaceDB uses **Matryoshka Representation Learning (MRL)**. The engine defines a **Cascade Pipeline** in the schema: a truncated "head" (e.g. 64D) is indexed in RAM for microsecond retrieval, while the "tail" (e.g. 1536D) is stored on disk for a final precision-rerank phase.

   *Implementation (4.2.5).* For a single-component L2 / cosine collection whose first cascade layer has `8 ≤ cutoff_dimension < dimension`, the shard's HNSW index is created with `index_dim = cutoff` (`CollectionImpl::index_view` takes the prefix and re-normalizes it for cosine) and the exact store keeps the full `f32` vector. Inserts, WAL replay, `RebuildIndex` and MemTable flushes index the prefix; searches walk the graph with the query prefix and always rerank `max(top_k × HS_RERANK_OVERSAMPLE, rerank_top_k)` candidates on the full vector (never deferred to the scatter-gather layer). The width is persisted in `mrl_index.dim`, so collections created before 4.2.5 (full-dimension data, no marker) keep their layout; `HS_MRL_INDEX=0` disables it. Cold chunks keep full vectors. Stats expose `dimension` (full) and `index_dimension` (prefix). Before 4.2.5 the cutoff was stored but unused. A per-request `mrl_dimension` (truncated scoring on a full-dimension index) re-scores a `4 × top_k` pool on the full vector.

---

## ⚡️ Seastar-Inspired Thread-per-Core Architecture (v4.0.0)

In v4.0.0, HyperspaceDB adopts the architectural philosophy of **Seastar**, transitioning from traditional shared-state concurrency to a **Thread-per-core (Shared-Nothing)** model.

```mermaid
graph TD
    subgraph "Thread-per-Core Ingestion & Query Router"
        REQ[Client Request] --> ROUTER[Deterministic Shard Router<br/>hash(id) % N]
    end

    subgraph "Core 0 Shard (CPU Pinned)"
        S0_MEM[MemTable HNSW 0]
        S0_WB[WriteBuffer 0]
        S0_DIO[Direct I/O Store 0]
        S0_AABB[Spatial AABB Index 0]
    end

    subgraph "Core 1 Shard (CPU Pinned)"
        S1_MEM[MemTable HNSW 1]
        S1_WB[WriteBuffer 1]
        S1_DIO[Direct I/O Store 1]
        S1_AABB[Spatial AABB Index 1]
    end

    subgraph "Core N Shard (CPU Pinned)"
        SN_MEM[MemTable HNSW N]
        SN_WB[WriteBuffer N]
        SN_DIO[Direct I/O Store N]
        SN_AABB[Spatial AABB Index N]
    end

    ROUTER -->|Point Ops: insert/get/delete| S0_MEM
    ROUTER -->|Point Ops: insert/get/delete| S1_MEM
    ROUTER -->|Point Ops: insert/get/delete| SN_MEM

    REQ -->|Scatter-Gather Search| SG[Scatter-Gather Dispatcher]
    SG -->|Parallel Query| S0_MEM
    SG -->|Parallel Query| S1_MEM
    SG -->|Parallel Query| SN_MEM
    SG -->|Lock-Free Merge top-K| RES[Aggregated Top-K]
```

### 1. The Shared-Nothing Principle
* **Zero Cross-Core Contention**: Traditional multi-threaded HNSW structures suffer from CPU cache line bouncing and lock contention across CPU sockets (NUMA). In HyperspaceDB v4, each physical CPU core manages its own isolated shard (`ShardedCollection<M>`).
* **Deterministic Routing**: Insertions, updates, deletions, and point lookups route deterministically via `hash(id) % num_shards`, executing with zero lock contention against other shards.
* **Scatter-Gather Parallel Search**: Queries broadcast simultaneously across all core-pinned shards. Each shard searches its independent sub-graph; the query router gathers the top-K candidate heaps and merges them lock-free in `O(K \log S)` time where $S$ is the number of shards.
* **Shard count follows the collection size (4.2.5)**: every shard is searched on every query, so on one node shards multiply the work per query instead of dividing it. At equal recall, 12 shards gave 4.3× less throughput than one on 100k × 1024-D (2.9× on 20k), and help single-query latency only at many millions of vectors. New collections therefore get one shard per `HS_SHARD_TARGET_VECTORS` (default 2,000,000) of the expected size — the `x-expected-vectors` gRPC metadata or the `expected_vectors` HTTP field — capped at the core count, and a single shard without a hint. `HS_SHARDS` forces a count; existing collections keep the shard layout on disk.
* **Load-aware fan-out**: while fewer searches run than there are cores, shards are searched on separate tasks (lower latency); once every core is busy they run one after another on the calling task, which removes per-shard task wake-ups (12 shards, 16 clients: +18% QPS, −25% p99).

---

## 💾 Storage Layer (Direct I/O & LSM-Tree)

HyperspaceDB uses an **LSM-Tree** inspired architecture with hardware-level **Direct I/O (DIO)** for vector persistence and cascade reranking.

```mermaid
graph TD
    subgraph "Local NVMe Storage"
        WAL_FILES[wal.log / wal.frozen.*]
        META[meta.json / state.json]
        C0[chunk_0.hyp - Direct I/O]
        C1[chunk_1.hyp - Direct I/O]
        AABB_FILE[spatial_aabb.bin]
    end
    
    subgraph "Memory (4096-byte Page Aligned)"
        MEM_T[MemTable HNSW]
        ALIGNED[AlignedBuffer DMA Ring]
        MMAP[Memory Map / Fallback]
    end

    subgraph "Cloud"
        S3[(S3 Bucket)]
    end
    
    C0 -.Direct I/O (O_DIRECT / F_NOCACHE).-> ALIGNED
    C1 -.Direct I/O.-> ALIGNED
    WAL_FILES -.replay.-> MEM_T
    C1 --Offload--> S3
    S3 --Lazy Load--> C1
```

### 1. Direct I/O Engine (`hyperspace-store::direct_io`)
To bypass OS page cache double-buffering and eradicate tail latency spikes during heavy disk reads (such as MRL tail reranking):
* **Page Alignment**: All disk buffers (`AlignedBuffer`) are strictly aligned to 4096-byte hardware page boundaries using `posix_memalign`.
* **Zero OS Buffering**:
  * **Linux**: Files are opened with `O_DIRECT`, streaming vector chunks straight between NVMe PCIe controllers and user-space memory without touching the kernel page cache.
  * **macOS / BSD**: Configured with `fcntl(fd, F_NOCACHE, 1)` to disable unified buffer cache pollution during massive dataset scans.
* **Predictable Tail Latency (p99)**: Eliminates kernel page flush pauses, reducing disk read jitter from >4 ms to under 0.35 ms.

### 2. MemTable, WAL and recovery
Every shard has its own directory, log and state (`shard_open.rs`, `shard_writes.rs`, `shard_storage.rs`):
* `wal.log`, `wal.frozen.<n>`: every write since the last checkpoint. Record format: `[Magic: u8][Length: u32][CRC32: u32][OpCode: u8][Data...]`.
* the memtable: vector files, `index.snap` and `exact_f32/`; `chunk_<uuid>.hyp` directories: immutable chunks.
* `state.json`: which of these are current, the id map, and the last log segment they contain. It is replaced atomically and is the commit point of checkpoints, sealing, rebuilds and compaction.

* **Writes** go to the log and the memtable; a write is acknowledged once it is in the log.
* **Recovery** loads what `state.json` names and replays the log segments after it. Replay is idempotent, so a crash at any moment is safe. `tests/crash_recovery.rs` kills a writer at random moments for every durability mode and shard count.
* **Sealing**: when the log reaches `HS_WAL_SEGMENT_SIZE_MB` or the memtable its RAM budget, and it holds at least `HS_SEAL_MIN_VECTORS` vectors, the memtable becomes an immutable chunk and an empty one takes its place.
* **One current version**: a point is live in the memtable or in exactly one chunk. Each chunk keeps the set of ids it still owns; a chunk without any is deleted.
* **Durability Modes** (all of them survive a crash of the process):
    1. **Strict** (group commit, v4.2.5): every acknowledged write is covered by an `fdatasync`. Writers append under the WAL lock but wait for durability *after* releasing it (`CommitTicket::wait`): the first waiter becomes the leader and one `fdatasync` releases every concurrent writer, so N strict writers cost ~1 fsync instead of N serialized ones.
    2. **Batch**: records are handed to the OS on the batch interval; the background `hs-wal-sync` thread fsyncs them (`HYPERSPACE_WAL_BATCH_INTERVAL`, default 100 ms). No writer pays an fsync under the WAL lock.
    3. **Async** (default): Relies on OS page cache. Max speed; a power loss can cost the latest writes.

### 3. Immutable Chunks (SSTables) & Direct Access
Data is stored in segmented `.hyp` files, each containing a subset of the collection.
* **Chunk Manifest (v4.2.5)**: every chunk directory carries `chunk.manifest` — storage layout (`element_size`, `storage_f32`, `dimension`) and the chunk-local → global user-ID table. Readers decode chunks with the exact layout they were written with, and chunk hits are merged with MemTable hits under their real user IDs.
* **Chunk Index Cache (v4.2.5)**: loaded chunk indexes live in a process-wide LRU (`HS_CHUNK_CACHE_SIZE`, default 64), invalidated on compaction or collection deletion; routed chunks are searched in parallel on Rayon.
* **Quantization**: Vectors are optionally quantized (e.g., `ScalarI8`), reducing size by 8x or more.
* **Direct Read Path**: MRL cascade tail vectors (e.g. dimensions 65..1536) are fetched directly via `DirectVectorStore` without inflating kernel memory.

### 4. S3 Cloud Tiering (hyperspace-tiering)
Cold chunks can be transparently offloaded to **S3-compatible storage**.
* **Upload**: finished chunks are uploaded in the background; a chunk leaves the local disk only once the bucket has it.
* **Local Cache**: uploaded chunks used last stay on the disk, up to `HS_MAX_LOCAL_CACHE_GB` for the whole server.
* **Dynamic Fetch**: Chunks not present locally are automatically downloaded on-demand during search.



---

## ⚡️ Real-Time Acceleration: L0 Cache & WriteBuffer

To bypass the classic bottleneck of HNSW databases (where bulk-inserted vectors remain isolated until fully indexed in the background), HyperspaceDB implements a transparent, dual-layered memory tier.

```
       Incoming Ingestion / Search Request
                     │
          ┌──────────┴──────────┐
          ▼                     ▼
   [WriteBuffer]         [L0 Hot Tier Cache]
   - In-memory DashMap   - L1: DashMap (~1 µs lookups)
   - Rayon-parallel      - L2: Fallback ANN HNSW (~100 µs)
     linear scanning     - Automatic TTL Eviction
   - Snapshot Promotion  - Auto-rebuild (>30% tombstones)
```

### 1. L0 Hot Tier Cache (`hyperspace-cache`)
The L0 Cache resides directly on the client read-path to bypass both HNSW graph traversal and disk reads.
* **L1 Tier (Exact Lookup)**: A 64-shard `DashMap` storing `Arc<Vec<f64>>` + `Arc<HashMap>` data indexed by ID. Lookups complete in **~1 µs**.
* **L2 Tier (ANN Search Fallback)**: Utilizes a high-performance in-memory fallback HNSW graph (`instant-distance`) utilizing `ArcSwap` for lock-free reads during background rebuilds. Lookups complete in **~100 µs**.
* **TTL (Time-To-Live)**: Evaluates the `__ttl` key in vector metadata every 100 ms. Expired records are invalidated from L1 and flagged as tombstones in L2.
* **Self-Healing Rebuilds**: To prevent performance decay from deleted records, a background task automatically rebuilds the L2 ANN graph when the tombstone ratio exceeds **30%**, with a **5-second cooldown** guarding against write storms.
* **Warmup Integration**: When opening collections, a background worker scans `metadata.forward` to preload active keys and de-quantized vectors into the L1 and L2 cache, ensuring high cache hit rates from startup.

### 2. WriteBuffer & Real-time Search Ingestion
The WriteBuffer guarantees that vectors are searchable from the millisecond they are inserted.
* **Buffer Mechanism**: Inserts write to a thread-safe `DashMap` before queuing for background graph linkage.
* **Rayon-Parallel Scanning**: Searches perform a multi-threaded linear scan over the WriteBuffer utilizing AVX2/NEON instructions, evaluating Euclidean or Hyperbolic distances alongside box, cone, or spherical filters.
* **Snapshot Promotion**: Once the background indexing thread completes linking a node into the main HNSW graph, it is removed from the `WriteBuffer`, preventing memory bloat.

---

## 🕸 Indexing Layer (hyperspace-index)

### Metric Abstraction & HNSW
We use a Generic Metric system (`Metric<N>`) to support multiple geometries efficiently, dispatched at compile-time via Const Generics.

```mermaid
graph TD
    L2_0[Layer 2: Entry Point]
    L1_0[Layer 1: Node 0]
    L1_1[Layer 1: Node 1]
    L0_0[Layer 0: Node 0]
    L0_1[Layer 0: Node 1]
    L0_2[Layer 0: Node 2]
    L0_3[Layer 0: Node 3]
    
    L2_0 --> L1_0
    L2_0 --> L1_1
    L1_0 --> L0_0
    L1_0 --> L0_1
    L1_1 --> L0_2
    L1_1 --> L0_3
    L0_0 --> L0_1
    L0_1 --> L0_2
    L0_2 --> L0_3
```

#### Core Metric Formulations
1. **Hyperbolic Space (Poincaré Ball)**
   * **Formula**: $ d(u, v) = \text{acosh}\left(1 + 2 \frac{||u-v||^2}{(1-||u||^2)(1-||v||^2)}\right) $
   * **Optimization**: Employs pre-computed scaling factors $\alpha = 1 - ||u||^2$ and bypasses expensive hyperbolic functions during graph routing.
   * **Constraint**: Vectors strictly satisfy $||u|| < 1$.

2. **Euclidean Space (Squared L2)**
   * **Formula**: $ d(u, v) = \sum (u_i - v_i)^2 $
   * **Optimization**: Squared L2 distance to avoid square root calls.

3. **Wasserstein-1 (Cross-Feature Matching)**
   * **Formula**: $ d(u, v) = \sum |CDF_u(i) - CDF_v(i)| $
   * **Optimization**: O(N) evaluation instead of $O(N^3)$ optimal transport solvers.

4. **Hybrid Metric (Fused Lorentz + L2)**
   * **Logic**: Linear combination of hyperbolic and Euclidean distance metrics per request.

### 5. Spatial AABB Indexing (`hyperspace-index::spatial_aabb`)
Spatial filtering (`InBox`, `InBall`) in high dimensions traditionally requires evaluating filters sequentially across thousands of visited nodes. In v4.0.0:
* **Bounding Box Segments**: Every 32 vectors are aggregated into an `AabbSegment` recording per-dimension min/max bounds.
* **Hierarchical Pruning**: Before candidate evaluation, the query's bounding box is checked against the segment bounds. If disjoint, the entire segment (all 32 vectors) is rejected with zero vector memory access.
* **Pruning Efficiency**: Eliminates **95% to 99.9%** of candidate vector reads on spatial bounded queries.

### 6. Hardware-Level L1 Cache Prefetching (Two-Phase Pipelining, K = 2)
Vector traversal during HNSW beam search is memory-latency bound. HyperspaceDB inserts hardware cache prefetch hints directly into the inner graph search loop (`search_layer0`, `search_layer0_flat`, and `search_layer_candidates`):
* **x86_64**: `core::arch::x86_64::_mm_prefetch(ptr, _MM_HINT_T0)` preloads neighbor vector headers into L1 data cache.
* **AArch64 (Apple Silicon / Graviton)**: `prfm pldl1keep, [ptr]` assembly prefetch instruction warms L1 cache lines prior to SIMD distance evaluation.
* **Two-Step Lookahead ($K = 2$)**: Empirically tuned lookahead distance fetching 2 candidates in advance (`idx + 2`), fully overlapping the 150–250 cycle DRAM latency with ongoing SIMD distance computation, yielding an extra +5% to +10% QPS on memory-bound workloads.

### 7. Epoch-Based Zero-Cost Visited Tracking Lifecycle (v4.2.2)
In v4.2.2, visited tracking was upgraded to an **Epoch-Based Generation Lifecycle** over the compact visited flat buffer:
* **Generational Epoch Tracking**: Rather than performing a linear `fill(0)` memset over hundreds of kilobytes or megabytes of memory on every search query, `VisitedScratch` tracks visits using a `u16` generation epoch (`scratch.epoch += 1`).
* **Zero-Cost Reset on Multi-Million Node Indexes**: Eliminates the linear memory scrubbing penalty as indexes scale. On a 50,000,000-node index, per-query visited reset overhead drops from **310 µs down to 4.3 µs** (a **72× speedup**).
* **Guaranteed Wrap-Around Safety**: When `epoch` wraps around at `u16::MAX` (after 65,535 queries per thread), the buffer performs a single sweep `fill(0)` and resets `epoch = 1`, completely amortizing the zeroing cost.

### 8. Flat Navigation & Cache-Aligned Layer-0 (`FlatLayer0Segment`) (v4.2.1 / v4.2.2)
In frozen `.hyp` chunks and SSTables generated by `SemanticCompactor`, HyperspaceDB eliminates pointer chasing (`ArcSwap<Vec<NodeId>>` and external vector store dereferencing) in favor of a monolithic, contiguous, 64-byte aligned memory buffer:

```
[Traditional HNSW Pointer Chasing]
Candidate Node -> [Boxcar Chunk Lookup] -> [ArcSwap Atomic Load] -> [Vec<NodeId> Heap Ptr] -> [VectorStore Heap Ptr]
                                                                                               (3-4 Cache Misses)

[Flat Navigation Layout (v4.2.1 / v4.2.2)]
offset = id * STRIDE
ptr = base_ptr + offset -> [64B FlatNodeHeader | Neighbors [u32; M] | Quantized Vector Bytes | 64B Padding]
                           (Single fetch brings Header, Edges, and Vector directly into L1/L2)
```

* **Cacheline Alignment**: Uses `AlignedBuffer` with `alloc_zeroed` at 64-byte boundaries. Every header, neighbor list, and vector payload starts at an exact multiple of 64 bytes, avoiding split cache line reads on modern CPU architectures.
* **Automatic Snapshot Freezing & Zero-Barrier Immutable Reads (v4.2.2 / v4.3.0)**: `HnswIndex::save_snapshot` freezes Layer-0 into `FlatLayer0Segment` and writes `flat_l0.bin` sidecars. In v4.3.0, immutable heap/mmap segments expose zero-barrier neighbor slices (`neighbors_slice_if_immutable`), `search_layer0_flat` prefetches the next beam candidate's cache lines, and `update_storage` automatically clears stale `flat_l0` copies.
* **Connected Parallel HNSW & Exact Store NVMe Auto-Tiering (v4.3.0)**:
  * `HnswIndex::index_nodes_parallel` (used by `RebuildIndex`, `Flush Worker`, and `Semantic Compactor`) combines a 64-node sequential warmup, atomic `(max_layer, entry_point)` CAS promotion (`entry_state: AtomicU64`), multi-threaded `index_node`, and `repair_disconnected_layer0` BFS bridging to guarantee 1 connected component.
  * `ExactVectorStore::open_with_hint` checks `available_ram_bytes()` (< 50 µs) and `HS_EXACT_STORE_MODE=auto|mmap|direct`: when exact `f32` vectors exceed 45% of available RAM, `ExactVectorStore` automatically spills to `DirectVectorStore` (`O_DIRECT` / `F_NOCACHE` with 64 KiB `append_batch` writes and thread-local aligned read buffers) while the quantized HNSW graph remains in RAM.
  * `MetadataIndex` interns repeated forward metadata keys via `KeyInterner` (`u32` IDs + `SmallVec`).
* **Empirical Benchmarks (50k × 1024D)**:
  * **1-bit extreme quantization**: **+26.5% QPS** (21,362 → 27,024 QPS), **2.3x lower P99 tail latency** (169.6 µs → 72.9 µs).
  * **8-bit scalar quantization**: **+14.3% QPS**, **23% lower P99 tail latency**.

### 9. Hardware Runtime SIMD SQ8 f32 Vector Kernels (v4.2.2)
HyperspaceDB v4.2.2 introduces optimized runtime SIMD distance evaluation for scalar-quantized 8-bit (SQ8) vectors:
* **Single-Precision f32 Kernel Acceleration**: Replaced scalar f64 accumulator loops in `distance_bytes_euclidean_sq_f32`, `distance_bytes_poincare_sq_f32`, and `distance_bytes_lorentz_f32` with high-throughput single-precision vector math.
* **Dynamic Hardware Dispatch**: Core distance routines (`sq8_l2_sq` and `sq8_dot`) dynamically select the highest-capability SIMD instruction set at runtime:
  * **x86_64 AVX-512**: Unrolled 512-bit FMA (`_mm512_fmadd_ps`) with fast i8-to-f32 widening.
  * **x86_64 AVX2**: 256-bit FMA (`_mm256_fmadd_ps`) with 8-way parallel accumulation.
  * **AArch64 NEON**: 128-bit vector fused multiply-accumulate (`vfmaq_f32`).
  * **Portable Scalar**: Auto-vectorized 4-accumulator unrolled fallback.
* **Single Query Quantization**: The incoming query vector is converted to `f32` once per search request and reused across all beam candidates, delivering up to **3.4× speedup** on distance evaluation kernels.
* **Zero-Allocation Exact Rerank Pipeline**: Direct buffer reuse in `crates/hyperspace-server/src/collection.rs` eliminates intermediate scratch allocations and redundant memory copies during exact reranking.

### 10. Hardware SIMD 801D Hybrid Engine, Stable Hyperbolic Difference & Zero-Alloc Traversal (v4.2.4)
HyperspaceDB v4.2.4 introduces deep mathematical and SIMD kernel optimizations for complex hybrid and non-16-multiple manifolds:
* **SIMD Alignment & 801D Hybrid Acceleration ($\mathbb{H}^{33} \times \mathbb{R}^{768}$)**:
  * **Hybrid head / tail codes (4.2.5)**: every quantized hybrid level stores `[head f32 × 33][tail code]` for any tail width. `AsymmetricHybrid801` (`medium`) codes the tail as int8 with a per-vector scale in the `alpha` slot (`alpha = max|tail|`; pre-4.2.5 codes stored `alpha = 1` with the fixed step 1/127 and decode unchanged) and scores it with the int8 `Sq8Query` kernel. `rabitq*` / `pq4` build their quantizer on the `dimension − 33` tail (`hybrid_tail_coded`, `code_dim`): calibration and query preparation see only the tail, and `hybrid_coded_dist_sq` returns `d_lor(head)² + tail estimate`. New hybrid collections map the other levels onto these codes (`CollectionMetadata::hybrid_tail_mode`: turbo / medium_plus → 4-bit, ternary → 2-bit, extreme → 1-bit, pq / opq → PQ4); the `hybrid_codes.v2` marker keeps older directories on their original codes.
  * Hybrid embeddings split into a 33D Lorentzian head ($1 \text{ time} + 32 \text{ spatial}$) and a 768D Euclidean tail. The 32 spatial coordinates align perfectly with 16-lane SIMD registers (`2 × 16` floats on AVX-512 or `4 × 8` on AVX2), executing with zero scalar tail iterations.
  * **Cross-Manifold Early-Abandon**: `hybrid_f32_bytes` checks the beam search threshold after evaluating the 33D hyperbolic head. If $d_{\text{lor}} > \text{threshold}$, the kernel immediately aborts without touching the remaining 768 Euclidean floats.
  * Vectorized `HybridQuantizedVector::distance_bytes_mrl_f32` combines hardware Lorentz difference with SQ8 L2 FMA (`simd::sq8_l2_sq`), dropping 801D Hybrid build time by **8.54×** (1379.9 ms → 161.6 ms) and surging search throughput by **17.41×** (1,910 → 33,249 QPS) with 100% Top-1 recall.
* **Numerically Stable Lorentz Difference Identity**:
  * Fixed catastrophic cancellation $t_u \cdot t_v - \mathbf{x}_u \cdot \mathbf{x}_v$ at large hyperbolic radii $t \gg 1$ in `lorentz_f32_bytes_thresh` using the identity:
    $$\cosh(d) = 1 + \frac{1}{2}(\|\Delta \mathbf{x}\|^2 - \Delta t^2)$$
  * Implemented a branchless 4-term Puiseux series for small hyperbolic distances $x = \cosh(d) - 1 < 0.0625$ ($\sqrt{2x}\,(1 - \frac{x}{12} + \frac{3x^2}{160} - \frac{5x^3}{896})$) in `acosh_from_cosh`, bypassing expensive transcendental `ln_1p` calculations while maintaining $< 10^{-7}$ relative error.
* **Zero-Allocation Node Decoding & Scoped StorageView**:
  * `load_node_coords_f32` decodes directly from memory-mapped slices into thread-local scratch vectors for `AsymmetricHybrid801` and `ProductQuantization`/`OPQ`, eliminating up to 3 heap allocations per candidate during HNSW heuristic pruning (`select_neighbors`).
  * Scoped `StorageView` holds a single `ArcSwap` guard across entire traversal loops (`prune_connections`, `select_neighbors`, `search_layer0`, greedy zoom-in), completely removing per-neighbor atomic atomic segment pointer loads.
  * Product Quantization ADC distance (`distance_bytes_thresh`) uses bounds-free unrolled lookups with a 50% subvector threshold check for $M \ge 32$, accelerating ADC lookups by 1.8×.
  * `collection.rs` skips write buffer search, sorting, and deduplication when `write_buffer.is_empty()`.

### 11. Zero-Copy Byte SIMD, 8B Packed Candidates & KAG Beam Routing (v4.2.4)
HyperspaceDB v4.2.5 eliminates memory copying and allocation bottlenecks across HNSW candidate queues, connection pruning, and knowledge graph traversal:
* **8-Byte Packed Candidate Structure (`Candidate` & `MaxCandidate`)**:
  * Packed priority queue candidates into `#[repr(C, align(8))] struct Candidate { id: NodeId, distance: f32 }`.
  * The heap key places the (order-preserving) distance bits in the high half and `id` in the low half of a `u64` (v4.2.5: built arithmetically instead of by `transmute`, see section 12). Comparisons execute in a **single 1-cycle integer `u64` comparison instruction** without float unpacking or bit-shifting, cutting `BinaryHeap` memory footprint by 50% (8B vs 16B) and doubling CPU cache line efficiency.
* **Zero-Copy Byte-to-Byte SIMD Distance Kernels (`&[u8]` vs `&[u8]`)**:
  * Implemented vectorized distance kernels that operate directly between stored vector slices in memory: `l2_sq_pair_neon`, `l2_sq_pair_avx2`, `l2_sq_f32_bytes_pair_adsampling`, `lorentz_f32_bytes_pair_thresh`, `hybrid_f32_bytes_pair`, and `sq8_lorentz_bytes_pair`.
  * `HnswIndex::select_neighbors` and `prune_connections` use `dist_storage_bytes_pair`, comparing candidates directly from `StorageView` without unpacking into `Vec<f32>` or performing intermediate `memcpy`s (saving up to 256 KB per node in 1024D spaces and eliminating 3 heap allocations per prune).
  * Inner loop in `search_layer_candidates` maintains a tightly coupled `curr_worst` threshold updated immediately when `results.len() >= ef`.
* **Optimized 2-Checkpoint ADSampling Early-Abandonment**:
  * Replaced multi-step statistical sampling with a 2-checkpoint early-abandon protocol at 50% and 75% of dimension, using precomputed constant bounds (`0.65 * t` and `0.92 * t`). Eliminates repeated `sqrt` calls and horizontal SIMD reductions.
  * v4.2.5: the statistical bounds are reserved for rotated data; unrotated storage checks the exact bound at the same checkpoints (section 12).
* **Fused SQ8 Lorentz Kernel & Integer Dot Accumulation (`sq8_dot_and_qsq`)**:
  * In `crates/hyperspace-core/src/simd.rs`, fused dot product and norm-square accumulation into a unified integer SIMD pipeline (`vmull_s8` + `vmlal_s8` + `vpadalq_s16`), cutting FP FMA ops in half and scaling once at the end.
  * Solved catastrophic cancellation and quantization degradation at deep hyperbolic radii ($t \approx 25$): **Recall@10 surged from 31.5% to 93.5%** while index build time dropped by **2.14×** (48 ms → 22.11 ms) at ~80,000 QPS.
* **KAG-Guided HNSW Traversal (`GraphEngine` CSR Beam Expansion)**:
  * Wired `HnswIndex::set_graph_engine` / `with_graph_engine`. During `search_layer0`, expanding active outgoing KAG CSR edges (`csr.neighbors(cand_id)`) seamlessly bridges semantic gaps across distant geometric clusters in a single traversal pass.
* **Lazy `SpatialAabbIndex` & Zero-Heap Scratch**:
  * Bounded spatial AABB index synchronization via `indexed_count: AtomicU32`, completely bypassing spatial index lock contention during high-throughput vector ingestion unless geometric bounding filters (`InBox`/`InBall`) are executed.
  * Zero-heap allocation serialization into `VectorStore` using thread-local `BYTES_SCRATCH` and metric-specific `build_hyper_vector`.

---

## 🔄 Upgrading Stored Data

`storage.json` in the data directory names the storage format. At startup (`upgrade.rs`):

1. **Newer format than this server knows**: it refuses to start.
2. **Older or no marker**: everything is copied to `.before-4.3.0`. The copy is made under a temporary
   name and renamed, so an existing copy is always complete, and it is never overwritten.
3. **3.x collections** (`migration.rs`) are read from their log and written as new collections. The
   originals move to `legacy_v3_migrated/` after the new collection is complete.
4. **4.0 to 4.2 collections** are converted when they are opened: the collection-wide log is merged
   into the logs of the shards (`sharded_engine.rs::merge_unified_wal`).
5. The marker is written after every collection has been opened. Until then each start continues.

`hyperspace-server data rollback` swaps the copy back in with renames.

---

## 🔁 Replication & Consistency (Anti-Entropy)

HyperspaceDB implements a hybrid replication model supporting both high-availability Cloud deployments and dynamic Edge swarms.

### 1. Leader-Follower replication
Implemented in `crates/hyperspace-server/src/replication.rs` over an internal gRPC service (`replication.proto`).
* **Numbered changes**: the leader numbers its changes and keeps the latest ones in memory (`HS_REPLICATION_BUFFER_MB`). A follower that knows its position (epoch + sequence) gets the changes after it; every other follower gets a full snapshot first. A restarted leader starts a new epoch.
* **Snapshots**: points the follower already has are skipped, points and collections the leader does not have are removed. Changes made meanwhile are replayed afterwards; they carry whole points, so repeating one is harmless.
* **Errors**: a follower that cannot apply a change forgets its position and synchronizes again instead of silently diverging.
* **Not covered**: automatic failover, and graph edges added by users.

### 2. Edge-to-Edge Gossip Swarm (Robotics / P2P)
Used for decentralized networks without a central coordinator:
* **UDP Heartbeats**: Nodes broadcast a `GossipMessage::Heartbeat` (containing collection hashes and clock state) every 5 seconds over raw `tokio::net::UdpSocket`.
* **Zero-Dependency**: No heavy DHT or libp2p layers; topology is self-healing using `PEER_TTL` timeouts.
* **Merkle Delta Sync**: Discovering nodes exchange 256-bucket rolling XOR hashes (vector ID % 256). Only diverging buckets are synchronized.

```mermaid
graph TD
    ROOT[Root Hash]
    B0[Bucket 0<br/>Hash]
    B1[Bucket 1<br/>Hash]
    B255[Bucket 255<br/>Hash]
    
    V0_0[Vec 0]
    V0_1[Vec 256]
    V1_0[Vec 1]
    V1_1[Vec 257]
    V255_0[Vec 255]
    
    ROOT --> B0
    ROOT --> B1
    ROOT --> B255
    
    B0 --> V0_0
    B0 --> V0_1
    B1 --> V1_0
    B1 --> V1_1
    B255 --> V255_0
```

---

## 🧹 Memory Management & Stability

### Cold Storage & Lazy Loading
1. **Lazy Loading**: Collections do not consume memory on startup; only collection metadata schemas are read. Active HNSW structures load on-demand during the first search/get operation.
2. **Idle Eviction (Reaper)**: A background monitor tracks collection access times. Collections inactive for over 1 hour (`HS_IDLE_TIMEOUT_SEC`, `0` = never) are automatically serialized to disk and pruned from memory.
3. **Graceful Shutdown**: Core `Collection` drop implementations ensure that active background indexing loops, UDP gossip heartbeats, and snapshot threads are immediately cancelled to prevent memory leaks and thread panics.
4. **Jemalloc Tuning**: Integrated with aggressive OS dirty-page decay models (`dirty_decay_ms:0`) to guarantee memory reclamation post-vacuuming.

---

## 🏙 Multi-Tenancy

* **Logical Isolation**: Collection namespaces are physically separated by `user_id` prefixes: `{user_id}_{collection_name}`.
* **API Protection**: The API key determines the tenant and the role (`auth.rs`); one table maps every HTTP route and gRPC method to the role it needs. Only administrators may act for another tenant through `x-hyperspace-user-id`.
* **Accounting Engine**: Per-tenant memory footprints and disk allocations (including `mmap` segments) are tracked dynamically to support resource-based billing models.

---

## 🛠 Technology Stack

```mermaid
graph LR
    subgraph "Core Runtime"
        RUST[Rust Nightly]
        SIMD[SIMD AVX2/NEON]
        TOKIO[Tokio Async]
        RAYON[Rayon Parallelism]
    end
    
    subgraph "Storage & Deserialization"
        MMAP[memmap2 Zero-Copy]
        RKYV[rkyv mmap serialization]
        DASH[DashMap Sharding]
    end
    
    subgraph "Networking"
        TONIC[Tonic gRPC]
        AXUM[Axum REST API]
        PROTO[Protobuf]
    end
    
    subgraph "WebAssembly / Browser"
        WBIND[wasm-bindgen]
        REXIE[rexie IndexedDB]
    end
    
    RUST --> SIMD
    RUST --> TOKIO
    RUST --> RAYON
    RUST --> MMAP
    RUST --> RKYV
    RUST --> DASH
    RUST --> TONIC
    RUST --> AXUM
    TONIC --> PROTO
    RUST --> WBIND
    WBIND --> REXIE
```

---

## 📊 Performance Characteristics (v4.0.0 vs v3.x)

| Operation | v3.x Latency (P99) | v4.0.0 Latency (P99) | v4.0.0 Throughput | Architecture Improvement Notes |
|-----------|--------------------|----------------------|-------------------|--------------------------------|
| **L1 Cache Lookup (exact)** | ~1 µs | **< 0.8 µs** | 1,250,000+ QPS | Bypasses all locks and IO |
| **L2 Cache Search (ANN)** | ~100 µs | **~85 µs** | 240,000+ QPS | Lock-free HNSW fallback, 64-bit VisitedScratch |
| **Server Core Ingest (Rust Engine)** | ~11,000 vec/s | **67,500 vec/s** | 7.4 ms / 500 vec | Lock-free MemTable + async WAL pipelining (6.1× faster) |
| **Fast Path Raw Bulk Ingest** | 10,932.9 vec/s | **15,319.4 vec/s** | 0.65 s / 10k vec | Single Shard Fast Path bulk import (+40.1%) |
| **WriteBuffer Insert (WAL + RAM)** | ~6.4 µs | **~4.1 µs** | 245,000 QPS | Thread-per-core deterministic routing, zero lock contention |
| **WriteBuffer Linear Scan** | < 2.0 ms | **< 1.1 ms** | 90,000 QPS | SIMD AVX2/Neon vectorized scan on pinned core |
| **Search (MRL Cascade + Direct I/O)** | 15.04 ms (P50) / 33.75 ms (P99) | **2.50 ms** (P50) / **3.14 ms** (P99) | **397.1 QPS** (measured) | 129D RAM Head + 801D Direct I/O NVMe Rerank (zero page cache overhead, 6.16× speedup) |
| **Search (Euclidean 1024D)** | 30.23 ms (P50) / 48.10 ms (P99) | **6.98 ms** (P50) / **7.84 ms** (P99) | **142.5 QPS** (C=1); **311.6 QPS** (C=10); **296.1 QPS** (C=30) | Lock-free `ArcSwap` neighbour lists + L1 prefetch + 64-bit VisitedScratch tokens |
| **Spatial Bounded Search (InBox/InBall)**| 6.68 ms (P50) / 67.46 ms (P99) | **0.51 ms** (P50) / **1.33 ms** (P99) | **1,774.0 QPS** (measured) | **Spatial AABB Index**: 95-99.9% candidate pruning (22.28× speedup) |
| **Direct I/O NVMe Read Jitter** | > 4.0 ms | **< 0.35 ms** | Line-rate NVMe | `O_DIRECT` / `F_NOCACHE` bypassing kernel page flush |
| **Cross-Core Lock Contention** | 280-450 ns | **0 ns** | Linear Scaling | Seastar-style Shared-Nothing Sharded Architecture |
| **HNSW Index Build (25k 1024D)** | 121.98 s (204.9 built/s) | **78.54 s** | **318.3 built/s** (measured) | Parallel shard construction queues (43.45 s saved, 1.55× faster) |
| **Cold Startup / Migration** | < 50 ms | **< 45 ms** | — | Automatic non-blocking startup migration (data -> data_v4) |
| **Synchronous Snapshot** | ~500 ms | **~320 ms** | — | Page-aligned Direct I/O streaming |

> 📌 *Empirically verified in [BENCHMARK_V3_VS_V4_REPORT.md](BENCHMARK_V3_VS_V4_REPORT.md) and `BENCHMARK_GRAND_REPORT.md` on Apple Silicon / target-cpu=native.*

### 12. Performance & Recall Audit (v4.2.5)
* **Flat Layer-0 Arena (`hyperspace-index::layer0`)**: all layer-0 neighbor lists of the *live* graph sit in fixed-stride `[seq | count | n_0 … n_cap]` slots of geometrically growing `AtomicU32` segments. Readers take a lock-free seqlock snapshot; writers serialize per slot by CAS on `seq`. Upper levels use `Box<[RwLock<SmallVec<[NodeId; 16]>>]>`, which is empty for the `1 − 1/M` of nodes that only live on layer 0. The beam prefetches the next candidate's slot while scoring the current neighbors.
* **Per-Query Distance Kernels (`DistKernel`)**: `(quantization mode, metric, storage precision)` is resolved once per query into a small enum (`F32L2`, `F32Poincare`, `F32Lorentz`, `F32HybridSq`, `F32Dot`, `Sq8L2`, `F64L2`, `F64Lorentz`, `RaBitQ` (1/2/4-bit), `Pq4`, `Generic`), so the hot loops dispatch on a loop-invariant value instead of the full decision tree.
* **Candidate Keys**: `(ordered_f32_key(d) << 32) | id` keeps 8-byte candidates correct for negative distances; hyperbolic metrics store `cosh(d) − 1` (`dist_bias`) so near neighbors keep full `f32` precision.
* **Hybrid Metric**: the index ranks by `d_lor² + ‖Δe‖²` and applies `sqrt` only to returned results (`finalize_distance`); the Lorentz head uses `acosh_sq_from_cosh` (6-term series, no `ln` / `sqrt` for `cosh − 1 < 0.1`).
* **Exact Early Abandon**: ADSampling's statistical slack requires randomly rotated vectors, so unrotated storage uses the exact lower bound `partial_sum > threshold` (`simd::EXACT_EARLY_ABANDON`).
* **Graph Maintenance**: standard HNSW level distribution (promotion probability `1/M`); pruning to `m_max` as soon as a list overflows when a SIMD pair kernel is available (25% slack for decode-heavy quantized modes); optional Vamana α (`HS_HNSW_ALPHA`); **`repair_deleted`** relinks live nodes around tombstones from their 2-hop neighborhoods (α = 1.2), restores reverse edges and moves a deleted entry point. It runs automatically once deletes exceed `max(256, 5%)`.
* **Filtered Search**: an order-preserving `f64` numeric index (`ordered_f64_key`) answers `Range` filters in `O(log N + matches)`; `Not` uses `insert_range` + bitmap difference. For selective filters, **ACORN-style traversal** never scores filtered-out neighbors and explores their neighbors (2-hop) instead; **adaptive ef** (`HS_SEARCH_PATIENCE`) stops a beam that has stopped improving.
* **Online Quantizer Calibration**: trained modes (`rabitq`, `rabitq4`, `rabitq2`, `pq4`, `pq`, `opq`) hold their quantizer in an `ArcSwapOption`. The shard indexer fits it on exact vectors from the raw-vector cache once the shard holds `HS_AUTO_CALIBRATE_MIN` vectors (4,096 minimum for `pq` / `opq`) and again after every 8× growth. `calibrate_online` / `refit_online` swap the quantizer under an exclusive calibration gate, while every encode-and-append holds it shared, then re-encode all codes stored before the swap on every core (rayon, short gate sections); the state is persisted as `quantizer.calibrated`.
* **Per-Query Prepared Kernels**: `prepare_query` builds a `QueryPrep` once per query (and per inserted node): PQ / OPQ / PQ4 lookup tables, the RaBitQ bit-plane query (1-bit) or int8 plane-layout query (`rabitq4` / `rabitq2`), a `BitPlaneLut` nibble table for `extreme` / `ternary` (masked sums in `D/4` table loads; Σq and ‖q‖² hoisted out of the candidate loop) and a de-interleaved `f32` query for `medium_plus`, scored with a NEON block kernel on aarch64.
* **Per-Request Beam Width**: `SearchRequest.ef_search` (clamped to `HS_MAX_EF_SEARCH`) overrides the collection's `ef_search`; an unset field passes 0 so the collection's configured value (`HS_HNSW_EF_SEARCH`, `ConfigUpdate`) applies on every shard.
* **Exact Flat Scan for Small Shards**: an unfiltered search on a shard with at most `ef · 2M` live nodes (`HS_FLAT_SCAN`) scans every live vector sequentially with the per-query kernel and an early-abandon threshold instead of walking the graph; such shards also skip the frozen layer-0 segment copy. Shards return results without metadata (`skip_metadata`); the scatter-gather layer fetches it for the merged top-k only.
* **Auto-tuned beam (`HS_AUTO_EF`, 4.2.5)**: a graph over more nodes needs a wider beam for the same recall, and how much depends on the data *and on the queries*. The index keeps every 8th unfiltered query (last 64). A background task (`spawn_ef_tuner`) re-measures the beam when the graph has doubled, when 16 real queries are first available, and after every 512 new samples (at most once a minute), always with the indexing queue idle (a due measurement counts in `indexing_queue`, so readiness checks wait for it). `HnswIndex::tune_ef_search` takes the exact top-10 of a flat scan of the same codes for each query — the sampled real queries, or before any arrive local centroids of stored vectors — and picks the smallest beam of a fixed ladder (16 … 1024) whose top-`10 × oversample` graph candidates contain ≥ `HS_AUTO_EF_TARGET` (0.99) of the flat scan's top-`10 × oversample` (with rerank the true top-10 can sit anywhere in that list). Synthetic queries alone proved unreliable: on diffuse clusters they chose ef = 16 where the real queries needed 768 (recall 90.2% → 100% once tuned on them). The collection's `ef_search` stays a floor; an explicit request `ef_search` is used as given.
* **Idle-core parallelism inside one query**: while fewer searches run than half the cores, a flat scan is split across idle cores (rayon, ≥ 2,048 rows per part) and a wide rerank pool across ≥ 128-candidate parts; under load both stay on the calling thread. One 20k × 1024-D shard: f32 flat scan 1.28 → 0.42 ms, int8 0.42 → 0.16 ms per query.
* **Coarse-code rerank pool**: 1–2-bit and PQ codes rank true neighbours far down the list, so their rerank pool is `top_k × oversample × 24` in total (split across shards), the pool the former 12-shard default gave implicitly.
* **Scatter-Gather Fan-Out**: a collection is split into `S` shards (`id % S`). Each shard runs the caller's full `ef_search` and returns `max(top_k + 6, 2·top_k)` candidates (`shard_fanout`); the results are merged by distance. HNSW cost grows only logarithmically with shard size, so shrinking the per-shard beam (as 4.2.4 did with `ef / √S`) trades recall for QPS rather than removing redundant work.
* **Frozen Flat L0 Safety**: the immutable `FlatLayer0Segment` is used only while it covers every live node (fresh inserts are never hidden), neighbor reads are seqlock-validated, and `flat_l0.bin` is written to a temporary file and renamed: rewriting a file from its own memory map deadlocks in the macOS kernel.

---

## 🗜️ Multi-Tier Vector Quantization & Rerank Engine (v4.0.0)

HyperspaceDB v4.0.0 integrates five distinct quantization precision tiers, verified empirically across 20,000 unit-normalized 1024D embeddings (see [BENCHMARK_QUANTIZATION_SWEEP.md](BENCHMARK_QUANTIZATION_SWEEP.md)):

| Mode | Bits / Dim | Bytes / Vec | Compression | Single-Pass Recall@10 | With Server Rerank | Search QPS (single-pass → rerank) | Target Workload |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **`none`** | 32-bit | 4,100 B | **1.0×** | **99.95%** | — | 219 | Ground truth, legal / medical |
| **`medium`** | 8-bit | 1,028 B | **4.0×** | **88.45%** | 99.75% (×4) | 310 → 242 | Enterprise RAG standard |
| **`medium_plus`** | 4-bit | 772 B | **5.3×** | **87.10%** | 99.80% (×4) / 99.90% (×8) | 281 → 311 / 278 | High-throughput microservices |
| **`turbo`** | 4-bit | 520 B | **7.9×** | **87.35%** | **100.00%** (×4) | 759 → 682 | Spherical Lloyd-Max + FWHT rotation |
| **`ternary`** | 1.58-bit (BitNet) | 264 B | **15.5×** | **41.00%** | **92.60%** (×10) | 1,420 → 980 | SOTA BitNet weights, 25.2× SIMD popcount dot speed |
| **`extreme`** | 1-bit (RaBitQ-style) | 132 B | **31.1×** | **36.00%** | 96.55% (×4) / 99.20% (×8) / 99.90% (×16) | 1,127 → 886 / 670 / 535 | Edge, IoT, robotics, ultra-high-scale |

> Figures measured on Apple Silicon (single node, 20k × 1024D, `ef_search=100`, release + `target-cpu=native`); see the sweep report for P50/P95 latency and RSS. Server rerank re-scores `rerank_factor × top_k` candidates against exact vectors in the memory-mapped exact store (`exact_f32/`, one `dim × 4 + 4`-byte slot per internal id with a presence flag); it is on by default for quantized collections.

* **Two-stage search (4.2.5)**: `medium` (ScalarI8) codes carry a per-vector scale (`round(x · 127 / max|x|)`, scale in the code tail, marker `sq8.scaled`) and are scored by an int8 dot-product kernel (`SDOT` / NEON / AVX2) against an int8-quantized query: `‖x − q‖² = s_x²Σc² − 2 s_x s_q Σc·q̂ + ‖q‖²`. Multi-shard collections with fine codes (`medium`, `medium_plus`, `turbo`) defer the exact rerank: shards return code candidates and the merged `top_k × oversample` are reranked once with the f32 SIMD kernel straight from the exact store. Coarse codes (1–2 bit, PQ) keep the wider per-shard pool, reranked in parallel inside each shard.
* **`RebuildIndex`** streams exact vectors one at a time into a new graph built in parallel with the collection's `M` (`HS_REBUILD_M` / `HS_REBUILD_EF_CONSTRUCT` override it), then remaps every structure keyed by internal ids (id maps, rerank cache, exact store) and persists them at once; payloads are compacted by user id. Survivors keep id order: inserting them in BFS order of the old graph was measured to cost 1 pp recall and 34% QPS.

### Zero-Allocation Scoring Architecture
* **Ternary BitNet (`ternary`)**: Encodes coordinates into 1.58-bit ternary states $\{-1, 0, +1\}$ using an adaptive Lloyd-Max Gaussian threshold $\tau = 0.67 \cdot \text{mean}(|\mathbf{x}|)$ and dynamic projection scale $\alpha$. Stored as bit-packed `nz` and `sign` bitmasks ($2 \cdot \lceil D/8 \rceil + 8$ bytes). Distance kernels evaluate asymmetric popcount dot products directly with branchless early block skipping (`if nz_byte == 0 { continue; }`), evaluating at **17.4 ns per 1024D vector** and reaching **92.6% Recall@10** with 10× rerank.
* **TurboQuant (`turbo`)**: Uses precomputed non-linear centroid tables (`[-2.401, ..., 2.401]`), a Lloyd-Max bias-correction factor (`TURBOQUANT_BIAS_CORRECTION`) and a randomized Walsh-Hadamard (FWHT) rotation. `TurboVector::distance_bytes_cosine` computes dot products directly on packed nibbles (8-byte unrolled) without heap-allocating intermediate float vectors. Cosine uses the squared-Euclidean scale `2(1-cos)` so graph heuristics see a consistent metric.
* **Extreme ADC (`extreme`)**: A 1-bit sign mask per dimension after FWHT rotation (RaBitQ-style). The HNSW graph navigates with branchless SIMD Asymmetric Distance Computation (`BinaryHyperVector::adc_distance_to_float`, sign-LUT nibbles) against the full-precision rotated query.
* **RaBitQ (`rabitq`, `hyperspace_core::rabitq`, v4.2.5)**: residuals `v − c` (centroid fitted during index rebuild) are FWHT-rotated and stored as 1 bit per dimension plus `‖x‖` and the correction factor `⟨o', x̄⟩` (`⌈D/64⌉·8 + 8` bytes). The query is quantized to 4 bit-planes, so `Σ_{b=1} q'` costs one `popcount` per plane and word; `⟨o, q⟩ ≈ ⟨x̄, q'⟩ / ⟨o', x̄⟩` is unbiased (Gao & Long, SIGMOD 2024).
* **Extended RaBitQ (`rabitq4`, `rabitq2`, v4.2.5)**: multi-bit RaBitQ (Gao et al., SIGMOD 2025). The rotated unit residual `o'` is coded on the grid `w = u − m`, `u ∈ [0, 2^B − 1]`, `m = (2^B − 1)/2`, with the scale that maximizes `cos(w, o')` (12-step coarse + 10-step fine search, no codes written until the final pass). The estimator is `⟨o, q⟩ ≈ ⟨w, q'⟩ / ⟨w, o'⟩`; with an int8 query `⟨w, q'⟩ = s_q (Σ u·q̂ − m Σ q̂)`, so the kernel is a `u8 × i8` dot product (NEON `SDOT`, AVX2 `maddubs` + `madd`, scalar fallback). Codes are `8/B` planes of `L = ⌈D·B/8⌉` bytes (rounded to 32; byte `j` holds dimension `j + p·L` in bits `B·p..`) followed by `‖x‖` and `1/⟨w, o'⟩`: 520 B (4-bit) and 264 B (2-bit) for 1024-D. Recall@10 on 1024-D clustered data: 1-bit ~36%, 2-bit ~60%, 4-bit ~87% single-pass (top-40 containment 70% / 96% / 100%), so `rabitq4` defers the rerank like `medium` and `rabitq2` uses the coarse ×24 pool.
* **Graph construction on RaBitQ / OPQ codes**: the RNG heuristic needs distances between stored neighbours. Codes are decoded into the rotated, centred domain (no inverse FWHT, no centroid; the rotation is orthonormal, so pairwise L2 is unchanged), and 1-bit RaBitQ uses an exact popcount pair kernel (`rabitq::code_pair_l2_sq`, `n_a² + n_b² − 2 n_a n_b (D − 2·popcount(a⊕b))/D`). 100k × 1024-D indexing: `rabitq` 8.4k → 25.1k, `rabitq4` 4.6k → 10.8k, `rabitq2` 6.0k → 12.3k vectors/s, recall unchanged.
* **PQ4 Fast-Scan (`pq4`, `hyperspace_core::pq4`, v4.2.5)**: 16 centroids per 4-D sub-space and nibble-packed codes (`D/8` bytes). The per-query table is `m × 16` `u8` entries (768 B for 768-D, L1-resident, vs 48 KB+ for 8-bit PQ); distances accumulate in integers (`bias + scale · Σ lut[s][code_s]`), and `scan_block` evaluates code blocks sub-space-major for sequential scans.
* **Product Quantization (`hyperspace_core::pq`)**: `ProductQuantizer` / `PQVector` / `PQLookupTable` provide PQ and OPQ (FWHT-rotated) codebooks with LUT-based ADC (Asymmetric Distance Computation). Fully integrated into `hyperspace-index` and selectable via collection quantization modes (`"opq"` and `"pq"` or `HS_QUANTIZATION_LEVEL=opq|pq`), achieving 60.3×–64× memory compression (64 bytes/vector for 1024D).

### Search Hot-Path Concurrency
* Layer-0 neighbour lists live in the seqlocked flat arena (v4.2.5, section 12): readers never take a lock or write to shared cache lines; writers serialize per slot. Upper levels keep small per-node `RwLock<SmallVec>` lists.
* L2/Cosine f32 distance uses early abandoning against the current worst result, and the query is cast to `f32` once per search.
* `ShardedCollection::search` oversamples each shard to `max(top_k + 6, 2·top_k)` using the base `ef_search`, instead of multiplying `ef_search` by the shard count.


---

## 🕸️ Native Vector-Graph (KAG) Engine (v4.1.0)

HyperspaceDB v4.1 introduces a **Native Vector-Graph (KAG) Engine** that internalizes topological document relations alongside the HNSW vector index and 33D Lorentz hyperbolic manifold. This completely eliminates the fragile, high-latency dual-database pattern (e.g., Qdrant/Milvus paired with Neo4j/Memgraph connected via Python orchestration).

```mermaid
graph TB
    subgraph "HyperspaceDB v4.1 Unified Engine"
        QUERY[Unified Query: Vector + Graph]
        HNSW[HNSW Vector Index<br/>Poincaré / Lorentz / Cosine]
        CSR[Property CSR Graph<br/>12-byte CompactEdge]
        INDUCT[Declarative Induction Engine<br/>Path Hierarchy / Foreign Key / Exact Match]
        LORENTZ[Lorentz Spacetime Subsumption<br/>Minkowski Light-Cone Partial Order]
        
        QUERY --> HNSW
        HNSW -->|Seed Node IDs| CSR
        CSR -->|Sub-microsecond BFS/DFS| RESULT[Unified KAG Context]
        INDUCT -->|Auto-Generated Edges| CSR
        LORENTZ -->|Causal Light-Cone Edges| CSR
    end
```

### 1. Property Compressed Sparse Row (CSR) Architecture
* **In-Memory Mutable Stage (`DynamicGraph`)**: Uses a fine-grained adjacency list with an atomic relation interner (`RwLock<HashMap<String, u16>>`). Edges are indexed bidirectionally for complete multi-hop exploration.
* **Compact Edge Representation (`CompactEdge`)**: Packed into exactly **12 bytes**:
  * `target_node`: 32-bit dense internal node identifier (`u32`).
  * `relation_id`: 16-bit interned relation enum/string key (`u16`).
  * `weight`: 32-bit floating point weight (`f32`).
* **Dense Node ID Translation (`to_graph_id` / `to_user_id`)**:
  * Prevents memory blowouts when user IDs are sparse 32-bit hashes (e.g., `391195170`).
  * Bidirectional lock-free lookup maps sparse user IDs to dense $0 \dots N$ indices using `DashMap<u32, u32>`.
  * Persisted alongside the binary CSR as `graph_id_map.json` and `graph.csr`. Total memory footprint for tens of thousands of edges is under **1 MB of RAM**.
* **Thread-Per-Core Native Routing (`ShardedCollection<M>`)**:
  * `Arc<GraphEngine>` is embedded directly into each shard across all 5 metric spaces: `Poincare`, `Lorentz`, `Euclidean`, `Cosine`, and `Hybrid`.
  * Eliminates cross-core lock contention and guarantees zero network overhead between HNSW candidate retrieval and topological reachability.

### 2. Declarative Metadata Induction Engine
To eliminate manual relationship labeling and avoid expensive LLM token costs ($0 extraction cost), the v4.1 engine features an in-engine induction pipeline that materializes topological edges in $O(N)$ time:
* **`path_hierarchy`**: Parses hierarchical paths (e.g., `AUTONOMOUS_TRANSPORT/AUTOMOTIVE_FMVSS_SAFETY/DOT-FMVSS-571-209`) and materializes bidirectional `SUBORDINATE_TO` edges between parent and child nodes.
* **`foreign_key`**: Connects documents where a foreign attribute matches a primary attribute, creating typed semantic links.
* **`exact_match`**: Identifies documents sharing common tags, categories, or techniques (e.g., `technique_id: T1059.005`), establishing bounded bidirectional similarity cliques.

### 3. Minkowski Light-Cone Subsumption & Tribunal Verification (`tribunal.rs`)
For 33D Lorentzian hyperbolic embeddings, semantic hierarchies map naturally to spacetime intervals:
$$\Delta s^2 = -(\Delta x_0)^2 + \sum_{i=1}^{32} (\Delta x_i)^2$$
When $\Delta s^2 \le 0$ and $\Delta x_0 > 0$, document $A$ is in the causal past of document $B$, meaning $A$ conceptually **subsumes** $B$.
* **Tribunal Post-Generation Verification**: Computes geometric geodesic distances and Lyapunov stability to verify that LLM responses do not wander outside the Lorentz causal cone of the source context.
* Returns an exact mathematical `trust_score` (0.0–1.0) and boolean `is_hallucination` flag in microseconds.

### 4. Dual-Database Elimination & Empirical Performance (Full Cluster)
* **Zero Network Hops**: Replaces inter-process TCP/REST roundtrips between vector DB and graph DB (e.g. Pinecone + Neo4j) with direct pointer dereferencing in shared memory.
* **Empirical Multi-Collection Benchmark (16,001 vectors, 18,402 active edges across 12 collections)**:
  * **Context Completeness**: Pure vector search captures only **22.1%** of necessary structural prerequisites (dropping up to **93.8%** of causal containment steps in SOC and Fintech playbooks). Native KAG delivers **100.0% Context Recall** with **zero lost steps**.
  * **Latency Profile**: 2-hop topological subgraph reachability over native CSR packed bitsets executes in **~5 µs** at the CPU level and **2.36 ms (p50)** end-to-end over HTTP (including JSON deserialization).
  * **Decision Latency**: Combined Vector Search + Native Graph Traversal resolves in **3.37 ms (p50)** cluster-wide.

---

## 🧬 Out-of-Core SuperKMeans & Semantic Voronoi Compaction (v4.1.0)

HyperspaceDB employs a native, pure-Rust implementation of the CWI SuperKMeans algorithm with Adaptive Distance Sampling (ADSampling) in `crates/hyperspace-clustering`.

```mermaid
graph LR
    subgraph "Out-of-Core Streaming Pipeline"
        DISK[".hyp Chunks on NVMe<br/>mmap / File Scans"] -->|Matrix Chunks| DATASET["Dataset Trait<br/>Zero-Copy Matrix<'a>"]
        DATASET -->|Pass 0: Reservoir| CENT0["Initial K Centroids"]
        CENT0 -->|Pass 1..M: Lloyd| WORK["GEMM Coalescing<br/>batch_rows width"]
        WORK -->|Accumulate| ASSIGN["RAM: Centroids + 4B/vec<br/>(99.9% RAM Reduction)"]
        ASSIGN -->|2-Phase Split| CLUSTERS["Row-Order Fine Clusters<br/>Max Leaf Bounded"]
        CLUSTERS -->|Sequential Write| COMPACT[".hyp Voronoi Chunks<br/>SemanticCompactor"]
    end
```

### 1. Zero-Copy `Matrix<'a>` and Replayable `Dataset`
* Traditional in-memory clustering requires allocating $N \times D \times 4$ contiguous bytes. For 100M 768D vectors, this exceeds 300 GB RAM.
* `hyperspace-clustering` introduces the `Dataset` trait, which streams `Matrix<'a>` batches directly from memory-mapped files or network channels. Small matrices are coalesced into hardware GEMM-sized blocks so SIMD kernels (NEON/AVX2/AVX-512) execute at peak memory-bus saturation.
* **Peak Memory Reduction**: Only cluster centroids ($K \times D \times 4$ bytes) and row assignment tokens ($N \times 4$ bytes) persist between iterations. Peak RAM drops from **61.4 GB to 58 MB for 10M vectors (1,058× reduction)**.

### 2. BKT-Drop 2-Phase Split
* Legacy Balanced K-Means Trees (`ClusterTree`, `TreeNode`, `NodeId`) created millions of heap allocations for node pointers and forced rigid fan-out constraints.
* v4.1.0 replaces search trees with a streamlined 2-phase split:
  1. **Meso Split**: Quickly partitions data into $\lceil\sqrt{K}\rceil$ macro clusters in **3 Lloyd iterations**.
  2. **Leaf Refinement**: Re-clusters only groups exceeding `max_leaf_size` in **5 iterations** until all clusters fit within the leaf size cap.
* **Throughput**: Clustered **100,000 vectors (128D) into 604 balanced clusters in 144.88 ms** (~690,000 vectors/sec) with coefficient of variation $CV = 0.277$.

### 3. Disk-Backed Voronoi Compaction (`SemanticCompactor`)
* During background index consolidation, `SemanticCompactor` partitions immutable `.hyp` files into Voronoi chunks.
* **Lossless input (v4.2.5)**: compaction exports every flushed chunk (via its manifest) plus the MemTable — points superseded by a newer version are skipped — writes the new chunks (manifest + snapshot) first, and only then removes the chunks it re-ingested. Legacy chunks without a manifest are kept untouched.
* Leaves are emitted strictly in **row order**, enabling sequential streaming disk writes without filesystem random-access fragmentation.

---

## ⚡️ Hardware-Level Performance Engine: Runtime SIMD, Linux io_uring, NUMA & Zero-Copy Traversal (v4.1.0)

HyperspaceDB v4.1 introduces deep hardware-level acceleration and memory subsystem optimizations, targeting the micro-architectural bottlenecks that appear under extreme multi-gigabyte and multi-socket throughput.

```mermaid
graph TD
    subgraph "Hardware Acceleration Layer (v4.1.0)"
        SIMD["Runtime SIMD Dispatch<br/>(AVX-512F / AVX2+FMA / NEON / Scalar)"]
        ZEROCP["Zero-Copy Traversal Kernels<br/>(distance_bytes_* direct on slices)"]
        URING["Linux io_uring Batched I/O<br/>(submission ring: fetch_many & DirectVectorStore)"]
        NUMA["NUMA-Aware Topology<br/>(Core socket affinity + first-touch RAM locality)"]
        SHARD_PAYLOAD["ShardedPayloadIndex<br/>(32-striped concurrent read/write locks)"]
    end

    SIMD -->|Zero Heap Allocation| HNSW_CORE["HNSW Layer-0 Traversal"]
    ZEROCP -->|0 ns Copy Overhead| HNSW_CORE
    URING -->|Single-Syscall Batching| NVME_DMA["NVMe Storage Bus"]
    NUMA -->|Interconnect Bypass| TOKIO_THREADS["Tokio Runtime Workers"]
    SHARD_PAYLOAD -->|Cacheline Bouncing Elimination| PAYLOAD_STORE["Sidecar Payload Store"]
```

### 1. Dynamic Runtime SIMD Dispatch (`crates/hyperspace-core/src/simd.rs`)
* **Multi-ISA CPU Feature Detection**: Rather than relying only on compiler baseline flags (which fall back to SSE2 on generic x86_64 distributions), the f32 kernels are compiled with explicit `#[target_feature]` attributes and dynamically selected once at startup:
  * **x86_64**: AVX-512F (`_mm512_loadu_ps` / `_mm512_fmadd_ps`, processing 16 `f32` floats per cycle) with fallback to AVX2 + FMA (`_mm256_loadu_ps` / `_mm256_fmadd_ps`, 8 `f32` floats per cycle).
  * **AArch64 (Apple Silicon / AWS Graviton)**: NEON (`vld1q_f32` / `vfmaq_f32`, 4 `f32` floats per cycle with dual accumulator registers).
  * **Portable Fallback**: 4 independent accumulator scalar registers avoiding CPU FPU pipeline stalls.
* **Direct Unaligned Byte Reading**: Kernels read little-endian float bytes directly from disk or RAM byte slices with zero intermediate copies or buffer casting.
* **Early-Exit Thresholding**: During HNSW beam traversal, candidate distances that already exceed the beam threshold are terminated early every 64 floats, saving up to 70% of arithmetic cycles on distant nodes.
* **Runtime Override**: Controllable via `HS_SIMD=scalar|avx2|avx512|neon` for deterministic benchmarking and cloud environments where AVX-512 frequency scaling is undesirable.

### 2. Zero-Copy Inner Search Traversal Loop
* **The Elimination of `get_vector` Allocations**: In previous versions, computing the distance to candidate nodes required unpacking quantized storage into temporary heap buffers (`Vec<i8>`, `Vec<f32>`, or `HyperVector`). Under high concurrency ($ef\_search = 100$), this generated up to 50,000 short-lived heap allocations per query.
* **Native `distance_bytes_*` Suite**:
  * `QuantizedHyperVector::distance_bytes_euclidean_sq` & `distance_bytes_poincare_sq`
  * `BinaryHyperVector::poincare_distance_sq_bytes` & `adc_distance_bytes`
  * `HybridQuantizedVector::distance_bytes_mrl` & `distance_bytes_l2_sq_mrl`
  * `ScalarI4Vector` & `storage_f32` direct streaming
* All distance computations operate strictly by reference (`&[u8]`) without allocating a single byte on the heap.

### 3. Asynchronous Linux `io_uring` Batched Positional I/O (`crates/hyperspace-store/src/uring_io.rs`)
* **Single-Syscall Submission Rings**: For high-concurrency top-K payload retrieval (`PayloadStore::fetch_many`) and DirectVectorStore batch gathers (`read_vectors_batch`), requests are submitted as a single batched array to the Linux `io_uring` submission queue (`io_uring_enter`).
* **Hardware Interleaving**: Multiple non-contiguous NVMe blocks are read concurrently by the kernel block layer without context switches.
* **Transparent Fallback**: On macOS, BSD, Windows, or non-io_uring Linux kernels, requests cleanly fall back to high-throughput `pread_exact_at` loops. Controllable via `HS_IO_URING=0`.

### 4. Multi-Socket NUMA-Aware Topology & Core Affinity (`crates/hyperspace-server/src/numa.rs`)
* **Interconnect Bottleneck Elimination**: On multi-socket AMD EPYC and Intel Xeon systems (2–4 sockets), threads traversing memory owned by a remote socket pay high UPI / Infinity Fabric latency penalties.
* **Topology Detection**: Reads Linux `/sys/devices/system/node/node*/cpulist` and intersects it with the active process `sched_getaffinity` cpuset.
* **First-Touch Memory Locality**: Tokio worker threads and blocking thread pools are pinned round-robin to the CPU cores of their respective NUMA sockets via `on_thread_start`. All thread-local allocations (jemalloc arenas, `VisitedScratch` generations, query buffers) stay strictly local to that socket's memory bus. Controllable via `HS_NUMA=0`.

### 5. 32-Stripe Sharded Payload Index (`ShardedPayloadIndex`)
* **Lock Contention Elimination in Sidecar Storage**: Replaced the monolithic global `RwLock<HashMap<u32, PayloadSlot>>` with a 32-stripe sharded index keyed by `(id as usize) & (NUM_PAYLOAD_SHARDS - 1)`.
* Concurrent reads to different vector IDs execute with zero lock contention and zero cacheline bouncing across CPU cores.

### 6. Mathematical Kernel & Algorithmic Optimizations
* **Gromov Hyperbolicity**: Replaced `powi(2)` with `d * d` via `as_chunks::<4>()` and replaced sorting arrays of 3 elements with branchless direct comparisons, yielding a **4× reduction in delta latency**.
* **Fast Walsh-Hadamard Transform (`TurboRot`)**: Precomputes transformation plans for standard embedding dimensions (64, 128, 256, 384, 512, 768, 1024, 1536) in `OnceLock`, with 4-way unrolled butterfly loops.
* **Conical Aperture Cache**: Caches trigonometric threshold calculations (`cos(aperture)`) in a thread-local cell, eliminating transcendental functions from the candidate evaluation hot path.
* **Sparse BM25 Search**: Fast sequential accumulator for $\le 8$ token queries, bypassing Rayon thread pool scheduling overhead on short keyword lookups.

---

## 🔐 Client-Side Zero-Knowledge Encryption & Vec2Text Defense (v4.1.1)

HyperspaceDB features an end-to-end zero-knowledge vector and payload encryption subsystem that neutralizes *Vec2Text* neural inversion attacks while maintaining 100% Top-K neighbor recall across all geometric manifolds.

```mermaid
sequenceDiagram
    autonumber
    participant Client as SDK / Agent (Client-Side)
    participant Server as HyperspaceDB Node
    participant Index as HNSW / CSR Graph

    Note over Client: Plaintext Vector v & Text Payload
    Client->>Client: Generate Isometric Projection Matrix P (Seed-based O(n) / Lorentz)
    Client->>Client: Projected Vector v' = v * P
    Client->>Client: Inject Anisotropic Perturbation (sigma <= 0.02)
    Client->>Client: AES-256-GCM Encrypt Text Payload -> Ciphertext
    Client->>Server: gRPC Insert(v'_noisy, Ciphertext, encrypted=true)
    Note over Server,Index: Server only indexes ciphertext coordinates & opaque payloads
    Server->>Index: Store v'_noisy in HNSW & Graph CSR
    
    Note over Client,Server: Query Workflow
    Client->>Client: Projected Query q' = q * P
    Client->>Server: gRPC Search(q', top_k=10)
    Server->>Index: Search isometric space
    Server-->>Client: Return Ciphertext Results (Exact same Top-K IDs!)
    Client->>Client: AES-256-GCM Decrypt Payload
```

### 1. Manifold-Preserving Isometric Transformations
* **Euclidean & Cosine Spaces ($O(n)$)**: Deterministic orthogonal random matrix derived via QR decomposition of Gaussian matrices seeded by client secret key. Guarantees $\|Uu - Uv\|_2 = \|u - v\|_2$ and $\langle Uu, Uv \rangle = \langle u, v \rangle$.
* **Minkowski Hyperboloid ($SO^+(1, d)$)**: Proper orthochronous Lorentz transformation matrices combining random spatial rotation $R \in O(d)$ and Lorentz boost $\Lambda_B(\beta)$ along random velocity vector $\beta$ ($\|\beta\| \in [0.1, 0.8]$). Preserves the Minkowski bilinear form $\langle \Lambda u, \Lambda v \rangle_L = \langle u, v \rangle_L$ and upper sheet hyperboloid invariant $x_0 = \sqrt{1 + \|x_{spatial}\|^2}$.
* **Poincaré Ball Space**: Rotations around origin $O(n)$ act as exact isometries of the Poincaré metric $d_{\mathbb{B}}(u, v) = \text{arcosh}\left(1 + \frac{2\|u-v\|^2}{(1-\|u\|^2)(1-\|v\|^2)}\right)$.
* **Hybrid MRL Space**: Block-diagonal projection with independent Lorentz matrix for 33D prefix and orthogonal matrix for 96D Euclidean suffix.

### 2. Neural Vector Inversion Defense (`Vec2Text` Immunity)
* **Threat Model**: An adversary accessing raw vector coordinates in cloud RAM or storage trains continuous regressors or diffusion models to invert embeddings into raw source prompts.
* **Defense Mechanism**: Anisotropic perturbation $\Delta v$ is computed via HMAC-SHA256 of the vector buffer and scaled by $\sigma \le 0.02$. The resulting vector is statistically indistinguishable from a uniform random sphere distribution (observed cross-cosine $0.052$ vs theoretical random sphere expectation $0.088$).

### 3. Per-Collection Granularity & Badge
* Encryption is strictly optional per collection.
* The collection schema, `meta.json`, gRPC summary, and Dashboard reflect an immutable `encrypted: true` state badge.

---

## 🧠 Autonomous Cognitive Agent Memory Architecture (v4.1.1)

Unlike legacy agent memory systems (Mem0, Zep) that require 2–4 roundtrips to external LLMs and secondary graph databases for fact extraction and deduplication, HyperspaceDB executes cognitive memory retention natively inside the database kernel.

| Feature | HyperspaceDB Autonomous Memory | Mem0 | Zep |
| :--- | :--- | :--- | :--- |
| **Temporal Retention** | Native Ebbinghaus Exponential Decay: $S(t) = S_0 \cdot e^{-\lambda \Delta t}$ | Client-side post-filters or prompt context | Background worker re-ranking |
| **Conflict Resolution** | Real-time directed `SUPERSEDES` edge creation in graph | Multi-turn LLM contradiction check | Entity consolidation in Neo4j |
| **Latency (P95)** | **3.8 ms write / 2.1 ms read** | 1,450 ms write / 680 ms read | 2,200 ms write / 850 ms read |
| **LLM Overhead** | **0 additional LLM tokens** | 2–3 LLM calls per write | 2–4 LLM calls per write |
| **Zero-Knowledge** | Supported (Client-side vector & payload encryption) | No (Plaintext sent to 3rd party APIs) | No (Plaintext in SaaS) |

### 1. Ebbinghaus Temporal Decay Kernel
Relevance scores naturally decay over elapsed time $\Delta t$ according to:
$$S_{decayed}(t) = S_{semantic} \cdot \exp(-\lambda \cdot \Delta t)$$
Where $\lambda$ (default $0.001 \text{ hr}^{-1}$) models human memory retention. Highly accessed memories receive reinforcement, resetting their effective consolidation timestamp.

### 2. Autonomous Temporal Superseding
When an incoming memory assertion conflicts with or updates an existing fact (e.g. *"I moved to London"* replacing *"I live in Paris"*):
1. The engine identifies previous candidate memories within the similarity radius.
2. A directed `SUPERSEDES` edge is created in the Property CSR graph linking the new memory node to the superseded node.
3. The previous memory's metadata is tagged `is_superseded: "true"`, preventing outdated facts from polluting downstream LLM context windows while preserving historical audit trails.

---

## 🔌 Hyperspace Plugin Development Kit (`hyperspace-pdk` v4.2.0)

HyperspaceDB v4.2.0 introduces a modular, `pgrx`-inspired extension runtime (`hyperspace-pdk` / `hs-pdk`). Rather than hardcoding specialized domain features into the core engine, developers can extend ingestion, AST extraction, cryptographic security, and metrics via built-in plugins or external dynamically loaded shared libraries (`cdylib`).

```
┌────────────────────────────────────────────────────────────────────────┐
│                        HyperspaceDB Core Engine                        │
│                                                                        │
│  ┌──────────────────────┐   REST & gRPC    ┌─────────────────────────┐ │
│  │   Sharded Engine     │ ◄──────────────► │  PDK Plugin Registry    │ │
│  │ (HNSW, CSR, Storage) │                  │  (Runtime Dispatcher)   │ │
│  └──────────┬───────────┘                  └───────────┬─────────────┘ │
└─────────────┼──────────────────────────────────────────┼───────────────┘
              │                                          │
              │ Hook Pipeline: BeforeInsert, AfterSearch │ Procedure RPC:
              │ Custom Metrics                           │ call_procedure()
              ▼                                          ▼
┌───────────────────────────────┐          ┌─────────────────────────────┐
│    Built-in Native Plugins    │          │  External Dynamic Plugins   │
│   (Static Linking, in-proc)   │          │ (cdylib in ./plugins/*.so)  │
├───────────────────────────────┤          ├─────────────────────────────┤
│ • hs-embed (Unified Chunker,  │          │ • hs-git-ast (Codebase AST  │
│   ONNX/HF/Remote & Manifold)  │          │   Topology & KAG Linker)    │
│ • hs-shield (Server-side ZK   │          │ • hs-eco (Carbon footprint, │
│   Orthogonal Projection FWHT) │          │   ESG compliance & metrics) │
└───────────────────────────────┘          └─────────────────────────────┘
```

### 1. Two-Tier Architecture: Built-in vs External Plugins
1. **Built-in Plugins (`crates/hyperspace-pdk`)**:
   * **`hs-embed` (`embed`)**: Unified semantic Markdown chunker preserving heading breadcrumbs, multi-metric vectorizer, and KAG sequential/containment graph linker (`REL_NEXT_CHUNK`, `REL_CONTAINS_CHUNK`). Features optional ONNX Runtime (`ort`) and HuggingFace Hub support via `hyperspace-pdk/onnx`, plus zero-dependency deterministic multi-manifold projection (`embed_for_manifold`).
   * **`hs-shield` (`shield`)**: Server-side Zero-Knowledge Orthogonal Projection ($O(D \log D)$ Fast Walsh-Hadamard Transform + SHA-256 Rademacher sign flipping) defending embeddings in the index against `Vec2Text` neural inversion attacks with 100% Top-K distance and recall preservation.
2. **External Dynamic Plugins (`./plugins/` directory)**:
   * Standalone Rust `cdylib` shared libraries (`.so` on Linux, `.dylib` on macOS, `.dll` on Windows) dynamically loaded via `libloading`.
   * **`hs-git-ast` (`git_ast`)**: Instant AST Codebase Topology & KAG Builder for Rust, Python, TypeScript/JavaScript, and Go. Parses function/class/struct symbols, dependencies, and imports into property CSR graph edges.
   * **`hs-eco` (`eco`)**: Carbon footprint, ESG compliance tracking, and RAM compression efficiency telemetry plugin.

### 2. Plugin Contract & Dynamic Export (`hs_export_plugin!`)
Plugins implement the `HsPlugin` trait and declare their export using `hs_export_plugin!`:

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
            author: "Engineering Team",
            description: "Custom domain processor",
            hooks: [HookStage::BeforeInsert],
            procedures: [
                ProcedureSchema {
                    name: "process".to_string(),
                    description: "Enrich incoming points".to_string(),
                    requires_collection: true,
                    input_schema: json!({ "type": "object" }),
                    output_schema: json!({ "type": "object" })
                }
            ]
        )
    }

    async fn before_insert(
        &self,
        collection: &str,
        metric: &str,
        dimension: usize,
        points: &mut Vec<InsertPoint>,
    ) -> Result<(), String> {
        // Intercept and mutate or enrich points in-flight
        Ok(())
    }

    async fn call_procedure(
        &self,
        method: &str,
        args: serde_json::Value,
        ctx: &EngineContext,
    ) -> Result<serde_json::Value, String> {
        // Execute arbitrary domain RPCs with engine context access
        Ok(serde_json::json!({ "status": "ok" }))
    }
}

// Generates C ABI symbols hs_plugin_create, hs_plugin_api_version, hs_plugin_name
hs_export_plugin!(MyPlugin);
```

### 3. Dynamic Management REST API
The server exposes dynamic lifecycle endpoints allowing operational control without restarts:
* `GET /v1/extensions`: Catalog of all registered plugins with health, version, runtime mode, hooks, and procedure schemas.
* `POST /v1/extensions/{name}/enable`: Activates a plugin at runtime.
* `POST /v1/extensions/{name}/disable`: Deactivates a plugin at runtime.
* `POST /v1/extensions/reload`: Rescans `./plugins/`, loads newly compiled shared libraries, and validates ABI version compatibility (`40200`).
* `POST /v1/extensions/{name}/call/{procedure}`: Dispatches JSON-RPC payloads directly to any registered procedure.

### 4. Web Dashboard Plugins Workbench (`/plugins`)
HyperspaceDB includes a web-based Plugins Workbench embedded directly into the binary via `rust-embed`:
* Real-time grid of all installed extensions with version, author, and enabled/disabled state pills.
* Instant toggle buttons to enable or disable plugins without service interruption.
* Hot-reload trigger button.
* Interactive Procedure Runner with JSON schema input validation and real-time output inspector.

---

*Copyright © 2026 YARlabs - Confidential & Proprietary*

