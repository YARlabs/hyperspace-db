import { useState } from "react"
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { useSearchParams } from "react-router-dom"
import { createCollection, errorText, fetchCollections } from "@/lib/api"
import { exportPoints, firstDimension, importPoints } from "@/lib/jsonl"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"

const NEW = "\u0000new"
const METRICS = ["cosine", "l2", "dot", "l1", "linf", "angular", "jaccard", "hamming", "poincare", "lorentz", "hybrid", "wasserstein"]
/** Databases the importer in `dashboard/service` reads, with their usual address. */
const DATABASES: Record<string, { label: string; url: string }> = {
    qdrant: { label: "Qdrant", url: "http://localhost:6333" },
    chroma: { label: "Chroma", url: "http://localhost:8000" },
    pinecone: { label: "Pinecone", url: "https://api.pinecone.io" },
    weaviate: { label: "Weaviate", url: "http://localhost:8080" },
    milvus: { label: "Milvus", url: "http://localhost:19530" },
    hyperspace: { label: "Another HyperspaceDB", url: "http://localhost:50050" },
}

const dimensionOf = (c: any): number =>
    c.dimension ?? c.schema?.components?.reduce((sum: number, part: any) => sum + part.full_dimension, 0)

export function ImportExportPage() {
    const [params] = useSearchParams()
    const { data: collections } = useQuery({ queryKey: ["collections"], queryFn: fetchCollections })
    const list: any[] = collections ?? []

    return (
        <div className="space-y-6 fade-in">
            <div>
                <h1 className="text-3xl font-bold tracking-tight">Import & Export</h1>
                <p className="text-muted-foreground">
                    One JSON object per line: <code>{`{"id": 1, "vector": [0.1, 0.2], "metadata": {"title": "…"}}`}</code>
                </p>
            </div>
            <div className="grid gap-6 lg:grid-cols-2">
                <ExportCard collections={list} initial={params.get("collection") ?? ""} />
                <ImportCard collections={list} />
                <DatabaseCard />
            </div>
        </div>
    )
}

function CollectionSelect({ id, value, onChange, collections, children }: {
    id: string
    value: string
    onChange: (name: string) => void
    collections: any[]
    children?: React.ReactNode
}) {
    return (
        <Select value={value} onValueChange={onChange}>
            <SelectTrigger id={id}><SelectValue placeholder="Select a collection" /></SelectTrigger>
            <SelectContent>
                {children}
                {collections.map((c) => <SelectItem key={c.name} value={c.name}>{c.name}</SelectItem>)}
            </SelectContent>
        </Select>
    )
}

function ExportCard({ collections, initial }: { collections: any[]; initial: string }) {
    const [name, setName] = useState(initial)
    const [progress, setProgress] = useState("")
    const run = useMutation({
        mutationFn: async () => {
            const blob = await exportPoints(name, (done, total) => setProgress(`${done.toLocaleString()} of ${total.toLocaleString()} points`))
            const link = document.createElement("a")
            link.href = URL.createObjectURL(blob)
            link.download = `${name.replace(/[^\w.-]/g, "_")}.jsonl`
            link.click()
            setTimeout(() => URL.revokeObjectURL(link.href), 60_000)
        },
    })
    return (
        <Card>
            <CardHeader>
                <CardTitle>Export</CardTitle>
                <CardDescription>
                    Vectors and metadata, without binary payloads, graph edges and index settings. The file is built in the browser:
                    for millions of points use an SDK, and for backups copy the data directory of a stopped server.
                </CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
                <div className="space-y-1">
                    <Label htmlFor="export-collection">Collection</Label>
                    <CollectionSelect id="export-collection" value={name} onChange={setName} collections={collections} />
                </div>
                <Button disabled={!name || run.isPending} onClick={() => run.mutate()}>
                    {run.isPending ? "Exporting…" : "Export"}
                </Button>
                {(run.isPending || run.isSuccess) && <p className="text-sm text-muted-foreground">{progress}{run.isSuccess && " exported"}</p>}
                {run.error && <p className="text-sm text-destructive">{errorText(run.error)}</p>}
            </CardContent>
        </Card>
    )
}

