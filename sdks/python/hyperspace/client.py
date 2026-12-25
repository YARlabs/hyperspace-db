import grpc
from dataclasses import dataclass
from typing import List, Dict, Optional, Tuple, Union, Iterator
import sys
import logging
import os

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "proto"))

from .proto import hyperspace_pb2
from .proto import hyperspace_pb2_grpc
from .embedders import BaseEmbedder
from . import crypto
from . import math as hs_math

class Durability:
    DEFAULT = 0
    ASYNC = 1
    BATCH = 2
    STRICT = 3

@dataclass
class VerificationResult:
    """
    Result of mathematically verifying an LLM-generated answer against source context vectors.

    Attributes:
        trust_score (float): Normalized geometric confidence score between 0.0 and 1.0
            indicating how well the answer adheres to the topological boundaries of the source context.
        is_hallucination (bool): Boolean flag indicating whether the generation semantically
            breaks the topological/geometric boundaries of the source context.
        is_valid (bool): Boolean flag indicating topological validity.
        min_distance (float): Minimum geometric distance between the generation and source context chunks.
        avg_distance (float): Average geometric distance to the source context chunks.
        geodesic_distance (float): Geodesic distance in the context neighborhood graph.
        geodesic_hops (int): Number of geodesic hops traversed in the neighborhood graph.
        cone_satisfied (bool): Whether causal cone subsumption or directional boundaries hold.
        details (str): Diagnostic details from the tribunal verification engine.
        resolved_context_ids (Optional[List[int]]): Resolved IDs of the source context chunks.
    """
    trust_score: float
    is_hallucination: bool
    is_valid: bool = True
    min_distance: float = 0.0
    avg_distance: float = 0.0
    geodesic_distance: float = 0.0
    geodesic_hops: int = 0
    cone_satisfied: bool = True
    details: str = ""
    resolved_context_ids: Optional[List[int]] = None


def create_collection_metadata(quantization: Optional[str] = None, expected_vectors: Optional[int] = None) -> List[Tuple[str, str]]:
    """gRPC metadata of a ``CreateCollection`` call (``x-quantization-level``, ``x-expected-vectors``)."""
    meta: List[Tuple[str, str]] = []
    if quantization and str(quantization).strip():
        meta.append(("x-quantization-level", str(quantization).strip()))
    if expected_vectors is not None and int(expected_vectors) > 0:
        meta.append(("x-expected-vectors", str(int(expected_vectors))))
    return meta


logger = logging.getLogger("hyperspace")


