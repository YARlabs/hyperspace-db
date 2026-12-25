import { countFiltered, insertBatch, scrollCollection } from "@/lib/api"

export interface Point {
    id: number
    vector: number[]
    metadata?: Record<string, string>
    typed_metadata?: Record<string, string | number | boolean>
}

const PAGE = 500
/** Below the server's default limit of 64 MB per request. */
const MAX_BATCH_CHARS = 16_000_000
const MAX_ID = 2 ** 32 - 1

/** JSON of a point. JavaScript has one number type; the string copy of a value in `metadata`
 *  tells the float 30.0 from the integer 30, which the server stores differently. */
function toJson(p: Point): string {
    const typed = Object.entries(p.typed_metadata ?? {}).map(([key, value]) => {
        const float = typeof value === "number" && p.metadata?.[key] === `${value}.0`
        return `${JSON.stringify(key)}:${float ? `${value}.0` : JSON.stringify(value)}`
    })
    const rest = JSON.stringify({ id: p.id, vector: p.vector, metadata: p.metadata })
    return `${rest.slice(0, -1)},"typed_metadata":{${typed.join(",")}}}`
}

/** Splits a file into lines without loading it as a whole. */
async function* lines(file: Blob): AsyncGenerator<string> {
    const reader = file.stream().pipeThrough(new TextDecoderStream()).getReader()
    let rest = ""
    for (;;) {
        const { done, value } = await reader.read()
        if (done) break
        const parts = (rest + value).split("\n")
        rest = parts.pop() ?? ""
        yield* parts
    }
    if (rest) yield rest
}

function parse(line: string, number: number, dimension?: number): Point {
    const fail = (why: string) => new Error(`Line ${number}: ${why}`)
    let row: any
    try {
        row = JSON.parse(line)
    } catch {
        throw fail("not valid JSON")
    }
    if (!Number.isInteger(row?.id) || row.id < 0 || row.id > MAX_ID) {
        throw fail(`"id" must be a whole number from 0 to ${MAX_ID}`)
    }
    if (!Array.isArray(row.vector) || !row.vector.length || !row.vector.every(Number.isFinite)) {
        throw fail(`"vector" must be a list of numbers`)
    }
    if (dimension && row.vector.length !== dimension) {
        throw fail(`the vector has ${row.vector.length} dimensions instead of ${dimension}`)
    }
    const metadata: Record<string, string> = {}
    const typed: Record<string, string | number | boolean> = { ...row.typed_metadata }
    for (const [key, value] of Object.entries(row.metadata ?? {})) {
        if (typeof value === "string") metadata[key] = value
        else if (typeof value === "number" || typeof value === "boolean") typed[key] = value
        else metadata[key] = JSON.stringify(value)
    }
    return { id: row.id, vector: row.vector, metadata, typed_metadata: typed }
}

/** Dimension of the first vector, for creating a collection. */
export async function firstDimension(file: Blob): Promise<number> {
    let number = 0
    for await (const line of lines(file)) {
        number++
        if (line.trim()) return parse(line, number).vector.length
    }
    throw new Error("The file is empty")
}

export async function importPoints(
    file: Blob,
    collection: string,
    dimension: number,
    onProgress: (done: number) => void,
): Promise<number> {
    let batch: Point[] = []
    let chars = 0
    let done = 0
    let number = 0
    const send = async () => {
        if (!batch.length) return
        try {
            await insertBatch(collection, `[${batch.map(toJson).join(",")}]`)
        } catch (e: any) {
            throw new Error(`${done} points were imported, then: ${e.response?.data || e.message}`)
        }
        done += batch.length
        batch = []
        chars = 0
        onProgress(done)
    }
    for await (const line of lines(file)) {
        number++
        if (!line.trim()) continue
        let point: Point
        try {
            point = parse(line, number, dimension)
        } catch (e: any) {
            throw new Error(`${e.message}. ${done} points before it were imported`)
        }
        batch.push(point)
        chars += line.length
        if (batch.length >= PAGE || chars >= MAX_BATCH_CHARS) await send()
    }
    await send()
    return done
}

export async function exportPoints(
    collection: string,
    onProgress: (done: number, total: number) => void,
): Promise<Blob> {
    const total: number = (await countFiltered(collection, {})).count
    const parts: string[] = []
    const seen = new Set<number>()
    for (let offset = 0; ; offset += PAGE) {
        const page: Point[] = await scrollCollection(collection, { limit: PAGE, offset })
        for (const p of page) {
            seen.add(p.id)
            parts.push(toJson(p) + "\n")
        }
        onProgress(seen.size, total)
        if (page.length < PAGE) break
    }
    if (seen.size < total) {
        throw new Error(`Only ${seen.size} of ${total} points could be read. Was the collection changed meanwhile? Try again`)
    }
    return new Blob(parts, { type: "application/x-ndjson" })
}