function ImportCard({ collections }: { collections: any[] }) {
    const queryClient = useQueryClient()
    const writable = collections.filter((c) => c.privilege !== "ReadOnly")
    const [file, setFile] = useState<File | null>(null)
    const [target, setTarget] = useState(NEW)
    const [name, setName] = useState("")
    const [metric, setMetric] = useState("cosine")
    const [done, setDone] = useState(0)
    const run = useMutation({
        mutationFn: async () => {
            setDone(0)
            const existing = writable.find((c) => c.name === target)
            const dimension = existing ? dimensionOf(existing) : await firstDimension(file!)
            const collection = existing ? target : name.trim()
            if (!existing) await createCollection(collection, dimension, metric)
            return importPoints(file!, collection, dimension, setDone)
        },
        onSettled: () => queryClient.invalidateQueries({ queryKey: ["collections"] }),
    })
    return (
        <Card>
            <CardHeader>
                <CardTitle>Import</CardTitle>
                <CardDescription>Points whose id already exists are replaced. Keep this page open until it is done.</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
                <div className="space-y-1">
                    <Label htmlFor="import-file">File (.jsonl)</Label>
                    <Input id="import-file" type="file" accept=".jsonl,.ndjson,.json" onChange={(e) => setFile(e.target.files?.[0] ?? null)} />
                </div>
                <div className="space-y-1">
                    <Label htmlFor="import-collection">Into</Label>
                    <CollectionSelect id="import-collection" value={target} onChange={setTarget} collections={writable}>
                        <SelectItem value={NEW}>A new collection</SelectItem>
                    </CollectionSelect>
                </div>
                {target === NEW && (
                    <div className="grid gap-3 sm:grid-cols-2">
                        <div className="space-y-1">
                            <Label htmlFor="import-name">Name</Label>
                            <Input id="import-name" value={name} onChange={(e) => setName(e.target.value)} />
                        </div>
                        <div className="space-y-1">
                            <Label htmlFor="import-metric">Metric</Label>
                            <Select value={metric} onValueChange={setMetric}>
                                <SelectTrigger id="import-metric"><SelectValue /></SelectTrigger>
                                <SelectContent>{METRICS.map((m) => <SelectItem key={m} value={m}>{m}</SelectItem>)}</SelectContent>
                            </Select>
                        </div>
                    </div>
                )}
                <Button disabled={!file || run.isPending || (target === NEW && !name.trim())} onClick={() => run.mutate()}>
                    {run.isPending ? "Importing…" : "Import"}
                </Button>
                {(run.isPending || run.isSuccess) && <p className="text-sm text-muted-foreground">{done.toLocaleString()} points imported</p>}
                {run.error && <p className="text-sm text-destructive">{errorText(run.error)}</p>}
            </CardContent>
        </Card>
    )
}

/** Builds the command of the importer: it reads the other database directly, which a browser may not. */
function DatabaseCard() {
    const [source, setSource] = useState("qdrant")
    const [url, setUrl] = useState(DATABASES.qdrant.url)
    const [collection, setCollection] = useState("")
    const [copied, setCopied] = useState(false)
    const quote = (text: string) => (/^[\w./:-]+$/.test(text) && !text.startsWith("-") ? text : `'${text.replaceAll("'", `'\\''`)}'`)
    const command = [
        "node src/cli.ts",
        source,
        quote(collection.trim() || "my_collection"),
        `--url ${quote(url.trim())}`,
        `--hyperspace ${quote(window.location.origin)}`,
    ].join(" ")
    return (
        <Card className="lg:col-span-2">
            <CardHeader>
                <CardTitle>From another database</CardTitle>
                <CardDescription>
                    The importer copies vectors, ids and metadata. It is in <code>dashboard/service</code> of the HyperspaceDB repository and
                    needs Node.js 22.18 or later. Put the keys into <code>HYPERSPACE_API_KEY</code> and <code>SOURCE_API_KEY</code>, then run
                    the command in that folder.
                </CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
                <div className="grid gap-3 sm:grid-cols-3">
                    <div className="space-y-1">
                        <Label htmlFor="source-kind">Database</Label>
                        <Select value={source} onValueChange={(kind) => { setSource(kind); setUrl(DATABASES[kind].url) }}>
                            <SelectTrigger id="source-kind"><SelectValue /></SelectTrigger>
                            <SelectContent>
                                {Object.entries(DATABASES).map(([kind, { label }]) => <SelectItem key={kind} value={kind}>{label}</SelectItem>)}
                            </SelectContent>
                        </Select>
                    </div>
                    <div className="space-y-1">
                        <Label htmlFor="source-url">Address</Label>
                        <Input id="source-url" value={url} onChange={(e) => setUrl(e.target.value)} />
                    </div>
                    <div className="space-y-1">
                        <Label htmlFor="source-collection">Collection</Label>
                        <Input id="source-collection" placeholder="my_collection" value={collection} onChange={(e) => setCollection(e.target.value)} />
                    </div>
                </div>
                <pre className="overflow-x-auto rounded-md bg-muted p-3 text-sm">{command}</pre>
                <Button
                    variant="outline"
                    onClick={async () => {
                        await navigator.clipboard.writeText(command)
                        setCopied(true)
                        setTimeout(() => setCopied(false), 2000)
                    }}
                >
                    {copied ? "Copied" : "Copy command"}
                </Button>
            </CardContent>
        </Card>
    )
}