class HyperspaceClient:
    def __init__(self, host: str = "localhost:50051", api_key: Optional[str] = None, embedder: Optional[BaseEmbedder] = None, user_id: Optional[str] = None, pool_size: int = 8, collection_keys: Optional[Dict[str, str]] = None, compact_vectors: bool = False, http_url: Optional[str] = None, raise_errors: bool = True):
        """
        Args:
            http_url: Base URL of the HTTP API (e.g. ``http://localhost:50050``). Defaults to
                ``HYPERSPACE_HTTP_URL`` or the gRPC host with port − 1 (50051 → 50050).
            compact_vectors: Send vectors as ``repeated float`` (``vector_f32``) instead of
                ``repeated double``: half the wire size and decode cost. Requires a
                HyperspaceDB server >= 4.2.5 (older servers ignore ``vector_f32``).
            raise_errors: Raise ``grpc.RpcError`` when a call fails (since 4.3.0). ``False``
                restores the old behavior: the error is logged and an empty result or
                ``False`` is returned, which looks the same as "nothing found".
        """
        self.raise_errors = raise_errors
        self.compact_vectors = compact_vectors
        self.http_url = (http_url or os.environ.get("HYPERSPACE_HTTP_URL") or self._derive_http_url(host)).rstrip("/")
        # Optimized gRPC Channel with KeepAlive and Max Message Size
        options = [
            ('grpc.max_send_message_length', 64 * 1024 * 1024), # 64MB
            ('grpc.max_receive_message_length', 64 * 1024 * 1024), # 64MB
            ('grpc.keepalive_time_ms', 10000),
            ('grpc.keepalive_timeout_ms', 5000),
            ('grpc.keepalive_permit_without_calls', 1),
            ('grpc.http2.max_pings_without_data', 0),
            ('grpc.http2.min_time_between_pings_ms', 10000),
            ('grpc.http2.min_ping_interval_without_data_ms', 5000),
        ]
        self.host = host
        self.api_key = api_key
        self.user_id = user_id
        
        import threading
        self.num_channels = pool_size
        self._lock = threading.Lock()
        self._thread_local = threading.local()
        self.channels = [grpc.insecure_channel(host, options=options) for _ in range(self.num_channels)]
        self.stubs = [hyperspace_pb2_grpc.DatabaseStub(c) for c in self.channels]
        self._stub_index = 0
        
        # Backwards compatibility channel reference
        self.channel = self.channels[0]
        
        meta = []
        if api_key:
            meta.append(('x-api-key', api_key))
        if user_id:
            meta.append(('x-hyperspace-user-id', user_id))
        self.metadata = tuple(meta) if meta else None
        self.embedder = embedder
        
        self.collection_keys = collection_keys or {}
        self._encryption_contexts = {}
        self._collection_metrics = {}
        self._collection_noise_sigmas = {}
        self._collection_schemas = {}
        self.ext = _ExtensionNamespace(self)

    def _rpc_failed(self, error: grpc.RpcError) -> None:
        """Raises ``error``, or logs it when the client was created with raise_errors=False."""
        if self.raise_errors:
            raise error
        logger.error("RPC failed: %s", error)

    def register_collection_key(self, collection_name: str, key: str, metric: str = "l2", noise_sigma: float = 0.02, schema: Optional[Dict] = None):
        self.collection_keys[collection_name] = key
        self._collection_metrics[collection_name] = metric
        self._collection_noise_sigmas[collection_name] = noise_sigma
        if schema:
            self._collection_schemas[collection_name] = schema
        if collection_name in self._encryption_contexts:
            del self._encryption_contexts[collection_name]

    def _get_encryption_context(self, collection: str, vector_dim: int = None, metric: str = "l2"):
        if not collection:
            return None
        
        key = self.collection_keys.get(collection)
        if not key:
            return None

        # Fetch schema from server lazily if not cached locally
        if collection not in self._collection_schemas:
            try:
                stats = self.get_collection_stats(collection)
                if stats and "schema" in stats and stats["schema"]:
                    self._collection_schemas[collection] = stats["schema"]
            except Exception:
                pass
            
        if collection not in self._encryption_contexts:
            aes_key, hmac_key = crypto.derive_keys(key, collection)
            self._encryption_contexts[collection] = {
                "aes_key": aes_key,
                "hmac_key": hmac_key,
                "projection_matrices": {}
            }
            
        context = self._encryption_contexts[collection]
        
        if vector_dim is not None:
            if vector_dim not in context["projection_matrices"]:
                is_lorentz = metric.lower() in ("lorentz", "poincare")
                matrix_dim = (vector_dim + 1) if metric.lower() == "poincare" else vector_dim
                if is_lorentz:
                    matrix = hs_math.generate_lorentz_matrix(matrix_dim, context["hmac_key"])
                else:
                    matrix = hs_math.generate_orthogonal_matrix(matrix_dim, context["hmac_key"])
                context["projection_matrices"][vector_dim] = matrix
                
        return context

    def _project_single_block(self, sub_vec: List[float], metric: str, context, block_id: str = None) -> List[float]:
        dim = len(sub_vec)
        if dim == 0:
            return []
            
        cache_key = (dim, block_id) if block_id else dim
        
        if cache_key not in context["projection_matrices"]:
            is_lorentz = metric.lower() in ("lorentz", "poincare")
            matrix_dim = (dim + 1) if metric.lower() == "poincare" else dim
            
            import hashlib
            seed = context["hmac_key"]
            if block_id:
                seed = hashlib.sha256(seed + block_id.encode('utf-8')).digest()
                
            if is_lorentz:
                matrix = hs_math.generate_lorentz_matrix(matrix_dim, seed)
            else:
                matrix = hs_math.generate_orthogonal_matrix(matrix_dim, seed)
            context["projection_matrices"][cache_key] = matrix
            
        matrix = context["projection_matrices"][cache_key]
        
        if metric.lower() == "poincare":
            lorentz_vec = hs_math.poincare_to_lorentz(sub_vec)
            proj_lorentz = hs_math.project_vector(lorentz_vec, matrix)
            return hs_math.lorentz_to_poincare(proj_lorentz)
        else:
            return hs_math.project_vector(sub_vec, matrix)

    def _project_collection_vector(self, collection: str, vector: List[float], context, metric: str = "l2") -> List[float]:
        schema = self._collection_schemas.get(collection)
        if not schema or "components" not in schema or not schema["components"]:
            return self._project_single_block(vector, metric, context)
            
        components = schema["components"]
        cascade = schema.get("cascade_pipeline", [])
        component_cutoffs = {}
        for layer in cascade:
            comp_name = layer.get("component_name")
            cutoff = layer.get("cutoff_dimension")
            if comp_name and cutoff:
                if comp_name not in component_cutoffs:
                    component_cutoffs[comp_name] = []
                component_cutoffs[comp_name].append(cutoff)
                
        for comp_name in component_cutoffs:
            component_cutoffs[comp_name] = sorted(list(set(component_cutoffs[comp_name])))
            
        projected_parts = []
        current_offset = 0
        
        for comp in components:
            comp_name = comp["name"]
            comp_metric = comp["metric"]
            comp_dim = comp["full_dimension"]
            
            if current_offset >= len(vector):
                break
                
            sub_vec = vector[current_offset : current_offset + comp_dim]
            if len(sub_vec) < comp_dim:
                sub_vec = sub_vec + [0.0] * (comp_dim - len(sub_vec))
                
            cutoffs = component_cutoffs.get(comp_name, [])
            valid_cutoffs = [c for c in cutoffs if c < comp_dim]
            
            if not valid_cutoffs:
                proj_sub = self._project_single_block(sub_vec, comp_metric, context)
            else:
                proj_sub = []
                block_start = 0
                for cutoff in valid_cutoffs:
                    block_data = sub_vec[block_start : cutoff]
                    proj_block = self._project_single_block(block_data, comp_metric, context, block_id=f"{comp_name}_block_{block_start}_{cutoff}")
                    proj_sub.extend(proj_block)
                    block_start = cutoff
                    
                if block_start < comp_dim:
                    block_data = sub_vec[block_start : comp_dim]
                    proj_block = self._project_single_block(block_data, comp_metric, context, block_id=f"{comp_name}_block_{block_start}_{comp_dim}")
                    proj_sub.extend(proj_block)
                    
            projected_parts.extend(proj_sub)
            current_offset += comp_dim
            
        if current_offset < len(vector):
            projected_parts.extend(vector[current_offset:])
            
        return projected_parts

    _FILTER_TYPES = ("match", "prefix", "range", "in_cone", "in_ball", "in_box", "and", "or", "not")

    @classmethod
    def _nested_filter(cls, f: Dict) -> Dict:
        """Accepts ``{"type": "match", "key": ..., "value": ...}`` (the form of the HTTP API) and
        ``{"match": {"key": ..., "value": ...}}``; returns the second form."""
        kind = f.get("type")
        if kind is None:
            if len(f) == 1 and next(iter(f)) in cls._FILTER_TYPES:
                return dict(f)
        elif kind in cls._FILTER_TYPES:
            if kind in ("and", "or"):
                return {kind: f["conditions"] if "conditions" in f else f[kind]}
            if kind == "not":
                return {kind: f["condition"] if "condition" in f else f[kind]}
            if isinstance(f.get(kind), dict):
                return {kind: f[kind]}
            return {kind: {k: v for k, v in f.items() if k != "type"}}
        raise ValueError(f"Unknown filter {f!r}: expected one of {', '.join(cls._FILTER_TYPES)}")

    def _encrypt_filters(self, filters: List[Dict], context) -> List[Dict]:
        if not filters:
            return filters
        
        new_filters = []
        for f in filters:
            nf = self._nested_filter(f)
            f_type = nf.get("type")
            
            if f_type == "match" or "match" in nf:
                match_data = dict(nf.get("match", nf))
                match_data["key"] = crypto.hash_metadata_key(match_data["key"], context["hmac_key"])
                match_data["value"] = crypto.hash_metadata_value(match_data["value"], context["hmac_key"])
                if "match" in nf:
                    nf["match"] = match_data
                else:
                    nf.update(match_data)
            elif f_type == "prefix" or "prefix" in nf:
                prefix_data = dict(nf.get("prefix", nf))
                prefix_data["key"] = crypto.hash_metadata_key(prefix_data["key"], context["hmac_key"])
                prefix_data["prefix"] = crypto.hash_metadata_value(prefix_data["prefix"], context["hmac_key"])
                if "prefix" in nf:
                    nf["prefix"] = prefix_data
                else:
                    nf.update(prefix_data)
            elif f_type == "range" or "range" in nf:
                range_data = dict(nf.get("range", nf))
                range_data["key"] = crypto.hash_metadata_key(range_data["key"], context["hmac_key"])
                if "range" in nf:
                    nf["range"] = range_data
                else:
                    nf.update(range_data)
            elif f_type == "and" or "and" in nf:
                key = "and" if "and" in nf else "conditions"
                nf[key] = self._encrypt_filters(nf[key], context)
            elif f_type == "or" or "or" in nf:
                key = "or" if "or" in nf else "conditions"
                nf[key] = self._encrypt_filters(nf[key], context)
            elif f_type == "not" or "not" in nf:
                key = "not" if "not" in nf else "condition"
                nf[key] = self._encrypt_filters([nf[key]], context)[0]
                
            new_filters.append(nf)
        return new_filters

    @property
    def stub(self):
        # Lock-free thread-local fast path
        if hasattr(self._thread_local, "stub"):
            return self._thread_local.stub
            
        with self._lock:
            self._stub_index = (self._stub_index + 1) % self.num_channels
            selected_stub = self.stubs[self._stub_index]
            self._thread_local.stub = selected_stub
            return selected_stub

    @staticmethod
    def _normalize_vector(vector: Union[List[float], tuple]) -> List[float]:
        # Fast path: already Python list (protobuf will consume directly).
        if isinstance(vector, list):
            return vector
        # Common path for tuples/numpy arrays/iterables.
        # Keep explicit list conversion once per request.
        return list(vector)

    @staticmethod
    def _derive_http_url(host: str) -> str:
        """HTTP API next to a gRPC endpoint: same host, port − 1 (server defaults 50051 / 50050)."""
        h = host.replace("http://", "").replace("https://", "").rstrip("/")
        name, _, port = h.rpartition(":")
        if not name:
            return f"http://{h}:50050"
        try:
            return f"http://{name}:{int(port) - 1}"
        except ValueError:
            return f"http://{h}:50050"

    def _vec_kwargs(self, vector) -> Dict[str, List[float]]:
        """Proto field for a vector: ``vector_f32`` when ``compact_vectors`` is on, else ``vector``."""
        v = self._normalize_vector(vector)
        return {"vector_f32": v} if self.compact_vectors else {"vector": v}

    @staticmethod
    def _ef_kwargs(ef_search: Optional[int]) -> Dict[str, int]:
        """Per-request HNSW beam width (server >= 4.2.5). ``None`` = the collection's
        configured ``ef_search``; larger values raise recall at the cost of latency."""
        if ef_search is None:
            return {}
        ef = int(ef_search)
        if ef < 0:
            raise ValueError("ef_search must be >= 0")
        return {"ef_search": ef}

    @staticmethod
    def _graph_kwargs(graph_depth: Optional[int], graph_limit: Optional[int]) -> Dict[str, int]:
        """``graph_depth``: also return the points that your edges connect to the hits within
        this many steps (at most 5), after the ``top_k`` hits. ``graph_limit``: at most this
        many of them (default 50)."""
        out = {}
        if graph_depth is not None:
            out["graph_depth"] = int(graph_depth)
        if graph_limit is not None:
            out["graph_limit"] = int(graph_limit)
        return out

    @staticmethod
    def _typed_values(values) -> Dict[str, object]:
        """Typed metadata as plain str, int, float and bool."""
        return {k: getattr(v, v.WhichOneof("kind")) for k, v in values.items() if v.WhichOneof("kind")}

    @staticmethod
    def _to_proto_metadata_value(value):
        mv = hyperspace_pb2.MetadataValue()
        if isinstance(value, bool):
            mv.bool_value = value
        elif isinstance(value, int) and not isinstance(value, bool):
            mv.int_value = value
        elif isinstance(value, float):
            mv.double_value = value
        else:
            mv.string_value = str(value)
        return mv

    def _to_proto_filter(self, f: Dict) -> hyperspace_pb2.Filter:
        pf = hyperspace_pb2.Filter()
        f = self._nested_filter(f)
        f_type = f.get("type")
        
        if f_type == "match" or "match" in f:
            match_data = f.get("match", f)
            pf.match.key = match_data["key"]
            pf.match.value = str(match_data["value"])
        elif f_type == "prefix" or "prefix" in f:
            prefix_data = f.get("prefix", f)
            pf.prefix.key = prefix_data["key"]
            pf.prefix.prefix = str(prefix_data["prefix"])
        elif f_type == "range" or "range" in f:
            range_data = f.get("range", f)
            pf.range.key = range_data["key"]
            if "gte" in range_data:
                val = range_data["gte"]
                if isinstance(val, int): pf.range.gte = val
                else: pf.range.gte_f64 = float(val)
            if "lte" in range_data:
                val = range_data["lte"]
                if isinstance(val, int): pf.range.lte = val
                else: pf.range.lte_f64 = float(val)
        elif f_type == "in_cone" or "in_cone" in f:
            cone_data = f.get("in_cone", f)
            pf.in_cone.axes.extend(cone_data.get("axes", []))
            pf.in_cone.apertures.extend(cone_data.get("apertures", []))
            pf.in_cone.cen = cone_data.get("cen", [0.0])[0] if isinstance(cone_data.get("cen"), list) else float(cone_data.get("cen", 0.0))
        elif f_type == "in_ball" or "in_ball" in f:
            ball_data = f.get("in_ball", f)
            pf.in_ball.center.extend(ball_data.get("center", []))
            pf.in_ball.radius = float(ball_data.get("radius", 0.0))
        elif f_type == "in_box" or "in_box" in f:
            box_data = f.get("in_box", f)
            pf.in_box.min_bounds.extend(box_data.get("min_bounds", []))
            pf.in_box.max_bounds.extend(box_data.get("max_bounds", []))
        elif f_type == "and" or "and" in f:
            and_data = f.get("and", []) if "and" in f else f.get("conditions", [])
            pf.and_op.conditions.extend([self._to_proto_filter(cond) for cond in and_data])
        elif f_type == "or" or "or" in f:
            or_data = f.get("or", []) if "or" in f else f.get("conditions", [])
            pf.or_op.conditions.extend([self._to_proto_filter(cond) for cond in or_data])
        elif f_type == "not" or "not" in f:
            not_data = f.get("not") if "not" in f else f.get("condition")
            pf.not_op.condition.CopyFrom(self._to_proto_filter(not_data))
        return pf

    # ... (create/delete/list unchanged) ...

    def create_collection(self, name: str, schema: Union[Dict, hyperspace_pb2.CollectionSchema] = None, dimension: int = None, metric: str = None, encryption_key: str = None, noise_sigma: float = 0.0, quantization: str = None, encrypted: bool = None, expected_vectors: Optional[int] = None) -> bool:
        """Creates a collection.

        ``quantization``: ``medium`` (default), ``none``, ``medium_plus``, ``turbo``, ``ternary``,
        ``extreme`` and, for l2 / cosine, ``rabitq4`` / ``rabitq2`` (extended RaBitQ), ``rabitq``,
        ``pq4``, ``pq``, ``opq``.

        ``expected_vectors`` (server >= 4.2.5, ``x-expected-vectors`` metadata) sizes the shard
        count at creation: one shard per ``HS_SHARD_TARGET_VECTORS`` (2M by default). Set it only
        for collections that will hold millions of vectors; older servers ignore it.
        """
        # Extract metric for encryption context
        derived_metric = metric
        if not derived_metric and isinstance(schema, dict) and "components" in schema and schema["components"]:
            derived_metric = schema["components"][0].get("metric")
        if not derived_metric:
            derived_metric = "l2"

        is_encrypted = bool(encryption_key or encrypted)
        if not is_encrypted:
            if isinstance(schema, dict):
                is_encrypted = bool(schema.get("encrypted"))
            elif schema is not None:
                try:
                    if hasattr(schema, "HasField") and schema.HasField("encrypted"):
                        is_encrypted = bool(schema.encrypted)
                    else:
                        is_encrypted = bool(getattr(schema, "encrypted", False))
                except (ValueError, AttributeError):
                    is_encrypted = bool(getattr(schema, "encrypted", False))

        if encryption_key:
            self.register_collection_key(name, encryption_key, derived_metric, noise_sigma)

        # If quantization override is provided or dimension/metric flat params are passed via HTTP
        if quantization:
            import urllib.request
            import json
            url = f"{self.http_url}/api/collections"
            headers = {'Content-Type': 'application/json'}
            if self.api_key:
                headers['x-api-key'] = self.api_key
            if self.user_id:
                headers['x-hyperspace-user-id'] = self.user_id
            
            comp = schema["components"][0] if (schema and isinstance(schema, dict) and "components" in schema and schema["components"]) else {}
            full_dim = comp.get("full_dimension") or comp.get("fullDimension") or dimension or 1024
            metric_space = comp.get("metric") or metric or "l2"
            
            payload = {
                "name": name,
                "dimension": full_dim,
                "metric": metric_space,
                "quantization": quantization,
                "encrypted": is_encrypted,
            }
            pipeline = (schema.get("cascade_pipeline") or schema.get("cascadePipeline", [])) if (schema and isinstance(schema, dict)) else []
            if pipeline:
                payload["mrl_cutoff_dimension"] = pipeline[0].get("cutoff_dimension") or pipeline[0].get("cutoffDimension")
                payload["mrl_rerank_top_k"] = pipeline[0].get("rerank_top_k") or pipeline[0].get("rerankTopK", 100)
                
            data = json.dumps(payload).encode('utf-8')
            req = urllib.request.Request(url, data=data, headers=headers, method='POST')
            try:
                with urllib.request.urlopen(req) as response:
                    if response.status in (200, 201):
                        return True
            except Exception:
                pass

        if schema is None:
            if dimension is not None and metric is not None:
                schema = {
                    "components": [
                        {
                            "name": "default",
                            "metric": metric,
                            "full_dimension": dimension,
                            "weight": 1.0
                        }
                    ],
                    "encrypted": is_encrypted
                }
            else:
                raise ValueError("Either schema or both dimension and metric must be provided")

        if isinstance(schema, dict):
            proto_schema = hyperspace_pb2.CollectionSchema()
            proto_schema.encrypted = is_encrypted
            if "components" in schema:
                for c in schema["components"]:
                    dim = c.get("full_dimension") or c.get("fullDimension", 801)
                    comp = hyperspace_pb2.VectorComponent(
                        name=c["name"],
                        metric=c["metric"],
                        full_dimension=dim,
                        weight=c.get("weight", 1.0)
                    )
                    proto_schema.components.append(comp)
            pipeline_list = schema.get("cascade_pipeline") or schema.get("cascadePipeline", [])
            for p in pipeline_list:
                comp_name = p.get("component_name") or p.get("componentName", "default")
                cutoff = p.get("cutoff_dimension") or p.get("cutoffDimension", 129)
                store_ram = p.get("store_in_ram") if "store_in_ram" in p else p.get("storeInRam", True)
                rerank = p.get("rerank_top_k") or p.get("rerankTopK", 100)
                layer = hyperspace_pb2.MrlLayer(
                    component_name=comp_name,
                    cutoff_dimension=cutoff,
                    store_in_ram=store_ram,
                    rerank_top_k=rerank
                )
                proto_schema.cascade_pipeline.append(layer)
            schema = proto_schema

        req = hyperspace_pb2.CreateCollectionRequest(name=name, schema=schema)
        meta = list(self.metadata) if self.metadata else []
        meta.extend(create_collection_metadata(quantization, expected_vectors))
        try:
            self.stub.CreateCollection(req, metadata=meta)
            return True
        except grpc.RpcError as e:
            if "already exists" in (e.details() or ""):
                return False
            self._rpc_failed(e)
            return False

    def delete_collection(self, name: str) -> bool:
        req = hyperspace_pb2.DeleteCollectionRequest(name=name)
        try:
            resp = self.stub.DeleteCollection(req, metadata=self.metadata)
            return True
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def freeze_collection(self, name: str) -> str:
        req = hyperspace_pb2.FreezeCollectionRequest(name=name)
        try:
            resp = self.stub.FreezeCollection(req, metadata=self.metadata)
            return resp.status
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return f"Error: {e}"

    def unfreeze_collection(self, name: str) -> str:
        req = hyperspace_pb2.UnfreezeCollectionRequest(name=name)
        try:
            resp = self.stub.UnfreezeCollection(req, metadata=self.metadata)
            return resp.status
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return f"Error: {e}"

    def list_collections(self) -> List[Dict]:
        req = hyperspace_pb2.Empty()
        try:
            resp = self.stub.ListCollections(req, metadata=self.metadata)
            res = []
            for c in resp.collections:
                has_schema = False
                try:
                    has_schema = c.HasField("schema")
                except (ValueError, AttributeError):
                    has_schema = hasattr(c, "schema") and bool(c.schema)

                has_encrypted = False
                c_encrypted = False
                try:
                    if hasattr(c, "HasField") and c.HasField("encrypted"):
                        has_encrypted = True
                        c_encrypted = c.encrypted
                    elif hasattr(c, "encrypted"):
                        c_encrypted = bool(c.encrypted)
                except (ValueError, AttributeError):
                    c_encrypted = bool(getattr(c, "encrypted", False))

                schema_dict = self._schema_to_dict(c.schema) if has_schema else None
                schema_encrypted = schema_dict.get("encrypted", False) if schema_dict else False

                res.append({
                    "name": c.name,
                    "count": c.count,
                    "schema": schema_dict,
                    "encrypted": c_encrypted or schema_encrypted
                })
            return res
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def _schema_to_dict(self, schema: hyperspace_pb2.CollectionSchema) -> Dict:
        res = {
            "components": [
                {
                    "name": c.name,
                    "metric": c.metric,
                    "full_dimension": c.full_dimension,
                    "weight": c.weight
                }
                for c in schema.components
            ],
            "cascade_pipeline": [
                {
                    "component_name": p.component_name,
                    "cutoff_dimension": p.cutoff_dimension,
                    "store_in_ram": p.store_in_ram,
                    "rerank_top_k": p.rerank_top_k
                }
                for p in schema.cascade_pipeline
            ]
        }
        try:
            if schema.HasField("encrypted"):
                res["encrypted"] = schema.encrypted
        except (ValueError, AttributeError):
            if hasattr(schema, "encrypted"):
                res["encrypted"] = bool(schema.encrypted)
        return res

    def get_collection_stats(self, name: str) -> Dict:
        req = hyperspace_pb2.CollectionStatsRequest(name=name)
        try:
            resp = self.stub.GetCollectionStats(req, metadata=self.metadata)
            encrypted_val = False
            try:
                if resp.HasField("encrypted"):
                    encrypted_val = resp.encrypted
                elif resp.HasField("schema") and resp.schema.HasField("encrypted"):
                    encrypted_val = resp.schema.encrypted
            except (ValueError, AttributeError):
                encrypted_val = bool(getattr(resp, "encrypted", False))
            return {
                "count": resp.count,
                "indexing_queue": resp.indexing_queue,
                "disk_usage_bytes": resp.disk_usage_bytes,
                "ram_usage_bytes": resp.ram_usage_bytes,
                "active_tasks": resp.active_tasks,
                "schema": self._schema_to_dict(resp.schema) if resp.HasField("schema") else None,
                "encrypted": encrypted_val
            }
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return {}

    def configure(self, collection: str = "", ef_search: Optional[int] = None, ef_construction: Optional[int] = None, m: Optional[int] = None) -> bool:
        req = hyperspace_pb2.ConfigUpdate(collection=collection)
        if ef_search is not None:
            req.ef_search = ef_search
        if ef_construction is not None:
            req.ef_construction = ef_construction
        if m is not None:
            req.m = m
        try:
            resp = self.stub.Configure(req, metadata=self.metadata)
            return True
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def insert(self, id: int, vector: List[float] = None, document: str = None, payload: bytes = None, metadata: Dict[str, str] = None, typed_metadata: Dict[str, object] = None, collection: str = "", durability: int = Durability.DEFAULT) -> bool:
        if vector is None and document is not None:
            if self.embedder is None:
                raise ValueError("No embedder configured. Please pass 'vector' or init client with an embedder.")
            vector = self.embedder.encode(document)
        
        if vector is None:
             raise ValueError("Either 'vector' or 'document' must be provided.")
        vector = self._normalize_vector(vector)

        # Handle zero-knowledge encryption if collection key exists
        encrypted_payload = None
        metric = self._collection_metrics.get(collection, "l2")
        context = self._get_encryption_context(collection, len(vector), metric)
        
        if context:
            # 1. Inject deterministic anisotropic noise & project vector
            sigma = self._collection_noise_sigmas.get(collection, 0.02)
            if sigma > 0.0 and vector:
                vector = hs_math.inject_anisotropic_noise(vector, context["hmac_key"], sigma)
            vector = self._project_collection_vector(collection, vector, context, metric)
            
            # 2. Encrypt document or payload
            raw_payload = None
            if document is not None:
                raw_payload = document.encode('utf-8')
            elif payload is not None:
                raw_payload = payload
                
            if raw_payload is not None:
                encrypted_payload = crypto.encrypt_payload(raw_payload, context["aes_key"])
                
            # 3. Hash metadata keys and values
            encrypted_metadata = {}
            if metadata:
                for k, v in metadata.items():
                    ek = crypto.hash_metadata_key(k, context["hmac_key"])
                    ev = crypto.hash_metadata_value(v, context["hmac_key"])
                    encrypted_metadata[ek] = ev
            metadata = encrypted_metadata
            
            # Hash typed_metadata
            encrypted_typed_metadata = {}
            if typed_metadata:
                for k, v in typed_metadata.items():
                    ek = crypto.hash_metadata_key(k, context["hmac_key"])
                    ev = crypto.hash_metadata_value(v, context["hmac_key"])
                    mv = hyperspace_pb2.MetadataValue(string_value=ev)
                    encrypted_typed_metadata[ek] = mv
            typed_metadata = encrypted_typed_metadata
        else:
            if payload is not None:
                encrypted_payload = payload
            elif document is not None:
                encrypted_payload = document.encode('utf-8')

        req = hyperspace_pb2.InsertRequest(
            id=id,
            **self._vec_kwargs(vector),
            collection=collection,
            origin_node_id="",
            logical_clock=0,
            durability=durability
        )
        if encrypted_payload is not None:
            req.payload = encrypted_payload
            
        if metadata:
            req.metadata.update(metadata)
            
        if typed_metadata:
            if context:
                for k, mv in typed_metadata.items():
                    req.typed_metadata[k].CopyFrom(mv)
            else:
                for k, v in typed_metadata.items():
                    req.typed_metadata[k].CopyFrom(self._to_proto_metadata_value(v))
                    
        try:
            resp = self.stub.Insert(req, metadata=self.metadata)
            return resp.success
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def insert_text(self, id: int, text: str, metadata: Dict[str, str] = None, collection: str = "", durability: int = Durability.DEFAULT) -> bool:
        if collection in self.collection_keys:
            if self.embedder is None:
                raise ValueError("Cannot insert text into encrypted collection without an embedder. Please configure an embedder or use insert() directly with a vector.")
            vector = self.embedder.encode(text)
            return self.insert(id=id, vector=vector, document=text, metadata=metadata, collection=collection, durability=durability)

        req = hyperspace_pb2.InsertTextRequest(
            id=id,
            text=text,
            collection=collection,
            durability=durability
        )
        if metadata:
            req.metadata.update(metadata)
        try:
            resp = self.stub.InsertText(req, metadata=self.metadata)
            return resp.success
        except grpc.RpcError as e:
            err_str = str(e)
            if "Embedding engine disabled" in err_str or "UNIMPLEMENTED" in err_str or "FAILED_PRECONDITION" in err_str:
                vector = self.vectorize(text, metric="hybrid")
                if vector and len(vector) > 0:
                    return self.insert(id=id, vector=vector, document=text, metadata=metadata, collection=collection, durability=durability)
            self._rpc_failed(e)
            return False

    def delete(self, id: int, collection: str = "") -> bool:
        req = hyperspace_pb2.DeleteRequest(
            id=id,
            collection=collection
        )
        try:
            resp = self.stub.Delete(req, metadata=self.metadata)
            return resp.success
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def vectorize(self, text: str, metric: str = "l2") -> List[float]:
        req = hyperspace_pb2.VectorizeRequest(text=text, metric=metric)
        try:
            resp = self.stub.Vectorize(req, metadata=self.metadata)
            return list(resp.vector)
        except grpc.RpcError as e:
            if e.code() not in (grpc.StatusCode.UNIMPLEMENTED, grpc.StatusCode.FAILED_PRECONDITION):
                self._rpc_failed(e)
                return []
            vector = self._vectorize_over_http(text)
            if not vector:
                self._rpc_failed(e)
            return vector

    def _vectorize_over_http(self, text: str) -> List[float]:
        """Embedding services used when the server has no embedding engine.

        Text goes to the YAR cloud only if a key for it is configured (``YAR_API_KEY``,
        ``CDE_API_KEY`` or an ``sk_`` client key). The database key is never sent.
        """
        import json
        import urllib.request
        cloud_key = (
            os.environ.get("YAR_API_KEY")
            or os.environ.get("CDE_API_KEY")
            or (self.api_key if (self.api_key and self.api_key.startswith("sk_")) else None)
        )
        targets = [(f"http://{self.host.split(':')[0]}:8080/v1/embeddings", {})]
        if cloud_key:
            targets.insert(0, ("https://the.yar.ink/v1/embeddings", {"Authorization": f"Bearer {cloud_key}"}))
        data = json.dumps({"model": "v5_Light", "input": text}).encode("utf-8")
        for url, auth in targets:
            request = urllib.request.Request(url, data=data, headers={"Content-Type": "application/json", **auth})
            try:
                with urllib.request.urlopen(request, timeout=10) as response:
                    body = json.loads(response.read().decode("utf-8"))
                return body["data"][0]["embedding"]
            except (OSError, ValueError, KeyError, IndexError) as err:
                logger.debug("Embedding service %s: %s", url, err)
        return []

    def batch_insert(self, vectors: List[List[float]], ids: List[int], metadatas: List[Dict[str, str]] = None, typed_metadatas: List[Dict[str, object]] = None, collection: str = "", durability: int = Durability.DEFAULT) -> bool:
        if len(vectors) != len(ids):
             raise ValueError("Vectors and IDs length mismatch")
        
        proto_vectors = []
        if metadatas is None and typed_metadatas is None:
            for v, i in zip(vectors, ids):
                proto_vectors.append(hyperspace_pb2.VectorData(
                    **self._vec_kwargs(v),
                    id=i
                ))
        else:
            if metadatas is None:
                metadatas = [{} for _ in vectors]
            if typed_metadatas is None:
                typed_metadatas = [{} for _ in vectors]
            for v, i, m, tm in zip(vectors, ids, metadatas, typed_metadatas):
                if m:
                    vd = hyperspace_pb2.VectorData(
                        **self._vec_kwargs(v),
                        id=i,
                        metadata=m
                    )
                else:
                    vd = hyperspace_pb2.VectorData(
                        **self._vec_kwargs(v),
                        id=i
                    )
                if tm:
                    for k, val in tm.items():
                        vd.typed_metadata[k].CopyFrom(self._to_proto_metadata_value(val))
                proto_vectors.append(vd)

        req = hyperspace_pb2.BatchInsertRequest(
            collection=collection,
            vectors=proto_vectors,
            origin_node_id="",
            logical_clock=0,
            durability=durability
        )
        try:
            resp = self.stub.BatchInsert(req, metadata=self.metadata)
            return resp.success
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def search(self, vector: List[float] = None, query_text: str = None, top_k: int = 10, filter: Dict[str, str] = None, filters: List[Dict] = None, hybrid_query: str = None, hybrid_alpha: float = None, bm25: Dict = None, mrl_dimension: int = None, use_wasserstein: bool = None, collection: str = "", options: Dict = None, use_wave: bool = False, restart_factor: float = None, include_payload: bool = None, ef_search: Optional[int] = None, graph_depth: Optional[int] = None, graph_limit: Optional[int] = None) -> List[Dict]:
        if vector is None and query_text is not None:
            if self.embedder is None:
                raise ValueError("No embedder configured. Please pass 'vector' or init client with an embedder.")
            # For pure vector search using text query
            vector = self.embedder.encode(query_text)
            
        if hybrid_query is None and hybrid_alpha is not None and query_text is not None:
             hybrid_query = query_text
        
        if vector is None:
             raise ValueError("Either 'vector' or 'query_text' must be provided.")
        vector = self._normalize_vector(vector)

        # Zero-knowledge processing if key exists
        metric = self._collection_metrics.get(collection, "l2")
        context = self._get_encryption_context(collection, len(vector) if vector else None, metric)
        
        if context:
            # 1. Project search vector
            sigma = self._collection_noise_sigmas.get(collection, 0.02)
            if sigma > 0.0:
                vector = hs_math.inject_anisotropic_noise(vector, context["hmac_key"], sigma)
            vector = self._project_collection_vector(collection, vector, context, metric)
            
            # 2. Hash filter keys and values
            if filter:
                encrypted_filter = {}
                for k, v in filter.items():
                    ek = crypto.hash_metadata_key(k, context["hmac_key"])
                    ev = crypto.hash_metadata_value(v, context["hmac_key"])
                    encrypted_filter[ek] = ev
                filter = encrypted_filter
                
            if filters:
                filters = self._encrypt_filters(filters, context)

        proto_filters = [self._to_proto_filter(f) for f in filters] if filters else []

        if restart_factor is not None:
            if filter is None:
                filter = {}
            else:
                filter = dict(filter)
            filter["wave_restart_factor"] = str(restart_factor)

        req = hyperspace_pb2.SearchRequest(
            **self._vec_kwargs(vector),
            top_k=top_k,
            collection=collection,
            use_wave=use_wave,
            include_payload=include_payload if include_payload is not None else (True if context else False),
            **self._ef_kwargs(ef_search),
            **self._graph_kwargs(graph_depth, graph_limit),
        )
        if filter:
            req.filter.update(filter)
        if proto_filters:
            req.filters.extend(proto_filters)
        if hybrid_query is not None:
            if not context:
                req.hybrid_query = hybrid_query
        if hybrid_alpha is not None:
            if not context:
                req.hybrid_alpha = hybrid_alpha
        if mrl_dimension is not None:
            req.mrl_dimension = mrl_dimension
        if use_wasserstein is not None:
            req.use_wasserstein = use_wasserstein
        if options and "component_weights" in options:
             for k, v in options["component_weights"].items():
                 req.component_weights[k] = float(v)
            
        if bm25 is not None and not context:
            bm25_msg = hyperspace_pb2.Bm25Options()
            if "method" in bm25: bm25_msg.method = bm25["method"]
            if "k1" in bm25: bm25_msg.k1 = bm25["k1"]
            if "b" in bm25: bm25_msg.b = bm25["b"]
            if "delta" in bm25: bm25_msg.delta = bm25["delta"]
            if "language" in bm25: bm25_msg.language = bm25["language"]
            if "ngrams" in bm25: bm25_msg.ngrams = bm25["ngrams"]
            if "fusion_method" in bm25: bm25_msg.fusion_method = bm25["fusion_method"]
            req.bm25_options.CopyFrom(bm25_msg)
            
        try:
            resp = self.stub.Search(req, metadata=self.metadata)
            results = []
            for r in resp.results:
                item = {
                    "id": r.id,
                    "distance": r.distance,
                    "metadata": (dict(r.metadata) if r.metadata else {}),
                    "typed_metadata": self._typed_values(r.typed_metadata),
                }
                
                # Decrypt payload if context is active
                if hasattr(r, "payload") and r.payload:
                    if context:
                        try:
                            decrypted_payload = crypto.decrypt_payload(r.payload, context["aes_key"])
                            try:
                                item["payload"] = decrypted_payload.decode('utf-8')
                            except UnicodeDecodeError:
                                item["payload"] = decrypted_payload
                        except Exception:
                            item["payload"] = r.payload
                    else:
                        try:
                            item["payload"] = r.payload.decode('utf-8')
                        except UnicodeDecodeError:
                            item["payload"] = r.payload
                else:
                    item["payload"] = None
                    
                results.append(item)
            return results
        except grpc.RpcError as e:
            if use_wave and e.code() == grpc.StatusCode.FAILED_PRECONDITION and "Server-side wave search is disabled" in e.details():
                # AUTOMATIC FALLBACK to client-side multi-seed consensus wave search
                seeds = self.search(
                    vector=vector,
                    query_text=query_text,
                    top_k=5,
                    filter=filter,
                    filters=filters,
                    hybrid_query=hybrid_query,
                    hybrid_alpha=hybrid_alpha,
                    bm25=bm25,
                    mrl_dimension=mrl_dimension,
                    use_wasserstein=use_wasserstein,
                    collection=collection,
                    options=options,
                    use_wave=False,
                    ef_search=ef_search
                )
                if not seeds:
                    return []
                
                node_scores = {}
                node_metas = {}
                node_typed_metas = {}
                
                for seed in seeds:
                    seed_dist = seed.get("distance", 1.0)
                    seed_weight = 1.0 / (1.0 + seed_dist)
                    
                    traversed = self.traverse(
                        start_id=seed["id"],
                        max_depth=3,
                        max_nodes=top_k * 3,
                        traversal_mode=1,
                        collection=collection
                    )
                    
                    for rank_n, node in enumerate(traversed):
                        node_id = node["id"]
                        node_score = seed_weight * (1.0 / (1.0 + rank_n))
                        
                        node_scores[node_id] = node_scores.get(node_id, 0.0) + node_score
                        node_metas[node_id] = node.get("metadata", {})
                        node_typed_metas[node_id] = node.get("typed_metadata", {})
                        
                sorted_nodes = sorted(node_scores.items(), key=lambda x: x[1], reverse=True)
                
                return [
                    {
                        "id": node_id,
                        "distance": 1.0 / score - 1.0,
                        "metadata": node_metas[node_id],
                        "typed_metadata": node_typed_metas[node_id],
                        "payload": None
                    }
                    for node_id, score in sorted_nodes[:top_k]
                ]
            else:
                self._rpc_failed(e)
                return []

    def search_text(self, text: str, top_k: int = 10, filter: Dict[str, str] = None, filters: List[Dict] = None, hybrid_alpha: float = None, bm25: Dict = None, collection: str = "", ef_search: Optional[int] = None, graph_depth: Optional[int] = None, graph_limit: Optional[int] = None) -> List[Dict]:
        if collection in self.collection_keys:
            if self.embedder is None:
                raise ValueError("Cannot search text in encrypted collection without an embedder. Please configure an embedder or use search() directly with a vector.")
            return self.search(query_text=text, top_k=top_k, filter=filter, filters=filters, hybrid_alpha=hybrid_alpha, bm25=bm25, collection=collection, ef_search=ef_search, graph_depth=graph_depth, graph_limit=graph_limit)

        proto_filters = [self._to_proto_filter(f) for f in filters] if filters else []

        req = hyperspace_pb2.SearchTextRequest(
            text=text,
            top_k=top_k,
            collection=collection,
            **self._ef_kwargs(ef_search),
            **self._graph_kwargs(graph_depth, graph_limit),
        )
        if filter:
            req.filter.update(filter)
        if proto_filters:
            req.filters.extend(proto_filters)
            
        if hybrid_alpha is not None:
            req.hybrid_alpha = hybrid_alpha
            
        if bm25 is not None:
            bm25_msg = hyperspace_pb2.Bm25Options()
            if "method" in bm25: bm25_msg.method = bm25["method"]
            if "k1" in bm25: bm25_msg.k1 = bm25["k1"]
            if "b" in bm25: bm25_msg.b = bm25["b"]
            if "delta" in bm25: bm25_msg.delta = bm25["delta"]
            if "language" in bm25: bm25_msg.language = bm25["language"]
            if "ngrams" in bm25: bm25_msg.ngrams = bm25["ngrams"]
            if "fusion_method" in bm25: bm25_msg.fusion_method = bm25["fusion_method"]
            req.bm25_options.CopyFrom(bm25_msg)
            
        try:
            resp = self.stub.SearchText(req, metadata=self.metadata)
            return [
                {
                    "id": r.id,
                    "distance": r.distance,
                    "metadata": (dict(r.metadata) if r.metadata else {}),
                    "typed_metadata": self._typed_values(r.typed_metadata),
                    "payload": r.payload.decode('utf-8') if (hasattr(r, "payload") and r.payload) else None
                }
                for r in resp.results
            ]
        except grpc.RpcError as e:
            err_str = str(e)
            if "Embedding engine disabled" in err_str or "UNIMPLEMENTED" in err_str or "FAILED_PRECONDITION" in err_str:
                vector = self.vectorize(text, metric="hybrid")
                if vector and len(vector) > 0:
                    return self.search(vector=vector, top_k=top_k, filter=filter, filters=filters, collection=collection)
            self._rpc_failed(e)
            return []

    def search_batch(
        self,
        vectors: List[List[float]],
        top_k: int = 10,
        collection: str = "",
        ef_search: Optional[int] = None,
    ) -> List[List[Dict]]:
        searches = []
        for vector in vectors:
            searches.append(
                hyperspace_pb2.SearchRequest(
                    **self._vec_kwargs(vector),
                    top_k=top_k,
                    collection=collection,
                    **self._ef_kwargs(ef_search),
                )
            )
        req = hyperspace_pb2.BatchSearchRequest(searches=searches)
        try:
            resp = self.stub.SearchBatch(req, metadata=self.metadata)
            batch = []
            for search_resp in resp.responses:
                batch.append(
                    [
                        {
                            "id": r.id,
                            "distance": r.distance,
                            "metadata": (dict(r.metadata) if r.metadata else {}),
                            "typed_metadata": self._typed_values(r.typed_metadata),
                        }
                        for r in search_resp.results
                    ]
                )
            return batch
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def subscribe_to_events(self, types: Optional[List[str]] = None, collection: Optional[str] = None) -> Iterator[Dict]:
        req = hyperspace_pb2.EventSubscriptionRequest()
        if collection:
            req.collection = collection
        if types:
            for t in types:
                if t == "insert":
                    req.types.append(hyperspace_pb2.VECTOR_INSERTED)
                elif t == "delete":
                    req.types.append(hyperspace_pb2.VECTOR_DELETED)
        try:
            stream = self.stub.SubscribeToEvents(req, metadata=self.metadata)
            for ev in stream:
                payload = {}
                if ev.HasField("vector_inserted"):
                    payload = {
                        "id": ev.vector_inserted.id,
                        "collection": ev.vector_inserted.collection,
                        "logical_clock": ev.vector_inserted.logical_clock,
                        "origin_node_id": ev.vector_inserted.origin_node_id,
                        "metadata": dict(ev.vector_inserted.metadata),
                        "typed_metadata": self._typed_values(ev.vector_inserted.typed_metadata),
                    }
                elif ev.HasField("vector_deleted"):
                    payload = {
                        "id": ev.vector_deleted.id,
                        "collection": ev.vector_deleted.collection,
                        "logical_clock": ev.vector_deleted.logical_clock,
                        "origin_node_id": ev.vector_deleted.origin_node_id,
                    }
                yield {
                    "type": ev.type,
                    "payload": payload,
                }
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return

    def trigger_vacuum(self) -> bool:
        try:
            self.stub.TriggerVacuum(hyperspace_pb2.Empty(), metadata=self.metadata)
            return True
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def rebuild_index(self, collection: str, filter_query: Dict[str, object] = None) -> bool:
        req = hyperspace_pb2.RebuildIndexRequest(name=collection)
        if filter_query:
            fq = hyperspace_pb2.VacuumFilterQuery(
                key=str(filter_query.get("key", "")),
                op=str(filter_query.get("op", "")),
                value=float(filter_query.get("value", 0.0)),
            )
            req.filter_query.CopyFrom(fq)
        try:
            self.stub.RebuildIndex(req, metadata=self.metadata)
            return True
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def trigger_snapshot(self) -> bool:
        try:
            resp = self.stub.TriggerSnapshot(hyperspace_pb2.Empty(), metadata=self.metadata)
            return True
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False



    def get_digest(self, collection: str = "") -> Dict:
        req = hyperspace_pb2.DigestRequest(collection=collection)
        try:
            resp = self.stub.GetDigest(req, metadata=self.metadata)
            return {
                "logical_clock": resp.logical_clock,
                "state_hash": resp.state_hash,
                "count": resp.count
            }
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return {}

    def get_node(self, id: int, layer: int = 0, collection: str = "") -> Dict:
        req = hyperspace_pb2.GetNodeRequest(collection=collection, id=id, layer=layer)
        try:
            resp = self.stub.GetNode(req, metadata=self.metadata)
            return {
                "id": resp.id,
                "layer": resp.layer,
                "neighbors": list(resp.neighbors),
                "metadata": dict(resp.metadata),
                "typed_metadata": self._typed_values(resp.typed_metadata),
            }
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return {}

    def get_neighbors(self, id: int, layer: int = 0, limit: int = 64, offset: int = 0, collection: str = "") -> List[Dict]:
        req = hyperspace_pb2.GetNeighborsRequest(
            collection=collection, id=id, layer=layer, limit=limit, offset=offset
        )
        try:
            resp = self.stub.GetNeighbors(req, metadata=self.metadata)
            return [
                {
                    "id": n.id,
                    "layer": n.layer,
                    "neighbors": list(n.neighbors),
                    "metadata": dict(n.metadata),
                    "typed_metadata": self._typed_values(n.typed_metadata),
                }
                for n in resp.neighbors
            ]
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def get_concept_parents(self, id: int, layer: int = 0, limit: int = 32, collection: str = "") -> List[Dict]:
        req = hyperspace_pb2.GetConceptParentsRequest(
            collection=collection, id=id, layer=layer, limit=limit
        )
        try:
            resp = self.stub.GetConceptParents(req, metadata=self.metadata)
            return [
                {
                    "id": n.id,
                    "layer": n.layer,
                    "neighbors": list(n.neighbors),
                    "metadata": dict(n.metadata),
                    "typed_metadata": self._typed_values(n.typed_metadata),
                }
                for n in resp.parents
            ]
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def traverse(self, start_id: int, max_depth: int = 2, max_nodes: int = 256, layer: int = 0, traversal_mode: int = 0, filter: Dict[str, str] = None, filters: List[Dict] = None, collection: str = "") -> List[Dict]:
        req = hyperspace_pb2.TraverseRequest(
            collection=collection,
            start_id=start_id,
            max_depth=max_depth,
            max_nodes=max_nodes,
            layer=layer,
            traversal_mode=traversal_mode,
        )
        if filter:
            req.filter.update(filter)
        if filters:
            for f in filters:
                if f.get("type") == "match":
                    req.filters.append(
                        hyperspace_pb2.Filter(
                            match=hyperspace_pb2.Match(key=f["key"], value=f["value"])
                        )
                    )
                elif f.get("type") == "prefix":
                    req.filters.append(
                        hyperspace_pb2.Filter(
                            prefix=hyperspace_pb2.Prefix(key=f["key"], prefix=str(f["prefix"]))
                        )
                    )
                elif f.get("type") == "range":
                    kwargs = {"key": f["key"]}
                    if "gte" in f:
                        gte_val = f["gte"]
                        if isinstance(gte_val, int):
                            kwargs["gte"] = int(gte_val)
                        else:
                            kwargs["gte_f64"] = float(gte_val)
                    if "lte" in f:
                        lte_val = f["lte"]
                        if isinstance(lte_val, int):
                            kwargs["lte"] = int(lte_val)
                        else:
                            kwargs["lte_f64"] = float(lte_val)
                    req.filters.append(
                        hyperspace_pb2.Filter(range=hyperspace_pb2.Range(**kwargs))
                    )
        try:
            resp = self.stub.Traverse(req, metadata=self.metadata)
            return [
                {
                    "id": n.id,
                    "layer": n.layer,
                    "neighbors": list(n.neighbors),
                    "metadata": dict(n.metadata),
                    "typed_metadata": self._typed_values(n.typed_metadata),
                }
                for n in resp.nodes
            ]
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def find_semantic_clusters(self, layer: int = 0, min_cluster_size: int = 3, max_clusters: int = 32, max_nodes: int = 10000, collection: str = "") -> List[List[int]]:
        req = hyperspace_pb2.FindSemanticClustersRequest(
            collection=collection,
            layer=layer,
            min_cluster_size=min_cluster_size,
            max_clusters=max_clusters,
            max_nodes=max_nodes,
        )
        try:
            resp = self.stub.FindSemanticClusters(req, metadata=self.metadata)
            return [list(cluster.node_ids) for cluster in resp.clusters]
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def sync_handshake(self, collection: str, client_buckets: list, client_logical_clock: int = 0, client_count: int = 0) -> dict:
        """
        Initiate synchronization by sending local bucket hashes to the server.
        """
        if len(client_buckets) != 256:
            raise ValueError("client_buckets must contain exactly 256 elements")
            
        req = hyperspace_pb2.SyncHandshakeRequest(
            collection=collection,
            client_buckets=client_buckets,
            client_logical_clock=client_logical_clock,
            client_count=client_count
        )
        try:
            resp = self.stub.SyncHandshake(req, metadata=self.metadata)
            diff_buckets = [{"bucket_index": b.bucket_index, "server_hash": b.server_hash, "client_hash": b.client_hash} for b in resp.diff_buckets]
            return {
                "diff_buckets": diff_buckets,
                "server_logical_clock": resp.server_logical_clock,
                "server_count": resp.server_count,
                "in_sync": resp.in_sync
            }
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return {}

    def sync_pull(self, collection: str, bucket_indices: list):
        """
        Pull specific buckets from the remote server.
        Returns a generator yielding SyncVectorData dicts.
        """
        req = hyperspace_pb2.SyncPullRequest(
            collection=collection,
            bucket_indices=bucket_indices
        )
        try:
            for item in self.stub.SyncPull(req, metadata=self.metadata):
                yield {
                    "collection": item.collection,
                    "id": item.id,
                    "vector": list(item.vector),
                    "metadata": dict(item.metadata),
                    "bucket_index": item.bucket_index
                }
        except grpc.RpcError as e:
            self._rpc_failed(e)

    def exists(self, name: str) -> bool:
        try:
            self.get_collection_stats(name)
            return True
        except grpc.RpcError as e:
            if e.code() == grpc.StatusCode.NOT_FOUND or "not found" in str(e).lower():
                return False
            raise

    def get_metrics(self) -> Iterator[Dict]:
        req = hyperspace_pb2.MonitorRequest()
        try:
            stream = self.stub.Monitor(req, metadata=self.metadata)
            for ev in stream:
                yield {
                    "total_collections": ev.total_collections,
                    "total_vectors": ev.total_vectors,
                    "total_memory_mb": ev.total_memory_mb,
                    "qps": ev.qps,
                }
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return

    def search_multi_collection(self, query: List[float], collections: List[str], top_k: int = 10, ef_search: Optional[int] = None) -> Dict[str, List[Dict]]:
        req = hyperspace_pb2.SearchMultiCollectionRequest(
            collections=collections,
            **self._vec_kwargs(query),
            top_k=top_k,
            **self._ef_kwargs(ef_search)
        )
        try:
            resp = self.stub.SearchMultiCollection(req, metadata=self.metadata)
            result = {}
            for col_name, search_resp in resp.responses.items():
                result[col_name] = [
                    {
                        "id": r.id,
                        "distance": r.distance,
                        "metadata": (dict(r.metadata) if r.metadata else {}),
                        "typed_metadata": self._typed_values(r.typed_metadata)
                    }
                    for r in search_resp.results
                ]
            return result
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return {}

    def search_multi_collection_text(self, text: str, collections: List[str], top_k: int = 10, ef_search: Optional[int] = None) -> Dict[str, List[Dict]]:
        vector = self.vectorize(text)
        return self.search_multi_collection(vector, collections, top_k, ef_search=ef_search)

    def trigger_reconsolidation(self, collection: str, target_vector: List[float], learning_rate: float = 0.01) -> bool:
        req = hyperspace_pb2.ReconsolidationRequest(
            collection=collection,
            target_vector=self._normalize_vector(target_vector),
            learning_rate=learning_rate
        )
        try:
            self.stub.TriggerReconsolidation(req, metadata=self.metadata)
            return True
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False


    def predict_relation(self, id_a: int, id_b: int, collection: str = "", curvature: float = 1.0) -> List[float]:
        """
        Computes the semantic relation vector R such that A + R ≈ B.
        """
        pts = self.get_points([id_a, id_b], collection=collection)
        if len(pts) < 2:
            return []
        
        id_to_vec = {p["id"]: p["vector"] for p in pts}
        vec_a = id_to_vec[id_a]
        vec_b = id_to_vec[id_b]
        
        from .math import log_map
        return log_map(vec_a, vec_b, c=curvature)

    def close(self):
        for c in self.channels:
            try:
                c.close()
            except:
                pass

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        self.close()

    def get_points(self, ids: List[int], collection: str = "") -> List[Dict]:
        req = hyperspace_pb2.GetPointsRequest(collection=collection, ids=ids)
        try:
            resp = self.stub.GetPoints(req, metadata=self.metadata)
            return [
                {
                    "id": p.id,
                    "vector": list(p.vector),
                    "metadata": dict(p.metadata),
                    "typed_metadata": self._typed_values(p.typed_metadata)
                }
                for p in resp.points
            ]
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def get_subsumption_tree(self, root_id: int, max_depth: int = 3, collection: str = "") -> List[Dict]:
        """
        Returns a directed hierarchy tree starting from root_id.
        """
        req = hyperspace_pb2.GetSubsumptionTreeRequest(
            collection=collection,
            root_id=root_id,
            max_depth=max_depth
        )
        try:
            resp = self.stub.GetSubsumptionTree(req, metadata=self.metadata)
            return [
                {
                    "id": n.id,
                    "metadata": dict(n.metadata),
                    "edge_types": n.edge_types
                }
                for n in resp.nodes
            ]
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def explore_graph(self, start_id: int, max_depth: int = 2, max_nodes: int = 256, collection: str = "") -> Dict:
        """
        High-level wrapper that returns a JSON Ego-Graph for visualization.
        """
        req = hyperspace_pb2.TraverseRequest(
            collection=collection,
            start_id=start_id,
            max_depth=max_depth,
            max_nodes=max_nodes,
            traversal_mode=1, # DIFFUSIVE
            breadth_limit=10
        )
        try:
            resp = self.stub.Traverse(req, metadata=self.metadata)
            nodes = [
                {
                    "id": n.id,
                    "metadata": dict(n.metadata),
                    "edge_types": n.edge_types,
                    "neighbors": list(n.neighbors)
                }
                for n in resp.nodes
            ]
            return {
                "nodes": nodes,
                "center_id": start_id,
                "count": len(nodes)
            }
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return {}

    def link(
        self,
        source_id: int,
        target_id: int,
        relation: str = "OWNS",
        weight: float = 1.0,
        collection: str = "",
    ) -> bool:
        """
        Creates an explicit directed labeled edge between two nodes in the collection's topology.
        """
        edge = hyperspace_pb2.EdgeItem(
            source_id=source_id,
            target_id=target_id,
            relation=relation,
            weight=weight,
        )
        req = hyperspace_pb2.LinkRequest(
            collection=collection,
            edge=edge,
        )
        try:
            resp = self.stub.Link(req, metadata=self.metadata)
            return resp.status == "OK"
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def link_batch(
        self,
        edges: List[Dict[str, Union[int, str, float]]],
        collection: str = "",
    ) -> int:
        """
        Batch inserts multiple directed labeled edges into the collection's topology.
        
        Args:
            edges: List of dicts, e.g. [{"source_id": 1, "target_id": 2, "relation": "OWNS", "weight": 1.0}]
            collection: Target collection name
        """
        edge_items = [
            hyperspace_pb2.EdgeItem(
                source_id=e["source_id"],
                target_id=e["target_id"],
                relation=str(e.get("relation", "OWNS")),
                weight=float(e.get("weight", 1.0)),
            )
            for e in edges
        ]
        req = hyperspace_pb2.LinkBatchRequest(
            collection=collection,
            edges=edge_items,
        )
        try:
            resp = self.stub.LinkBatch(req, metadata=self.metadata)
            return resp.edges_linked
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return 0

    def get_edges(self, id: int, collection: str = "", limit: int = 1000) -> List[Dict]:
        """Your edges from and to a point (over the HTTP API), at most 1000: dicts with
        ``source_id``, ``target_id``, ``relation`` and ``weight``."""
        from urllib.parse import quote
        path = f"/api/collections/{quote(collection or 'default', safe='')}/graph/links"
        answer = self._http("GET", f"{path}?id={int(id)}&limit={int(limit)}")
        return answer["edges"] if answer else []

    def unlink(
        self,
        source_id: int,
        target_id: int,
        relation: str = "OWNS",
        collection: str = "",
    ) -> bool:
        """
        Deletes an explicit directed edge with 0 us invalidation lag.
        """
        req = hyperspace_pb2.UnlinkRequest(
            collection=collection,
            source_id=source_id,
            target_id=target_id,
            relation=relation,
        )
        try:
            resp = self.stub.Unlink(req, metadata=self.metadata)
            return resp.status == "OK"
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def induce_edges_from_metadata(
        self,
        rules: List[Dict[str, Union[str, float]]],
        collection: str = "",
    ) -> int:
        """
        Automatically induces explicit edges from existing metadata fields according to declarative rules.
        
        Rule types:
            - 'path_hierarchy': Infers tree parent-child links from paths like '/a/b/c' -> '/a/b'.
            - 'foreign_key': Links nodes referencing target entity IDs in metadata fields.
            - 'exact_match': Clusters nodes sharing the exact same metadata property.
        
        Args:
            rules: List of rule dicts:
                [
                    {
                        "field": "file_path",
                        "rule_type": "path_hierarchy",
                        "relation": "CONTAINS",
                        "weight": 1.0
                    },
                    {
                        "field": "parent_id",
                        "rule_type": "foreign_key",
                        "relation": "OWNS",
                        "weight": 1.0
                    }
                ]
            collection: Target collection name
        """
        rule_protos = [
            hyperspace_pb2.MetadataInductionRuleProto(
                field=r["field"],
                rule_type=r["rule_type"],
                target_field=r.get("target_field"),
                relation=str(r.get("relation", "OWNS")),
                weight=float(r["weight"]) if "weight" in r else None,
            )
            for r in rules
        ]
        req = hyperspace_pb2.InduceEdgesRequest(
            collection=collection,
            rules=rule_protos,
        )
        try:
            resp = self.stub.InduceEdgesFromMetadata(req, metadata=self.metadata)
            return resp.edges_created
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return 0

    def predict_momentum(self, trajectory_ids: List[int], steps: float = 1.0, collection: str = "", curvature: Optional[float] = None) -> List[float]:
        """
        Client-side trajectory prediction using Koopman/Riemannian math.
        Without `curvature`, vectors outside the unit ball are treated as Euclidean.
        """
        if len(trajectory_ids) < 2:
            return []
            
        pts = self.get_points(trajectory_ids, collection=collection)
        id_to_vec = {p["id"]: p["vector"] for p in pts}
        vectors = [id_to_vec[i] for i in trajectory_ids if i in id_to_vec]
        
        if len(vectors) < 2:
            return []
            
        from .math import fitting_curvature, koopman_extrapolate
        if curvature is None:
            curvature = fitting_curvature(vectors)
        return koopman_extrapolate(vectors[-2], vectors[-1], steps, c=curvature)

    def get_trust_score(self, trajectory_ids: List[int], collection: str = "", curvature: Optional[float] = None) -> float:
        """
        Evaluates the Lyapunov stability of a trajectory.
        Lower values mean more stable/reliable path.
        Without `curvature`, vectors outside the unit ball are treated as Euclidean.
        """
        pts = self.get_points(trajectory_ids, collection=collection)
        id_to_vec = {p["id"]: p["vector"] for p in pts}
        vectors = [id_to_vec[i] for i in trajectory_ids if i in id_to_vec]
        
        if len(vectors) < 3:
            return 0.0
            
        from .math import fitting_curvature, lyapunov_convergence
        if curvature is None:
            curvature = fitting_curvature(vectors)
        try:
            return lyapunov_convergence(vectors, c=curvature)
        except Exception:
            return 1.0 # Max chaos on error

    def update_payload(self, id: int, metadata: Dict[str, str], collection: str = "") -> bool:
        context = self._get_encryption_context(collection)
        if context:
            encrypted_metadata = {}
            for k, v in metadata.items():
                ek = crypto.hash_metadata_key(k, context["hmac_key"])
                ev = crypto.hash_metadata_value(v, context["hmac_key"])
                encrypted_metadata[ek] = ev
            metadata = encrypted_metadata

        req = hyperspace_pb2.UpdatePayloadRequest(id=id, metadata=metadata, collection=collection)
        try:
            resp = self.stub.UpdatePayload(req, metadata=self.metadata)
            return True
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return False

    def scroll(self, limit: int, offset: int = 0, filters: Optional[List[Dict]] = None, collection: str = "") -> List[Dict]:
        context = self._get_encryption_context(collection)
        if context and filters:
            filters = self._encrypt_filters(filters, context)
            
        req = hyperspace_pb2.ScrollRequest(limit=limit, offset=offset, collection=collection)
        if filters:
            req.filters.extend([self._to_proto_filter(f) for f in filters])
        try:
            resp = self.stub.Scroll(req, metadata=self.metadata)
            return [
                {
                    "id": p.id,
                    "vector": list(p.vector),
                    "metadata": dict(p.metadata),
                    "typed_metadata": self._typed_values(p.typed_metadata)
                }
                for p in resp.points
            ]
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return []

    def count(self, filters: Optional[List[Dict]] = None, collection: str = "") -> int:
        context = self._get_encryption_context(collection)
        if context and filters:
            filters = self._encrypt_filters(filters, context)
            
        req = hyperspace_pb2.CountRequest(collection=collection)
        if filters:
            req.filters.extend([self._to_proto_filter(f) for f in filters])
        try:
            resp = self.stub.Count(req, metadata=self.metadata)
            return resp.count
        except grpc.RpcError as e:
            self._rpc_failed(e)
            return 0

    def health_check(self) -> str:
        req = hyperspace_pb2.Empty()
        try:
            resp = self.stub.HealthCheck(req, metadata=self.metadata)
            return resp.status
        except grpc.RpcError:
            return "unreachable"

    def _http(self, method: str, path: str, payload: Optional[dict] = None):
        """Calls the HTTP API. Returns the decoded answer, or None after a failure that is logged
        because the client was created with raise_errors=False."""
        import json
        import urllib.request
        headers = {"Content-Type": "application/json"}
        if self.api_key:
            headers["x-api-key"] = self.api_key
        if self.user_id:
            headers["x-hyperspace-user-id"] = self.user_id
        data = None if payload is None else json.dumps(payload).encode("utf-8")
        req = urllib.request.Request(self.http_url + path, data=data, headers=headers, method=method)
        try:
            with urllib.request.urlopen(req) as response:
                body = response.read()
        except OSError as e:  # URLError and HTTPError are subclasses
            if self.raise_errors:
                raise
            logger.error("%s %s failed: %s", method, path, e)
            return None
        try:
            return json.loads(body) if body else {}
        except ValueError:  # some endpoints answer with a line of text
            return {"status": body.decode("utf-8", "replace")}

    @staticmethod
    def _cache_path(name: str, action: str) -> str:
        from urllib.parse import quote
        return f"/api/collections/{quote(name, safe='')}/cache/{action}"

    def get_cache_stats(self, name: str) -> dict:
        return self._http("GET", self._cache_path(name, "stats")) or {}

    def clear_cache(self, name: str) -> bool:
        return self._http("POST", self._cache_path(name, "clear"), {}) is not None

    def update_cache_config(self, name: str, policy: str, ann_threshold: Optional[float] = None) -> bool:
        payload = {"policy": policy}
        if ann_threshold is not None:
            payload["ann_threshold"] = ann_threshold
        return self._http("POST", self._cache_path(name, "config"), payload) is not None

    def start_run(self, session_id: str, task_description: str) -> bool:
        payload = {"session_id": session_id, "task_description": task_description}
        return self._http("POST", "/api/admin/runs/start", payload) is not None

    def step_run(self, session_id: str, x: float, y: float, metadata: Optional[dict] = None) -> bool:
        payload = {"session_id": session_id, "x": x, "y": y}
        if metadata is not None:
            payload["metadata"] = metadata
        return self._http("POST", "/api/admin/runs/step", payload) is not None

    def end_run(self, session_id: str, status: str, final_score: Optional[float] = None, lyapunov_stability: Optional[float] = None) -> bool:
        payload = {"session_id": session_id, "status": status}
        if final_score is not None:
            payload["final_score"] = final_score
        if lyapunov_stability is not None:
            payload["lyapunov_stability"] = lyapunov_stability
        return self._http("POST", "/api/admin/runs/end", payload) is not None

    def verify_generation(
        self,
        llm_answer: str,
        context_ids: List[str],
        collection: str = "",
        max_distance_threshold: Optional[float] = None,
        check_geodesic: bool = True,
    ) -> VerificationResult:
        """
        Mathematically verifies if the LLM's answer semantically breaks the topological/geometric
        boundaries of the source context.

        The server vectorizes the drafted LLM answer on the fly and evaluates geodesic paths
        and manifold boundaries relative to the provided source context chunks in the index.
        Geometric distance calculations and boundary verifications are performed opaquely
        by the server engine.

        Args:
            llm_answer (str): The response text drafted by the LLM.
            context_ids (List[str]): List of source context chunk identifiers (string IDs or UUIDs)
                used by the LLM to generate the answer.
            collection (str, optional): Target collection name. If empty, the server's default collection is used.
            max_distance_threshold (float, optional): Maximum acceptable geometric distance threshold.
            check_geodesic (bool, optional): Whether to verify geodesic paths in the context graph. Defaults to True.

        Returns:
            VerificationResult: A typed object containing `trust_score` (float 0.0-1.0) and
                `is_hallucination` (boolean) flag.
        """
        req = hyperspace_pb2.VerifyGenerationRequest(
            collection=collection,
            llm_answer=llm_answer,
            context_ids=context_ids,
            check_geodesic=check_geodesic,
        )
        if max_distance_threshold is not None:
            req.max_distance_threshold = max_distance_threshold

        resp = self.stub.VerifyGeneration(req, metadata=self.metadata)
        return VerificationResult(
            trust_score=float(resp.trust_score),
            is_hallucination=not resp.is_valid,
            is_valid=resp.is_valid,
            min_distance=float(resp.min_distance),
            avg_distance=float(resp.avg_distance),
            geodesic_distance=float(resp.geodesic_distance),
            geodesic_hops=int(resp.geodesic_hops),
            cone_satisfied=resp.cone_satisfied,
            details=resp.details,
            resolved_context_ids=list(resp.resolved_context_ids),
        )

    def _resolve_http_base_url(self, http_url: Optional[str] = None) -> str:
        if http_url:
            return http_url.rstrip("/")
        return self.http_url

    def list_extensions(self, http_url: Optional[str] = None) -> Dict:
        """
        Lists all registered Hyperspace PDK server-side extensions and their procedure schemas.
        Uses gRPC `ListExtensions` when available in generated stubs, with automatic HTTP fallback.
        """
        import json
        if hasattr(hyperspace_pb2, "ExtensionRequest") and hasattr(self.stub, "ListExtensions"):
            resp = self.stub.ListExtensions(hyperspace_pb2.Empty(), metadata=self.metadata)
            plugins = []
            for ext in resp.extensions:
                plugins.append({
                    "name": ext.name,
                    "version": ext.version,
                    "description": ext.description,
                    "author": ext.author,
                    "hooks": list(ext.hooks),
                    "procedures": [
                        {
                            "name": p.name,
                            "description": p.description,
                            "requires_collection": p.requires_collection,
                            "input_schema": json.loads(p.input_schema_json or "{}"),
                            "output_schema": json.loads(p.output_schema_json or "{}"),
                        }
                        for p in ext.procedures
                    ],
                })
            return {
                "pdk_version": getattr(resp, "pdk_version", "4.2.0"),
                "supported_metrics": list(getattr(resp, "supported_metrics", [])),
                "plugins": plugins,
            }

        import urllib.request
        base = self._resolve_http_base_url(http_url)
        req = urllib.request.Request(f"{base}/v1/extensions/schema", method="GET")
        if self.api_key:
            req.add_header("x-api-key", self.api_key)
        if self.user_id:
            req.add_header("x-hyperspace-user-id", self.user_id)
        with urllib.request.urlopen(req, timeout=15) as r:
            return json.loads(r.read().decode("utf-8"))

    def call_extension(
        self,
        plugin: str,
        method: str,
        payload: Optional[Dict] = None,
        collection: Optional[str] = None,
        http_url: Optional[str] = None,
    ) -> Dict:
        """
        Invokes a procedure on a server-side Hyperspace PDK plugin (`embed`, `git_ast`, `shield`, etc.).
        """
        import json
        body_dict = dict(payload or {})
        target_col = collection or body_dict.get("collection", "")
        if hasattr(hyperspace_pb2, "ExtensionRequest") and hasattr(self.stub, "CallExtension"):
            req = hyperspace_pb2.ExtensionRequest(
                plugin=plugin,
                method=method,
                collection=target_col or "",
                json_payload=json.dumps(body_dict),
            )
            resp = self.stub.CallExtension(req, metadata=self.metadata)
            if not resp.success:
                raise RuntimeError(f"Plugin {plugin}.{method} failed: {resp.error}")
            return json.loads(resp.json_result or "{}")

        import urllib.request
        base = self._resolve_http_base_url(http_url)
        if target_col:
            url = f"{base}/api/collections/{target_col}/ext/{plugin}/{method}"
        else:
            url = f"{base}/api/ext/{plugin}/{method}"
        data = json.dumps(body_dict).encode("utf-8")
        req = urllib.request.Request(url, data=data, method="POST")
        req.add_header("Content-Type", "application/json")
        if self.api_key:
            req.add_header("x-api-key", self.api_key)
        if self.user_id:
            req.add_header("x-hyperspace-user-id", self.user_id)
        with urllib.request.urlopen(req, timeout=30) as r:
            parsed = json.loads(r.read().decode("utf-8"))
            if isinstance(parsed, dict) and not parsed.get("success", True):
                raise RuntimeError(parsed.get("error", "Extension call failed"))
            return parsed.get("result", parsed) if isinstance(parsed, dict) else parsed


