import { Http } from "../http.ts"
import { type Source, type SourceInfo, type SourceOptions, type SourcePoint, UserError } from "../types.ts"

const METRICS: Record<string, string> = { Cosine: "cosine", Euclid: "l2", Dot: "dot", Manhattan: "l1" }

export class Qdrant implements Source {
    readonly #http: Http
    readonly #path: string
    #vector: string | undefined

    constructor(o: SourceOptions) {
        this.#http = new Http(o.url, { "api-key": o.apiKey })
        this.#path = `/collections/${encodeURIComponent(o.collection)}`
        this.#vector = o.vector
    }

    async inspect(): Promise<SourceInfo> {
        const vectors = (await this.#http.get(this.#path)).result.config.params.vectors ?? {}
        let params = vectors
        if (typeof vectors.size !== "number") {
            const names = Object.keys(vectors)
            if (!names.length) throw new UserError("The collection has only sparse vectors, which cannot be copied")
            if (!this.#vector && names.length > 1) {
                throw new UserError(`Points have several vectors. Choose one with --vector: ${names.join(", ")}`)
            }
            this.#vector ??= names[0]
            params = vectors[this.#vector]
            if (!params) throw new UserError(`There is no vector "${this.#vector}", only: ${names.join(", ")}`)
        } else if (this.#vector) {
            throw new UserError("Points have a single vector without a name: leave out --vector")
        }
        if (params.multivector_config) throw new UserError("Vectors of vectors (multivectors) cannot be copied")
        const { count } = (await this.#http.post(`${this.#path}/points/count`, { exact: true })).result
        return {
            dimension: params.size,
            metric: METRICS[params.distance] ?? null,
            sourceMetric: params.distance,
            count,
        }
    }

    async *batches(limit: number): AsyncGenerator<SourcePoint[]> {
        let offset: string | number | undefined
        do {
            const { result } = await this.#http.post(`${this.#path}/points/scroll`, {
                limit,
                offset,
                with_payload: true,
                with_vector: this.#vector ? [this.#vector] : true,
            })
            yield result.points.map((p: any) => ({
                id: p.id,
                vector: this.#vector ? p.vector?.[this.#vector] : p.vector,
                metadata: p.payload ?? {},
            }))
            offset = result.next_page_offset ?? undefined
        } while (offset !== undefined)
    }
}
