import { Http } from "../http.ts"
import { type Source, type SourceInfo, type SourceOptions, type SourcePoint, UserError } from "../types.ts"

const METRICS: Record<string, string> = {
    cosine: "cosine",
    "l2-squared": "l2",
    dot: "dot",
    manhattan: "l1",
    hamming: "hamming",
}

export class Weaviate implements Source {
    readonly #http: Http
    readonly #class: string
    readonly #tenant: string | undefined
    #vector: string | undefined

    constructor(o: SourceOptions) {
        this.#http = new Http(o.url, { Authorization: o.apiKey && `Bearer ${o.apiKey}` })
        // Weaviate itself writes the first letter of a collection in upper case
        this.#class = o.collection.charAt(0).toUpperCase() + o.collection.slice(1)
        this.#tenant = o.namespace
        this.#vector = o.vector
    }

    async inspect(): Promise<SourceInfo> {
        const schema = await this.#http.get(`/v1/schema/${encodeURIComponent(this.#class)}`)
        if (schema.multiTenancyConfig?.enabled && !this.#tenant) {
            throw new UserError("The collection is divided into tenants. Choose one with --namespace")
        }
        let config = schema.vectorIndexConfig
        const named = Object.keys(schema.vectorConfig ?? {})
        if (named.length) {
            if (!this.#vector && named.length > 1) {
                throw new UserError(`Objects have several vectors. Choose one with --vector: ${named.join(", ")}`)
            }
            this.#vector ??= named[0]
            config = schema.vectorConfig[this.#vector]?.vectorIndexConfig
            if (!config) throw new UserError(`There is no vector "${this.#vector}", only: ${named.join(", ")}`)
        } else if (this.#vector) {
            throw new UserError("Objects have a single vector without a name: leave out --vector")
        }
        const tenant = this.#tenant ? `(tenant: ${JSON.stringify(this.#tenant)})` : ""
        const answer = await this.#http.post("/v1/graphql", {
            query: `{ Aggregate { ${this.#class}${tenant} { meta { count } } } }`,
        })
        const metric = config?.distance ?? "cosine"
        return {
            dimension: 0,
            metric: METRICS[metric] ?? null,
            sourceMetric: metric,
            count: answer.data?.Aggregate?.[this.#class]?.[0]?.meta?.count,
        }
    }

    async *batches(limit: number): AsyncGenerator<SourcePoint[]> {
        const query = new URLSearchParams({ class: this.#class, limit: String(limit), include: "vector" })
        if (this.#tenant) query.set("tenant", this.#tenant)
        // An empty `after` starts the cursor
        for (let after = ""; ; ) {
            query.set("after", after)
            const { objects } = await this.#http.get(`/v1/objects?${query}`)
            if (!objects?.length) return
            yield objects.map((o: any) => ({
                id: o.id,
                vector: this.#vector ? o.vectors?.[this.#vector] : o.vector,
                metadata: o.properties ?? {},
            }))
            after = objects.at(-1).id
        }
    }
}
