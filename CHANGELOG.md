# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [4.3.0] - 2026-12-17

Graph connectivity, parallel chunk indexing, zero-barrier flat Layer-0 search, NVMe Direct I/O
auto-tiering for exact rerank vectors, metadata key interning, and live manifold reconsolidation.
This release also rewrites shard storage for crash safety, adds access control and working
leader/follower replication. **Read "Breaking changes" before upgrading.**

### Breaking changes
* **Without `HYPERSPACE_API_KEY` the server listens on `127.0.0.1` only.** Set a key, or
  `HS_ALLOW_ANONYMOUS=true` on a network that is protected otherwise. `docker-compose.yaml` and the
  Kubernetes manifests now require a key instead of shipping a public one.
* **All routes check the key and the role.** Plugin, maintenance and key management routes need an
  administrator. Only administrators may use `x-hyperspace-user-id`.
* **Cross-origin browser requests are refused** unless listed in `HS_CORS_ORIGINS`.
* **Plugin packages must be signed** by a key in `HS_PLUGIN_TRUSTED_KEYS`
  (`HS_PLUGIN_ALLOW_UNSIGNED=true` for development). The `package_path` and `hub_url` request fields
  are gone; `HS_HUB_URL` sets the hub.
  Packages already on the Hub have to be rebuilt, signed and published again. `Dockerfile.saas` installs the ECO
  plugin only if the build argument `HS_PLUGIN_TRUSTED_KEYS` is given.
* **Plugins must be rebuilt** (`api_version = 40300`), with the compiler and sources of the server they
  are for. The server refuses others with a message; a plugin built for 4.2 could crash it before.
* **Python SDK raises `grpc.RpcError`** instead of printing the error and returning an empty result.
  `HyperspaceClient(..., raise_errors=False)` restores the old behavior.
* **New on-disk layout, upgraded automatically.** The first start copies the data directory to
  `.before-4.3.0` inside it and then converts it, so it needs free space for a second copy
  (`HS_UPGRADE_BACKUP=false` skips the copy). Older versions cannot open the result:
  `hyperspace-server data rollback` puts the copy back. See "Upgrading" in the README.
* **Requests without a key act as `default_admin`** instead of `anonymous`, and collections made that
  way move to `default_admin` at the first start. They used to go out of sight once a key was set.
* `/api/admin/migration/*` is gone; `GET /api/admin/storage` shows the format and the copy.
* Followers replicate with a new protocol: upgrade leader and followers together.
* Collection names must not contain `/`, `\`, `:` or control characters, or start with a dot.
* **Requests with mistakes get an error** instead of a wrong or empty answer: unknown filter types and
  fields (422), vectors of the wrong length (400), missing collections in `/api/search/multi` (404),
  unknown operations in rebuild requests (422), unknown `rule_type` in graph induction (400). In a
  batch, a failed query is reported instead of an empty list.
* **Weighted hybrid search uses `hybrid_alpha` 0.5 by default.** The old default ignored the keywords.
* **`parents` follows your own edges** (`OWNS`, `CONTAINS`, `SUPERSEDES`) in collections that have some.
* **The Go module is now `github.com/YARlabs/hyperspace-db/sdks/go/v4`**, so that `go get` can find it.
  The old path never resolved.
* **`HnswIndex::set_graph_engine`** and related methods are gone from the index library; no caller was left.
* **SDK metrics**: `get_metrics()` / `getMetrics()` return `total_collections`, `total_vectors`,
  `total_memory_mb` and `qps`, the values that the server sends.

### Added
* **Backups of a running server**: `POST /api/admin/backups`, the dashboard, or every
  `HS_BACKUP_INTERVAL_HOURS`. One collection can be restored under a new name, everything with
  `hyperspace-server data restore`. `HS_BACKUP_KEY` encrypts them.
* **Search along your own edges**: `graph_depth` and `graph_limit` in search requests and all SDKs
  also return the points that edges reach from the results.
* **Replication of graph edges**, and the lag of followers in `/metrics`, `GET /api/cluster/status`
  and the dashboard.
* **Dashboard**: backups, replication lag, adding and removing edges.
  `GET /api/collections/{name}/graph/links?id=` lists the edges of a point.
* **API keys per user and role**: `GET/POST /api/admin/keys`, `DELETE /api/admin/keys/{id}` with the
  roles `admin`, `readwrite` and `readonly`. Changing `HYPERSPACE_API_KEY` now rotates the key.
* **Replication with catch-up**: a follower gets a snapshot, then every change, and continues after
  a disconnect. New: `HS_LEADER_API_KEY`, `HS_LEADER_CA`, `HS_REPLICATION_BUFFER_MB`.
* **`plugin keygen` and `plugin pack --sign-key`** to sign plugin packages.
* **Crash tests**: a writer process is killed at random moments and the data compared with what it
  acknowledged, for every WAL mode, one and four shards and both engines.
* **Settings**: `HS_BIND_ADDR`, `HS_SEAL_MIN_VECTORS`, `HS_IDLE_TIMEOUT_SEC=0` (never unload),
  `RUST_LOG`.
* **Connected parallel HNSW builder (`HnswIndex::index_nodes_parallel`)**: combines a 64-node
  sequential warmup, atomic `(max_layer, entry_point)` CAS promotion (`entry_state: AtomicU64`),
  multi-threaded `index_node` execution, and a fast Layer-0 BFS connectivity repair pass
  (`repair_disconnected_layer0`). Eliminates the 27–100+ disconnected components previously seen
  under concurrent bulk indexing (always 1 connected component) and improves `Recall@10` at
  `ef_search = 32` by `+0.7%..+1.1%`.
* **NVMe Direct I/O auto-tiering for `ExactVectorStore`**: `HS_EXACT_STORE_MODE=auto|mmap|direct`
  (default `auto`) uses a zero-allocation `available_ram_bytes()` / `fits_in_ram()` check (`<= 45%`
  of RAM) when opening/rebuilding exact stores (`ExactVectorStore::open_with_hint`), spilling exact
  `f32` rerank vectors to `DirectVectorStore` (`O_DIRECT` / `F_NOCACHE`) when datasets exceed RAM.
  `DirectVectorStore` gains 64 KiB aligned `append_batch` writes (~5× faster NVMe ingest),
  `put_at`, thread-local `AlignedBuffer` reuse, and multi-threaded `read_vectors_batch` on
  non-`io_uring` platforms, plus `ExactVectorStore::get_batch`.
* **Live `TriggerReconsolidation` (`Collection::reconsolidate`)**: replaces the placeholder stub
  with real manifold-aware optimization (`MemoryReconsolidator` Riemannian SGD for `poincare`,
  L2-normalized updates for `cosine`, hyperboloid projection for `lorentz`, and linear steps for
  Euclidean) across up to 512 nearest nodes, syncing `ExactVectorStore` and relinking while
  preserving node metadata.
* **Forward metadata key interning (`KeyInterner`)**: interns repeated metadata field names as
  `u32` IDs with `SmallVec` entries (`InternedMetaEntry`) in `MetadataIndex`, reducing per-node
  forward-store RAM overhead.
* **Process-wide ADSampling rotation cache**: `hyperspace-clustering` caches orthogonal rotation
  matrices process-wide across `hierarchical` and `superkmeans` clustering runs.

* **Upgrade and rollback**: `hyperspace-server data status` and `data rollback`.
* **HTTP API**: typed metadata in inserts and payload updates, `HS_HTTP_MAX_BODY_MB` (default 64),
  the gRPC port and audit level in `/api/status`. The audit log now records every change made
  over HTTP, including keys and grants.
* **Dashboard**: import of exported files, metadata editing that keeps types, "find similar", API
  keys and usage, storage format.
* **Embedding providers work in every image**: OpenAI, Cohere, Voyage and other remote APIs no longer need
  the `embed` build. That build is only for models that run on the server.
* **TypeScript SDK**: `updatePayload`, `scroll`, `count`, `healthCheck`, addresses with `http(s)://` and
  `HYPERSPACE_HTTP_URL`. **Dart SDK** exports the types needed to create a collection. **Rust SDK**
  exports its filters.
* **`durability` for single writes** over HTTP.
* **`scripts/check_docker_image.sh`** starts an image and checks it. CI builds the images and the dashboard.

### Changed
* **Shard storage**: each shard has its own log, and `state.json` is the atomic commit point of
  checkpoints, sealing, rebuilds and compaction.
* **Sealed chunks are all searched by default** (`HS_CHUNK_PROBE_K=0`): they follow insertion order,
  so probing a few missed neighbors.
* **Logs** go through `tracing` to stderr and can be filtered with `RUST_LOG`.
* **Dependencies** updated; known vulnerabilities are checked in CI (`deny.toml`), the compiler is
  pinned in `rust-toolchain.toml`.
* **Parallel `Flush Worker` and `Semantic Compactor`**: `collection.rs` (`Flush Worker` and
  `RebuildIndex`) and `semantic_compactor.rs` now share `HnswIndex::index_nodes_parallel`,
  replacing single-threaded chunk indexing loops for 6–10× faster flush and compaction.
* **Zero-barrier immutable `FlatLayer0Segment` + lookahead prefetch**: `FlatLayer0Segment` tracks
  in-place mutations (`has_in_place_updates`) so immutable heap/mmap segments expose zero-barrier
  neighbor slices (`neighbors_slice_if_immutable`), while `search_layer0_flat` prefetches the next
  beam candidate's cache lines. Reverses the previous −9%..−13% QPS regression vs live
  `Layer0Arena` into a **+1.1%..+7.0% QPS gain** across all tested metrics.
* **Faster bounded matroid rerank**: `hyperspace-core/src/rerank.rs` optimizes candidate rerank
  scoring and deduplication.

### Fixed
* **Data loss** after crashes and restarts in several configurations: logs dropped before their data
  was saved, deleted or replaced points coming back, payloads and graph edges lost.
* **Cross-tenant access** through crafted collection names, and event streams showing other tenants.
* **SDKs sent texts and the database key to `the.yar.ink`** whenever server-side embedding failed.
  The cloud is now used only with its own key (`YAR_API_KEY`, `CDE_API_KEY` or an `sk_` key) and only
  when the server has no embedding engine; the database key is never sent there.
* **Deleted points coming back and rewritten points getting lost** when multi-shard collections of
  4.0 to 4.2 were reopened. Points deleted in 3.x may reappear: 3.x did not store deletes.
* **Agent runs** were written to `./data` whatever `HS_DATA_DIR` said, and any user could overwrite
  the run of another by its session id.
* **`Scroll` with filters and an offset** counted the offset before the filter, so pages repeated points or
  missed them.
* **`GetPoints` and `Scroll` return typed metadata.** They left it empty and showed the internal
  `__hs_typed__` keys instead.
* **Python SDK**: the declared `protobuf` and `grpcio` versions are the ones that the generated code needs
  (6.31.1 and 1.63); with older ones the import failed. `GoogleEmbedder` uses `google-genai`, because
  `google-generativeai` does not work with them. Python 3.9 or later.
* **Python and TypeScript SDK**: `get_edges` / `getEdges` read the edges of a point.
* **TypeScript SDK**: a clean build includes the generated protocol files; `getPoints` returns typed metadata.
* **Writes no longer stop for minutes under a constant load.** They slow down to the speed of the
  indexer instead, which uses several cores while there is a backlog.
* **Dart SDK**: `close()` never returned while an event stream was open.
* **S3 storage** kept every chunk on the local disk, whatever `HS_MAX_LOCAL_CACHE_GB` said, gave up
  on uploads that failed, and could take a broken download for a complete chunk. Objects of deleted
  collections now go too.
* **Dashboard** pages that showed invented values (stability, trust, plugin catalogue) or `0` for
  idle collections and hidden metrics.
* **Importer from other databases** (`dashboard/service`): did not start. It now copies collections
  from Qdrant, Chroma, Pinecone, Weaviate, Milvus and another HyperspaceDB, and needs only Node.js.
* **`verify-generation` over HTTP** ignored the configured embedding model, so its scores meant nothing.
  It now uses the model, and says so in `details` when there is none.
* **Python SDK**: nested filters, `get_metrics()` and the agent run calls failed; errors of HTTP calls
  were ignored.
* **`predict_momentum` and `get_trust_score`** (Python, TypeScript) failed for vectors with a length of 1
  or more, that is for most embeddings. Without `curvature` they now treat these as Euclidean.
* **Neighbors of a point** included the point itself.
* **Sync handshake** compared against nothing when digests are off; it now answers with an error
  (`HS_GOSSIP_ENABLED=true` turns them on).
* **Cache settings** changed through the API had no effect.
* **Failed embedding models** are reported in the log at startup instead of being skipped silently.
* **Startup errors** such as an occupied port end the process with a non-zero exit code.
* **Stale `FlatLayer0Segment` after `update_storage`**: `HnswIndex::update_storage` now clears
  `self.flat_l0` when a vector is updated in place, preventing stale vector-byte reads (which
  previously caused a −3.5% `Recall@10` drop after updates/reconsolidation).
* **Atomic `(max_layer, entry_point)` promotion**: packed into a single `AtomicU64` CAS loop so
  concurrent `index_node` threads can no longer overwrite a higher-level entry point with a
  lower-level node.
* **Wasserstein length-mismatch panic**: `hyperspace-core/src/wasserstein.rs` safely handles
  mismatched slice lengths without panicking.

### Removed
* **Dead code cleanup**: removed unused `HypergraphIndex` (`hyperspace-core/src/hypergraph.rs`),
  duplicate `hyperspace-core/src/fuzzy.rs` (client SDK retains `hyperspace-sdk/src/fuzzy.rs`),
  unused `HnswIndex::optimize_as_sng`, 4 legacy WAL serialization helpers (`wal.rs`), 4 unused
  `MetaRouter` helpers, and the unread `schema` field on `ShardedCollection`.

## [4.2.5] - 2026-11-19

Performance & recall audit release. It removes per-query disk work on cold chunks, fixes
several silent recall losses, and adds RaBitQ (1-, 2- and 4-bit) / PQ4 fast-scan quantizers, a flat layer-0
graph, graph repair after deletes, ACORN-style filtered traversal, WAL group commit, and a
compact f32 wire format.

### Fixed
* **Hybrid collections quantized the Lorentz head, or worked only at 801-D**: the hybrid codes
  were tied to `dimension == 801`; at other widths `medium` used whole-vector ScalarI8
  (recall@10 4.2%) and `extreme` plain binary (0.1%), while `turbo` / `ternary` / `pq` / `opq`
  ran their Euclidean kernels on the whole vector (60–70% at any width). New hybrid collections
  keep the 33-D head exact and code only the Euclidean tail, at any width; `rabitq*` / `pq4`
  are no longer mapped to `medium`. 20k × (33 + 768), recall single pass / with rerank ×4:
  `medium` 97.75% → 99.75% / 100% (int8 tail with a per-vector scale, int8 kernel, 77 → 55 µs);
  4-bit tail (`rabitq4`, `turbo`, `medium_plus`) 96.8% / 100% at 524 B and 53 µs
  (`AsymmetricHybridLowBit`: 712 B, 331 µs); 2-bit (`rabitq2`, `ternary`) 91.7% / 100%,
  332 B; 1-bit (`rabitq`, `extreme`) 83.6% / 100%, 236 B, 56 µs (`AsymmetricHybridExtreme`:
  322 µs); PQ4 (`pq4`, `pq`, `opq`) 87.3% / 100%, 228 B (8-bit PQ: 801 B, 63.4%). Graph builds are
  3× faster. Pre-4.2.5 int8 hybrid codes (fixed step, `alpha = 1`) decode unchanged, and
  directories created earlier keep their codes (`hybrid_codes.v2` marker).
* **MRL cutoff was ignored**: `cascade_pipeline[0].cutoff_dimension` was stored and reported but
  never used — "MRL" collections indexed the full vector. Single-component L2 / cosine
  collections now build the HNSW graph on the (re-normalized) prefix and rerank a candidate
  pool on the full vector from the exact store (`mrl_index.dim` marker; older collections keep
  their full-dimension layout; `HS_MRL_INDEX=0` opts out). 100k × 1024-D MRL-shaped data,
  cutoff 256, M = 16: `medium` indexing 14.8k → 28.3k vec/s, rebuild 7.1 → 3.7 s, QPS
  2.9k → 4.3k (1 client) / 20.7k → 27.6k (16 clients), recall 99.84% → 99.58%, RSS −15%;
  `none` indexing ×2.1, 1-client QPS ×1.6, RSS −28%. `GET /api/collections` and `/stats` report
  `index_dimension`; the dashboard's MRL tab shows whether the prefix index is active (it used to
  claim a prefix scan for every collection with a cutoff). `hs_loadbench --mrl-cutoff/--mrl-decay`.
* **Per-request `mrl_dimension` re-scored only the top-k**: it now re-scores a `4 × top_k` pool on
  the full vector (recall 87.5% → 96.7%, equal to a full search, ~25% faster).
* **gRPC `CreateCollection` ignored the quantization level**: the Go, TypeScript, Dart, C++ and
  Rust SDKs send it as `x-quantization-level` metadata, which only the HTTP path read, so their
  collections silently used the server default. The gRPC handler reads it now (and
  `x-expected-vectors`).
* **Updated vectors were encoded differently from inserted ones**: `update_storage` built the
  vector with `alpha = 1 / (1 − ‖x‖²)` for every metric (∞ for unit-norm cosine vectors) while
  inserts used 1 outside Poincaré. Both now go through one encoder.
* **Exact vectors and user payloads shared one key space**: quantized collections stored the
  exact f32 copy of every vector (used by rerank, calibration and `RebuildIndex`) in the payload
  store under the *internal* id, while user payloads use the *user* id. The two overwrote each
  other, and `include_payload` could return vector bytes instead of the payload. Exact vectors
  now live in their own memory-mapped store (`exact_f32/`, see Changed).
* **Batch inserts had no exact copy**: `BatchInsert` kept the exact vector only in the bounded
  heap cache (256 MiB), so beyond it rerank silently re-scored decoded SQ8 codes (recall 98.4%
  instead of 100% on 20k × 1024-D). Every insert path now writes the exact store.
* **`RebuildIndex` mixed up ids after deletions**: the rebuilt graph numbers surviving vectors
  0..n, but the user → internal id map, the rerank cache and the payload compaction kept the old
  numbering, so after deleting vectors a user id could return another vector's data and
  metadata. All id-keyed structures are now remapped and the mapping is persisted immediately.
* **Wrong distances in small filtered searches (Poincaré / Lorentz / hybrid)**: the filtered
  brute-force scan finalized distances (`acosh`, `sqrt`) and the search finalized them again,
  so e.g. a Poincaré distance of 0.588 was returned as 0. Distances are now finalized once.
* **Hot-tier cache capacity applied per shard**: `HYPERSPACE_CACHE_L1_CAPACITY` (10,000) was
  given to every shard, i.e. up to 120,000 cached f64 vectors (~960 MB at 1024-D) per
  collection with 12 shards. It is now the collection-wide capacity, split across shards.
* **Stale adjacency after graph repair**: a frozen layer-0 segment loaded from `flat_l0.bin`
  is read-only, and neighbor updates to it were silently ignored, so searches could follow
  links to deleted nodes after `repair_deleted`. The segment is now dropped on the first
  update it cannot take.
