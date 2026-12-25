#pragma once

#include <string>
#include <cstdint>
#include <cmath>
#include <unordered_map>
#include <vector>
#include <memory>
#include <optional>
#include <grpcpp/grpcpp.h>
#if __has_include(<hyperspace.grpc.pb.h>)
#include <hyperspace.grpc.pb.h>
#elif __has_include("../../proto/hyperspace.grpc.pb.h")
#include "../../proto/hyperspace.grpc.pb.h"
#else
#include "hyperspace.grpc.pb.h"
#endif
#include <google/protobuf/arena.h>

namespace hyperspace {

struct SearchResultRec {
    uint32_t id;
    std::unordered_map<std::string, std::string> metadata;
    std::unordered_map<std::string, ::hyperspace::MetadataValue> typed_metadata;
    double score;
    double distance; // Alias for score
    std::vector<uint8_t> payload; // Sidecar Payload Storage (v3.2)
};

struct CollectionSummaryRec {
    std::string name;
    uint64_t count;
    ::hyperspace::CollectionSchema schema;
    bool encrypted = false;
};

struct VerificationResultRec {
    double trust_score;
    bool is_hallucination;
    bool is_valid;
    double min_distance;
    double avg_distance;
    double geodesic_distance;
    uint32_t geodesic_hops;
    bool cone_satisfied;
    std::string details;
    std::vector<uint32_t> resolved_context_ids;
};


struct CollectionStats {
    uint64_t count;
    uint64_t indexing_queue;
    uint64_t disk_usage_bytes;
    uint64_t ram_usage_bytes;
    uint64_t active_tasks;
    ::hyperspace::CollectionSchema schema;
    bool encrypted = false;
};

struct Bm25Params {
    std::string method = "bm25plus";
    float k1 = 1.2f;
    float b = 0.75f;
    float delta = 1.0f;
    std::string language = "english";
};

class HyperspaceClient {
    bool compact_vectors_ = false;

    // Writes `vec` into `vector` or, in compact mode, `vector_f32` of any request message.
    template <typename Msg, typename Vec>
    void AddWireVector(Msg* msg, const Vec& vec) const {
        if (compact_vectors_) {
            for (double x : vec) msg->add_vector_f32(static_cast<float>(x));
        } else {
            for (double x : vec) msg->add_vector(x);
        }
    }

public:
    HyperspaceClient(const std::string& endpoint, const std::string& app_id = "");
    ~HyperspaceClient() = default;

    // Send vectors as compact `repeated float` (vector_f32): half the wire size of
    // `repeated double`. Requires HyperspaceDB server >= 4.2.5.
    void SetCompactVectors(bool enabled) { compact_vectors_ = enabled; }

    // Create collection with optional quantization: "none", "medium", "medium_plus", "turbo",
    // "ternary" (BitNet 1.58-bit), "extreme", "rabitq", "rabitq4", "rabitq2", "pq4", "pq", "opq".
    // Trained levels (rabitq*, pq4, pq, opq) calibrate online on servers >= 4.2.5; RebuildIndex()
    // after a large initial ingest also rebuilds the graph on the trained codes.
    // expected_vectors (server >= 4.2.5, `x-expected-vectors` metadata) sizes the shard count at
    // creation (one shard per 2M vectors by default); leave 0 unless the collection will hold
    // millions of vectors. Older servers ignore it.
    bool CreateCollection(const std::string& name, const ::hyperspace::CollectionSchema& schema, const std::string& quantization = "", bool encrypted = false, uint64_t expected_vectors = 0);
    // Deletes a collection and its data. Returns false if it does not exist or the call fails.
    bool DeleteCollection(const std::string& name);
    std::vector<CollectionSummaryRec> ListCollections();
    std::string FreezeCollection(const std::string& name);
    std::string UnfreezeCollection(const std::string& name);

