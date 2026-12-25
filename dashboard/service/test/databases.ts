/** Copies test points out of real databases. Needs them running, see README.md:
 *    node test/databases.ts [qdrant chroma ...]
 *  Addresses come from `<NAME>_URL`, HyperspaceDB from HYPERSPACE_URL and HYPERSPACE_API_KEY. */
import assert from "node:assert/strict"
import { Http } from "../src/http.ts"
import { migrate } from "../src/migrate.ts"
import { SOURCES } from "../src/sources/index.ts"
import { Target } from "../src/target.ts"

const COUNT = 1203
const DIMENSION = 8
const hyperspace = process.env.HYPERSPACE_URL ?? "http://localhost:50050"
const key = process.env.HYPERSPACE_API_KEY
const own = new Http(hyperspace, { "x-api-key": key })
const run = Date.now().toString(36)
const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms))

const range = [...Array(COUNT).keys()]
const vector = (i: number) => Array.from({ length: DIMENSION }, (_, d) => Math.fround(Math.sin(i * (d + 1)) + 1.5))
const uuid = (i: number) => `00000000-0000-4000-8000-${i.toString(16).padStart(12, "0")}`
const properties = (i: number) => ({ title: `Point "${i}" ü`, number: i, half: i + 0.5, even: i % 2 === 0 })
const parts = <T>(list: T[], size: number) =>
    Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, (i + 1) * size))

interface Case {
    /** Id of point `i` in the source. */
    id: (i: number) => string | number
    fill: (http: Http, name: string) => Promise<void>
}

const CASES: Record<string, Case> = {
    qdrant: {
        id: (i) => (i % 2 ? uuid(i) : i),
        async fill(_, name) {
            const url = process.env.QDRANT_URL ?? SOURCES.qdrant.url
            const put = async (path: string, body: object) => {
                const headers = { "Content-Type": "application/json" }
                const res = await fetch(url + path, { method: "PUT", headers, body: JSON.stringify(body) })
                assert.ok(res.ok, await res.text())
            }
            await put(`/collections/${name}`, { vectors: { size: DIMENSION, distance: "Euclid" } })
            const points = range.map((i) => ({ id: this.id(i), vector: vector(i), payload: properties(i) }))
            await put(`/collections/${name}/points?wait=true`, { points })
        },
    },
    chroma: {
        id: (i) => `doc-${i}`,
        async fill(http, name) {
            const base = "/api/v2/tenants/default_tenant/databases/default_database/collections"
            const { id } = await http.post(base, { name, configuration: { hnsw: { space: "l2" } } })
            for (const part of parts(range, 300)) {
                await http.post(`${base}/${id}/add`, {
                    ids: part.map(this.id),
                    embeddings: part.map(vector),
                    metadatas: part.map(properties),
                    documents: part.map((i) => `Text ${i}`),
                })
            }
        },
    },
    weaviate: {
        id: uuid,
        async fill(http, name) {
            await http.post("/v1/schema", {
                class: name,
                vectorizer: "none",
                vectorIndexConfig: { distance: "l2-squared" },
                properties: [
                    { name: "title", dataType: ["text"] },
                    { name: "number", dataType: ["int"] },
                    { name: "half", dataType: ["number"] },
                    { name: "even", dataType: ["boolean"] },
                ],
            })
            const objects = range.map((i) => ({ class: name, id: uuid(i), vector: vector(i), properties: properties(i) }))
            const answer = await http.post("/v1/batch/objects", { objects })
            for (const o of answer) assert.equal(o.result.errors, undefined)
        },
    },
    pinecone: {
        id: (i) => `v/${i}&x`,
        async fill(http, name) {
            const spec = { serverless: { cloud: "aws", region: "us-east-1" } }
            await http.post("/indexes", { name, dimension: DIMENSION, metric: "euclidean", spec })
            await pause(1000)
            const { host } = await http.get(`/indexes/${name}`)
            const data = new Http(/^http/.test(host) ? host : `http://${host}`)
            for (const part of parts(range, 200)) {
                const vectors = part.map((i) => ({ id: this.id(i), values: vector(i), metadata: properties(i) }))
                await data.post("/vectors/upsert", { vectors })
            }
            await pause(1000)
        },
    },
    milvus: {
        // Does not fit a JavaScript number
        id: (i) => String(9007199254740993n + BigInt(i)),
        async fill(http, name) {
            const call = async (path: string, body: object) => {
                const answer = await http.post(`/v2/vectordb/${path}`, body)
                assert.equal(answer.code, 0, answer.message)
            }
            await call("collections/create", {
                collectionName: name,
                schema: {
                    autoID: false,
                    enableDynamicField: true,
                    fields: [
                        { fieldName: "key", dataType: "Int64", isPrimary: true },
                        { fieldName: "embedding", dataType: "FloatVector", elementTypeParams: { dim: DIMENSION } },
                        { fieldName: "title", dataType: "VarChar", elementTypeParams: { max_length: 100 } },
                    ],
                },
                indexParams: [{ fieldName: "embedding", indexName: "e", metricType: "L2", params: { index_type: "AUTOINDEX" } }],
                params: { consistencyLevel: "Strong" },
            })
            // As text the ids keep all digits in JSON
            const data = range.map((i) => ({ key: this.id(i), embedding: vector(i), ...properties(i) }))
            await call("entities/insert", { collectionName: name, data })
        },
    },
    hyperspace: {
        id: (i) => i,
        async fill(http, name) {
            await http.post("/api/collections", { name, dimension: DIMENSION, metric: "l2" })
            const vectors = range.map((i) => {
                const { title, ...typed_metadata } = properties(i)
                return { id: i, vector: vector(i), metadata: { title }, typed_metadata }
            })
            await http.post(`/api/collections/${name}/insert/batch`, { vectors })
        },
    },
}

