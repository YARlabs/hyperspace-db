import assert from "node:assert/strict"
import { createServer } from "node:http"
import { type TestContext, test } from "node:test"
import { Http } from "../src/http.ts"
import { migrate, type MigrateOptions } from "../src/migrate.ts"
import { Target } from "../src/target.ts"
import type { Source, SourceInfo, SourcePoint } from "../src/types.ts"

type Handler = (method: string, path: string, body: any) => [status: number, answer: unknown]

async function serve(t: TestContext, handler: Handler): Promise<string> {
    const server = createServer(async (req, res) => {
        let text = ""
        for await (const chunk of req) text += chunk
        const [status, answer] = handler(req.method!, req.url!, text && JSON.parse(text))
        res.writeHead(status).end(JSON.stringify(answer))
    })
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve))
    t.after(() => server.close())
    return `http://127.0.0.1:${(server.address() as any).port}`
}

/** As much of HyperspaceDB as the importer uses. */
async function database(t: TestContext, collections: any[] = []) {
    const points = new Map<number, any>()
    const created: any[] = []
    const url = await serve(t, (method, path, body) => {
        if (path === "/api/collections" && method === "GET") return [200, collections]
        if (path === "/api/collections") return created.push(body), [201, null]
        if (path.endsWith("/count")) return [200, { count: points.size }]
        for (const point of body.vectors) points.set(point.id, point)
        return [200, null]
    })
    return { target: new Target(url), points, created }
}

const source = (points: SourcePoint[], info: Partial<SourceInfo> = {}): Source => ({
    inspect: async () => ({ dimension: 2, metric: "l2", sourceMetric: "l2", count: points.length, ...info }),
    async *batches(size) {
        for (let i = 0; i < points.length; i += size) yield points.slice(i, i + size)
    },
})
const point = (id: string | number, metadata: SourcePoint["metadata"] = {}, vector = [1, 2]) => ({ id, vector, metadata })
const options = (more: Partial<MigrateOptions> = {}): MigrateOptions => ({
    collection: "c",
    batchSize: 2,
    overwrite: false,
    idKey: "_source_id",
    ...more,
})

test("points keep their values and types", async (t) => {
    const { target, points, created } = await database(t)
    const metadata = { text: "a", number: 1.5, yes: true, nothing: null, list: ["x", 1], nested: { a: 1 } }
    const result = await migrate(source([point(1, metadata), point("b"), point(3)]), target, options())
    assert.deepEqual(result, { points: 3, changedIds: 1 })
    assert.deepEqual(created, [{ name: "c", dimension: 2, metric: "l2", expected_vectors: 3 }])
    assert.deepEqual(points.get(1), {
        id: 1,
        vector: [1, 2],
        metadata: { text: "a", list: '["x",1]', nested: '{"a":1}' },
        typed_metadata: { number: 1.5, yes: true },
    })
    assert.ok([...points.values()].some((p) => p.metadata._source_id === "b"))
})

test("an unknown metric must be chosen", async (t) => {
    const { target, created } = await database(t)
    const odd = source([point(1)], { metric: null, sourceMetric: "Odd" })
    await assert.rejects(migrate(odd, target, options()), /"Odd".*--metric/)
    assert.equal(created.length, 0)
    await migrate(odd, target, options({ metric: "cosine" }))
    assert.equal(created[0].metric, "cosine")
})

test("existing points are safe", async (t) => {
    const { target, points } = await database(t, [{ name: "c", dimension: 2, metric: "l2", count: 5 }])
    await assert.rejects(migrate(source([point(1)]), target, options()), /already has 5 points/)
    assert.equal(points.size, 0)
    await migrate(source([point(1)]), target, options({ overwrite: true }))
    assert.equal(points.size, 1)
})

test("a collection that does not fit is refused", async (t) => {
    const { target } = await database(t, [{ name: "c", dimension: 3, metric: "cosine", count: 0 }])
    await assert.rejects(migrate(source([point(1)]), target, options()), /uses the metric cosine/)
    await assert.rejects(migrate(source([point(1)]), target, options({ metric: "cosine" })), /has 3 dimensions/)
})

test("missing and broken points are reported", async (t) => {
    const { target } = await database(t)
    await assert.rejects(migrate(source([point(1)], { count: 2 }), target, options()), /Only 1 of 2/)
    await assert.rejects(migrate(source([]), target, options()), /no points/)
    await assert.rejects(migrate(source([point(1, {}, [1])]), target, options()), /1 dimensions instead of 2/)
    const without = { id: 7, metadata: {} } as unknown as SourcePoint
    await assert.rejects(migrate(source([without]), target, options()), /Point 7 has no vector/)
})

test("requests are repeated after errors that pass", async (t) => {
    let calls = 0
    const url = await serve(t, () => (++calls < 3 ? [calls === 1 ? 429 : 503, "busy"] : [200, "done"]))
    assert.equal(await new Http(url, {}, 1).get("/"), "done")
    assert.equal(calls, 3)
})

test("other errors are not", async (t) => {
    let calls = 0
    const url = await serve(t, () => (calls++, [401, "no key"]))
    await assert.rejects(new Http(url, {}, 1).get("/x?secret=1"), (e: Error) => /401.*no key/.test(e.message) && !/secret/.test(e.message))
    assert.equal(calls, 1)
})