    bool Insert(uint32_t id, const std::vector<double>& vector, const std::string& collection = "", const std::vector<uint8_t>& payload = {});
    bool InsertText(uint32_t id, const std::string& text, const std::string& collection = "");
    bool Delete(uint32_t id, const std::string& collection = "");
    bool BatchInsert(const std::vector<uint32_t>& ids, const std::vector<std::vector<double>>& vectors, const std::string& collection = "");
    std::vector<double> Vectorize(const std::string& text, const std::string& metric = "l2");
    std::vector<SearchResultRec> Search(const std::vector<double>& vector, int top_k = 10, const std::string& collection = "", const std::string& hybrid_query = "", float hybrid_alpha = 0.0, const Bm25Params* bm25 = nullptr, uint32_t mrl_dimension = 0, bool use_wasserstein = false, bool include_payload = false, const std::unordered_map<std::string, float>& component_weights = {}, bool use_wave = false, const std::optional<float>& restart_factor = std::nullopt, uint32_t ef_search = 0, uint32_t graph_depth = 0, uint32_t graph_limit = 0);
    std::vector<std::vector<SearchResultRec>> SearchBatch(const std::vector<std::vector<double>>& vectors, int top_k = 10, const std::string& collection = "", uint32_t ef_search = 0);
    std::vector<SearchResultRec> SearchText(const std::string& text, int top_k = 10, const std::string& collection = "", float hybrid_alpha = 0.0, const Bm25Params* bm25 = nullptr, uint32_t ef_search = 0);
    std::unordered_map<std::string, std::vector<SearchResultRec>> SearchMultiCollection(const std::vector<std::string>& collections, const std::vector<double>& query, int top_k = 10, uint32_t ef_search = 0);
    
    // Tribunal Anti-Hallucination Verification API
    VerificationResultRec VerifyGeneration(
        const std::string& llm_answer,
        const std::vector<std::string>& context_ids,
        const std::string& collection = "",
        std::optional<double> max_distance_threshold = std::nullopt,
        bool check_geodesic = true
    );

    // Admin & Ops API
    bool GetCollectionStats(const std::string& name, CollectionStats& stats_out);
    bool Exists(const std::string& name);
    bool UpdateCollection(const std::string& name, uint32_t ef_search = 0, uint32_t ef_construction = 0, uint32_t m = 0);
    bool CreateSnapshot();
    bool Vacuum();
    bool RebuildIndex(const std::string& name);
    bool TriggerReconsolidation(const std::string& collection, const std::vector<double>& target, double lr);
    
    // Graph API
    bool GetNode(const std::string& collection, uint32_t id, uint32_t layer, ::hyperspace::GraphNode& node_out);
    bool GetNeighbors(const std::string& collection, uint32_t id, uint32_t layer, uint32_t limit, uint32_t offset, ::hyperspace::GetNeighborsResponse& resp_out);
    bool GetSubsumptionTree(const std::string& collection, uint32_t root_id, uint32_t max_depth, ::hyperspace::GetSubsumptionTreeResponse& resp_out);
    
    // Native Vector-Graph (KAG) Linking API
    bool Link(uint32_t source_id, uint32_t target_id, const std::string& relation = "OWNS", float weight = 1.0f, const std::string& collection = "");
    uint64_t LinkBatch(const std::vector<::hyperspace::EdgeItem>& edges, const std::string& collection = "");
    bool Unlink(uint32_t source_id, uint32_t target_id, const std::string& relation = "OWNS", const std::string& collection = "");
    uint64_t InduceEdgesFromMetadata(const std::vector<::hyperspace::MetadataInductionRuleProto>& rules, const std::string& collection = "");

    
    // Sync & Events
    bool GetDigest(const std::string& collection, ::hyperspace::DigestResponse& resp_out);
    std::unique_ptr<::grpc::ClientReader<::hyperspace::SystemStats>> Monitor();
    std::unique_ptr<::grpc::ClientReader<::hyperspace::EventMessage>> SubscribeToEvents(const std::vector<::hyperspace::EventType>& types, const std::string& collection = "");
    
