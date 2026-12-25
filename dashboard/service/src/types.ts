export type Json = string | number | boolean | null | Json[] | { [key: string]: Json }

export interface SourcePoint {
    id: string | number
    vector: number[]
    metadata: Record<string, Json>
}

export interface SourceInfo {
    /** 0 when the source does not tell; the first vector decides then. */
    dimension: number
    /** Name used by HyperspaceDB, or `null` with `sourceMetric` saying what the source has. */
    metric: string | null
    sourceMetric: string
    /** Number of points, if the source can tell. */
    count?: number
}

export interface Source {
    inspect(): Promise<SourceInfo>
    batches(size: number): AsyncGenerator<SourcePoint[]>
}

export interface SourceOptions {
    url: string
    apiKey?: string
    collection: string
    /** Name of the vector to copy when points have several. */
    vector?: string
    /** Pinecone namespace, Weaviate tenant. */
    namespace?: string
    /** Chroma `tenant/database`, Milvus database. */
    database?: string
}

/** An error the user can act on; shown without a stack trace. */
export class UserError extends Error {}
