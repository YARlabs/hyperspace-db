import assert from "node:assert/strict"
import { test } from "node:test"
import { IdMap } from "../src/ids.ts"

test("whole numbers in range stay, as text too", () => {
    const ids = new IdMap()
    assert.deepEqual(ids.assign(0), { id: 0, kept: true })
    assert.deepEqual(ids.assign("42"), { id: 42, kept: true })
    assert.deepEqual(ids.assign(4294967295), { id: 4294967295, kept: true })
})

test("everything else gets a number of its own", () => {
    const ids = new IdMap()
    for (const id of ["007", "-1", "1.5", 1.5, -1, 4294967296, "4294967296", "", "a", "ü"]) {
        const got = ids.assign(id)
        assert.equal(got.kept, false, String(id))
        assert.ok(Number.isInteger(got.id) && got.id >= 0 && got.id < 2 ** 32)
    }
})

test("an occupied number is never given twice", () => {
    const ids = new IdMap()
    const hashed = ids.assign("a").id
    const next = ids.assign(hashed)
    assert.deepEqual(next, { id: hashed + 1, kept: false })

    const many = new IdMap()
    const seen = new Set<number>()
    // By the birthday bound 200 000 hashes of 32 bits have about 5 collisions
    for (let i = 0; i < 200_000; i++) seen.add(many.assign(`document-${i}`).id)
    assert.equal(seen.size, 200_000)
})

test("the same ids in the same order get the same numbers", () => {
    const run = () => {
        const ids = new IdMap()
        return ["x", 5, "y", "5", "x"].map((id) => ids.assign(id).id)
    }
    assert.deepEqual(run(), run())
})