    // Sync API signatures
    bool SyncHandshake(const std::string& collection, const std::vector<uint64_t>& client_buckets, uint64_t client_logical_clock, uint64_t client_count, std::vector<uint32_t>& out_diff_buckets);
    std::unique_ptr<::grpc::ClientReader<::hyperspace::SyncVectorData>> SyncPull(const std::string& collection, const std::vector<uint32_t>& bucket_indices);
    std::unique_ptr<::grpc::ClientWriter<::hyperspace::SyncVectorData>> SyncPush(::hyperspace::SyncPushResponse* resp_out);

    // Advanced Data Ops
    std::vector<::hyperspace::VectorData> GetPoints(const std::vector<uint32_t>& ids, const std::string& collection = "");
    bool UpdatePayload(uint32_t id, const std::unordered_map<std::string, std::string>& metadata, const std::unordered_map<std::string, ::hyperspace::MetadataValue>& typed_metadata = {}, const std::string& collection = "");
    std::vector<::hyperspace::VectorData> Scroll(uint32_t limit, uint32_t offset = 0, const std::vector<::hyperspace::Filter>& filters = {}, const std::string& collection = "");
    uint64_t Count(const std::vector<::hyperspace::Filter>& filters = {}, const std::string& collection = "");
    std::string HealthCheck();

    // Zero-Knowledge Client-Side Encryption
    void RegisterCollectionKey(const std::string& collection_name, const std::string& key, const std::string& metric = "l2", double noise_sigma = 0.02, const ::hyperspace::CollectionSchema* schema = nullptr);
    // Create collection securely with client-side encryption and optional quantization ("ternary", "turbo", etc.)
    bool CreateCollectionSecure(const std::string& name, const ::hyperspace::CollectionSchema& schema, const std::string& encryption_key = "", double noise_sigma = 0.02, const std::string& quantization = "", uint64_t expected_vectors = 0);
    bool InsertSecure(uint32_t id, const std::vector<double>& vector, const std::unordered_map<std::string, std::string>& metadata = {}, const std::string& collection = "", const std::vector<uint8_t>& payload = {});

private:
    struct EncryptionContext {
        std::vector<uint8_t> aes_key;
        std::vector<uint8_t> hmac_key;
        mutable std::unordered_map<std::string, std::vector<std::vector<double>>> projection_matrices;
    };

    std::unique_ptr<::hyperspace::Database::Stub> stub_;
    std::string app_id_;

    std::unordered_map<std::string, std::string> collection_keys_;
    std::unordered_map<std::string, std::shared_ptr<EncryptionContext>> encryption_contexts_;
    std::unordered_map<std::string, std::string> collection_metrics_;
    std::unordered_map<std::string, double> collection_noise_sigmas_;
    std::unordered_map<std::string, ::hyperspace::CollectionSchema> collection_schemas_;

    std::vector<uint8_t> derive_pbkdf2(const std::vector<uint8_t>& password, const std::vector<uint8_t>& salt, int iterations, int key_len);
    std::pair<std::vector<uint8_t>, std::vector<uint8_t>> derive_keys(const std::string& password, const std::string& collection_name);
    std::vector<uint8_t> encrypt_payload(const std::vector<uint8_t>& plaintext, const std::vector<uint8_t>& aes_key);
    std::vector<uint8_t> decrypt_payload(const std::vector<uint8_t>& ciphertext, const std::vector<uint8_t>& aes_key);
    std::string hash_metadata_key(const std::string& key, const std::vector<uint8_t>& hmac_key);
    std::string hash_metadata_value(const std::string& value, const std::vector<uint8_t>& hmac_key);
    std::shared_ptr<EncryptionContext> get_encryption_context(const std::string& collection, size_t vector_dim, const std::string& metric);
    std::vector<double> project_single_block(const std::vector<double>& sub_vec, const std::string& metric, const EncryptionContext& context, const std::string& block_id = "");
    std::vector<double> project_collection_vector(const std::string& collection, const std::vector<double>& vector, const EncryptionContext& context, const std::string& metric);
    std::vector<::hyperspace::Filter> encrypt_filters(const std::vector<::hyperspace::Filter>& filters, const EncryptionContext& context);
};

} // namespace hyperspace