async function check(kind: string) {
    const test = CASES[kind]
    const url = process.env[`${kind.toUpperCase()}_URL`] ?? SOURCES[kind].url
    const apiKey = kind === "hyperspace" ? key : process.env.SOURCE_API_KEY
    const name = kind === "weaviate" ? `Import${run}` : `import${run}`
    await test.fill(kind === "hyperspace" ? own : new Http(url), name)

    const target = new Target(hyperspace, key)
    const collection = `from_${kind}_${run}`
    const options = { collection, batchSize: 250, overwrite: false, idKey: "_source_id" }
    const source = () => SOURCES[kind].open({ url, apiKey, collection: name })
    const result = await migrate(source(), target, options)
    assert.equal(result.points, COUNT)

    const stored: any[] = []
    for (let offset = 0; offset < COUNT; offset += 1000) {
        stored.push(...(await own.post<any[]>(`/api/collections/${collection}/scroll`, { limit: 1000, offset })))
    }
    assert.equal(stored.length, COUNT)
    const byId = new Map(stored.map((p) => [String(p.metadata._source_id ?? p.id), p]))
    for (const i of range) {
        const point = byId.get(String(test.id(i)))
        assert.ok(point, `point ${test.id(i)} is missing`)
        vector(i).forEach((x, d) => assert.ok(Math.abs(x - point.vector[d]) < 1e-6))
        const { title, ...typed } = properties(i)
        assert.equal(point.metadata.title, title)
        for (const [name, value] of Object.entries(typed)) assert.equal(point.typed_metadata[name], value, name)
        if (kind === "chroma") assert.equal(point.metadata.document, `Text ${i}`)
    }

    await assert.rejects(migrate(source(), target, options), /already has/)
    await migrate(source(), target, { ...options, overwrite: true })
    assert.equal(await target.count(collection), COUNT, "a repeated import gives the same ids")
    console.log(`${kind}: ok`)
}

const chosen = process.argv.slice(2)
for (const kind of chosen.length ? chosen : Object.keys(CASES)) {
    await check(kind).catch((e) => {
        console.error(`${kind}: ${e.stack}`)
        process.exitCode = 1
    })
}
