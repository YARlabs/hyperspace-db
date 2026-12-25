import { IdMap } from "./ids.ts"
import { type TargetPoint, Target } from "./target.ts"
import { type Json, type Source, type SourceInfo, type SourcePoint, UserError } from "./types.ts"

export interface MigrateOptions {
    collection: string
    metric?: string
    quantization?: string
    batchSize: number
    /** Allows writing into a collection that already has points. */
    overwrite: boolean
    /** Metadata key that keeps the id of the source when it had to change. */
    idKey: string
    onStart?: (info: SourceInfo, metric: string) => void
    onProgress?: (done: number, total?: number) => void
}

export interface MigrateResult {
    points: number
    changedIds: number
}

function convert(point: SourcePoint, ids: IdMap, dimension: number, idKey: string): { point: TargetPoint; kept: boolean } {
    if (!Array.isArray(point.vector) || !point.vector.every(Number.isFinite)) {
        throw new UserError(`Point ${point.id} has no vector`)
    }
    if (point.vector.length !== dimension) {
        throw new UserError(`Point ${point.id} has ${point.vector.length} dimensions instead of ${dimension}`)
    }
    const { id, kept } = ids.assign(point.id)
    const metadata: Record<string, string> = {}
    const typed: Record<string, number | boolean> = {}
    for (const [key, value] of Object.entries<Json>(point.metadata)) {
        if (value === null || value === undefined) continue
        if (typeof value === "string") metadata[key] = value
        else if (typeof value === "number" || typeof value === "boolean") typed[key] = value
        else metadata[key] = JSON.stringify(value)
    }
    if (!kept) metadata[idKey] = String(point.id)
    return { point: { id, vector: point.vector, metadata, typed_metadata: typed }, kept }
}

export async function migrate(source: Source, target: Target, options: MigrateOptions): Promise<MigrateResult> {
    const name = options.collection
    const info = await source.inspect()
    const existing = await target.find(name)
    const metric = options.metric ?? info.metric ?? existing?.metric
    if (!metric) {
        throw new UserError(
            `The source compares vectors by "${info.sourceMetric}", which has no counterpart in HyperspaceDB. ` +
                `Choose one with --metric`,
        )
    }
    if (existing?.count && !options.overwrite) {
        throw new UserError(
            `Collection "${name}" already has ${existing.count} points, and points with the same id would be replaced. ` +
                `Choose another name with --to, or add --overwrite (also to repeat an interrupted import)`,
        )
    }
    if (existing && existing.metric !== metric) {
        throw new UserError(`Collection "${name}" uses the metric ${existing.metric}, not ${metric}`)
    }

    const ids = new IdMap()
    let dimension = existing?.dimension || info.dimension
    if (existing && info.dimension && info.dimension !== existing.dimension) {
        throw new UserError(`Collection "${name}" has ${existing.dimension} dimensions, the source has ${info.dimension}`)
    }
    let created = Boolean(existing)
    let points = 0
    let changedIds = 0
    options.onStart?.(info, metric)
    for await (const batch of source.batches(options.batchSize)) {
        if (!batch.length) continue
        dimension ||= batch[0].vector?.length ?? 0
        const rows = batch.map((p) => convert(p, ids, dimension, options.idKey))
        if (!created) {
            await target.create(name, { dimension, metric, quantization: options.quantization, expected: info.count })
            created = true
        }
        await target.insert(name, rows.map((r) => r.point))
        points += rows.length
        changedIds += rows.filter((r) => !r.kept).length
        options.onProgress?.(points, info.count)
    }
    if (!points) throw new UserError("The source has no points")

    if (info.count !== undefined && points < info.count) {
        throw new UserError(
            `Only ${points} of ${info.count} points could be read. If the source was not changed meanwhile, ` +
                `repeat the import with --overwrite`,
        )
    }
    const stored = await target.count(name)
    if (stored < points) throw new UserError(`${points} points were sent, but "${name}" has ${stored}`)
    return { points, changedIds }
}
