import type { Source, SourceOptions } from "../types.ts"
import { Chroma } from "./chroma.ts"
import { Hyperspace } from "./hyperspace.ts"
import { Milvus } from "./milvus.ts"
import { Pinecone } from "./pinecone.ts"
import { Qdrant } from "./qdrant.ts"
import { Weaviate } from "./weaviate.ts"

export const SOURCES: Record<string, { url: string; open: (options: SourceOptions) => Source }> = {
    qdrant: { url: "http://localhost:6333", open: (o) => new Qdrant(o) },
    chroma: { url: "http://localhost:8000", open: (o) => new Chroma(o) },
    pinecone: { url: "https://api.pinecone.io", open: (o) => new Pinecone(o) },
    weaviate: { url: "http://localhost:8080", open: (o) => new Weaviate(o) },
    milvus: { url: "http://localhost:19530", open: (o) => new Milvus(o) },
    hyperspace: { url: "http://localhost:50050", open: (o) => new Hyperspace(o) },
}
