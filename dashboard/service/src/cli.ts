#!/usr/bin/env node
import { parseArgs } from "node:util"
import { migrate } from "./migrate.ts"
import { SOURCES } from "./sources/index.ts"
import { Target } from "./target.ts"
import { UserError } from "./types.ts"

const HELP = `Copies a collection from another vector database into HyperspaceDB.

  node src/cli.ts <source> <collection> [options]

Sources: ${Object.keys(SOURCES).join(", ")}

  --url <address>         Source server (default: the usual local port; Pinecone's cloud)
  --hyperspace <address>  HTTP port of HyperspaceDB (default: http://localhost:50050)
  --to <name>             Collection in HyperspaceDB (default: same name)
  --metric <name>         cosine, l2, dot, l1, ... (default: as in the source)
  --quantization <mode>   Compression of a new collection (default: the server's)
  --vector <name>         Which vector to copy when points have several
  --namespace <name>      Pinecone namespace or Weaviate tenant
  --database <name>       Milvus database, Chroma database or tenant/database
  --batch <n>             Points per request (default: 500)
  --id-key <name>         Metadata key for ids that had to change (default: _source_id)
  --overwrite             Write into a collection that already has points

Keys are read from the environment, so they do not end up in the shell history:
  SOURCE_API_KEY          Key of the source (Milvus: token or user:password)
  HYPERSPACE_API_KEY      Key of HyperspaceDB
`

async function main() {
    const { values, positionals } = parseArgs({
        allowPositionals: true,
        options: {
            url: { type: "string" },
            hyperspace: { type: "string", default: "http://localhost:50050" },
            to: { type: "string" },
            metric: { type: "string" },
            quantization: { type: "string" },
            vector: { type: "string" },
            namespace: { type: "string" },
            database: { type: "string" },
            batch: { type: "string", default: "500" },
            "id-key": { type: "string", default: "_source_id" },
            overwrite: { type: "boolean", default: false },
            help: { type: "boolean", short: "h", default: false },
        },
    })
    if (values.help || !positionals.length) {
        console.log(HELP)
        return
    }
    const [kind, collection, ...rest] = positionals
    const entry = Object.hasOwn(SOURCES, kind) ? SOURCES[kind] : undefined
    if (!entry) throw new UserError(`Unknown source "${kind}". Known: ${Object.keys(SOURCES).join(", ")}`)
    if (!collection || rest.length) throw new UserError("Give the source and one collection, see --help")
    const batchSize = Number(values.batch)
    if (!Number.isInteger(batchSize) || batchSize < 1 || batchSize > 10_000) {
        throw new UserError("--batch must be a whole number from 1 to 10000")
    }

    const source = entry.open({
        url: values.url ?? entry.url,
        apiKey: process.env.SOURCE_API_KEY,
        collection,
        vector: values.vector,
        namespace: values.namespace,
        database: values.database,
    })
    const target = new Target(values.hyperspace, process.env.HYPERSPACE_API_KEY)
    const name = values.to ?? collection
    const live = process.stderr.isTTY
    let shown = 0
    const result = await migrate(source, target, {
        collection: name,
        metric: values.metric,
        quantization: values.quantization,
        batchSize,
        overwrite: values.overwrite,
        idKey: values["id-key"],
        onStart: (info, metric) => {
            const total = info.count === undefined ? "" : `${info.count} points, `
            console.error(`${kind} "${collection}" → "${name}": ${total}metric ${metric}`)
        },
        onProgress: (done, total) => {
            if (!live && Date.now() - shown < 5000) return
            shown = Date.now()
            const text = total ? `${done} of ${total} points` : `${done} points`
            process.stderr.write(live ? `\r${text}` : `${text}\n`)
        },
    })
    if (live) process.stderr.write("\n")
    console.log(`Copied ${result.points} points into "${name}".`)
    if (result.changedIds) {
        console.log(`${result.changedIds} ids were not 32-bit numbers and were replaced; the old ones are in the metadata key "${values["id-key"]}".`)
    }
}

main().catch((e) => {
    const usage = String(e?.code ?? "").startsWith("ERR_PARSE_ARGS")
    console.error(e instanceof UserError || usage ? `\nError: ${e.message}` : e)
    process.exitCode = 1
})
