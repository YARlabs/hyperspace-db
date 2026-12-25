import { Http, HttpError } from "../http.ts"
import type { Source, SourceInfo, SourceOptions, SourcePoint } from "../types.ts"

const METRICS: Record<string, string> = { cosine: "cosine", l2: "l2", ip: "dot" }

export class Chroma implements Source {
    readonly #http: Http
    readonly #name: string
    readonly #tenant: string
    readonly #database: string
    /** Path of the collection by its id, known after `inspect`. */
    #path = ""

    constructor(o: SourceOptions) {
        this.#http = new Http(o.url, { "x-chroma-token": o.apiKey })
        this.#name = o.collection
        const [tenant, database] = o.database?.includes("/") ? o.database.split("/") : [undefined, o.database]
        this.#tenant = encodeURIComponent(tenant || "default_tenant")
        this.#database = encodeURIComponent(database || "default_database")
    }

    async inspect(): Promise<SourceInfo> {
        const name = encodeURIComponent(this.#name)
        const v2 = `/api/v2/tenants/${this.#tenant}/databases/${this.#database}/collections`
        let base = v2
        let found: any
        try {
            found = await this.#http.get(`${v2}/${name}`)
        } catch (e) {
            // Chroma before 0.6 has only the first version of the API
            if (!(e instanceof HttpError) || e.status !== 404) throw e
            base = "/api/v1/collections"
            try {
                found = await this.#http.get(`${base}/${name}?tenant=${this.#tenant}&database=${this.#database}`)
            } catch {
                throw e
            }
        }
        this.#path = `${base}/${found.id}`
        const config = found.configuration_json ?? {}
        const metric = config.hnsw?.space ?? config.spann?.space ?? found.metadata?.["hnsw:space"] ?? "l2"
        return {
            dimension: found.dimension ?? 0,
            metric: METRICS[metric] ?? null,
            sourceMetric: metric,
            count: await this.#http.get<number>(`${this.#path}/count`),
        }
    }

    async *batches(limit: number): AsyncGenerator<SourcePoint[]> {
        for (let offset = 0; ; offset += limit) {
            const page = await this.#http.post(`${this.#path}/get`, {
                limit,
                offset,
                include: ["embeddings", "metadatas", "documents"],
            })
            if (!page.ids.length) return
            yield page.ids.map((id: string, i: number) => {
                const document = page.documents?.[i]
                return {
                    id,
                    vector: page.embeddings[i],
                    metadata: { ...page.metadatas?.[i], ...(document == null ? {} : { document }) },
                }
            })
            if (page.ids.length < limit) return
        }
    }
}
