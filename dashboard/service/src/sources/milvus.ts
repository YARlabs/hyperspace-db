import { Http } from "../http.ts"
import { type Json, type Source, type SourceInfo, type SourceOptions, type SourcePoint, UserError } from "../types.ts"

const METRICS: Record<string, string> = { COSINE: "cosine", L2: "l2", IP: "dot" }

/** Through the REST API v2 of Milvus 2.4 and later, and of Zilliz Cloud. */
export class Milvus implements Source {
    readonly #http: Http
    readonly #target: { collectionName: string; dbName?: string }
    #vector: string | undefined
    #key = ""
    #keyIsText = false
    #integers = new Set<string>()
    #vectors = new Set<string>()

    constructor(o: SourceOptions) {
        this.#http = new Http(o.url, {
            Authorization: o.apiKey && `Bearer ${o.apiKey}`,
            // 64-bit numbers as text: JavaScript would round them
            "Accept-Type-Allow-Int64": "false",
        })
        this.#target = { collectionName: o.collection, dbName: o.database }
        this.#vector = o.vector
    }

    async inspect(): Promise<SourceInfo> {
        const about = await this.#call("collections/describe", {})
        const dense: any[] = []
        for (const field of about.fields) {
            if (field.primaryKey) {
                this.#key = field.name
                this.#keyIsText = field.type === "VarChar"
            }
            if (field.type === "Int64") this.#integers.add(field.name)
            if (/Vector$/.test(field.type)) this.#vectors.add(field.name)
            if (field.type === "FloatVector") dense.push(field)
        }
        const names = dense.map((f) => f.name)
        if (!names.length) throw new UserError("The collection has no FloatVector field")
        if (!this.#vector && names.length > 1) {
            throw new UserError(`There are several vectors. Choose one with --vector: ${names.join(", ")}`)
        }
        this.#vector ??= names[0]
        const field = dense.find((f) => f.name === this.#vector)
        if (!field) throw new UserError(`There is no FloatVector field "${this.#vector}", only: ${names.join(", ")}`)
        const dimension = Number(field.params?.find((p: any) => p.key === "dim")?.value ?? 0)
        const metric = about.indexes?.find((i: any) => i.fieldName === this.#vector)?.metricType ?? "unknown"
        const [row] = await this.#call("entities/query", { filter: "", outputFields: ["count(*)"] })
        return {
            dimension,
            metric: METRICS[metric] ?? null,
            sourceMetric: metric,
            count: Number(row["count(*)"]),
        }
    }

    async *batches(limit: number): AsyncGenerator<SourcePoint[]> {
        // offset + limit may not exceed 16384, so pages follow the primary key
        const literal = (key: string) => (this.#keyIsText ? JSON.stringify(key) : key)
        let filter = this.#keyIsText ? `${this.#key} >= ""` : `${this.#key} >= 0 || ${this.#key} < 0`
        for (;;) {
            const rows: any[] = await this.#call("entities/query", { filter, limit, outputFields: ["*"] })
            if (!rows.length) return
            const keys = rows.map((r) => String(r[this.#key]))
            yield rows.map((row, i) => ({ id: keys[i], vector: row[this.#vector!], metadata: this.#metadata(row) }))
            if (rows.length < limit) return
            const last = this.#keyIsText
                ? keys.reduce((a, b) => (Buffer.compare(Buffer.from(a), Buffer.from(b)) > 0 ? a : b))
                : keys.map(BigInt).reduce((a, b) => (a > b ? a : b)).toString()
            filter = `${this.#key} > ${literal(last)}`
        }
    }

    #metadata(row: Record<string, Json>): Record<string, Json> {
        const metadata: Record<string, Json> = {}
        for (const [name, value] of Object.entries(row)) {
            if (this.#vectors.has(name)) continue
            const number = Number(value)
            metadata[name] = this.#integers.has(name) && Number.isSafeInteger(number) ? number : value
        }
        return metadata
    }

    async #call(path: string, body: object): Promise<any> {
        const answer = await this.#http.post(`/v2/vectordb/${path}`, { ...this.#target, ...body })
        if (answer.code !== 0) throw new UserError(`Milvus: ${answer.message ?? JSON.stringify(answer)}`)
        return answer.data
    }
}