class _PluginProxy:
    """Dynamic proxy for a single Hyperspace PDK plugin (`client.ext.<plugin>.<method>(**kwargs)`)."""

    def __init__(self, client: HyperspaceClient, plugin_name: str):
        self._client = client
        self._plugin_name = plugin_name

    def __getattr__(self, method_name: str):
        def _invoke(collection: Optional[str] = None, http_url: Optional[str] = None, **kwargs):
            return self._client.call_extension(
                plugin=self._plugin_name,
                method=method_name,
                payload=kwargs,
                collection=collection,
                http_url=http_url,
            )
        return _invoke


class _ExtensionNamespace:
    """Adaptive namespace exposing installed server-side plugins via `client.ext.<plugin>.<method>(...)`."""

    def __init__(self, client: HyperspaceClient):
        self._client = client

    def __getattr__(self, plugin_name: str) -> _PluginProxy:
        return _PluginProxy(self._client, plugin_name)


def analyze_delta_hyperbolicity(vectors: List[List[float]], num_samples: int = 1000) -> (float, str):
    """
    Computes Gromov's delta-hyperbolicity of a dataset.
    A metric space is delta-hyperbolic if for any 4 points x,y,u,v:
    d(x,y) + d(u,v) <= max(d(x,u)+d(y,v), d(x,v)+d(y,u)) + 2*delta
    """
    import random
    import math

    if len(vectors) < 4:
        return 0.0, "euclidean"

    def l2_dist(a, b):
        return math.sqrt(sum((ax - bx) ** 2 for ax, bx in zip(a, b)))

    max_delta = 0.0
    for _ in range(num_samples):
        i, j, k, l = random.sample(range(len(vectors)), 4)
        
        d_ij = l2_dist(vectors[i], vectors[j])
        d_kl = l2_dist(vectors[k], vectors[l])
        
        d_ik = l2_dist(vectors[i], vectors[k])
        d_jl = l2_dist(vectors[j], vectors[l])
        
        d_il = l2_dist(vectors[i], vectors[l])
        d_jk = l2_dist(vectors[j], vectors[k])
        
        s1 = d_ij + d_kl
        s2 = d_ik + d_jl
        s3 = d_il + d_jk
        
        sums = sorted([s1, s2, s3], reverse=True)
        delta = (sums[0] - sums[1]) / 2.0
        if delta > max_delta:
            max_delta = delta

    # Recommendation heuristic
    if max_delta < 0.15:
        return max_delta, "lorentz"
    elif max_delta < 0.30:
        return max_delta, "poincare"
    else:
        return max_delta, "l2"
