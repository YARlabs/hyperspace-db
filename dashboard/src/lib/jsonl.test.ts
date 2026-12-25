import { beforeEach, expect, test, vi } from "vitest"

const server = vi.hoisted(() => ({ points: new Map<number, any>(), requests: 0, count: undefined as number | undefined }))
vi.mock("@/lib/api", () => ({
    insertBatch: async (_name: string, vectors: string) => {
        server.requests++
        for (const p of JSON.parse(vectors)) server.points.set(p.id, p)
    },
    countFiltered: async () => ({ count: server.count ?? server.points.size }),
    scrollCollection: async (_name: string, { limit, offset }: { limit: number; offset: number }) =>
        [...server.points.values()].slice(offset, offset + limit),
}))

import { exportPoints, firstDimension, importPoints } from "./jsonl"

const file = (...lines: (object | string)[]) => new Blob([lines.map((l) => (typeof l === "string" ? l : JSON.stringify(l))).join("\n")])
const nothing = () => {}

beforeEach(() => {
    server.points.clear()
    server.requests = 0
    server.count = undefined
})

test("an exported file gives the same points back", async () => {
    for (let id = 0; id < 1201; id++) {
        server.points.set(id, { id, vector: [id, 0.5], metadata: { name: `ü "${id}"` }, typed_metadata: { year: id, yes: true } })
    }
    const before = [...server.points.values()]
    const blob = await exportPoints("c", nothing)
    server.points.clear()
    expect(await importPoints(blob, "c", 2, nothing)).toBe(1201)
    expect([...server.points.values()]).toEqual(before)
    expect(server.requests).toBe(3)
})

test("whole floats stay floats", async () => {
    server.points.set(1, { id: 1, vector: [1], metadata: { a: "30.0", b: "30" }, typed_metadata: { a: 30, b: 30 } })
    const text = await (await exportPoints("c", nothing)).text()
    expect(text).toContain(`"typed_metadata":{"a":30.0,"b":30}`)
})

test("plain metadata values become typed", async () => {
    await importPoints(file({ id: 1, vector: [1], metadata: { a: "x", b: 2, c: false, d: [1] } }), "c", 1, nothing)
    expect(server.points.get(1)).toEqual({ id: 1, vector: [1], metadata: { a: "x", d: "[1]" }, typed_metadata: { b: 2, c: false } })
})

test("a mistake names its line", async () => {
    const good = { id: 1, vector: [1, 2] }
    await expect(importPoints(file(good, "", "{"), "c", 2, nothing)).rejects.toThrow(/Line 3: not valid JSON/)
    await expect(importPoints(file({ id: -1, vector: [1, 2] }), "c", 2, nothing)).rejects.toThrow(/Line 1: "id"/)
    await expect(importPoints(file(good, { id: 2, vector: [1] }), "c", 2, nothing)).rejects.toThrow(/Line 2: .*1 dimensions instead of 2/)
    await expect(firstDimension(file(""))).rejects.toThrow(/empty/)
    expect(await firstDimension(file("", good))).toBe(2)
})

test("an incomplete export is an error", async () => {
    server.points.set(1, { id: 1, vector: [1] })
    server.count = 2
    await expect(exportPoints("c", nothing)).rejects.toThrow(/Only 1 of 2/)
})