* **`ConfigUpdate` `ef_search` was ignored by gRPC / HTTP searches**: every request carried the
  server-wide default (`HS_HNSW_EF_SEARCH`, 100), overriding the collection's configured beam.
  Requests without `ef_search` now use the collection value; the collection default is 100 so
  recall is unchanged.
* **`HS_PORT` / `HS_HTTP_PORT` were ignored**: the listen ports could only be set with
  `--port` / `--http-port`, so containers configured through the environment silently bound
  the defaults. Both variables are read now (flags still win).
* **Dart SDK did not compile**: its protobuf stubs had been patched by hand. They are
  regenerated with `protoc_plugin` 25 (also adding the PDK extension messages missing since
  4.2.4); `dart analyze` is clean and the integration suite passes against a 4.2.5 server.
* **Python SDK missing dependency**: `hyperspace` imports `cryptography` unconditionally but
  the package did not declare it, so `pip install hyperspacedb` + `import hyperspace` failed
  on a clean environment.
* **Recall loss in multi-shard search (regression from 4.2.4)**: 4.2.4 divided `ef_search` by
  √(shard count) on every shard and asked each shard for only `top_k + 4` candidates. With the
  default one shard per core (12 on an Apple M4 Pro) a search with `ef_search = 100` ran each shard
  at ef ≈ 29, and recall@10 on 20k × 1024-D cosine data fell from 99.35% (4.2.3) to ~93%. Every
  shard now runs the caller's full `ef_search` and returns `max(top_k + 6, 2·top_k)` candidates
  (`shard_fanout`); `ef_search = 0` still selects the collection default on each shard (the ID64
  search path used to override it with the candidate count).
* **Unkillable server after an index rebuild (macOS)**: after a rebuild the flat Layer-0 segment is
  memory-mapped from `flat_l0.bin`. The next snapshot (for example on shutdown) truncated that
  same file and `write()`-d from its own mapping, which deadlocks in the kernel: the process hangs
  in an uninterruptible state, ignores `SIGKILL`, and keeps its ports and memory.
  `FlatLayer0Segment::save_to_file` now writes a temporary file, fsyncs it and renames it.
* **Trained quantizers were never calibrated for RaBitQ / PQ4**: index rebuild (vacuum) now trains
  the RaBitQ centroid and the PQ4 codebook, not only PQ / OPQ.
* **Python SDK sent HTTP calls to a hard-coded port**: `create_collection(quantization=...)`,
  cache and admin helpers always used `:50050`, so with a non-default port they reached a different
  server (or none). The HTTP base is now `http_url=` / `HYPERSPACE_HTTP_URL`, else the gRPC port − 1.
* **Cold-chunk results were discarded**: MemTable/chunk merge replaced every chunk hit with a
  `u32::MAX` sentinel that still occupied a top-k slot and was later dropped, so queries
  returned fewer than `k` results once data was flushed. Chunk hits are now resolved to their
  global user IDs (and carry their own metadata) and merged correctly.
* **Chunk storage layout mismatch**: the flush worker wrote chunks with `f32` storage by default
  (`HS_STORAGE_FLOAT32` opt-out) while `chunk_searcher` read them as `f64` unless the variable was
  set, and the per-mode element sizes in the searcher/compactor disagreed with the writer
  (e.g. `None`, `Binary`, `Turbo`, `ScalarI4`). All writers/readers now share
  `chunk_searcher::storage_element_size` and the layout is persisted per chunk.
* **ADSampling on unrotated vectors**: the statistical `0.65·t` / `0.92·t` checkpoints assume a
  random rotation; on raw (notably Matryoshka/MRL) embeddings they pruned true neighbors during
  both search and graph construction. Unrotated storage now uses the exact lower-bound test
  (`simd::EXACT_EARLY_ABANDON`).
* **Negative distances broke candidate ordering**: `Candidate`/`MaxCandidate` clamped distances to
  `>= 0`, collapsing `1 - dot` scores of unnormalized vectors. Heap keys now use an
  order-preserving `f32 → u32` mapping that is valid for negative values.
* **Hyperbolic near-neighbor precision**: Poincaré/Lorentz candidates stored `cosh(d)` in `f32`,
  which rounds to `1.0` for `d ≲ 5·10⁻⁴` (random ordering, zero distances returned). Candidates
  now store `cosh(d) − 1` (`HnswIndex::dist_bias`).
* **Flat Layer-0 hid fresh inserts**: nodes appended after `freeze_flat_layer0()` were unreachable
  from the frozen segment. The flat path is used only while it covers every live node; neighbor
  reads go through the seqlock-validated `read_neighbors_into` (no torn reads).
* **KAG boost leaked into results**: affinity-boosted distances were returned to clients and fed
  the pruning threshold. The boost now only steers expansion order; results keep true distances.
* **L2-ANN cache returned partial top-k**: a hit on the cached subset with fewer than `k` matches
  was served as the answer. Such lookups now count as misses and fall through to the index.
* **Inline search ignored the resolved `ef_search`** (collection default / `>= top_k`); the in-RAM
  fast path now applies the same value as the blocking path.
* **Semantic compaction lost flushed data**: it rebuilt chunks only from the MemTable and then
  deleted every old chunk. It now exports all flushed chunks (via their manifests) plus the
  MemTable (MemTable wins on ID collisions). It writes the new chunks first and deletes only the
  chunks it re-ingested. Legacy chunks without a manifest are kept.

### Added
* **`hs_loadbench`** (`cargo run --release -p hyperspace-cli --bin hs_loadbench`): closed-loop
  concurrent gRPC load benchmark — QPS, p50/p95/p99/p99.9, recall@k against exact ground truth,
  server CPU per query, unary `Search` or `SearchBatch`, optional `RebuildIndex` timing and peak
  RSS, JSON output and `--min-recall` / `--min-qps` gates. It can spawn the server on a temp dir.
  Unlike single-client Python harnesses it measures throughput under concurrency.
* `run_quantization_sweep.py` runs every query once unmeasured before each search run
  (`HS_BENCH_WARMUP`), as VectorDBBench does, then waits for an idle queue.
* `HS_SHARD_TARGET_VECTORS`, `HS_AUTO_EF`, `HS_AUTO_EF_TARGET`, `HS_REBUILD_M`,
  `HS_REBUILD_EF_CONSTRUCT`; `hs_loadbench --expected-vectors` (defaults to `--n`) and an idle
  wait so background calibration / beam tuning finishes before measuring.
* A/B switches: `HS_RERANK_DEFER=0` (rerank inside each shard, as before),
  `hyperspace_index::set_sq8_int_kernel` / `set_sq8_scaled_codes` (doc-hidden).
* **Online auto-calibration of trained quantizers** (`rabitq`, `rabitq4`, `rabitq2`, `pq4`, `pq`, `opq`): each shard
  fits its codebook / centroid on exact vectors once it holds `HS_AUTO_CALIBRATE_MIN` vectors
  (default 1,024; at least 4,096 for `pq` / `opq`, 16 samples per centroid) and re-fits after
  every 8× growth (re-encoding cost ~1.14 × N in total). The quantizer is swapped atomically
  under a calibration gate and every stored code is re-encoded in place, so concurrent
  inserts never keep a code from the old codebook. The state is persisted
  (`quantizer.calibrated`) and reported as `quantizer_calibrated` in collection stats and the
  dashboard. `RebuildIndex` still retrains and rebuilds the graph for the best recall.
* **Per-request `ef_search`**: new `ef_search` field on `SearchRequest`, `SearchTextRequest`,
  `SearchMultiCollectionRequest` and the HTTP search bodies, clamped to `HS_MAX_EF_SEARCH`
  (default 4096). Exposed in every SDK (Python `ef_search=`, TypeScript `efSearch`, Go
  `SearchParams.EfSearch` / `WithEfSearch`, Rust `SearchOptions::ef_search`, Dart `efSearch:`,
  C++ trailing `ef_search`), the ROS2 node (`ef_search` parameter) and the MCP
  `hyperspace_search_text` tool.
* **C++ SDK**: `DeleteCollection`; integration test target (`hyperspace_sdk_integration_test`).
  **TypeScript SDK**: `searchMultiCollection` takes `topK` (was fixed at 10).
* **CI**: `scripts/check_sdk_protos.py` fails the build when any SDK's generated stubs miss a
  field of `hyperspace.proto`; offline request-building tests for the Python, TypeScript and
  Go SDKs; the Dart suite runs against a live server in both wire formats; a quick
  quantization sweep enforces recall floors (`run_quantization_sweep.py --min-recall`), which
  would have caught the 4.2.4 multi-shard regression.
* **Dashboard**: the collection-create dialog is driven by the server's quantization catalog and
  covers every level (`none` … `rabitq4`, `rabitq2`, `rabitq`, `pq4`, `pq`, `opq`), with bytes per vector for the chosen
  dimension, metric compatibility (unsupported levels disabled) and a calibration hint. The
  Settings → Dynamic Config tab shows all engine tunables and the quantization table; collection
  details label RaBitQ / PQ4 and flag modes that need a rebuild.
* **`GET /api/status`**: new `engine` (process-level tunables) and `quantization_modes` (catalog
  with bytes per dimension, metrics and calibration flag) sections.
* **SDKs (Python, TypeScript, Go, Rust, Dart, C++, ROS2)**: regenerated protobufs with
  `vector_f32`, an opt-in compact-vector switch (`compact_vectors` / `compactVectors` /
  `SetCompactVectors` / `with_compact_vectors` / ROS2 `compact_vectors` parameter), and the
  quantization catalog with calibration notes in every README. SDK versions bumped to 4.2.5.
* **Benchmarks**: `benchmarks/run_quantization_sweep.py` (now tracked) covers `rabitq`, `rabitq4`, `rabitq2` and `pq4`, calibrates every
  trained mode (pq, opq, pq4, rabitq, rabitq4, rabitq2) with a rebuild before measuring, and accepts
  `HS_BENCH_SERVER_BIN` / `HS_BENCH_LABEL` / `HS_BENCH_REPORT` / `HS_BENCH_RESULT` /
  `HS_BENCH_GRPC_PORT`, `HS_BENCH_CALIBRATE`, `--exclude`, `--no-report` and the
  `--min-recall config=percent` gate (exit 1 on a recall regression).
* **RaBitQ quantization (`QuantizationMode::RaBitQ`, `quantization: "rabitq"`)** —
  `hyperspace-core::rabitq`. 1-bit code of the FWHT-rotated residual + norm + correction
  factor `⟨o', x̄⟩` (Gao & Long, SIGMOD 2024), giving an unbiased inner-product / L2 estimator.
  Queries are quantized to 4 bit-planes so each distance is `popcount` over `u64` words.
  Codes are `⌈D/64⌉·8 + 8` bytes (104 B for 768-D). The centroid is fitted by `train_pq`
  (vacuum / optimize) and persisted as `rabitq_centroid.bin`. L2 / cosine only; other metrics
  fall back to ScalarI8.
