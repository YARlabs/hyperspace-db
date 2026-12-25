import { Http } from "../http.ts"
import { type Source, type SourceInfo, type SourceOptions, type SourcePoint, UserError } from "../types.ts"

/** Another HyperspaceDB server through its HTTP port. */
export class Hyperspace implements Source {
    readonly #http: Http
    readonly #name: string

    constructor(o: SourceOptions) {
        this.#http = new Http(o.url, { "x-api-key": o.apiKey })
        this.#name = o.collection
    }

    async inspect(): Promise<SourceInfo> {
        const list = await this.#http.get<any[]>("/api/collections")
        const found = list.find((c) => c.name === this.#name)
        if (!found) throw new UserError(`There is no collection "${this.#name}"`)
        const { count } = await this.#http.post(this.#path("count"), {})
        return { dimension: found.dimension, metric: found.metric, sourceMetric: found.metric, count }
    }

    async *batches(size: number): AsyncGenerator<SourcePoint[]> {
        const limit = Math.min(size, 1000)
        for (let offset = 0; ; offset += limit) {
            const page = await this.#http.post<any[]>(this.#path("scroll"), { limit, offset })
            yield page.map((p) => ({ id: p.id, vector: p.vector, metadata: { ...p.metadata, ...p.typed_metadata } }))
            if (page.length < limit) return
        }
    }

    #path(action: string) {
        return `/api/collections/${encodeURIComponent(this.#name)}/${action}`
    }
}
