import { Http } from "./http.ts"
import { UserError } from "./types.ts"

export interface TargetPoint {
    id: number
    vector: number[]
    metadata: Record<string, string>
    typed_metadata: Record<string, string | number | boolean>
}

/** Below the server's default limit of 64 MB per request. */
const MAX_BODY = 16_000_000

export class Target {
    readonly #http: Http

    constructor(url: string, apiKey?: string) {
        this.#http = new Http(url, { "x-api-key": apiKey })
    }

    async find(name: string): Promise<{ dimension: number; metric: string; count: number } | undefined> {
        const list = await this.#http.get<any[]>("/api/collections")
        if (!Array.isArray(list)) throw new UserError("The address does not answer like a HyperspaceDB HTTP port (50050)")
        const found = list.find((c) => c.name === name)
        return found && { dimension: found.dimension, metric: found.metric, count: found.count }
    }

    async create(name: string, options: { dimension: number; metric: string; quantization?: string; expected?: number }) {
        await this.#http.post("/api/collections", {
            name,
            dimension: options.dimension,
            metric: options.metric,
            quantization: options.quantization,
            expected_vectors: options.expected,
        })
    }

    async insert(name: string, points: TargetPoint[]) {
        let part: string[] = []
        let size = 0
        const send = async () => {
            if (!part.length) return
            await this.#http.post(`${this.#path(name)}/insert/batch`, `{"vectors":[${part.join(",")}]}`)
            part = []
            size = 0
        }
        for (const point of points) {
            const json = JSON.stringify(point)
            if (size + json.length > MAX_BODY) await send()
            part.push(json)
            size += json.length
        }
        await send()
    }

    async count(name: string): Promise<number> {
        return (await this.#http.post<{ count: number }>(`${this.#path(name)}/count`, {})).count
    }

    #path(name: string) {
        return `/api/collections/${encodeURIComponent(name)}`
    }
}