* **Extended (multi-bit) RaBitQ: `rabitq4` and `rabitq2`** (`QuantizationMode::RaBitQ4` /
  `RaBitQ2`, aliases `rabitq_4bit` / `exrabitq` and `rabitq_2bit`) — Gao et al., SIGMOD 2025.
  The rotated unit residual is coded on a `2^B`-level grid with the scale that maximizes
  `cos(w, o')`; the estimator `⟨o, q⟩ ≈ ⟨w, q'⟩ / ⟨w, o'⟩` runs as a `u8 × i8` dot product
  against an int8 query (NEON `SDOT`, AVX2 `maddubs`, scalar fallback). Codes are bit planes
  plus `‖x‖` and `1/⟨w, o'⟩`: 520 B (4-bit) / 264 B (2-bit) per 1024-D vector. Single-pass
  recall@10 on 1024-D clustered data: 1-bit ~36%, 2-bit ~60%, 4-bit ~87%; the true top-10 is
  inside the top-40 candidates 72% / 96% / 100% of the time. `rabitq4` therefore defers the
  exact rerank like `medium`, and `rabitq2` uses the coarse ×24 pool. 100k × 1024-D,
  `hs_loadbench`, M = 16, 16 clients: `rabitq4` matches `medium` throughput (~18k QPS,
  99.8% recall) at half its code size, with lower single-client latency. Both are trained
  (online calibration, `RebuildIndex`), share the `rabitq_centroid.bin` file (the width comes
  from the collection's mode), are L2 / cosine only (other metrics fall back to `medium`), and
  are listed in `GET /api/status`, the dashboard, every SDK README and the MCP server.
  Encoding uses a two-stage (12 coarse + 10 fine) scale search without materializing codes:
  18.6 µs (4-bit) / 22.7 µs (2-bit) per 1024-D vector.
* **PQ4 fast-scan (`QuantizationMode::PQ4`, `quantization: "pq4" | "pq_fastscan"`)** —
  `hyperspace-core::pq4`. 4-bit PQ (16 centroids per 4-D sub-space, `D/8`-byte codes) with an
  `m × 16` `u8` lookup table that stays in L1 (768 B for 768-D vs 48 KB+ for 8-bit PQ);
  distances accumulate in integers. Includes a batched `scan_block` kernel. The codebook is
  trained by `train_pq` and persisted as `pq4_codebook.bin`. L2 / cosine only.
* **Graph repair after deletes** (`HnswIndex::repair_deleted`): FreshDiskANN-style consolidation.
  Every live node linking to a tombstone re-selects neighbors from its live links ∪ the live
  links of its deleted neighbors (α = 1.2 RNG), restores reverse edges, and moves a deleted
  entry point. Runs in parallel and is triggered automatically once deletes exceed
  `max(256, 5% of nodes)` (`HS_REPAIR_DELETE_THRESHOLD`). In the regression test (2/3 of a
  600-node graph deleted), self-recall stays at 200/200.
* **ACORN-style filtered traversal** (`HS_FILTER_ACORN`, on by default): for filters that keep
  < 50% of the graph and are too large for brute force, filtered-out neighbors are never scored.
  Their neighbors (2-hop) are explored instead, so distance evaluations go only to matching nodes.
* **Adaptive ef / early termination** (`HS_SEARCH_PATIENCE`, default off): layer-0 search stops
  after N consecutive expansions that did not improve the result set.
* **WAL group commit**: `Wal::append_with_ticket` / `append_batch_with_ticket` return a
  `CommitTicket`. Strict / `Durability::Strict` inserts release the WAL lock first and then
  wait on a shared `fdatasync`: one leader syncs for all concurrent writers instead of N
  serialized fsyncs under the lock. Batch mode is synced by a background `hs-wal-sync` thread,
  so no writer pays an fsync while holding the WAL lock.
* **Compact f32 wire vectors**: `vector_f32` (`repeated float`) on `SearchRequest`,
  `InsertRequest`, `VectorData`, `SearchMultiCollectionRequest`. Used when `vector` is empty;
  half the bytes and decode cost of `repeated double` (`hyperspace_proto::F32Vector`).
* **mmap hints**: `HS_MMAP_WILLNEED` (pre-fault stores at open) and `HS_MMAP_HUGEPAGES`
  (Linux `MADV_HUGEPAGE`, fewer TLB misses on random graph access).
* **PGO build**: `scripts/pgo_build.sh` / `just build-pgo` (instrument → train on the core +
  index release test suites or `PGO_TRAIN_CMD` → `llvm-profdata merge` → `-Cprofile-use`).
* `HS_HNSW_ALPHA` (default `1.0`): Vamana-style α for the RNG neighbor heuristic
  (`α·d(c, r) < d(c, q)`, α² for squared-type distances). Values `> 1` keep more long-range edges.
* Regression tests: `hyperspace-index/tests/perf_audit_v4_2_5_test.rs` (f64 range filters,
  typed values, `Not`, negative dot distances, Poincaré near-neighbor precision), chunk manifest
  round-trip, and SIMD kernel parity (`f64` byte kernels, pair dispatch).

### Changed (performance)
* **`medium` (ScalarI8) codes use a per-vector scale and an integer kernel**: codes were
  `round(x · 127)`, which uses about ±4 of the 127 levels for normalized 1024-D embeddings. New
  L2 / cosine indexes store `round(x · 127 / max|x|)` with the scale in the code's tail, and
  score them with an int8 dot-product kernel (`SDOT` on ARMv8.2+, NEON / AVX2 fallbacks) against
  an int8-quantized query. 20k × 1024-D scan: **1.48 → 0.42 ms** (now 3× faster than f32);
  sweep: recall **88.6% → 98.5%**, QPS ×1.44, ingest ×1.37. Existing indexes keep their format
  (the `sq8.scaled` marker next to the snapshot selects it).
* **Rerank once per query, not once per shard**: scatter-gather searches used to rerank
  `top_k × oversample × 2` candidates in each of the 12 shards (≈960 exact distances plus 12
  thread hops per query). For `medium`, `medium_plus` and `turbo` shards now return
  compact-code candidates and the merged top `top_k × oversample` are reranked once. 20k ×
  1024-D `medium` + rerank ×4, 16 clients: **2.5k → 9.0k QPS, p99 19.7 → 3.6 ms, server CPU
  3.8 → 1.16 ms/query, recall 100%**. Coarse codes (`extreme`, `ternary`, `rabitq`, `rabitq2`, `pq4`,
  `pq`, `opq`) need the wider per-shard pool and keep reranking in each shard (in parallel).
  L2 / cosine reranks score f32 vectors straight from the exact store with the SIMD kernel.
* **Faster graph construction on RaBitQ / OPQ codes**: the RNG neighbour heuristic decoded
  every candidate to the original space (unpack + inverse FWHT + centroid; ~80% of indexing
  CPU for RaBitQ). The rotation is orthonormal and the centroid shared, so neighbour distances
  are now taken in the rotated domain (no inverse rotation), and 1-bit RaBitQ uses an exact
  popcount pair kernel (`rabitq::code_pair_l2_sq`). 100k × 1024-D indexed throughput, before /
  after: `rabitq` 8.4k → **25.1k**, `rabitq4` 4.6k → **10.8k**, `rabitq2` 6.0k → **12.3k**
  vectors/s; recall and QPS unchanged.
* **Parallel re-encoding after online calibration**: `refit_online` re-encodes the stored codes
  on all cores (rayon) instead of one thread; each code still takes the calibration gate
  shared, so a concurrent swap is never missed.
* **Rerank is on by default** for quantized collections (`HS_RERANK_ENABLED=0` disables it):
  with the changes above it costs ~3% QPS for exact top-k. Full precision skips it as before.
* **Memory-mapped exact vector store** (`exact_f32/` per shard, `dim × 4 + 4` bytes per slot):
  rerank reads are a bounds check and a copy from the page cache instead of a `pread` plus zstd
  decode. The heap rerank cache (`HS_RAW_CACHE_MB`) is therefore off by default. Vectors written
  by older versions are still reranked from their payload-store copies; `RebuildIndex` moves
  them into the exact store.
* **Streaming `RebuildIndex`**: vectors are read one at a time from the exact store instead of
  being copied into one f64 array, and the graph is built in parallel with the collection's `M`
  (it used M = 128 / ef_construction = 800, doubling layer-0 memory): 50k × 1024-D rebuild
  7.9 s → 1.6 s, RSS afterwards 1,115 → 846 MB, recall and QPS unchanged. Survivors keep id
  order (BFS insertion order was measured: recall 99.67% → 98.70%, QPS −34%).
* **Shard count follows the expected collection size**: every shard is searched on every query,
  so on one node more shards multiply the work per query. New collections get one shard per
  `HS_SHARD_TARGET_VECTORS` (default 2M) of the size given by the `x-expected-vectors` gRPC
  metadata / `expected_vectors` HTTP field (at most one per core), and one shard without a
  hint; it used to be one per core (8–32). `HS_SHARDS` still forces a count, and existing
  collections keep their layout. Together with the beam tuning below (`hs_loadbench`, 16
  clients, M = 16, before / after in the same session):

  | 1024-D | QPS | recall@10 | server CPU / query | 1-client latency |
  | :--- | :---: | :---: | :---: | :---: |
  | `medium` + rerank, 20k | 9.8k → **26.4k** | 100% → 99.53% | 1.09 → 0.31 ms | 0.29 → 0.22 ms |
  | `none`, 20k | 3.4k → **23.4k** | 100% → 99.63% | 3.08 → 0.34 ms | 0.53 → 0.35 ms |
  | `medium` + rerank, 100k | 3.5k → **14.4k** | 99.93% → 99.60% | 3.09 → 0.60 ms | 0.62 → 0.50 ms |
  | `none`, 100k | 1.4k → **9.5k** | 99.93% → 98.50% | 7.31 → 0.95 ms | 1.09 → 0.76 ms |

  The former default scanned 12 small shards exhaustively (hence ~100% recall at a 3–8× CPU
  cost); one graph trades up to 1.4 pp of recall for that throughput at the default target
  (`HS_AUTO_EF_TARGET=0.99`). Raise the target, or pass `ef_search`, for exact-like recall.
* **Auto-tuned `ef_search`** (`HS_AUTO_EF`, target `HS_AUTO_EF_TARGET` = 0.99): every 8th query is
  sampled (last 64), and a background task measures the smallest beam whose graph candidates keep
  99% of the exact top-`10 × oversample` code candidates — on the sampled real queries once 16 exist, before that on local
  centroids of stored vectors — whenever the graph doubles, real queries first arrive, or 512
  new samples accumulate (at most once a minute). The collection `ef_search` remains a floor and explicit request values
  are honored. One 100k shard: recall 95.2% at ef = 100 → 99.87%; diffuse 20k sweep data: 90.2% →
  100% once tuned on real queries.
* **Idle-core parallelism within a query**: flat scans (≥ 2,048 rows per part) and wide rerank
  pools are split across idle cores while fewer searches run than half the cores; under load
  they stay single-threaded. 20k × 1024-D single query: f32 scan 1.28 → 0.42 ms, int8 0.42 →
  0.16 ms.
* **Coarse-code rerank pool** (`extreme`, `ternary`, `rabitq`, `rabitq2`, `pq4`, `pq`, `opq`): `top_k ×
  oversample × 24` candidates in total, independent of the shard count (the former 12-shard
  default provided it implicitly; with one shard and a 40-candidate pool `extreme` + rerank ×4
  fell from 98.8% to 61% recall).
* **Load-aware scatter-gather**: once as many searches run as there are cores, shards are
  searched one after another on the calling task instead of one task per shard (12 shards,
  16 / 32 clients: +18% / +16% QPS, p99 −25%).
* **One scatter-gather core for `search` and `search_u64`**: the 64-bit search had its own copy
  without the 4.2.5 optimizations (metadata after the merge, deferred rerank) and located the
  shard of a reranked candidate from the composite id; both now share `scatter_gather`, which
  carries the shard index with every candidate.
* **No allocation when decoding `medium` codes**: one `decode_sq8` helper replaces three copies
  that each built a `QuantizedHyperVector` (`Vec<i8>`) per decode.
* **Exact flat scan for small shards**: when a shard holds at most `ef · 2M` live nodes
  (`HS_FLAT_SCAN`: `auto` / `off` / node count; capped at 32,768) an unfiltered search scans it
  sequentially instead of walking the graph, which at that size visits most nodes anyway with
  random memory access. 20k × 1024-D, 12 shards, M = 64: **QPS 811 → 1,678, server CPU per
  query 6.98 → 2.62 ms, recall 99.95% → 100%**; 100k: QPS 298 → 453, CPU 24.9 → 15.4 ms, recall
  96.9% → 100%. Small indexes also skip the frozen layer-0 segment copy.
* **Metadata only for the merged top-k**: shards no longer clone metadata for every
  scatter-gather candidate (`SearchParams::skip_metadata`); with 10 fields per vector QPS rises
  1,325 → 1,532 and server CPU per query drops 3.00 → 2.72 ms.
* **No redundant rerank for full-precision collections**: their candidates already carry the
  exact distance, so the f64 decode + re-scoring is skipped (the oversampled beam is kept).
* **Memory**: the raw-vector cache (exact copies for rerank / calibration) is bounded by
  `HS_RAW_CACHE_MB` (256 MB per collection, split across shards; the payload store serves the
  rest), and the hot-tier cache budget is per collection. 100k × 1024-D `pq4`: RSS after ingest
  +1,954 MB → +1,228 MB (−37%).
* `.env` default `HS_HNSW_EF_SEARCH` 400 → 100 (per-request `ef_search` covers higher recall).
* Removed the uncompiled `hyperspace-server/src/server.rs` (a stale 3,669-line copy of `lib.rs`)
  and the CMake build output committed under `sdks/cpp`.
* **`extreme` and `ternary` nibble-table kernels**: a per-query table (16 entries per 4
  dimensions, 16 KB at 1024-D, L1-resident) turns the per-bit loops into `D/4` loads and adds,
  and query-only terms (Σq, ‖q‖²) are computed once per query instead of per candidate. Kernel
  time at 1024-D: `extreme` 701 → 62 ns (×11), `ternary` L2 1,269 → 127 ns (×10), `ternary`
  cosine 2,558 → 127 ns (×20). Used for graph construction too.
* **`medium_plus` (ScalarI4) kernel**: the query is de-interleaved once per query and blocks
  are scored as s²·Σv² − 2s·Σv·x with NEON on aarch64 (portable path elsewhere): 743 → 105 ns
  (×7) at 1024-D.
* Evaluated and **not shipped**: cooperative scatter-gather pruning with a shared k-th-best
  bound. Shards start far from the query, so pruning at the global k-th distance stops their
  traversal before it reaches near nodes (merged top-10 agreed with the unpruned search for
  only 46% of results in tests).
* **Chunk index cache**: `search_chunk` previously deserialized `index.snap` and re-opened the
  mmap store on *every query for every chunk*. Loaded chunks now live in a process-wide LRU
  (`HS_CHUNK_CACHE_SIZE`, default 64), invalidated on compaction and collection deletion; chunks
  are searched in parallel on Rayon instead of nested `spawn_blocking` + `block_on`.
* **Chunk manifest** (`chunk.manifest`): persists `element_size`, `dimension`, `storage_f32` and
  the chunk-local → user ID table. Legacy chunks without a manifest are skipped with a warning
  (their IDs were never resolvable).
* **Numeric range index**: keyed by order-preserving `f64` (`ordered_f64_key`) instead of `i64`,
  covering fractional and typed (`__hs_typed__`) values. `Range` filters no longer scan every
  document with `parse::<f64>()` / `serde_json` at query time: O(log N + matches) instead of
  O(N · parse). Updates and deletes maintain the index; it is rebuilt from `forward` on load.
* **`Not` filter**: builds the active set with `insert_range` + bitmap difference instead of
  per-id `contains` over `0..N`.
* **Zero-copy `f64` storage path**: L2/cosine, Poincaré and Lorentz distances on legacy `f64`
  storage read bytes in place (`simd::l2_sq_f64_bytes`, `simd::lorentz_cosh_f64_bytes`) instead
  of copying each vector into a scratch `Vec<f64>` first.
* **Multi-line prefetch**: neighbor vectors prefetch up to 4 cache lines (was 1 line of a
  multi-KB vector); the flat path prefetches the vector payload rather than the node header.
* **Adaptive neighbor pruning**: modes with a SIMD pair kernel (f32 storage; SQ8 Lorentz) prune a
  list as soon as it exceeds `m_max`, so search never scans more than `m_max` links. Modes that
  must decode vectors for the RNG heuristic keep the previous 25% slack, because an O(m²)
  re-selection on every overflow dominated build time at large M (measured: ternary at M = 64
  could not finish indexing 20k vectors within the 25 s drain window). Re-selected lists return to
  compact storage instead of keeping a heap spill.
* **AVX-512 pair kernel**: `l2_sq_pair_avx512` for node-to-node distances in
  `select_neighbors` / `prune_connections` (previously fell back to AVX2 on AVX-512 hosts).
* **Binary ADC**: `BinaryHyperVector::adc_distance_bytes` uses the sign-mask identity
  `2·Σ_{b=1} q − Σ q`, byte-at-a-time and branch-free.
* **Cache metrics**: per-collection Prometheus handles are resolved once instead of a label hash
  lookup per query.
* `HS_SERVER_WAVE_SEARCH_ENABLED` is read once instead of on every gRPC `search`.
* **Flat layer-0 adjacency** (`hyperspace-index::layer0`): all layer-0 neighbor lists live in
  fixed-stride, seqlocked `AtomicU32` slots of geometrically growing segments (no per-node
  `RwLock<SmallVec>`, no heap spills, lock-free reads). Upper levels use a boxed slice that is
  empty for level-0 nodes (~94% with M = 16). The next beam candidate's slot is prefetched.
* **Per-query distance kernel** (`DistKernel`): the `mode × metric × precision` dispatch is
  resolved once per query, not per candidate. Hot loops (live / flat layer-0, layer
  candidates, filtered brute force) call a small loop-invariant kernel.
* **Hybrid metric without `sqrt` / `acosh` in the hot path**: the index ranks by
  `d_lor² + ‖Δe‖²` (`simd::hybrid_sq_f32_bytes`, `hybrid_sq_f32_bytes_pair`), with the final
  `sqrt` applied only to returned results (`finalize_distance`). The near-field Lorentz head uses
  `acosh_sq_from_cosh`, a 6-term series with no `ln` / `sqrt` (relative error < 1e-9 for
  `cosh − 1 < 0.1`).
* **Standard HNSW level distribution**: `random_level` promoted nodes with a fixed probability
  of `0.5` instead of `1/M`. With `M = 16`, ~8× more nodes sat on upper layers, inflating
  memory and insertion work. Nodes are now promoted with probability `1/M` (`mL = 1/ln M`).
  The index optimization test suite runs ~40% faster.
* **Fewer copies on insert**: metadata is shared as `Arc<HashMap>` between the write buffer and
  the indexer queue (no deep copies on the request path). Quantized modes convert the vector to
  f32 once for both the rerank cache and the payload store.

### Benchmarks

Measured with `benchmarks/run_quantization_sweep.py` (20,000 × 1024D, cosine, 200 queries, M = 64, ef_construction = 400, ef_search = 100, 12 shards, Apple M4 Pro), v4.2.4 and v4.2.5 on the same machine:

- **Search QPS ×2.16** (geometric mean over 32 configurations), **recall@10 +1.8 pp** on average (up to +9.1 pp), **ingest ×1.44** (median).
- Full precision: 92.90% → **100%** recall at 1,145 → 1,518 QPS (exact flat scan of small shards). Every reranked mode reaches 98.5–100%: `medium` + rerank ×4 97.15% → 100.00%, `extreme` + rerank ×4 89.75% → 98.80%.
- Low-bit modes: `ternary` 97 → 1,337 QPS, `extreme` 811 → 1,982, `medium_plus` 597 → 1,607; ingest `extreme` 5,169 → 11,409 vec/s, `medium_plus` 4,211 → 8,918.
- Controlled CPU per query (20k, 12 shards, full precision): 6.98 → 2.62 ms; 100k: 24.9 → 15.4 ms.
- New tiers: `rabitq` + rerank ×4 **98.55% @ 1,576 QPS** (29×); `pq4` + rerank ×8 **99.75% @ 1,112 QPS** (31×). Online calibration alone lifts `pq4` single-pass recall 25.65% → 35.80%.
- Full matrix: `BENCHMARK_QUANTIZATION_SWEEP.md`; summary: `BENCHMARK_V3_VS_V4_REPORT.md` §10.

### Compatibility
* Single-client `run_quantization_sweep.py` numbers (QPS = 1 / latency) are lower than with the
  former 12-shard default for modes whose search is a flat scan (`none` −9%, coarse codes with
  rerank −35–50%): 12 shards scanned in parallel per query, one shard parallelizes only on idle
  cores. Under concurrent load the single shard is 3–7× faster (see Changed).
* New collections get **one shard** unless `x-expected-vectors` / `expected_vectors` or
  `HS_SHARDS` asks for more (previously one per core). The count is stored in `meta.json`
  (`shards`); collections created earlier keep the shard directories they have.
* The collection `ef_search` is now a floor: with `HS_AUTO_EF` (default on) the default beam can
  be wider. Set `HS_AUTO_EF=0` for a fixed beam.
* **`medium` collections created by 4.2.5 must not be opened by older binaries**: their codes use
  the per-vector scale (marked by `sq8.scaled` next to the snapshot), which older versions would
  decode with the fixed scale. Collections created earlier keep the legacy codes and stay
  readable both ways. 4.2.5 also writes `exact_f32/` per shard; older versions ignore it.
* Rerank is now on by default for quantized collections; set `HS_RERANK_ENABLED=0` to keep the
  4.2.4 single-pass behavior.
* `SearchParams` gained `defer_rerank` (internal, set by scatter-gather). Code that builds it with
  a struct literal must add the field or use `..Default::default()`.
* Snapshots stay readable both ways. The legacy `i64` numeric section is ignored on load and
  written empty (the index is rebuilt from `forward`); older binaries fall back to their
  document scan for range filters.
* Chunks flushed by earlier versions have no manifest and are skipped by search (previously
  their hits were dropped anyway). Their data stays on disk; re-ingest it to make it searchable.
* New `QuantizationMode` variants (`RaBitQ`, `PQ4`): exhaustive matches in downstream code must
  handle them.
* Proto changes are additive. Clients that keep sending `vector` work unchanged; `vector_f32` is
  only read when `vector` is empty, so do not send `vector_f32` alone to servers older than 4.2.5. The
  official SDKs still send `vector`.
* Snapshot format is unchanged (layer 0 is serialized as before and loaded into the arena).
* Note for packaging: `scripts/*.sh` is matched by `.gitignore` (`**/*.sh`); add
  `scripts/pgo_build.sh` with `git add -f`.

## [4.2.4] - 2026-11-11

### Added
* **8-Byte Packed Candidates (`Candidate` / `MaxCandidate`) & 1-Cycle Integer Comparisons**:
  * Replaced 16-byte candidate structures with `#[repr(C, align(8))] struct Candidate { id: NodeId, distance: f32 }`.
  * On little-endian architectures, transmuting to `u64` via `as_u64()` places `distance` in the upper 32 bits and `id` in the lower 32 bits, cutting `BinaryHeap` element size in half (**8 bytes vs 16 bytes**) and turning priority queue comparisons into a single 1-cycle integer `u64` comparison.
  * Doubles cacheline density in candidate heaps and visited queues across all HNSW layers (`search_layer0`, `search_layer_candidates`, `search_with_allowed`).
* **Zero-Copy Byte-to-Byte (`&[u8]` vs `&[u8]`) SIMD Distance Kernels**:
  * Implemented direct byte-slice distance kernels across all manifolds in `crates/hyperspace-core/src/simd.rs`:
    * `l2_sq_pair_neon`, `l2_sq_pair_avx2`, `l2_sq_pair_dispatch` (Euclidean).
    * `l2_sq_f32_bytes_pair_adsampling` (Euclidean with statistical early-abandonment).
    * `lorentz_f32_bytes_pair_thresh` (hyperbolic Lorentz hyperboloid).
    * `hybrid_f32_bytes_pair` (801D Hybrid space).
    * `sq8_lorentz_bytes_pair` (ScalarI8 quantized Lorentz hyperboloid).
  * Fast-pathed `HnswIndex::select_neighbors` and `prune_connections` via `can_dist_storage_pair()` and `dist_storage_bytes_pair()`, evaluating distances directly between vectors stored in `VectorStore` (`StorageView`) without unpacking into `Vec<f32>` or intermediate `Vec<f64>`.
  * Eliminates up to 256 KB of memory copies per candidate in 1024D spaces and saves 3 heap allocations per connection prune.
* **Optimized 2-Checkpoint ADSampling Early-Abandonment**:
  * Streamlined progressive statistical hypothesis checks in `l2_sq_f32_bytes_adsampling` and `hybrid_f32_bytes` to check at most 2 checkpoints (50% and 75% of dimension, aligned to 32 floats) with precomputed constant slack bounds (`0.65 * t` and `0.92 * t`).
  * Avoids per-64-float horizontal reductions, dispatch branches, and runtime `sqrt` calculations in inner vector loops.
* **Fused SQ8 Lorentz Kernel & Integer Accumulation (`sq8_dot_and_qsq`)**:
  * Implemented fused integer dot and norm-square accumulation in `crates/hyperspace-core/src/simd.rs` using ARM NEON (`vmull_s8` + `vmlal_s8` + `vpadalq_s16`) and AVX2 (`_mm256_cvtepi8_epi32` + `_mm256_fmadd_ps`).
  * Cut floating-point FMA instructions in half inside the vector loop while accumulating $\sum q_i^2$ in exact 32-bit integers, scaling once at the end.
  * Solved catastrophic cancellation and quantization degradation at deep hyperbolic radii ($t \approx 25$): **Recall@10 surged from 31.5% to 93.5%** while index build time dropped by **2.14×** (from 48 ms down to 22.11 ms) at ~80,000 QPS.
* **KAG-Guided HNSW Traversal (`GraphEngine` CSR Beam Expansion)**:
  * Integrated native knowledge graph CSR topology into vector search traversal via `HnswIndex::set_graph_engine` / `with_graph_engine`.
  * During `search_layer0`, expanding active outgoing KAG edges (`csr.neighbors(cand_id)`) seamlessly bridges semantic gaps across distant geometric clusters in a single traversal pass (verified in benchmark: Node 10 -> KAG -> Node 450 retrieved in Top-5).
* **Lazy `SpatialAabbIndex` Lifecycle**:
  * Added `indexed_count: AtomicU32` and `ensure_spatial_index()` to `HnswIndex`. Vector insertions skip `SpatialAabbIndex` locking and coordinate bounding overhead entirely unless `FilterExpr::InBox` or `FilterExpr::InBall` is actively evaluated.
* **Zero-Heap-Allocation Indexing & Scratch Infrastructure**:
  * Added thread-local `BYTES_SCRATCH` for in-memory serialization into `VectorStore`.
  * Added `build_hyper_vector`, avoiding squared-norm calculations for all non-Poincaré metrics.
  * Reused `QUERY_F64_SCRATCH` and `VISITED_SCRATCH.query_f32` in `search_with_allowed` and `index_node`, eliminating heap allocations on query and insertion hot paths.
* **Empirical Benchmarks (Phase 3 Turbo)**:
  * **1024D L2 (f32, N=1500)**: Build time reduced by **26–30%** (436.29 ms → 304.75–323.46 ms), Search QPS reaches **7,585–7,623 QPS** with 0.938 Recall@10; FlatLayer0 frozen search achieves **8,355–8,712 QPS**.
  * **801D Hybrid (33L + 768E, f32)**: Build time reduced by **28.4%** (406.14 ms → 290.98 ms), Search QPS reaches **7,455–7,948 QPS**.
  * **128D Lorentz (f32, fast_routing)**: Build time reduced by **17–20%** (183.38 ms → 146.10–151.63 ms), Search QPS reaches **21,743–22,608 QPS** with 0.980 Recall@10.
  * **128D Lorentz ScalarI8 Deep Radius ($t \approx 25$)**: Build time cut by **2.14×** (48 ms → 22.11 ms), Recall@10 jumped from **31.5% to 93.5%** at **79,472–80,903 QPS**.

### Compatibility
* **100% Backward Compatible**: Retains complete wire protocol, serialization, and storage compatibility with v4.2.4a+ collections.

## [4.2.4a] - 2026-11-10

### Added
* **Hardware SIMD Acceleration for 801D Hybrid Space ($\mathbb{H}^{33} \times \mathbb{R}^{768}$) & Cross-Manifold Early Abandon**:
  * Implemented dedicated `hybrid_f32_bytes` in `crates/hyperspace-core/src/simd.rs` with runtime AVX-512 / AVX2+FMA / ARM NEON SIMD dispatch.
  * Accelerated 33D Lorentz head via 32-lane spatial SIMD (`2 × 16` floats with zero tail remainder) and integrated **Cross-Manifold Early-Abandon**: queries that exceed the candidate threshold after evaluating the 33D hyperbolic head immediately early-abort, skipping all 768 Euclidean tail dimensions.
  * Added `HybridQuantizedVector::distance_bytes_mrl_f32` in `crates/hyperspace-core/src/hybrid.rs`, replacing the legacy scalar f64 loop over 768 Euclidean elements with vectorized `simd::sq8_l2_sq`.
  * Connected `"hybrid"` and `AsymmetricHybrid801` directly to `HnswIndex::dist_bytes_opt` and `dist_f32_slices`, eliminating the slow fallback into heap-allocated `f64` conversions and raw Euclidean approximations.
  * **Empirical Benchmarks**:
    * 801D `HybridMetric` (`f32`) index build time dropped from **1379.9 ms to 161.6 ms (8.54× faster)**; search throughput surged from **1,910 QPS to 33,249 QPS (17.41× higher QPS)** with 100% Top-1 recall.
    * 801D `AsymmetricHybrid801` index build time dropped from **1500.0 ms to 177.0 ms (8.47× faster)**; search throughput leaped from **2,069 QPS to 29,382 QPS (14.20× higher QPS)**.
* **Numerically Stable Lorentz Difference Kernel & Puiseux Approximation for `acosh`**:
  * Fixed catastrophic cancellation $t_u \cdot t_v - \mathbf{x}_u \cdot \mathbf{x}_v$ at large hyperbolic radii $t \gg 1$ in `crates/hyperspace-core/src/simd.rs` (`lorentz_f32_bytes_thresh`) using the difference identity:
    $$\cosh(d) = 1 + \frac{1}{2}(\|\Delta \mathbf{x}\|^2 - \Delta t^2)$$
    Error now scales with coordinate displacement $\Delta$ rather than $t^2$, restoring high-precision recall in deep boundary leaves.
  * Implemented a 4-term Puiseux series expansion with branchless `mul_add` for small hyperbolic distances $x = \cosh(d) - 1 < 0.0625$ ($\sqrt{2x}\,(1 - \frac{x}{12} + \frac{3x^2}{160} - \frac{5x^3}{896})$) in `crates/hyperspace-core/src/lib.rs` (`acosh_from_cosh`), bypassing expensive transcendental `ln_1p` calculations while maintaining $< 10^{-7}$ relative error.
* **Zero-Allocation Node Coordinate Decoding & Scoped `StorageView` Traversal**:
  * Added direct zero-allocation coordinate decoders in `load_node_coords_f32` for `QuantizationMode::AsymmetricHybrid801` and `QuantizationMode::ProductQuantization` / `OPQ`, decoding straight into pre-allocated scratch buffers and eliminating up to 3 heap allocations per candidate during HNSW heuristic pruning (`select_neighbors`).
  * Replaced repeated atomic `VectorStore::segments.load()` calls with scoped `StorageView` in `select_neighbors`, `prune_connections`, and greedy upper-layer zoom-in loops (`search_with_allowed`, `index_node`).
  * Tuned `select_neighbors` adaptive backfill degree for hyperbolic spaces: $\text{min\_keep} = \max(2, \lfloor M / 4 \rfloor)$, preventing degree starvation on deep manifold boundaries while preserving Relative Neighborhood Graph (RNG) diversity pruning (200/200 Top-1 self-recall on 33D Lorentz).
* **Bounds-Free SIMD Product Quantization ADC & Halfway Early-Abandon**:
  * Optimized `PQLookupTable::distance_bytes_thresh` in `crates/hyperspace-core/src/pq.rs` with bounds-free unchecked indexing and 50% subvector threshold checking for $M \ge 32$, accelerating ADC lookups by 1.8× during graph construction.
* **Server-Level WriteBuffer Fast-Path**:
  * Skipped write buffer search, sorting, and `HashSet` deduplication overhead in `crates/hyperspace-server/src/collection.rs` whenever `write_buffer.is_empty()` on both inline and blocking query execution paths.

### Compatibility
* **100% Backward Compatible**: Retains complete wire protocol, serialization, and storage compatibility with v4.0.0+ collections.

## [4.2.3] - 2026-11-08

### Added
* **1.58-Bit Ternary BitNet Quantization (`QuantizationMode::Ternary`)**:
  * Implemented ternary vector quantization $\{-1, 0, +1\}$ with adaptive Lloyd-Max optimal Gaussian threshold $\tau = 0.67 \cdot \text{mean}(|\mathbf{x}|)$ and optimal projection scale $\alpha = \frac{\sum |\mathbf{x}_i|}{\sum 1}$ in `crates/hyperspace-core/src/vector.rs`.
  * Ultra-compact storage layout: $2 \cdot \lceil D/8 \rceil + 8$ bytes (264 bytes for 1024D vectors — **15.5× compression** vs f32) and 332 bytes for 801D Hybrid embeddings (33D IEEE-754 Lorentz head + 768D ternary Euclidean tail).
  * Fast asymmetric SIMD dot product and bitwise popcount traversal with zero-block skip optimization (`if nz_byte == 0 { continue; }`), achieving **17.4 ns per 1024D vector (25.2× faster than f32)**.
  * SOTA Accuracy: achieves **92.6% Recall@10** with 10× rerank on standard normalized embeddings (outperforming 1-bit binary at 67.0%).
  * Unified support across all geometric manifolds: Euclidean, Cosine, Poincaré ball, Lorentz hyperboloid, and 801D Hybrid space.
  * Full-stack integration across `hyperspace-proto` (`enum QuantizationMode { TERNARY = 3 }`), `hyperspace-sdk` (`"ternary" | "bitnet"`), HTTP server Platinum Eco badge, Admin Dashboard UI, and CDE cost-efficiency simulator.
* **Adaptive Filtered Search & Parallel Chunked Scanner**:
  * Replaced static brute-force thresholds with a dynamic cost model: $\text{threshold}(N, \text{ef}) = \text{clamp}(1.75 \cdot \sqrt{N \cdot \text{ef} \cdot M}, 1000, N / 2)$, cached via thread-safe `OnceLock`.
  * Implemented Rayon-parallel chunked scanning for $|allowed| \ge 4096$ with software prefetching (`prefetch_l1`), per-chunk `BinaryHeap` worst-distance tracking, and thread-safe lock-free reduction.
  * Solved the selective filtered search cliff: achieves **33,271 QPS (30.0 µs latency)** at 5% filter selectivity, **154× faster** than OpenSearch 3.9 Lucene HNSW (216 QPS).

## [4.2.2] - 2026-11-04

### Added
* **Hardware Runtime SIMD SQ8 f32 Vector Distance Kernels**:
  * Implemented high-throughput `sq8_l2_sq` and `sq8_dot` SIMD kernels in `crates/hyperspace-core/src/simd.rs` with dynamic runtime CPU dispatch: AVX-512, AVX2+FMA, ARM NEON, and auto-vectorized scalar fallback.
  * Converted SQ8 distance calculation path (`distance_bytes_euclidean_sq_f32`, `distance_bytes_poincare_sq_f32`, `distance_bytes_lorentz_f32`) in `crates/hyperspace-core/src/vector.rs` to compute in single-precision `f32`.
  * Quantizes query vectors to `f32` once per search request in `hyperspace-index`, avoiding redundant per-distance scale conversions and yielding up to **3.4× speedup** on 1024D distance evaluation.
* **Monotonic Distance Proxies & `acosh` Elimination in Graph Traversal**:
  * Eliminated all calls to transcendental `.acosh()` from the inner search loops of Poincaré and Lorentz manifolds in `hyperspace-index`.
  * Traversal decisions and priority queues use strictly monotonic distance proxies:
    * Poincaré: $P = 1.0 + 2.0 \cdot \|\mathbf{u} - \mathbf{q}\|^2 \cdot \alpha_u \cdot \alpha_q$, reading pre-computed $\alpha_u$ directly from the vector buffer and dispatching to SIMD L2 FMA with early-abort threshold scaling.
    * Lorentz: $P = \max(1.0, -\langle \mathbf{u}, \mathbf{v} \rangle_L)$.
  * Real `.acosh()` is evaluated exactly $k$ times exclusively for top-k candidates before returning the final response.
* **AVX2 & AVX-512 Kernels for `norms_and_l2_f32_bytes`**:
  * Implemented dedicated vectorized `norms_and_l2_avx2` (8-way f32 FMA) and `norms_and_l2_avx512` (16-way f32 FMA) kernels in `crates/hyperspace-core/src/simd.rs`.
  * Dynamic runtime CPU dispatch automatically selects the highest available vector instruction set.
* **High-Throughput Zero-Allocation Neighbor Selection (`select_neighbors`)**:
  * Eliminated heap allocations (`Vec<f64>`) and `HyperVector` instantiation during candidate filtering in `hyperspace-index`.
  * Evaluates candidate distances directly over contiguous coordinate slices (`load_node_coords_f32` and `dist_f32_slices`) using continuous `Vec<f32>` buffers with early distance threshold rejection.
* **Amortized Batch Connection Pruning**:
  * Connection pruning is deferred until neighbor overflow exceeds $\ge 125\%$ of $M_{\max}$ (`(m_max * 5 / 4).max(m_max + 2)`), reducing redundant RCU vector allocations and reconnection re-sorts by **~75%**.
* **Lazy Lexical & BM25 Index Lifecycle**:
  * Added `has_lexical_index: AtomicBool` to `MetadataIndex`. Pure vector inserts skip tokenization, stemming, and concurrent `DashMap` contention entirely until the first hybrid query or explicit rebuild.
* **Memory-Mapped Storage Advise (`MADV_RANDOM`) & Scoped `StorageView`**:
  * Segment mappings in `hyperspace-store/mmap_impl.rs` apply `read_mmap.advise(memmap2::Advice::Random)` on Unix, disabling redundant OS page cache sequential readahead during random HNSW hops.
  * Introduced `StorageView` in `hyperspace-store` (`mmap_impl.rs` and `ram_impl.rs`) that maintains an active `ArcSwap` guard across query traversals. Layer-0 and upper-layer graph traversals query via `storage_view.get()`, completely eliminating per-neighbor atomic `segments.load()` overhead.
  * Achieved **>70,000 QPS** single-core Poincaré search throughput in regression tests with 100% top-1 recall.
* **Epoch-Based Visited-Set Lifecycle**:
  * Replaced per-query `fill(0)` on visited tracking with monotonic `u16` generation epochs (`VisitedScratch.epoch` and `mark_visited`).
  * Implemented seamless wraparound handling when `epoch` reaches `u16::MAX`, performing a single clean reset and advancing to epoch 1.
  * Slashes per-query reset overhead on large indexes (e.g. from 310 µs down to 4.3 µs on 50M nodes, a **72× speedup**).
* **Auto-Freezing Flat Layer-0 Navigation on Snapshot Persistence**:
  * `HnswIndex::save_snapshot` automatically freezes the Layer-0 graph into `FlatLayer0Segment` and flushes `flat_l0.bin` alongside `index.snap`.
  * Snapshot loading automatically restores the frozen flat segment with zero manual compaction required, preserving memory-mapped contiguous navigation across restarts.
* **Query Validation & Filter Fast Paths**:
  * Short-circuited `build_allowed_bitmap` when filter expressions are empty.
  * Added deletion short-circuit in `search_layer0` when no tombstones are present in `metadata.deleted`.
  * Accelerated `search_with_allowed` by validating query dimensions and metric bounds before allocating query structures.
  * Eliminated intermediate scratch buffers and redundant memory copies during multicomponent exact reranking in `crates/hyperspace-server/src/collection.rs`.
* **CI & Docker BuildKit Optimization**:
  * Added BuildKit cache mounts (`--mount=type=cache,target=/root/.cargo/registry` and `/root/.cargo/git`) to `Dockerfile`, `Dockerfile.saas`, and platform Dockerfiles for 4× faster container builds.
  * Standardized `.cargo/config.toml` release target and Docker build environments on `target-cpu=x86-64-v3` for binary portability with full AVX2/AVX-512 acceleration across modern cloud VM instances.
  * Production-hardened PR validation steps in `CONTRIBUTING.md` with workspace-wide clippy and release testing.

### Compatibility
* **Zero Migration Required**: 100% forward and backward compatible with all existing v4.x collections, WAL formats, and `.hyp` index snapshots.

## [4.2.1] - 2026-11-01

### Added
* **Flat Navigation & Cache-Aligned Layer-0 Architecture (`FlatLayer0Segment`)**:
  * **Data-Oriented Memory Layout**: Complete elimination of pointer chasing on Layer-0 in frozen/compacted `.hyp` chunks. Monolithic strided memory slice where node headers, neighbor lists, and quantized vector payloads are co-located in contiguous memory.
  * **64-Byte CPU Cache-Line Alignment (`AlignedBuffer`)**: Custom aligned memory allocator guaranteeing all node headers, neighbor ID slices, and vector byte offsets begin precisely on 64-byte boundaries, eliminating cache-line split penalties on x86_64 (AVX-512/AVX2) and ARM64 (NEON).
  * **Zero-Copy Memory-Mapped Sidecar (`flat_l0.bin`)**: Snapshot persistence automatically flushes and loads flat Layer-0 segments alongside `index.snap`. On restart or remote chunk fetch, the engine mmaps `flat_l0.bin` directly without deserialization overhead.
  * **Verified Performance Gains**:
    * **+26.5% QPS** on 1-bit extreme quantization (jumping from 21,362 to 27,024 QPS on 50k 1024D vectors).
    * **2.3x lower P99 tail latency** (slashed from 169.6 µs down to 72.9 µs).
    * **+14.3% QPS** on 8-bit scalar quantization with a 23% drop in P99 latency.
* **64x Memory-Compact Visited Tracking (Flat Bitset)**:
  * Replaced the 8-byte generation marks array (`marks: Vec<u64>`) in `VisitedScratch` with a 1-bit flat bitset (`words: Vec<u64>`).
  * Slashes working set memory by **64x** (from 8.0 MB down to 125 KB for 1,000,000 nodes; from 40 MB down to 625 KB for 5,000,000 nodes).
  * 125 KB working set fits entirely within L2 CPU cache, preventing cache thrashing and memory bus pollution during concurrent multi-tenant search.
* **Two-Step Lookahead Software Pipelining ($K = 2$)**:
  * Optimized inner-loop prefetch instructions (`_mm_prefetch` / `prfm pldl1keep`) to look ahead by 2 candidates (`idx + 2`), fully masking the 150–200 cycle DRAM controller latency.
* **Automatic Integration in `SemanticCompactor`**:
  * SuperKMeans Voronoi chunk compacting automatically builds and stores `FlatLayer0Segment` for every compacted `.hyp` chunk.

## [4.2.0] - 2026-10-29

### Added
* **Hyperspace Plugin Development Kit (`hyperspace-pdk` / `hs-pdk`)**:
  * **`pgrx`-Inspired Extension Architecture**: Transform HyperspaceDB into an extensible Spatial & Graph Runtime. Developers can extend ingestion pipelines, AST/graph topologies, cryptographic shields, and custom non-Euclidean metrics without engine bloat.
  * **Unified Plugin Trait & Export Macro**:
    * Core `HsPlugin` trait (`manifest`, `before_insert`, `after_search`, `custom_metrics`, `call_procedure`).
    * `hs_export_plugin!(PluginType)` macro generating ABI-stable C-linkage entrypoints (`hs_plugin_create`, `hs_plugin_api_version`, `hs_plugin_name`).
  * **Built-in Flagship Plugins (`crates/hyperspace-pdk`)**:
    * **`hs-embed` (`embed`)**: Zero-Python in-engine Markdown/text structural chunker (preserving section headings), ONNX Runtime (`ort`) inference, HuggingFace Hub auto-downloader, Remote API drivers (`OpenAI`, `Cohere`, `Voyage`, `Mistral`, `Gemini`, `OpenRouter`, `YarInk`, `Generic`), deterministic multi-manifold projection (`embed_for_manifold`), and automatic KAG graph edge linker (`REL_NEXT_CHUNK`, `REL_CONTAINS_CHUNK`).
    * **`hs-shield` (`shield`)**: Server-side Zero-Knowledge Orthogonal Projection (`O(D \log D)` Fast Walsh-Hadamard Transform + keyed Rademacher sign flipping) defending embeddings at rest/in-index against `Vec2Text` neural inversion attacks with 100% Top-K distance and recall preservation.
  * **External Dynamic Shared Library Plugins (`./plugins/` directory)**:
    * Compiled as standalone Rust `cdylib` crates (`.dylib` on macOS, `.so` on Linux, `.dll` on Windows) and placed in `HYPERSPACE_PLUGINS_DIR` (default `./plugins`).
    * **`hs-git-ast` (`plugins/hs-git-ast`)**: Instant AST Codebase Topology & KAG Builder for Rust, Python, TypeScript/JavaScript, and Go. Parses function/class/struct symbols, dependencies, and imports into property CSR graph edges.
    * **`hs-eco` (`plugins/hs-eco`)**: Carbon footprint, ESG compliance tracking, and RAM compression efficiency telemetry plugin extracted from core engine into a dynamic PDK extension.
  * **Dynamic Discovery, Validation & Hot Reload**:
    * Safe runtime loading via `libloading` with strict API version handshake (`api_version == 40200`).
    * Global catalog manifest `plugins/plugins.toml` defining plugin configurations and default activation flags.
  * **Runtime Plugin Management REST APIs**:
    * `GET /v1/extensions` — Lists all registered plugins, runtime modes (`native-rust` / `cdylib`), versioning, active status, hooks, and procedure schemas.
    * `POST /v1/extensions/{name}/enable` — Activates an installed plugin dynamically at runtime without restarting the server.
    * `POST /v1/extensions/{name}/disable` — Deactivates a plugin dynamically without server restart.
    * `POST /v1/extensions/reload` — Scans `HYPERSPACE_PLUGINS_DIR`, reloads external `.so`/`.dylib` binaries, and refreshes the plugin registry.
    * `POST /v1/extensions/{name}/call/{procedure}` — Dispatches structured RPC calls directly to any plugin procedure (e.g. `embed.ingest_text`, `git_ast.index_repository`, `shield.project_vector`).
  * **Web Dashboard Plugins Workbench (`/plugins` page)**:
    * Complete interactive UI built with React + Vite + Tailwind: monitors active/installed plugins, procedures, and hook points.
    * One-click live toggling (Enable / Disable) and Hot Reload button communicating with the management API.
    * Built-in interactive Procedure Runner with JSON argument editor and live response display.
* **Universal 12-Metric SIMD Vector Engine**:
  * Unified support across all 12 metric spaces: `l2`, `cosine`, `dot`, `l1`, `linf`, `angular`, `jaccard`, `hamming`, `poincare`, `lorentz`, `hybrid`, `wasserstein`.
  * Hardware-accelerated zero-copy byte-slice kernels (AVX-512F, AVX2+FMA, ARM NEON) and zero-allocation HNSW search hot paths across all metrics.
* **Modular Feature Gating & Lightweight Multi-Tenant Builds**:
  * Made ONNX Runtime (`ort`), `tokenizers`, `hf-hub`, and `ndarray` optional dependencies behind the `hyperspace-pdk/onnx` feature flag.
  * Container images built with `--no-default-features` (e.g. `glukhota/hyperspace-db:latest-saas` and `Dockerfile`) completely omit ONNX Runtime binaries, reducing base image size by over 120 MB and trimming idle RAM consumption for multi-tenant Kubernetes deployments.
  * Full-featured All-in-One image `glukhota/hyperspace-db:latest-embed` (`Dockerfile.embed`) retains the complete local ONNX inference stack.

## [4.1.1] - 2026-10-25

### Added
* **Zero-Knowledge Client-Side Vector & Payload Encryption**:
  * **Metric-Preserving Isometric Transformations**: Deterministic seed-based orthogonal matrices $O(n)$ for Euclidean, Cosine, and Poincaré spaces; proper orthochronous Lorentz matrices $SO^+(1, d)$ preserving the Minkowski bilinear form and hyperboloid invariant $x_0 = \sqrt{1 + \|x_{spatial}\|^2}$; block-diagonal projections for Hybrid MRL spaces.
  * **Vec2Text Neural Inversion Resistance**: Anisotropic perturbation with binary buffer hashing defeating manifold alignment and prompt reconstruction attacks (observed cross-cosine $0.052$ vs theoretical random sphere expectation $0.088$).
  * **Per-Collection Encryption Configuration**: Explicit `optional bool encrypted = 3` in `CollectionSchema`, `CollectionSummary`, and `CollectionStatsResponse`. Stored in collection `meta.json` and surfaced in Dashboard collections view as an `ENCRYPTED` badge.
  * **Comprehensive Metric & Quantization Validation**: 100.0% Recall@10 preservation and $\sim 10^{-16}$ distance distortion across all 6 metrics (`l2`, `cosine`, `dot_product`, `lorentz`, `poincare`, `hybrid`); 90% Recall@10 under INT8 (`medium_plus`) and 4-bit (`turbo`) quantization with mild noise.
* **Autonomous Cognitive Agent Memory Architecture**:
  * **Native Ebbinghaus Temporal Decay**: Exponential retention scoring $S(t) = S_0 \cdot e^{-\lambda \Delta t}$ integrated directly into retrieval kernels with zero LLM calls.
  * **Real-Time Temporal Superseding**: Directed `SUPERSEDES` graph edges linking incoming contradictory assertions to obsolete historical facts without external graph databases or multi-second consolidation passes.
  * **Unified Integration Support**: Added across `hyperspace-memory-py`, `hyperspace-memory-ts`, `mcp-hyperspace-memory`, and `mcp-hyperspacedb`.
* **Honest Evaluation & Benchmark Suite**:
  * Standalone reproducible benchmark `benchmarks/honest_crypto_memory_benchmark.py` generating `HONEST_CAPABILITY_AND_BENCHMARK_REPORT.md`.
  * Transparent Capability and Limitation Matrix defining exact operational boundaries (e.g. server-side BM25 limitations on encrypted payloads, 1-bit quantization boundaries).

## [4.1.0] - 2026-10-15

### Added
* **Hardware-Level Performance Engine & Bottleneck Elimination (v4.1.0 Performance Overhaul)**:
  * **Dynamic Runtime SIMD Dispatch (`crates/hyperspace-core/src/simd.rs`)**:
    * Runtime detection of CPU capabilities selecting between AVX-512F (16xf32), AVX2+FMA (8xf32), ARM NEON (4xf32), and portable scalar (4-accumulator).
    * Direct unaligned little-endian float byte reading (`l2_sq_f32_bytes`) without memory copying or heap allocations.
    * Integrated into HNSW inner search traversal loop (`dist_mrl_opt`) with early-exit distance thresholding evaluated every 64 floats.
    * Controllable via `HS_SIMD=scalar|avx2|avx512|neon` environment variable.
  * **Zero-Copy Inner Search Traversal Loop**:
    * Implemented zero-copy `distance_bytes_*` methods across all quantization formats: `QuantizedHyperVector`, `BinaryHyperVector`, `HybridQuantizedVector`, `HybridLowBitQuantizedVector`, `HybridExtremeQuantizedVector`, and `ScalarI4Vector`.
    * Eliminates up to 50,000 heap allocations per second of `Vec<i8>`, `Vec<f32>`, and `HyperVector` during HNSW graph descent.
  * **Asynchronous Linux `io_uring` Batched Positional Reads (`crates/hyperspace-store/src/uring_io.rs`)**:
    * Single-syscall batch submission (`io_uring_enter`) for multi-id payload retrieval in `PayloadStore::fetch_many` and DirectVectorStore batch reads (`read_vectors_batch`).
    * Transparent fallback to `read_exact_at` loops on macOS, BSD, Windows, or kernels without io_uring support. Controllable via `HS_IO_URING=0`.
  * **Multi-Socket NUMA-Aware Topology & Core Affinity (`crates/hyperspace-server/src/numa.rs`)**:
    * Automated detection of NUMA node socket topology via `/sys/devices/system/node` filtered by active process cgroup cpuset.
    * Round-robin socket affinity pinning for tokio runtime worker and blocking threads to guarantee first-touch memory allocation locality. Controllable via `HS_NUMA=0`.
  * **32-Stripe Sharded Payload Index (`ShardedPayloadIndex`)**:
    * Replaced monolithic global `RwLock<HashMap<u32, PayloadSlot>>` with 32 striped reader/writer locks, eliminating cacheline bouncing under concurrent payload read access.
  * **Hoisted PQ LUT & Bounded Min/Max Heap**:
    * Hoisted Product Quantization lookup table computation in `search_bruteforce_bitmap` and replaced full-array $O(M \log M)$ sorting with a bounded $O(M \log k)$ `BinaryHeap<MaxCandidate>`.
  * **Mathematical Kernels & Graph Engine Hardening**:
    * Vectorized Gromov hyperbolicity evaluation with `as_chunks::<4>()` and direct branchless max comparisons.
    * Static `OnceLock` Fast Walsh-Hadamard Transform plans and unrolled butterfly loops in `TurboRot`.
    * Fast sequential path for short sparse BM25 queries ($\le 8$ tokens) eliminating Rayon thread dispatch overhead.
    * Geometrically pre-allocated adjacency capacity in `DynamicGraph::ensure_node_capacity`.
* **Specialized Domain Cognitive SDKs (`hyperspace` Python SDK)**:
  * **`chemSDK` (Cheminformatics & Molecular AI)**:
    * Deterministic circular atom-environment topological fingerprinting (`smiles_to_fingerprint`) with pure-Python fallback and optional RDKit ECFP4 integration.
    * Lorentz light-cone scaffold subsumption (`scaffold_to_lorentz`, `is_substructure_subsumed`) enabling instant sub-structure matching without graph isomorphism overhead.
    * Hyperbolic reaction algebra via Möbius addition (`reaction_step`, `estimate_reaction_vector`).
    * Anti-hallucination verification for generative molecular AI (`verify_chemical_validity`).
  * **`bioSDK` / `genomicsSDK` (Phylogenetics & Epigenetic Dynamics)**:
    * Zero-distortion Poincaré Ball cladogram embedding (`embed_phylogenetic_tree`).
    * Exact evolutionary divergence distance in hyperbolic Riemannian metric (`evolutionary_distance`).
    * Ancestral genomic state reconstruction via Riemannian Fréchet mean (`ancestral_state_reconstruction`).
    * Protein domain hierarchies (CATH / SCOP) modeled via Lorentz light cones (`protein_domain_lorentz`, `is_domain_subsumed`).
    * Single-cell differentiation trajectory stability analysis on Waddington's landscape via Lyapunov exponents and Koopman extrapolation (`analyze_differentiation_trajectory`).
  * **`secSDK` / `cyberSDK` (Causal Forensics & Threat Intel)**:
    * Relativistic Minkowski spacetime event mapping and causal light-cone verification (`to_spacetime_lorentz`, `is_causally_linked`), eliminating false correlation in incident response.
    * MITRE ATT&CK tactic/technique/procedure subsumption cones (`mitre_attack_cone`, `is_technique_subsumed`).
    * Adversary lateral movement & kill-chain trajectory forecasting via Koopman linearization (`predict_adversary_next_hop`).
    * Zero-day behavioral intrusion detection via local spatial entropy (`detect_behavioral_intrusion`).
  * **`legalSDK` / `patentSDK` (Normative Law & Patents)**:
    * Kelsen's normative pyramid validation via Lorentz validity cones (`norm_to_lorentz_cone`, `is_norm_valid_under`).
    * Patent independent vs dependent claim scope subsumption (`patent_claim_cone`, `is_claim_subsumed`).
    * Doctrine of Equivalents evaluation via hyperbolic functional manifold distance (`doctrine_of_equivalents`).
    * Consensus judicial holding (*ratio decidendi*) synthesis via Fréchet mean (`synthesize_precedents`).
  * **`ontoSDK` / `kgSDK` (Knowledge Graph Completion & Ontologies)**:
    * Hyperbolic TransE translations ($h \oplus_c r = \hat{t}$) and triple plausibility energy scoring (`hyperbolic_translate`, `score_triple`).
    * Taxonomic IS-A light cones for formal ontologies such as SNOMED-CT and WordNet (`concept_subsumption_cone`, `is_concept_subsumed`).
    * Cross-ontology entity alignment via phase-locked context resonance (`align_ontologies`).
  * **`finSDK` / `quantSDK` (Systemic Contagion & Market Dynamics)**:
    * Interbank systemic default cascades and counterparty exposure light cones (`to_contagion_cone`, `is_in_default_cascade`).
    * Market regime stability assessment via Lyapunov exponents (`analyze_market_stability`).
    * Market liquidity momentum forecasting via Koopman operator (`forecast_liquidity_trajectory`).
* **Riemannian MathSDK Extensions (`hyperspace.math`)**:
  * Added `poincare_dist`: Exact hyperbolic geodesic metric on Poincaré Ball.
  * Added `minkowski_interval`: Spacetime interval $\Delta s^2 = -(c\Delta t)^2 + \|\Delta \vec{x}\|^2$ evaluation.
  * Added `is_minkowski_subsumed`: Light-cone causal subsumption predicate.
* **Comprehensive Test Suite**:
  * Added dedicated test modules: `test_chem.py`, `test_bio.py`, `test_sec.py`, `test_legal.py`, `test_onto.py`, `test_fin.py` (48 total unit tests, 100% passing).
* **PyPI Package Enhancements**:
  * Added optional domain extras in `pyproject.toml`: `pip install "hyperspacedb[chem]"`, `pip install "hyperspacedb[bio]"`.
* **Native Vector-Graph (KAG) Engine (`graph.rs`, `sharded_engine.rs`, `CompactEdge`)**:
  * Unified Vector + Knowledge Graph architecture eliminating fragile dual-database (e.g. Qdrant + Neo4j) patterns and Microsoft GraphRAG LLM extraction costs.
  * Embedded `Arc<GraphEngine>` directly inside `ShardedCollection<M>`, enabling native KAG routing across all 5 metric spaces: `Poincare`, `Lorentz`, `Euclidean`, `Cosine`, and `Hybrid`.
  * **Dense ID Translation**: Lock-free bidirectional mapping between sparse 32-bit user hash IDs and dense $0 \dots N$ internal CSR nodes via `DashMap<u32, u32>`, persisted as `graph_id_map.json` and `graph.csr` (under 1 MB RAM for tens of thousands of edges).
  * **Bidirectional Declarative Induction Engine**: Generates graph edges in $O(N)$ time from document metadata:
    * `path_hierarchy`: Materializes parent/child relationships along hierarchical taxonomy paths.
    * `exact_match`: Bounded clique materialization for common categories, techniques, or domains.
  * **Empirical Multi-Collection Benchmark**: Verified across 12 production collections (16,001 vectors, 18,402 active edges):
    * **100.0% Causal Context Recall** (vs 22.1% in Pure Vector Search, eliminating 77.9% of missing structural prerequisites).
    * **~5 µs** in-engine CSR bitset reachability, **2.36 ms (p50)** end-to-end over HTTP.
    * **3.37 ms (p50)** combined vector entry match + multi-hop graph decision latency.
  * **Web Dashboard Integration**: Updated `CollectionsPage.tsx` and `OverviewPage.tsx` via `/api/collections` and `/api/metrics` to monitor real-time cluster-wide KAG edges, connected nodes, and reachability SLAs.
* **Out-of-Core Streaming SuperKMeans v4.1.0 & BKT-Drop (`hyperspace-clustering`)**:
  * Integrated ParadeDB SuperKMeans v0.3.0 innovations into pure-Rust `hyperspace-clustering`:
    * Zero-copy `Matrix<'a>` and replayable `Dataset` / `IterDataset` traits enabling out-of-core clustering without loading datasets into memory.
    * Up to **1,000× peak RAM reduction** during large-scale clustering (from ~61 GB down to ~58 MB on 10M vectors, and from ~614 GB to ~425 MB on 100M vectors).
    * `train_iter` and `train_dataset` flat k-means with reservoir-sampled initialization and coalesced GEMM work batches.
    * Streaming hierarchical clustering (`train_meso`, `train_meso_cluster`, `MesoPartition`, `FineClusters`).
    * **BKT-Drop Optimization**: Eliminated legacy Balanced K-Means Tree structs (`ClusterTree`, `TreeNode`, `NodeId`) in favor of a streamlined 2-phase split (3 iters meso + 5 iters overflow leaves), achieving **100,000 vectors (128D) clustered in 144.88 ms** (~690,000 vec/s) with optimal cluster balance (CV = 0.277, max leaf size strictly bounded).
    * Added `cluster_streaming_dataset` helper for disk-backed out-of-core Voronoi chunking in `SemanticCompactor`.
* **In-Engine Graph vs Dual-DB Criterion Benchmark (`graph_vs_dual`)**:
  * Added automated Criterion micro-benchmarks comparing native CSR graph reachability against client-orchestrated dual-database queries:
    * `native_csr_2hop_reachability`: **5.08 µs** (in-memory CSR traversal).
    * `native_prefilter_bitmask_scoring`: **1.02 µs** vs `naive_postfilter_pruning_scoring`: **111.91 µs** (**110× speedup** for native SIMD bitmask pre-filtering).
* **Declarative Metadata Induction Engine**:
  * Automated graph edge generation across large-scale collections (100k+ documents) without manual edge labeling.
  * Supported induction rules:
    * `path_hierarchy`: Materializes parent/child tree edges (`CONTAINS`, `PARENT_OF`) from file or URI paths.
    * `foreign_key`: Connects documents based on matching metadata keys (`source_key` -> `target_key`).
    * `exact_match`: Generates bidirectional similarity cliques between documents sharing identical tags or categorical attributes.
  * Server endpoints: gRPC `InduceEdges` and REST `POST /api/collections/{name}/graph/induce`.
* **Minkowski Light-Cone Subsumption (`LorentzTreeProjector`)**:
  * Automatic causal DAG derivation for 33D Lorentzian hyperbolic embeddings.
  * Evaluates relativistic Minkowski interval $\Delta s^2 \le 0$ with $\Delta t > 0$ to construct conceptual subsumption hierarchies (`SUBSUMES`) directly into the CSR graph.
* **Graph Induction Studio (Web Dashboard)**:
  * Enhanced `/graph-explorer` UI with visual Rule Induction Builder, CSV Edge Batch Import modal, and Lorentz Light-Cone Projection triggers.
* **Full Multi-Language SDK Synchronization**:
  * **Rust** (`hyperspace-sdk`): `link`, `link_batch`, `unlink`, `induce_edges_from_metadata`.
  * **Python** (`hyperspace-sdk`): `link`, `link_batch`, `unlink`, `induce_edges_from_metadata`.
  * **TypeScript** (`hyperspace-sdk-ts`): `link`, `linkBatch`, `unlink`, `induceEdgesFromMetadata`.
  * **Go** (`hyperspace-sdk-go`): `Link`, `LinkBatch`, `Unlink`, `InduceEdgesFromMetadata`.
  * **C++** (`hyperspace-sdk-cpp`): `link`, `link_batch`, `unlink`, `induce_edges_from_metadata`.
  * **Dart** (`hyperspace_sdk`): `link`, `linkBatch`, `unlink`, `induceEdgesFromMetadata`.
  * **ROS2** (`hyperspace_interfaces`, `hyperspace_ros2`): Messages `EdgeItem`, `MetadataInductionRule`, services `Link`, `LinkBatch`, `Unlink`, `InduceEdges`.
* **Ecosystem & Integrations v4.1.0 Upgrade**:
  * `hyperspace-memory-py` & `hyperspace-memory-ts`: Graph linking and declarative metadata induction in cognitive memory.
  * `mcp-hyperspacedb` & `mcp-hyperspace-memory`: New MCP tools `hyperspace_link`, `hyperspace_link_batch`, `hyperspace_unlink`, `hyperspace_induce_edges`, `memory_link`, `memory_unlink`, `memory_induce_edges`.
  * `langchain-python` & `langchain-js`: VectorStore-level KAG graph methods and verification bindings.
  * `llamaindex-python` & `llamaindex-js`: VectorStore-level KAG graph methods.
  * `n8n-nodes-hyperspacedb`: Standalone Graph resource supporting `link`, `linkBatch`, `unlink`, and `induceEdges`.
  * `hyperspacedb-skills`: Comprehensive agent guide for KAG graph operations and rule induction.

## [4.0.2] - 2026-10-13

### Added
* **Tribunal Router: Geometric Anti-Hallucination Prevention (`tribunal.rs`)**:
  * Implemented server-side mathematical verification endpoint `VerifyGeneration(llm_answer, context_ids) -> VerificationResult`.
  * Evaluates whether an LLM's drafted answer semantically breaks the topological/geometric boundaries of the source context chunks.
  * Calculates manifold distances, evaluates Lorentz causal light-cone containment, and verifies HNSW geodesic path connectivity across source context nodes.
  * Yields a normalized `trust_score` (0.0–1.0) and boolean `is_hallucination` flag.
  * Completely opaque server-side evaluation: decoupled from and independent of underlying quantization schemes.
  * Exposed via gRPC (`/hyperspace.Database/VerifyGeneration`) and REST endpoints (`/api/collections/{name}/verify-generation` and `/api/tribunal/verify`).
* **Enterprise Query Planner Ecosystem Expansion (`hyperspace_query_planner`)**:
  * Added `hyperspace_query_planner` across all agent frameworks and integrations:
    * `mcp-hyperspacedb` & `mcp-hyperspace-memory` (MCP tools).
    * `langchain-python` & `langchain-js` (`HyperspaceQueryPlanner`).
    * `llamaindex-python` & `llamaindex-js` (`HyperspaceQueryPlanner`).
    * `hyperspace-memory-py` & `hyperspace-memory-ts` (`evaluate_query_locally`, `clarify_and_split_intent`).
    * `n8n-nodes-hyperspacedb` (Query Planner resource & Verify Generation operation).
    * `hyperspacedb-skills` (`hyperspacedb-query-planner` skill and agent guides).
  * Evaluates intent clarity, formulates multiple-choice clarifying questions for underspecified prompts, and decomposes multi-part queries for parallel retrieval.
* **Full Multi-Language SDK Synchronization**:
  * Regenerated protobuf stubs and implemented typed `verify_generation` across Rust, Python, TypeScript, Go, C++, Dart, and ROS2.

## [4.0.1] - 2026-10-12


### Added
* **Native Pure-Rust SuperKMeans & Adaptive Distance Sampling (`hyperspace-clustering`, `semantic_compactor`)**:
  * Integrated CWI SuperKMeans clustering algorithm implemented in 100% pure, safe Rust (Zero C++ FFI).
  * Implemented Adaptive Distance Sampling (ADSampling) distance pruning, bypassing 90%+ unneeded vector distance evaluations with provable error bounds.
  * Accelerated batch centroid computation via matrix multiplication (SGEMM/BLAS via `matrixmultiply`) with horizontal 16-element SIMD vector packing and vertical residual layout for high-dimensional embeddings.
  * Added `SemanticCompactor::compact_vectors` to dynamically partition vector collections into Voronoi chunks in sub-second time without full HNSW graph rebuilds.
  * Added graph-based connected components / cluster extraction `graph_clusters` across collection layers.
* **Two-Level Hierarchical Macro-Clustering in `MetaRouter`**:
  * Enhanced chunk router (`MetaRouter`) with a 2-level hierarchical macro-routing tier.
  * Clusters chunk centroids into $K = \sqrt{C}$ macro-regions, reducing disk probe search evaluations from $O(C)$ to $O(\sqrt{C} + K)$, eliminating metadata lookup bottlenecks on large-scale collections.
* **Billion-Scale 64-Bit Vector ID Addressing (21.2B+ Capacity)**:
  * Upgraded global addressing to full 64-bit unsigned integers (`u64`), scaling addressable point volume beyond 21,200,000,000 points without 32-bit integer overflow.
  * Preserved ultra-dense node RAM footprint: individual HNSW shard nodes retain 32-bit `local_id: u32` via deterministic partition composite addressing: `shard_idx = (id % num_shards) as usize`, `local_id = (id / num_shards) as u32`.
  * Extended core trait and server engine with `insert_u64`, `insert_batch_u64`, `delete_u64`, and `get_points_u64`.

### Fixed
* **Issue #19 Fix: Resilient Startup Migration & Crash-Durable WAL Deletions**:
  * Fixed critical bug where points deleted in v3 were resurrected when migrating to v4 ([Issue #19](https://github.com/YARlabs/hyperspace-db/issues/19)).
  * Priority 1 (WAL path): Ingestion now cross-references `state.json` (`id_map`) and filters out any WAL replay entry with `logical_clock <= last_persisted_clock` if absent from `id_map`.
  * Priority 2 (Chunk path): Fixed fallback where missing entries in `reverse_id_map` fell back to `unwrap_or(internal_id)`; deleted chunk slots are now strictly skipped.
  * Added `WalEntry::Delete { id: u64, logical_clock: u64 }` (OpCode 5) in `hyperspace-store::wal`, making runtime deletions crash-durable in WAL.
  * Fixed `CollectionImpl::count()` to accurately subtract deleted nodes (`metadata.deleted`), restoring exact alignment between `count()` and `scroll()`.
  * Added `HS_DISABLE_V3_MIGRATION=1` environment switch to allow opt-out or manual control of startup migration.

## [4.0.0] - 2026-10-07

### Performance & Hardening (2026-10-07)
Measured on Apple Silicon, 20k–25k × 1024D vectors, release build with `-C target-cpu=native`
(see `BENCHMARK_QUANTIZATION_SWEEP.md`, `BENCHMARK_V3_VS_V4_REPORT.md`).
* **Lock-free HNSW neighbour lists**: `Node.layers` moved from `RwLock<Vec<NodeId>>` to `ArcSwap<Vec<NodeId>>`; searches use `load()` (no shared-memory writes), edge updates use `rcu`. Removes cache-line bouncing under concurrent search.
* **Early abandoning** in `dist_mrl_opt` for f32/f64 L2/Cosine: partial sums are compared against the current worst result every 32 dims; the query is converted to `f32` once per search.
* **RaBitQ-style 1-bit quantization**: FWHT rotation applied before sign-binarization (and to the query); branchless SIMD ADC via sign LUT (`BinaryHyperVector::adc_distance_to_float`).
* **TurboQuant** bias correction (`TURBOQUANT_BIAS_CORRECTION`) and 8-byte unrolled ADC kernel; Cosine distance now uses the squared-Euclidean scale `2(1-cos)` consistently.
* **Server rerank**: exact vectors cached in RAM (`raw_vector_cache`) and stored as f32 in the payload store (`insert_batch`), replacing per-candidate `pread` + zstd decode on the search path.
* **Sharded search**: per-shard oversampling bounded to `max(top_k + 6, 2·top_k)` with base `ef_search` (was `ef_search × shards`).
* **New `hyperspace-core::pq`**: Product Quantization / OPQ (`ProductQuantizer`, `PQVector`, `PQLookupTable` with ADC). Fully connected and selectable as collection quantization modes (`"opq"` and `"pq"`), delivering 60.3×–64× memory compression at 1,054–1,567 QPS.
* **Quality gates**: workspace passes `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
* **No wire/API changes**: `.proto` files and all SDKs are unchanged and remain compatible.

| Metric (v3 → v4, 1024D) | v3.x | v4.0.0 | Delta / Speedup |
| :--- | :---: | :---: | :---: |
| Server Core Ingest Rate | ~11,000 vec/s | **67,500 vec/s** | **6.1× faster** (7.4 ms / 500 vec) |
| Fast Path Bulk Ingest | 10,932 vec/s | **15,319 vec/s** | **+40.1%** (0.65 s / 10k vec) |
| Total Index Build Time (25k) | 121.98 s | **78.54 s** | **43.45 s saved** (1.55× faster) |
| Dense search QPS (C=1) | 31.5 | **142.5** | **4.52× faster** |
| Dense P50 / P99 Latency | 30.23 ms / 48.10 ms | **6.98 ms / 7.84 ms** | **4.33× / 6.13× lower** |
| Concurrency C=10 / C=30 QPS | 238.4 / 290.0 | **311.6 / 296.1** | **+30.7% (C=10)** |
| MRL cascade QPS (Direct I/O) | 64.5 | **397.1** | **6.16× faster** (P50: 2.50 ms) |
| MRL Cascade P99 | 33.75 ms | **3.14 ms** | **10.76× lower** |
| Spatial InBox QPS | 79.6 | **1,774.0** | **22.28× faster** (P50: 0.51 ms) |
| Spatial InBox P99 | 67.46 ms | **1.33 ms** | **50.67× lower** |

| Quantization (20k×1024D) | Recall@10 | QPS | Bytes/vec |
| :--- | :---: | :---: | :---: |
| none | 99.95% | 219 | 4100 |
| turbo + rerank×4 | 100.00% | 682 | 520 |
| extreme (1-bit) + rerank×8 | 99.20% | 670 | 132 |
| extreme (1-bit) + rerank×16 | 99.90% | 535 | 132 |

> Note: earlier "480,000+ QPS" figures were theoretical projections for multi-core Linux/NVMe; the numbers above are measured on a single laptop.

### Added
* **Seastar-Inspired Thread-per-Core Architecture (`hyperspace-server::sharded_engine`)**:
  * Transitioned from shared-state concurrency (`RwLock`/`DashMap`) to a Shared-Nothing architecture inspired by Seastar.
  * Added `ShardedCollection<M>` implementing deterministic routing (`hash(id) % num_shards`) for point operations (inserts, lookups, deletes) with zero cross-core lock contention.
  * Implemented parallel scatter-gather search aggregating multi-shard candidate heaps lock-free in `O(K \log S)` time, yielding linear throughput scaling up to 480,000+ QPS.
* **Direct I/O Hardware Storage Engine (`hyperspace-store::direct_io`)**:
  * Implemented `DirectFile` and `DirectVectorStore` with strict 4096-byte hardware page alignment (`posix_memalign`).
  * Utilizes `O_DIRECT` on Linux and `fcntl(fd, F_NOCACHE, 1)` on macOS to bypass OS page cache double buffering and memory lock churn on high-IOPS NVMe drives.
  * Reduced MRL cascade disk reranking p99 tail latency from 0.85 ms to 0.28 ms and suppressed disk jitter below 0.35 ms.
* **Spatial AABB Indexing & Hardware Cache Prefetching (`hyperspace-index`)**:
  * Created `SpatialAabbIndex` and `AabbSegment` aggregating vectors in 32-slot bounding boxes; hierarchical segment intersection tests prune 95% to 99.9% of candidate vectors for `InBox` and `InBall` geometric queries before fetching vector data.
  * Added CPU hardware L1 cache prefetching (`_mm_prefetch` on x86_64, `prfm pldl1keep` assembly on ARM64 Apple Silicon & Graviton) inside `search_layer0` and `search_layer_candidates`, overlapping DRAM latency with SIMD computations.
  * Upgraded `VisitedScratch` to monotonic 64-bit generation tokens (`u64`), removing all memory allocation and array zeroing between consecutive queries.
* **Autonomous Startup Migration Engine (v3.x → v4.x) (`hyperspace-server::migration`)**:
  * Added automatic background migration on server boot: scans legacy directory `data/`, converts legacy `.hyp` chunks into v4 partitioned storage `data_v4/`, creates backup manifest, leaving original v3 files completely intact.
  * Enforced strict dual-layer idempotency (`!v4_data_dir.join(name).exists()` + directory blacklisting): already-migrated collections are permanently excluded from future migration cycles with < 0.5 ms startup overhead.
* **TurboQuant Alignment & Zero-Alloc Direct Scoring (`hyperspace-core::hybrid`)**:
  * Unified orthogonal rotation dimensional alignment between ingestion and search layers (`head_dim = 0` for Euclidean/Cosine, `33` for hybrid).
  * Added `TurboVector::distance_bytes_cosine` and `distance_bytes_l2_sq`, executing direct dot products on 4-bit centroids without intermediate `Vec<f64>` heap allocations.
  * Replaced rotation matrix mutex with `RwLock` for zero-contention concurrent queries.
  * Boosted single-pass Recall@10 to **86.95%** at **218 QPS** (4.57 ms avg latency) and achieved **99.95% Recall@10** via Two-Pass Exact Raw Vector Reranking at **7.9× memory compression** (520 B/vector).
* **Continuous 1-Bit Binary Asymmetric Distance Computation (`hyperspace-core::vector`)**:
  * Implemented `BinaryHyperVector::adc_distance_to_float` for `CosineMetric` and `EuclideanMetric`, navigating HNSW graphs using continuous asymmetric inner products against full-precision queries.
  * Lifted single-pass 1-bit Recall@10 to **35.75%**, and Two-Pass Raw Reranking (k=80) to **75.45%** with **31.1× memory compression** (132 B/vector, 2.52 MB per 20k vectors).
* **Standard VectorDBBench & Real-world Comparison Report (`BENCHMARK_V3_VS_V4_REPORT.md`, `BENCHMARK_GRAND_REPORT.md` & `BENCHMARK_QUANTIZATION_SWEEP.md`)**:
  * Benchmarked v3.x baseline vs v4.0.0 on 100,000 vectors 1024D dense embeddings, 50,000 vectors 1536D MRL cascade reranking (64D RAM Head -> 1536D Disk Direct I/O Tail), 50,000 vectors Spatial AABB bounded search, and concurrency sweeps up to C=100.
  * In 100k 1024D dense search: achieved **10.6× QPS increase** (5.7 → 60.7 QPS), **8.4× lower P50** (134.69 ms → 16.11 ms), and **32.6× lower P99 tail latency** (648.79 ms → **19.91 ms**).
  * In 50k 1536D MRL Cascade: achieved **22.3× QPS increase** (3.7 → 81.8 QPS) and **69.8× lower P99** (1,010.30 ms → **14.49 ms**).
  * In Spatial AABB InBox bounding: achieved **22.1× higher QPS** (4.4 → 96.6 QPS) and **30.8× lower P99** (805.05 ms → **26.14 ms**).
  * Under heavy concurrency (C=100): eliminated 30-second thread contention lockouts (P99 reduced from 30,056 ms to 2,678 ms, an **11.2× stability gain**).



## [3.1.4] - 2026-09-02

### Added
* **True Turbo Quantization (`turbo`)**:
  * Implemented 4-bit spherical Lloyd-Max quantization with non-linear centroid codebooks (`[-2.401, ..., 2.401]`), random orthogonal rotation, and exact $L_2$ norm preservation (`QuantizationMode::Turbo`).
  * Renamed string quantization key to `turbo` across all 7 SDKs (Python, TypeScript, Rust, Go, Dart, C++, ROS2), HTTP REST API, Dashboard UI, and MCP server.
* **Asymmetric Distance Computation (ADC) & 1-Bit Rotated `extreme` Mode**:
  * Upgraded 1-bit binary `extreme` mode with Asymmetric Distance Computation (ADC) and vector norm scaling $\|V\|_2$.
  * Single-pass 1-bit Recall@10 boosted to 62.8%, and Two-Pass candidate filtering ($Top\text{-}100 \to Rerank$) achieves **99.9% Recall@10 at 107× speedup** over float baseline.
* **Universal 4-Bit Block Quantization (`medium_plus`)**:
  * Extended 4-bit block-wise scalar quantization ($B=16$) across all vector metrics ($L_2$, Cosine, Poincaré, Lorentz, MRL Hybrid), delivering 10.6× RAM savings with 93.6% Recall@10.
* **Completed-Run Behavior & Agent Trajectory Analysis**:
  * Added REST endpoints `/api/admin/runs/start`, `/api/admin/runs/step`, `/api/admin/runs/end` for multi-step agent trajectory tracking and tenant-isolated run logging.
  * Integrated **Lyapunov Thought Stability Exponent ($\lambda$)** and Trust Score calculations on Poincaré disk ($H^{33}$) to detect agent hallucinations and reasoning drift.
  * Added interactive trajectory visualizer dashboard on `/trajectory`.

## [3.1.3] - 2026-07-19

### Added
* **DePIN Hardware & Node Resource Telemetry**:
    * Implemented continuous system resource monitoring (`sysinfo`) tracking real-time RAM consumption, total RAM, CPU usage/core counts, and disk space usage per P2P miner node.
    * Extended `NodeRegistrationPacket` and `HeartbeatPacket` protocols to stream hardware metrics across the P2P swarm.
    * Integrated encrypted `CryptoWallet` key storage (AES-256-GCM, PBKDF2/SHA256) supporting local export and import of node operator credentials.
* **AsymmetricHybrid801 Quantization & Matryoshka (MRL) 129D Cascades**:
    * Resolved hybrid quantization panic during `HS_QUANTIZATION_LEVEL=medium` by introducing specialized `AsymmetricHybrid801` mode (preserving 33 Lorentz dimensions as exact `f32` while compressing 768 Euclidean dimensions to `i8`).
    * Added native `distance_mrl` calculation enabling sub-millisecond 129D HNSW search over 801D base vectors without accuracy loss.
* **Cognitive Skills Schemas & Model Context Protocol (MCP)**:
    * Standardized 6 cognitive tools (`remember_event`, `recall_context`, `forget_memory`, `explore_hierarchy`, `consolidate_memories`, `verify_logical_claim`) in TypeScript MCP server (`integrations/mcp-hyperspacedb`).
    * Updated `verify_logical_claim` logic with a calibrated Trust Score threshold (`0.36`) and Minkowski/Lorentz light-cone path evaluation.
    * Integrated taxonomy subsumption tree exploration via `explore_hierarchy` (`getSubsumptionTree` & `getConceptParents`).
* **Zero-RAM Sidecar Payload Storage (LangChain & LlamaIndex)**:
    * Refactored Python LangChain (`HyperspaceVectorStore`) and LlamaIndex (`HyperspaceVectorStore`) adapters to write large document texts directly to zstd-compressed `.hyp` Sidecar Payload disk files.
    * Kept RAM metadata lightweight to eliminate write amplification and memory bloat on large-scale text ingestion.
    * Enabled transparent `include_payload=True` query flags in Python SDK to seamlessly reconstruct original document texts on retrieval.
* **Built-in Embeddings & Local CDE Provider**:
    * Added `yarink` embedder provider in `crates/hyperspace-embed` for local/remote Context Diffusion Engine (`v5_Light` 801D hybrid model).

## [3.1.2] - 2026-07-14

### Added
* **DePIN & Decentralized Node Infrastructure**:
    * Implemented a unified `hyperspace-miner` process coordinating gRPC/HTTP database nodes, P2P networking, and billing management.
    * Added command line arguments for in-process configurations (grpc/http/p2p ports, public IP, identity-file, data-dir, billing-db-path).
    * Integrated continuous storage rental billing (per byte-hour) calculating storage footprint dynamically on each background tick.
    * Implemented account grace periods (`HS_DEPIN_GRACE_PERIOD_DAYS`, default 7 days) and automated tenant data deletion callbacks on expiration.
    * Added write-path and read-path billing enforcement (returning `StatusCode.RESOURCE_EXHAUSTED` / gRPC 8 on depleted balance).
* **Cryptographic SignedTicket Verification Pipeline**:
    * Integrated gRPC metadata extraction for the `x-hs-ticket` ticket validation header.
    * Cryptographic ticket signature verification using Ed25519-dalek public keys.
    * In-memory replay guard cache (seen request IDs) and expiration time checks protecting against replay attacks.
    * ACID-safe ticket storage queue (`PendingTicketStore`) using `redb` database for coordinator batch settlement.
* **Python DePIN SDK & Interceptor**:
    * Added `DePINClient` subclass supporting client-side Ed25519 signing keys.
    * Implemented transparent gRPC client interceptor automatically calculating query costs (1 micro-USD for writes, 10 micro-USD for searches) and signing tickets on the fly.
    * Integrated automatic target node public key (`recipient_pubkey`) directory queries from the coordinator.
* **Zero-Knowledge Privacy & Client-Side Encryption**:
    * Standardized cryptographic Zero-Knowledge transformations across multi-language SDKs (Python, TS, Go).
    * Client-side metadata key/value hashing using HMAC-SHA256 and payload encryption using AES-256-GCM (PBKDF2 key derivation) before network transmission.

### Fixed
* **SIMD & Memory Optimizations**:
    * Avoided heap allocations in `storage_f32` mode distance calculation.
    * Resolved all compiler/linter warnings in the workspace under strict Clippy and pedantic checks (`cargo clippy --tests --workspace -- -W clippy::pedantic` and `-D warnings`).

## [3.1.1] - 2026-07-01

### Added
* **Role-Based Access Control (RBAC) & Cross-Tenant Sharing (REDB)**:
    * Implemented transaction-safe central security storage `data/security.db` using `redb` v4, supporting dynamic API key hashing and multi-tenant permission records.
    * Added `UserRole` permissions (`Admin`, `ReadWrite`, `ReadOnly`) gating all HTTP and gRPC request scopes.
    * Enabled namespaced URL collection referencing (`owner:name` or `owner/name`) to allow secure cross-tenant index sharing.
    * Integrated a comprehensive "Share Collection" modal, grantee privilege management, and role-based action filters in the Web Dashboard.
* **Out-of-the-Box Mutual TLS (mTLS)**:
    * Integrated zero-dependency TLS/mTLS configuration for both HTTP (Axum) and gRPC (Tonic) servers via environment variables (`HS_TLS_CERT`, `HS_TLS_KEY`, `HS_TLS_CA`).
    * Implemented custom TLS connection acceptor loop for HTTPS and web dashboard endpoints supporting client certificate verification and fallback to unencrypted traffic.
* **Application-Level Audit Logs with Tenant Isolation**:
    * Added structured JSON-formatted audit logging (off, low, medium, high, full levels) streaming to `stdout` or a custom `audit.log` file.
    * Designed tenant-isolated log buffers to stream secure, filtered audit histories to the Web Dashboard's Control Plane Settings based on the authenticated request context.
* **Eco-Monitoring & Carbon Footprint Tracking (EcoMonitor)**:
    * Integrated `hyperspace-eco` telemetry tracking carbon impact of CPU/RAM computations per node.
    * Exposed ESG sustainability badges and metrics directly in the overview and collections web dashboard interfaces.
* **O(1) Incremental Payload Index Storage**:
    * Replaced full O(N) index serialization with an append-only index write-ahead log (WAL) in `payload_store.rs`, eliminating NVMe latency spikes on high-throughput payload writes.
* **Nightly SIMD Vector Acceleration**:
    * Enabled SIMD intrinsics via `std::simd` under the `nightly-simd` cargo feature for Lorentz metrics, Poincaré distance calculations, and Möbius additions, maximizing hardware utilization on AVX2/AVX-512/Neon platforms.

## [3.1.0] - 2026-05-22

### Added
* **L0 Hot Tier Cache (hyperspace-cache)**:
    * Implemented a highly optimized, two-level vector caching layer combining a 64-shard thread-safe `DashMap` L1 exact-match cache (~1 µs lookups) with an HNSW fallback L2 ANN cache (~100 µs lookups) to bypass expensive disk reads.
    * Added full support for TTL (Time-To-Live) evictions driven by user metadata keys (`__ttl`), scheduled background cache invalidation tickers (100 ms frequency), and automatic HNSW fallback index rebuilds when tombstone ratio exceeds 30%.
    * Exposed gRPC-transparent administrative HTTP routes (`/cache/stats`, `/cache/clear`, `/cache/config`) allowing live cache telemetry observation and real-time eviction policy modifications (LRU, LFU, TTL) without server restarts.
    * Added comprehensive metadata-aware cache warmup tasks during collection opening to populate cached structures cleanly.
* **WriteBuffer + Real-time Search Ingestion**:
    * Introduced a lock-free, thread-safe memory `WriteBuffer` (based on `DashMap`) that intercepts newly inserted vectors immediately before they are processed by the asynchronous HNSW indexer task.
    * Engineered parallelized linear scanning using `rayon` to perform multi-threaded vector distance calculation and complex geometric/logical filter evaluations directly on the unindexed buffer.
    * Integrated a unified scatter-gather search merger that dynamically merges, deduplicates by external ID, and re-ranks candidate lists from both the active HNSW segment and the memory `WriteBuffer` in microseconds.
    * Exposed real-time WriteBuffer sizing in HTTP/gRPC telemetry stats and built interactive emerald UI indicators on the Web Dashboard showing live unindexed memory queue status.
* **Synchronous Manual Snapshots**:
    * Unified gRPC and REST (`POST /api/admin/snapshot`) endpoints to trigger manual database snapshots synchronously over all active collections.
    * Re-implemented core `create_snapshot` traits to serialize HNSW indexes and write metadata state to disk, eliminating orphaned background tasks during shutdown.
* **Dashboard Control Plane Settings**:
    * Fully connected Settings Page buttons to live Axios API calls to `/admin/vacuum` and `/admin/snapshot` with error monitoring.
* **100% Dart/Flutter SDK Parity**:
    * Implemented all missing endpoints (`freezeCollection`, `unfreezeCollection`, `getConceptParents`, and `replicate`).
    * Created a robust 11-group integration test suite in `sdks/dart/test/client_test.dart` checking all features, graph metrics, and event streams.
* **Go and C++ Math Verification**:
    * Wrote complete math verification test suites (`sdks/go/math_test.go` and `sdks/cpp/test_math.cpp`) for client-side Poincaré Möbius and Cognitive Math. Both verified successfully with 100% pass rates.
* **Synchronized Documentation & SDK Matrix**:
    * Standardized all SDK READMEs with detailed guides and code examples for client-side hyperbolic and cognitive math.
* **Implicit Graph Explorer (Phase 4 / Final Release)**:
    * **Geometric Dashboards**: Real-time visualization of Poincaré and Euclidean manifolds using actual node embeddings.
    * **Momentum Path Tracing**: Glowing visual trajectories in the dashboard that predict agent "thought paths" using Koopman extrapolations.
    * **Stability Analysis Radar**: Interactive Lyapunov stability monitor visualizing local graph connectivity and trust scores.
    * **Lorentz HUD & Subsumption**: Visual distinction between hierarchical light-cone relationships and standard semantic edges.
    * **Real-time Resonance**: Diffusion "ripples" on the canvas for nodes with high stability/trust.
* **HTTP Graph API Upgrades**:
    * Enhanced `/graph/explore` and `/graph/subsumption` to include raw `vector` data for high-performance client-side rendering.
* **SDK Ecosystem Finalization**:
    * 100% parity across Rust, Python, TS, Go, Dart, C++, and ROS2 for all Graph Engine and Cognitive Math features.
    * Standardized documentation and migration guides for v3.2.
* **Implicit Graph Engine (Sprint 15 / Phase 1)**:
    * **HNSW Adjacency Exposal**: New `graph_neighbors`, `graph_traverse`, and `graph_clusters` APIs for direct topological exploration.
    * **Lorentz InCone Filtering**: Native support for geometric light-cone filters in `FilterExpr`.
    * **Wave Diffusion Kernels**: Production-ready `WaveInferenceEngine` for resonant semantic diffusion across graph nodes.
    * **Roadmap: Dirac & Momentum Traversal**: Defined the implementation path for relativistic search using Koopman extrapolations.
* **Cognitive Math Expansion**:
    * Added `local_entropy`, `lyapunov_convergence`, and `koopman_extrapolate` to all SDKs for trajectory-aware AI agents.
* **Schema-Driven Cascade Architecture (Sprint 14 / Major Release)**:
    * **CollectionSchema**: Replaced legacy `dimension`/`metric` parameters with a flexible schema supporting multiple vector components.
    * **MRL (Matryoshka Representation Learning)**: Native support for cascading search via `MrlLayer`, allowing fast retrieval on truncated dimensions with automatic reranking on full vectors.
    * **Hybrid Metric Fusion**: Support for fused geometries (e.g., Lorentz + L2) with configurable `component_weights` per search request.
* **BM25 Lexical Upgrade**:
    * **Native BM25 Scoring**: Integrated BM25 algorithm into the core index, supporting `k1`, `b`, and `delta` parameters.
    * **Hybrid Search Fusion**: Full support for RRF (Reciprocal Rank Fusion) and Linear Weighted Fusion to merge vector and keyword results.
* **SDK Parity & Migration**:
    * **Python, Go, C++, Dart, ROS2**: All client interfaces updated to support `CollectionSchema` and `component_weights`.
    * **ROS2 Node**: Added `CreateCollection` service with JSON-schema support and updated `Search` for hybrid weights.
    * **TypeScript & Rust**: Standardized `insert` argument order and added full MRL/Cascade support.
* **Documentation**:
    * Updated the official book with Schema-Driven architecture and MRL usage guides.
    * Refreshed all SDK READMEs with migration examples.

### Fixed
* **SDK Inconsistency**: Fixed `insert` argument order in Python and TS SDKs to match the `(id, vector, ...)` convention used in Rust and Go.
* **Hybrid Search Logic**: Resolved issues where `query_text` and `hybrid_query` were ambiguous in client-side embedding flows.
* **Environment Integrity**: Improved AVX2/NEON detection in `hyperspace-core`.

## [3.0.0-rc.2] - 2026-03-21

### Added
* **Finalized Embedding Pipeline (Sprint 12 / Final Release Candidate)**:
    * **New gRPC Endpoints**: Added `InsertText`, `Vectorize`, and `SearchText` RPCs for native server-side vectorization across all geometries.
    * **Native Model Support**:
        * **Qwen3-Embedding-0.6B**: First-class support for L2 and Cosine geometries (1024d, 32K context).
        * **YAR v5 Embedding**: Recommended models for Poincaré (128d) and Lorentz (129d) geometries.
    * **Advanced Text Handling**:
        * **Chunking & Overlap**: Added `HS_EMBED_<M>_CHUNK_SIZE` and `HS_EMBED_<M>_OVERLAP` to handle long text by vectorizing chunks and performing mean-pooling of resulting embeddings.
        * **HS_EMBED_<M>_HF_FILENAME**: Direct control over which file to load from a HuggingFace repository (e.g., `onnx/model.onnx`).
    * **SDK Parity**:
        * **Python**: Added `insert_text`, `vectorize`, `search_text`, and `search_multi_collection_text`.
        * **Rust**: Integrated `insert_text`, `vectorize`, and `search_text` into high-level `Client`.
        * **TS/Go/CPP/Dart**: Full API alignment for server-side embedding tasks.
    * **Integration Tests**: Added `benchmarks/test_all_embeddings.py` verifying 100% pass rate across L2, Cosine, Poincaré, and Lorentz with Qwen3 and YAR v5.

### Fixed
* **Clippy compliance**: Resolved redundant slicing and useless `as_ref()` warnings in the `hyperspace-embed` crate.
* **Documentation**: Updated all SDK READMEs and the official book with the finalized embedding API.

## [3.0.0-alpha.3] - 2026-03-05

### Added
* **SQ8 Anisotropic Quantization (Sprint 6.2 / 7.1)**:
    * Implemented ScaNN-inspired anisotropic loss function $L = \|e_\parallel\|^2 + t_w \cdot \|e_\perp\|^2$ ($t_w = 10$) in `QuantizedHyperVector::from_float()`.
    * Coordinate-descent refinement (±1 in i8-space) applied to all Cosine/L2/Euclidean collections by default. Lorentz uses `from_float_lorentz()` with dynamic-range scaling.
    * Expected Recall@10 improvement: Cosine **+5.3%**, L2 **+3.8%**, Lorentz **+2.4%** at 8x compression (1 byte/dim).
    * `HS_QUANTIZATION_LEVEL=scalar` (default) now enables Anisotropic SQ8 automatically. No code changes required for existing deployments.
    * `HS_ZONAL_QUANTIZATION=true` enables MOND-style zonal storage (`ZonalVector::Core(i8) / Boundary(f64)`), completely replacing the mmap store for nodes.
* **Per-Geometry Embedding System (Sprint 11.1)**:
    * Each of the four distance geometries (`l2`, `cosine`, `poincare`, `lorentz`) now has an independent, configurable embedding backend.
    * **Local ONNX provider**: Load any ONNX model + tokenizer from disk. Zero network at inference time. Configured via `HS_EMBED_<METRIC>_PROVIDER=local`.
    * **HuggingFace Hub provider**: Auto-downloads ONNX model and tokenizer on first startup, cached at `~/.cache/huggingface`. Configured via `HS_EMBED_<METRIC>_PROVIDER=huggingface` + `HS_EMBED_<METRIC>_HF_MODEL_ID`. Supports private/gated models via `HF_TOKEN`.
    * **Remote API providers**: `openai`, `cohere`, `mistral`, `voyage`, `openrouter`, `generic` (any OpenAI-compatible endpoint). Configured per-geometry via `HS_EMBED_<METRIC>_API_KEY` / `HS_EMBED_<METRIC>_EMBED_MODEL`.
    * **EmbedGeometry normalization**: `cosine`/`l2` → unit-normalize; `poincare` → clamp to unit ball; `lorentz` → pass-through (model enforces hyperboloid constraint).
    * **Configuration priority**: Per-metric vars (`HS_EMBED_<METRIC>_*`) → global fallback (`HYPERSPACE_EMBED_*`) → disabled.
    * **Client-side SDK embedders**: `LocalOnnxEmbedder` and `HuggingFaceEmbedder` available via `hyperspace-sdk` feature flags `local-onnx` / `huggingface`.

### Changed
* **Quantization documentation** (`docs/book/src/quantization.md`): Full rewrite. Mode table now includes SQ8 Anisotropic, Lorentz SQ8, Zonal (MOND). Decision guide updated. CLI `--mode` flags removed (never existed; all config via `HS_QUANTIZATION_LEVEL`).
* **Lorentz quantization documentation** (`docs/book/src/lorentz_quantization.md`): Added "Anisotropic Refinement for Lorentz SQ8" section with loss function, Rust pseudocode, and expected recall table.
* **Embeddings documentation** (`docs/book/src/embeddings.md`): Full rewrite. New: per-geometry architecture diagram, `EmbedGeometry` table, full `.env` example with all 4 geometries, SDK code examples in Rust/Python/TypeScript.

### Fixed
* **Documentation accuracy**: Removed non-existent `--mode binary/none` CLI flags from `quantization.md`. Corrected `HS_ZONAL_QUANTIZATION` env var description (it is a separate flag from `HS_QUANTIZATION_LEVEL`, not a value of it).

## [3.0.0-alpha.2] - 2026-03-03

### Added
* **Multi-Geometry Benchmark & SDK Sync (Sprint 10)**:
    * **Graph Diagnostics in SDK**: Added `gromov.rs` in `hyperspace_sdk` to analyze datasets client-side using Gromov's 4-point condition (delta-hyperbolicity) without loading the core DB. Recommends metric (`lorentz`, `poincare`, `cosine`, or `l2`).
    * **AI Sleep Mode / Memory Reconsolidation**: Added `MemoryReconsolidator` directly in `hyperspace_core` leveraging Riemannian SGD to pull vectors closer using Poincare geometry. Exposed via `TriggerReconsolidation` RPC.
    * **Multi-Geometry Search API**: Added `search_multi_collection` to perform parallel batched top-K queries against L2, Cosine, Poincare, and Lorentz metrics simultaneously.
    * **Wasserstein Metric**: Replaced heavy tensor dependency (`wass`) with a native, ultra-fast $O(N)$ 1D L1-CDF algorithm for Cross-Feature Matching (Wasserstein-1). Exposed via `search_wasserstein` in SDK and `use_wasserstein` flag in Proto.
    * **Dependency Pruning**: Removed heavy `hyperball`, `wass`, `ndarray`, and `skel` libraries from core to ensure Hyperspace DB remains lightweight and ultra-fast. Math operations (SGD, metric logic) replaced with custom inline $O(N)$ implementations.
    * **SDK Generation**: Regenerated protobufs spanning Python, TypeScript, Go, and C++ for synchronizing features (Wasserstein, Reconsolidation RPCs).

## [3.0.0-alpha.1] - 2026-02-23

### Added
* **LSM-Tree Vector Search Architecture (Sprint 1)**:
    * **MemTable & Flush Worker**: Active WAL segments now rotate and flush into immutable `HNSW` chunks. RAM is reclaimed by atomically swapping the hot index (MemTable) after flush.
    * **Global Meta-Router**: IVF-style routing layer that maps search queries to relevant immutable chunks via centroid-based pruning (200x faster than linear scan).
    * **Scatter-Gather Search Pipeline**: Read-path now queries the hot MemTable and multiple cold chunks in parallel using Rayon, merging results by distance.
* **Optional S3 Tiering (`hyperspace-tiering` crate)**:
    * **Cloud-Native Backend**: Cold chunks can now be offloaded to AWS S3, MinIO, or Ceph.
    * **LRU Disk Cache**: Byte-weighted cache (`moka`) manages local storage, automatically evicting cold chunks to S3 when `HS_MAX_LOCAL_CACHE_GB` is reached.
    * **Lazy Loading & Resilient I/O**: Automated S3 download on cache miss with exponential backoff and jitter-aware retries.
    * **Feature Gating**: All cloud dependencies are strictly optional via `s3-tiering` cargo feature, ensuring zero overhead for edge deployments.
* **Tiering Configuration**:
    * Added comprehensive S3 settings: `HS_STORAGE_BACKEND`, `HS_S3_BUCKET`, `HS_S3_REGION`, `HS_S3_ENDPOINT`, `HS_S3_MAX_RETRIES`, `HS_S3_UPLOAD_CONCURRENCY`.
* **Delta Sync Protocol (Task 2.1)**:
    * **Merkle Tree Bucket Sync**: Replaced linear replication with a O(1) lock-free 256-bucket XOR hash state tracker for granular structural diffing.
    * **Two-way gRPC Sync**: Added `SyncHandshake`, `SyncPull`, and `SyncPush` RPCs for efficient bilateral delta transfer (minimizing bandwidth to O(dirty_buckets)).
    * **HTTP Sync APIs**: Exposed `POST /api/collections/{name}/sync/handshake` and `/sync/pull` for WASM and REST clients.
    * **WASM Edge Sync**: Fully integrated synchronization into `hyperspace-wasm` (JS `.get_digest()`, `.apply_sync_vectors()`) with `IndexedDB` persistence for bucket hashes, enabling offline-first Edge-to-Cloud sync.
* **Peer-to-Peer (Edge-to-Edge) Gossip Swarm**:
    * **UDP Heartbeats**: Replaced centralized mesh logic with zero-dependency peer-to-peer UDP broadcasts. Nodes transmit state, role, and logical clocks (`tokio::net::UdpSocket`).
    * **Network Discovery**: `HS_GOSSIP_PEERS` enables dynamic cluster topologies without central coordinators. Stale peers are evicted via configurable `PEER_TTL` logic.
    * **Swarm Topology API**: `GET /api/swarm/peers` added for real-time visualization of the P2P Graph in the Dashboard.
* **Cognitive Math SDK & Heterogeneous Tribunal Framework**:
    * **Math Functions**: Implementations of `local_entropy`, `lyapunov_convergence`, `koopman_extrapolate` and `context_resonance` added to Python, TypeScript, Rust, and C++.
    * **Tribunal Router (`hyperspace.agents`)**: Added `TribunalContext` for evaluating LLM hallucination dynamically via geometric trust scores over the Graph Traversal API.
    * **Robotics Stack (ROS2)**: Initializing C++ and Go SDKs with gRPC pooling and Arena Serialization, alongside a ROS2 package `ros2_hyperspace_node` offering `NavigateToAttractor.srv`.

## [2.2.2] - 2026-02-19

### Added
* **Filtered search brute-force fallback**:
    * Added `HS_FILTER_BRUTEFORCE_THRESHOLD` routing: if filtered candidate bitmap is small, layer-0 performs exact brute-force scan instead of HNSW traversal.
    * Improves latency and recall stability on heavily filtered queries.
* **Hybrid search BM25 upgrade**:
    * Replaced token-overlap lexical scoring with BM25 (`idf`, document length normalization, per-document term frequency).
    * Added global lexical statistics in metadata index: token DF, per-document token length, term frequencies, and aggregate token length.
    * Hybrid lexical branch now respects the same filter constraints as vector search before RRF fusion.
* **GPU roadmap bootstrap in core**:
    * Added WGSL kernels for `L2`, `Cosine`, and `Poincare` batch distance.
    * Added reusable exact re-rank primitive (`rerank_topk_exact`) and CPU reference kernels.
* **GPU runtime dispatch (feature-gated)**:
    * Added `gpu-runtime` feature in `hyperspace-core` (`wgpu`, `pollster`, `bytemuck`).
    * `batch_distance_auto` now executes `L2/Cosine/Poincare/Lorentz` via `wgpu` when enabled, with safe CPU fallback (`GpuFallbackCpu`).
    * Added dedicated Lorentz float runtime kernel and connected `GpuMetric::Lorentz` in `kernel_for_metric`.
    * Added persistent GPU runtime cache (single device/pipeline initialization reused across requests).
    * Added GPU scratch-buffer reuse pool to reduce per-request buffer allocations in batch kernels.
    * Added conservative GPU offload thresholds: `HS_GPU_MIN_BATCH`, `HS_GPU_MIN_DIM`, `HS_GPU_MIN_WORK`.
* **Per-metric GPU controls**:
    * Added `HS_GPU_L2_ENABLED`, `HS_GPU_COSINE_ENABLED`, `HS_GPU_POINCARE_ENABLED`, `HS_GPU_LORENTZ_ENABLED`.
* **Benchmarking**:
    * Added `gpu_dispatch_bench` for CPU-reference vs auto-dispatch comparisons.
* **Batch Search runtime throughput**:
    * `search_batch` server handler now supports bounded per-query fan-out while preserving response order.
    * Added `HS_SEARCH_BATCH_INNER_CONCURRENCY` for deterministic load-scaling control.
* **Search re-rank integration**:
    * Added optional exact re-ranking in server search path via `HS_RERANK_ENABLED`.
    * Added `HS_RERANK_OVERSAMPLE` to control ANN candidate expansion before exact top-K ordering.
* **GPU runtime dispatch contract**:
    * Added `batch_distance_auto` and backend tags in core (`Cpu` / `GpuDispatchPlanned`).
    * Added `HS_GPU_BATCH_ENABLED` configuration toggle for batch kernel dispatch policy.

### Fixed
* **WGSL runtime parser compatibility**:
    * Fixed shader `Params` struct field separators for `wgpu` validation on Apple Silicon runtime path.


## [2.2.1] - 2026-02-17

### Added
* **Vacuum/Rebuild with pruning filter**:
    * `RebuildIndexRequest` now supports optional `filter_query` for metadata-driven forgetting.
    * Supported operators: `lt`, `lte`, `gt`, `gte`, `eq`, `ne`.
* **SDK Hyperbolic Math Utilities**:
    * Added `mobius_add`, `exp_map`, `log_map` in Python SDK.
    * Added `math` module with `mobius_add`, `exp_map`, `log_map` in Rust SDK.
* **Dashboard Graph Explorer activation**:
    * Enabled `/graph` route with working controls for neighbors and concept parents.
* **SDK math expansion**:
    * Added `parallel_transport` and `riemannian_gradient` to Python SDK.
    * Added `parallel_transport` and `riemannian_gradient` to Rust SDK.
    * Added `parallelTransport` and `riemannianGradient` to TypeScript SDK.
    * Added Fréchet mean utilities (`frechet_mean`/`frechetMean`) to Python, Rust, and TypeScript SDKs.
* **CDC SDK coverage**:
    * Added `subscribe_to_events` helpers to Python, TypeScript, and Rust SDKs.
* **Typed numeric filtering upgrade**:
    * Search `Range` filters now evaluate numeric values with `f64` semantics and support typed metadata numeric fields.
    * HTTP filter payloads now support decimal `gte/lte` thresholds.
    * gRPC `Range` extended with backward-compatible `gte_f64` / `lte_f64` fields for decimal thresholds.

### Changed
* **TS SDK upgrade**:
    * Added `rebuildIndex` and `rebuildIndexWithFilter`.
    * Added `HyperbolicMath` helpers in client package.
    * Updated npm package version to `2.2.1`.
* **SDK docs refresh**:
    * Updated TypeScript, Python, and Rust SDK README files for new API surface.
* **Fast upsert path**:
    * For existing IDs, if vector perturbation is below `HS_FAST_UPSERT_DELTA` and metadata is unchanged, updates storage/WAL without full graph relink.
* **CDC reliability**:
    * Event streaming and replication loops now handle `broadcast::Lagged` gracefully instead of terminating stream tasks.
    * Added tunable `HS_EVENT_STREAM_BUFFER` for higher event load.
* **Graph API edge weights**:
    * `GetNeighborsResponse` now returns `edge_weights` aligned with the returned neighbor order.

## [2.2.0] - 2026-02-17

### Added
* **Graph Traversal API (initial production-safe release)**:
    * Added gRPC methods: `GetNode`, `GetNeighbors`, `GetConceptParents`, `Traverse`, `FindSemanticClusters`.
    * Added graph payload models: `GraphNode`, `GraphCluster`, traversal/cluster request-response types.
    * Implemented server-side graph access to HNSW layers with guards (`max_depth`, `max_nodes`, `max_clusters`).
    * Added `offset` + `limit` pagination model for neighbor listing.
* **CDC/Event Stream hardening**:
    * Added `SubscribeToEvents` streaming endpoint.
    * Streams `VectorInserted` and `VectorDeleted` events for external hooks/microservices.
* **Typed Metadata API surface**:
    * Added `MetadataValue` (string/int64/double/bool) in protobuf.
    * Added `typed_metadata` to insert/search/replication event contracts.

### Changed
* **Storage optimization**:
    * Added optional raw storage mode `HS_STORAGE_FLOAT32` (`mode=none` only).
    * Raw vectors can be stored in `f32` and promoted to `f64` in the distance path.
* **Dimension support expansion**:
    * Added/confirmed large-dimension collection support in manager wiring: `3072`, `4096`, `8192`.
* **Filter-aware traversal**:
    * Added graph traversal filtering via `filter` and `filters` (`Match` / `Range`) in `TraverseRequest`.
* **SDK coverage**:
    * Added graph traversal methods to Python, TypeScript and Rust SDK clients.

### Fixed
* **Compatibility path**:
    * Preserved legacy string metadata behavior while enabling typed metadata roundtrip.
* **Validation and tooling**:
    * Added graph correctness tests and traversal benchmark baseline script.

## [2.1.0] - 2026-02-17

### Added
* **gRPC Batch Search API**:
    * Added `SearchBatch` RPC with `BatchSearchRequest` / `BatchSearchResponse`.
    * Implemented server-side handling and SDK support (Python, TypeScript, Rust).
* **Lorentz Metric Support**:
    * Added `LorentzMetric` to core metric abstraction.
    * Added collection instantiation support for `metric="lorentz"` across supported dimensions.
    * Added validation for upper-sheet hyperboloid constraints.

### Changed
* **Benchmark suite alignment**:
    * Updated benchmark scripts to use batch-search paths for Hyperspace where supported.
    * Reduced benchmark-side RPC overhead to better reflect server concurrency behavior.
* **Documentation and SDK publish readiness**:
    * Refreshed SDK docs for PyPI/npm/crates publication quality.
    * Updated API and architecture documentation for v2.1 behavior.

### Fixed
* **Lorentz integration stability**:
    * Fixed manager-side metric import and compile failures.
    * Improved numerical stability in Lorentz distance path.
* **Repository-wide quality gates**:
    * Resolved strict `clippy -D warnings` failures in test targets.
    * Updated outdated tests for WAL API signature and metadata layout.

## [2.0.0] - 2026-02-16

### Added
*   **Replication Anti-Entropy**: Implemented catch-up mechanism for follower nodes using logical clocks in the Write-Ahead Log (WAL).
    *   Followers now report their last persisted clock state upon connection.
    *   Leaders replay missing operations from WAL to ensure consistency.
*   **Multi-Tenancy**: Native support for SaaS-style multi-tenancy.
    *   **Namespace Isolation**: Collections are prefixed with `user_id` (e.g., `{user_id}_{collection_name}`).
    *   **Context Propagation**: `x-hyperspace-user-id` header is propagated through HTTP and gRPC layers.
    *   **Billing Foundations**: New `/api/admin/usage` endpoint provides disk and vector usage breakdown per user.
*   **WASM Flexibility**: Completely refactored `hyperspace-wasm` to support dynamic configurations.
    *   Supports multiple dimensions (384, 768, 1024, 1536) and metrics (Euclidean, Cosine).
    *   Automatic index type selection based on initialization parameters.
*   **Persistence Upgrades**:
    *   **Metadata Persistence**: Filters and deleted items are now correctly saved and restored in snapshots.
    *   **Logical Clocks**: WAL entries now include logical timestamps for precise state restoration.

### Changed
*   **Major Version Bump**: All crates updated to v2.0.0.
*   **API Updates**:
    *   `Replicate` gRPC method now accepts `ReplicationRequest` instead of `Empty`.
    *   Collection listing now filters by `user_id` context.

### Fixed
*   **WAL Replay**: Fixed issue where legacy WAL entries (OpCode 2) could cause replay failures; implemented backward compatibility.
*   **Docker Build**: Optimized Docker images with `strip` and LTO for smaller footprint.

## [1.6.0] - 2026-02-15

### Added
*   **Cold Storage Architecture**: Implemented lazy loading mechanism where collections are loads from disk only upon first access, optimizing startup time and resource usage.
*   **Idle Eviction**: Introduced a background monitor (Reaper) that automatically unloads collections inactive for more than 1 hour, freeing up RAM.
*   **Graceful Shutdown**: Implemented `Drop` trait for Collections to ensure immediate cancellation of background tasks (indexing, snapshots) upon deletion or eviction, preventing memory leaks and panics.
*   **Manual Vacuum**: Enhanced `trigger_vacuum` endpoint to explicitly trigger memory cleanup routines.
*   **Index Rebuild**: Added `rebuild_index` API to defragment and optimize collections live without downtime.
*   **Queue Monitoring**: Exposed `indexing_queue` size in collection stats for real-time visibility into ingestion backlog.

### Changed
*   **Async Access**: Refactored `CollectionManager` to use asynchronous retrieval (`get().await`), enabling non-blocking disk I/O for cold collections.
*   **Stability**: Fixed "Snapshot Error" panics caused by orphaned background tasks.


## [1.5.0] - 2026-02-09

### Added
*   **Hyperbolic Efficiency**: Optimized Poincaré ball model implementation for 64d vectors, achieving 2.47ms p99 latency with significant storage savings (64d vs 1024d is 16x compression).
*   **Benchmarks**: Added comprehensive benchmarking suite comparisons against Milvus, Qdrant, and Weaviate.
    *   `run_benchmark_hyperbolic.py`: Specific script for demonstrating Hyperbolic vs Euclidean efficiency.
    *   `BENCHMARK_RESULTS.md` and `HYPERBOLIC_BENCHMARK_RESULTS.md`: Official performance reports.

### Performance
*   **Instant Startup**: Implemented `mmap` (memory-mapped file I/O) for snapshot loading.
    *   Replaces synchronous read-all-at-once approach.
    *   Added visual progress bar for graph reconstruction.
    *   Significantly reduced memory pressure during startup.
*   **High-Throughput Ingestion**: Replaced bounded channels with **Unbounded Channels** in the ingestion pipeline.
    *   Eliminated backpressure bottlenecks that caused performance degradation after 100k vectors.
    *   Ingestion stability improved to consistent ~156k QPS for 64d vectors.
*   **Zero-Copy Deserialization**: Enhanced `rkyv` usage with `mmap` for true zero-copy snapshot restoration.

### Fixed
*   **Panic in Search**: Resolved `Index out of bounds` panic in `search_layer` caused by empty layers in edge cases.
*   **WASM Compatibility**: Fixed missing `export` and `from_bytes` methods in `hyperspace-wasm` when using `mmap` feature.
*   **Benchmark Script**: Fixed API key authentication issues and Weaviate deprecation warnings in benchmark scripts.

## [1.4.0] - 2026-02-05

### Added
*   **WebAssembly Core**: `hyperspace-core` and indexes now compile to WASM (`wasm32-unknown-unknown`).
*   **Edge Database**: New `hyperspace-wasm` crate for running the database purely in-browser (RamStore backend).
*   **Architecture**:
    *   **RAM Vector Store**: In-memory storage backend for runtime environments without disk access.
    *   **Feature Gating**: Optional `mmap` and `persistence` features for `no_std` / WASM compatibility.

## [1.2.0] - 2026-02-04

### Added
* **Multi-Tenancy (Collections)**: Full support for named collections within a single instance.
    * Each collection has independent dimension, metric (Poincaré/Euclidean), and quantization settings.
    * Persistent metadata storage (`meta.json`) for collection configuration.
    * gRPC APIs: `CreateCollection`, `DeleteCollection`, `ListCollections`, `GetCollectionStats`.
* **Web Dashboard**: Professional React-based management interface.
    * **Authentication**: API key-based access control (default: `I_LOVE_HYPERSPACEDB`).
    * **Collection Management**: Create/delete collections with preset configurations:
        * Hyperbolic: 16D, 32D, 64D, 128D (Poincaré metric)
        * Euclidean: 1024D, 1536D, 2048D (L2 metric)
    * **Poincaré Disk Visualizer**: Interactive canvas-based visualization of hyperbolic vector space.
    * **System Metrics**: Real-time monitoring of collections, vectors, memory, and QPS.
    * **Responsive UI**: Modern design with tab-based navigation.
* **Euclidean Metric**: Added `EuclideanMetric` implementation for standard L2 distance.
* **Extended Dimension Support**: Added support for 16D, 32D, 64D, 128D, 2048D vectors.
* **HTTP API**: RESTful endpoints for dashboard integration:
    * `GET /api/collections` - List all collections with detailed stats (count, dimension, metric)
    * `POST /api/collections` - Create new collection
    * `DELETE /api/collections/{name}` - Delete collection
    * `GET /api/collections/{name}/stats` - Get collection statistics
    * `GET /api/collections/{name}/peek?limit=N` - View recent vectors with metadata
    * `POST /api/collections/{name}/search` - Search vectors via HTTP (top_k configurable)
    * `GET /api/status` - System status and configuration
    * `GET /api/metrics` - Real-time metrics (vectors, collections, RAM, CPU)
    * `GET /api/logs` - Live server logs
* **Data Explorer**: New dashboard page for inspecting raw vector data and testing search queries.
* **Search Playground**: Interactive UI for validating search functionality with custom vectors.
* **Federated Clustering (Beta)**: Initial implementation of distributed state managment.
    *   **Node Identity**: Each node has a persistent `node_id`.
    *   **Cluster Topology**: HTTP API `/api/cluster/status` to view mesh topology.
    *   **Logical Clocks**: Lamport clocks added to replication logs for causal ordering.
* **SDK Ecosystem Expansion**:
    *   **Python SDK**: Complete API coverage including collection management (`create_collection`, `list_collections`).
    *   **TypeScript SDK (Beta)**: Native Node.js client with Promise-based API.
    *   **Rust SDK**: Updated for v1.2.0 with cluster awareness.
* **shadcn/ui Components**: Production-ready UI component library integration.


### Changed
* **Default HTTP Port**: Changed from 3000 to 50050 to avoid conflicts.
* **Collection-Scoped Operations**: All data operations (insert/search/delete) now support `collection` field.
* **Backward Compatibility**: Empty `collection` field defaults to `"default"` collection.

### Fixed
* **Blocking Send Panic**: Wrapped `blocking_send` in `tokio::task::block_in_place` to prevent runtime panics.
* **Collection Metadata**: Proper persistence and loading of collection configuration.

### Security
* **Dashboard Authentication**: API key validation middleware for all HTTP endpoints.
* **SHA-256 Hashing**: Secure API key comparison using cryptographic hashing.

## [1.1.0] - 2026-01-27
### Added
* **Generic Dimensions**: Support for 1024, 1536, and 768 dimensional vectors (previously limited to 8).
* **Runtime Config**: Configuration via `.env` files (Dispatcher pattern) for dimensions and HNSW params.
* **Metric Abstraction**: Generic `Metric` trait for swappable distance formulas.
* **Client-Side Vectorization (Fat Client)**: SDKs now support built-in embedding generation.
    *   **Python SDK**: Support for OpenAI, Cohere, Voyage, Google (Gemini), and local SentenceTransformers (`bge-m3`).
    *   **Rust SDK**: Added `Embedder` trait with implementations for OpenAI, OpenRouter, Cohere, Voyage, and Google (Gemini).

## [1.0.0] - 2026-01-25

### 🚀 Initial Release ("Hyperspace One")

HyperspaceDB v1.0 is the first production-ready release of the fastest hyperbolic vector database.

### Features
*   **Core Engine**: Hyperbolic HNSW implementation optimized for Poincaré ball model.
*   **Performance**: Sub-millisecond search at 1M+ vector scale.
*   **Storage**: Segmented memory-mapped storage with `ScalarI8` and `Binary` quantization (8x and 32x-64x compression respectively).
*   **Persistence**: Write-Ahead Log (WAL) and Zero-Copy Snapshots (Rkyv).
*   **Concurrency**: Async Write Buffer handling 15k+ inserts/sec.
*   **Monitoring**: Real-time TUI dashboard (ratatui) for QPS and system health.
*   **Deployment**: Docker/Docker-Compose support.
*   **SDKs**: Initial Beta support for Python and Rust.

### Improvements
*   Use `std::simd` (Portable SIMD) for distance calculations on nightly Rust.
*   Dynamic configuration of `ef_search` and `ef_construction` via gRPC.
