import { Http } from "../http.ts"
import { type Source, type SourceInfo, type SourceOptions, type SourcePoint, UserError } from "../types.ts"

const METRICS: Record<string, string> = { cosine: "cosine", euclidean: "l2", dotproduct: "dot" }
const PAGE = 100
/** Ids go into the address, which must stay short. */
const MAX_QUERY = 4000

export class Pinecone implements Source {
    readonly #control: Http
    readonly #headers: Record<string, string | undefined>
    readonly #index: string
    readonly #namespace: string
    readonly #secure: boolean
    #data!: Http

    constructor(o: SourceOptions) {
        this.#headers = { "Api-Key": o.apiKey, "X-Pinecone-API-Version": "2025-04" }
        this.#control = new Http(o.url, this.#headers)
        this.#secure = o.url.startsWith("https:")
        this.#index = o.collection
        this.#namespace = o.namespace ?? ""
    }

    async inspect(): Promise<SourceInfo> {
        const index = await this.#control.get(`/indexes/${encodeURIComponent(this.#index)}`)
        if (index.vector_type === "sparse") throw new UserError("Sparse indexes cannot be copied")
        const host = /^https?:/.test(index.host) ? index.host : `${this.#secure ? "https" : "http"}://${index.host}`
        this.#data = new Http(host, this.#headers)
        const { namespaces = {} } = await this.#data.post("/describe_index_stats", {})
        const counts = new Map<string, number>()
        for (const [name, stats] of Object.entries<any>(namespaces)) {
            const key = name === "__default__" ? "" : name
            counts.set(key, stats.vectorCount ?? 0)
        }
        const count = counts.get(this.#namespace)
        if (!count && counts.size) {
            const names = [...counts.keys()].map((n) => n || "(default)").join(", ")
            throw new UserError(`Namespace "${this.#namespace || "(default)"}" is empty. Choose one with --namespace: ${names}`)
        }
        // The number is only eventually exact, so it is not used to tell whether all was read
        return { dimension: index.dimension, metric: METRICS[index.metric] ?? null, sourceMetric: index.metric }
    }

    async *batches(size: number): AsyncGenerator<SourcePoint[]> {
        const namespace = encodeURIComponent(this.#namespace)
        let token: string | undefined
        do {
            const page = await this.#data.get(
                `/vectors/list?limit=${Math.min(size, PAGE)}&namespace=${namespace}` +
                    (token ? `&paginationToken=${encodeURIComponent(token)}` : ""),
            )
            const ids: string[] = (page.vectors ?? []).map((v: any) => v.id)
            const points: SourcePoint[] = []
            for (const query of queries(ids)) {
                const { vectors } = await this.#data.get(`/vectors/fetch?namespace=${namespace}${query}`)
                for (const [id, v] of Object.entries<any>(vectors)) {
                    points.push({ id, vector: v.values, metadata: v.metadata ?? {} })
                }
            }
            yield points
            token = page.pagination?.next
        } while (token)
    }
}

function* queries(ids: string[]): Generator<string> {
    let query = ""
    for (const id of ids) {
        const part = `&ids=${encodeURIComponent(id)}`
        if (query && query.length + part.length > MAX_QUERY) {
            yield query
            query = ""
        }
        query += part
    }
    if (query) yield query
}
