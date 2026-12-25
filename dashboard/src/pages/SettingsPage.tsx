import { useQuery } from "@tanstack/react-query"
import { fetchStatus, fetchLogs, grpcAddress } from "@/lib/api"
import { ApiKeysTab } from "@/components/ApiKeysTab"
import { StorageTab } from "@/components/StorageTab"
import { getActionColor } from "@/lib/utils"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { Card, CardContent, CardHeader, CardTitle, CardDescription } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { ScrollArea } from "@/components/ui/scroll-area"
import { Copy, HardDrive, KeyRound, Settings, Code, Terminal } from "lucide-react"
import { FALLBACK_QUANTIZATION_MODES, bytesPerVector, type QuantizationMode } from "@/lib/quantization"

const ENGINE_TUNABLES: { key: string; env: string; help: string }[] = [
    { key: "hnsw_m", env: "HS_HNSW_M", help: "Graph degree M (layer 0 holds 2·M links)." },
    { key: "hnsw_ef_construct", env: "HS_HNSW_EF_CONSTRUCT", help: "Beam width while building the graph." },
    { key: "hnsw_ef_search", env: "HS_HNSW_EF_SEARCH", help: "Floor of the search beam width; the server widens it from measured recall (HS_AUTO_EF) and raises it to top_k." },
    { key: "hnsw_alpha", env: "HS_HNSW_ALPHA", help: "Vamana α for neighbor selection (>1 keeps longer edges)." },
    { key: "filter_acorn", env: "HS_FILTER_ACORN", help: "ACORN 2-hop traversal for selective filters." },
    { key: "filter_bruteforce_threshold", env: "HS_FILTER_BRUTEFORCE_THRESHOLD", help: "Filter size below which a SIMD scan replaces HNSW." },
    { key: "search_patience", env: "HS_SEARCH_PATIENCE", help: "Adaptive ef: stop after N non-improving expansions (0 = off)." },
    { key: "repair_delete_threshold", env: "HS_REPAIR_DELETE_THRESHOLD", help: "Deletes before automatic graph repair." },
    { key: "rerank_enabled", env: "HS_RERANK_ENABLED", help: "Exact re-ranking of quantized candidates against the exact vector store (on by default)." },
    { key: "rerank_oversample", env: "HS_RERANK_OVERSAMPLE", help: "Candidate oversampling factor for re-ranking." },
    { key: "storage_float32", env: "HS_STORAGE_FLOAT32", help: "f32 vector storage for unquantized collections." },
    { key: "chunk_cache_size", env: "HS_CHUNK_CACHE_SIZE", help: "Loaded cold chunks kept in memory (LRU)." },
    { key: "mmap_willneed", env: "HS_MMAP_WILLNEED", help: "Pre-fault vector stores at open." },
    { key: "mmap_hugepages", env: "HS_MMAP_HUGEPAGES", help: "Transparent huge pages for stores (Linux)." },
    { key: "wal_sync_mode", env: "HYPERSPACE_WAL_SYNC_MODE", help: "strict (group commit) · batch (background fsync) · async." },
    { key: "wal_batch_interval_ms", env: "HYPERSPACE_WAL_BATCH_INTERVAL", help: "Background fsync interval in batch mode." },
    { key: "simd_backend", env: "HS_SIMD", help: "Active SIMD backend (force with HS_SIMD)." },
]

export function SettingsPage() {
    const { data: status } = useQuery({ queryKey: ['status'], queryFn: fetchStatus })
    const apiKey = localStorage.getItem("hyperspace_api_key") || "YOUR_KEY"
    const isAdmin = status?.user?.role?.toLowerCase() === "admin"

    return (
        <div className="space-y-6 fade-in">
            <div>
                <h1 className="text-3xl font-bold tracking-tight text-white mb-2">Control Plane</h1>
                <p className="text-muted-foreground">API keys, storage, configuration and client snippets.</p>
            </div>

            <Tabs defaultValue="integration" className="w-full">
                <TabsList className="flex w-full flex-wrap h-auto justify-start bg-zinc-950/50 border border-white/5 mb-6">
                    <TabsTrigger value="integration" className="data-[state=active]:bg-zinc-800"><Code className="w-4 h-4 mr-2" /> SDK & Integration</TabsTrigger>
                    <TabsTrigger value="config" className="data-[state=active]:bg-zinc-800"><Settings className="w-4 h-4 mr-2" /> Configuration</TabsTrigger>
                    {isAdmin && <TabsTrigger value="keys" className="data-[state=active]:bg-zinc-800"><KeyRound className="w-4 h-4 mr-2" /> API Keys & Usage</TabsTrigger>}
                    {isAdmin && <TabsTrigger value="storage" className="data-[state=active]:bg-zinc-800"><HardDrive className="w-4 h-4 mr-2" /> Storage & Backups</TabsTrigger>}
                    <TabsTrigger value="logs" className="data-[state=active]:bg-zinc-800"><Terminal className="w-4 h-4 mr-2" /> Audit Log</TabsTrigger>
                </TabsList>

                <TabsContent value="config" className="space-y-6">
                    <div className="grid gap-6 md:grid-cols-2">
                        <Card className="bg-zinc-950/50 border-white/5 shadow-2xl backdrop-blur-sm md:col-span-2">
                            <CardHeader>
                                <CardTitle className="text-white">Engine Tunables</CardTitle>
                                <CardDescription>
                                    Process-level settings read from the environment at startup (restart to change).
                                    Per-collection <code>ef_search</code> / <code>ef_construction</code> / <code>M</code> are edited live on the Collections page.
                                </CardDescription>
                            </CardHeader>
                            <CardContent>
                                <div className="grid gap-2 sm:grid-cols-2">
                                    {ENGINE_TUNABLES.map(t => (
                                        <div key={t.key} className="rounded border border-white/5 bg-zinc-900/60 p-3">
                                            <div className="flex items-center justify-between gap-2">
                                                <code className="text-[11px] text-zinc-400">{t.env}</code>
                                                <span className="font-mono text-sm font-semibold text-emerald-400">
                                                    {String(status?.engine?.[t.key] ?? "—")}
                                                </span>
                                            </div>
                                            <p className="mt-1 text-[11px] text-zinc-500">{t.help}</p>
                                        </div>
                                    ))}
                                </div>
                            </CardContent>
                        </Card>

                        <Card className="bg-zinc-950/50 border-white/5 shadow-2xl backdrop-blur-sm md:col-span-2">
                            <CardHeader>
                                <CardTitle className="text-white">Quantization Levels</CardTitle>
                                <CardDescription>
                                    Values accepted by <code>quantization</code> on collection create (default: <code>HS_QUANTIZATION_LEVEL</code> = {status?.config?.quantization ?? "medium"}).
                                </CardDescription>
                            </CardHeader>
                            <CardContent>
                                <div className="overflow-x-auto">
                                    <table className="w-full text-sm">
                                        <thead>
                                            <tr className="text-left text-[11px] uppercase tracking-wider text-zinc-500">
                                                <th className="py-2 pr-4">Value</th>
                                                <th className="py-2 pr-4">Mode</th>
                                                <th className="py-2 pr-4">B/vec @1024D</th>
                                                <th className="py-2 pr-4">Metrics</th>
                                                <th className="py-2 pr-4">Calibration</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {((status?.quantization_modes as QuantizationMode[] | undefined) ?? FALLBACK_QUANTIZATION_MODES).map(m => (
                                                <tr key={m.value} className="border-t border-white/5">
                                                    <td className="py-2 pr-4 font-mono text-amber-400">{m.value}</td>
                                                    <td className="py-2 pr-4 text-zinc-200">
                                                        {m.label}
                                                        <div className="text-[11px] text-zinc-500">{m.description}</div>
                                                    </td>
                                                    <td className="py-2 pr-4 font-mono text-zinc-300">{bytesPerVector(m.value, 1024).toLocaleString()}</td>
                                                    <td className="py-2 pr-4 text-[11px] text-zinc-400">{m.metrics.join(", ")}</td>
                                                    <td className="py-2 pr-4 text-[11px]">{m.calibration ? <span className="text-amber-400">rebuild after ingest</span> : <span className="text-zinc-500">—</span>}</td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>
                            </CardContent>
                        </Card>

                    </div>
                </TabsContent>

                {isAdmin && (
                    <>
                        <TabsContent value="keys"><ApiKeysTab /></TabsContent>
                        <TabsContent value="storage"><StorageTab /></TabsContent>
                    </>
                )}

                <TabsContent value="integration" className="space-y-6">
                    <Card className="bg-zinc-950/50 border-white/5 shadow-2xl backdrop-blur-sm">
                        <CardHeader>
                            <CardTitle className="text-white">Interactive SDK Playground</CardTitle>
                            <CardDescription>Generated snippets use the API key you are signed in with.</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <ClientSnippets apiKey={apiKey} grpc={grpcAddress(status)} dimension={status?.config?.dimension || 1024} />
                        </CardContent>
                    </Card>
                </TabsContent>

                <TabsContent value="logs" className="space-y-6">
                    <Card className="bg-zinc-950/50 border-white/5 shadow-2xl backdrop-blur-sm">
                        <CardHeader>
                            <CardTitle className="text-white">Audit Log</CardTitle>
                            <CardDescription>Who changed what, newest first. Server logs go to stderr (RUST_LOG).</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <ScrollArea className="h-[500px] w-full rounded-md border border-white/5 bg-zinc-950 font-mono text-xs text-green-400 shadow-inner p-4">
                                <LogViewer level={status?.audit_level} />
                            </ScrollArea>
                        </CardContent>
                    </Card>
                </TabsContent>
            </Tabs>
        </div>
    )
}

function ClientSnippets({ apiKey, grpc, dimension }: any) {
    const snippet_py = `# pip install hyperspacedb
from hyperspace import HyperspaceClient

client = HyperspaceClient("${grpc}", api_key="${apiKey}")

client.insert(
    id=1,
    vector=[0.01] * ${dimension},
    metadata={"type": "agent_memory"},
    collection="default",
)

for hit in client.search(vector=[0.01] * ${dimension}, top_k=5, collection="default"):
    print(hit["id"], hit["distance"])`

    const snippet_ts_sdk = `// npm install hyperspace-sdk-ts
import { HyperspaceClient } from "hyperspace-sdk-ts";

const client = new HyperspaceClient("${grpc}", "${apiKey}");

const vector = new Array(${dimension}).fill(0.01);
await client.insert(1, vector, { type: "agent_memory" }, "default");

const results = await client.search(vector, 5, "default");
console.log(results);`

    const snippet_rust = `use hyperspace_sdk::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = Client::connect(
        "http://${grpc}".to_string(),
        Some("${apiKey}".to_string()),
        None
    ).await?;

    // Upsert a vector node
    client.insert(
        42,
        vec![0.01; ${dimension}],
        std::collections::HashMap::new(),
        Some("default".to_string())
    ).await?;

    Ok(())
}`

    const copyToClipboard = (text: string) => {
        navigator.clipboard.writeText(text)
    }

    return (
        <Tabs defaultValue="python" className="w-full">
            <TabsList className="w-full justify-start bg-zinc-900 border border-white/5 mb-4">
                <TabsTrigger value="python" className="data-[state=active]:bg-zinc-800">Python</TabsTrigger>
                <TabsTrigger value="typescript" className="data-[state=active]:bg-zinc-800">TypeScript</TabsTrigger>
                <TabsTrigger value="rust" className="data-[state=active]:bg-zinc-800">Rust Core</TabsTrigger>
            </TabsList>
            <div className="relative group">
                <TabsContent value="python" className="mt-0">
                    <CodeBlock code={snippet_py} language="python" onCopy={() => copyToClipboard(snippet_py)} />
                </TabsContent>
                <TabsContent value="typescript" className="mt-0">
                    <CodeBlock code={snippet_ts_sdk} language="typescript" onCopy={() => copyToClipboard(snippet_ts_sdk)} />
                </TabsContent>
                <TabsContent value="rust" className="mt-0">
                    <CodeBlock code={snippet_rust} language="rust" onCopy={() => copyToClipboard(snippet_rust)} />
                </TabsContent>
            </div>
        </Tabs>
    )
}

function CodeBlock({ code, onCopy }: any) {
    return (
        <div className="relative">
            <pre className="p-4 rounded-lg bg-[#0d1117] text-[#c9d1d9] overflow-x-auto text-sm font-mono border border-white/10 shadow-xl">
                {code}
            </pre>
            <Button variant="ghost" size="icon" className="absolute top-2 right-2 text-zinc-400 hover:text-white bg-white/5 backdrop-blur-sm hover:bg-white/10" onClick={onCopy}>
                <Copy className="h-4 w-4" />
            </Button>
        </div>
    )
}

function LogViewer({ level }: { level?: string }) {
    const { data: logs, error } = useQuery({
        queryKey: ['logs'],
        queryFn: fetchLogs,
        refetchInterval: 2000,
        retry: false,
    })

    if (error) {
        const status = (error as any).response?.status;
        if (status === 403) {
            return (
                <div className="text-rose-400 font-semibold p-2">
                    Access Denied: your API key may not read the audit log.
                </div>
            )
        }
        return (
            <div className="text-zinc-500 p-2">
                [WARN] Log stream unreachable. Ensure backend is running.
            </div>
        )
    }

    if (!logs) return <div className="text-zinc-500 animate-pulse">Establishing secure connection...</div>

    if (logs.length === 0) {
        return <div className="text-zinc-600 p-2 italic">{level === "off"
            ? "The audit log is off. Start the server with HS_AUDIT_LOG_LEVEL=low (collections, keys, access) or medium (also writes)."
            : "Nothing recorded since the server started."}</div>
    }

    return (
        <div className="space-y-1 opacity-90">
            {Array.isArray(logs) && [...logs].reverse().map((l: string, i: number) => {
                try {
                    const parsed = JSON.parse(l);
                    const isSuccess = parsed.status === "success";
                    const timestampStr = parsed.timestamp 
                        ? parsed.timestamp.split('T')[1].split('.')[0].replace('Z', '')
                        : "00:00:00";
                    return (
                        <div key={i} className="hover:bg-zinc-900/50 px-2 py-0.5 rounded transition-colors flex flex-wrap gap-x-2 items-center">
                            <span className="text-zinc-500">{timestampStr}</span>
                            <span className="text-zinc-400 font-medium">[{parsed.actor}]</span>
                            <span className="text-zinc-500">({parsed.client_ip})</span>
                            <span className={getActionColor(parsed.action)}>{parsed.action}</span>
                            {parsed.collection && (
                                <span className="text-zinc-400 font-mono text-[10px] bg-white/5 px-1.5 py-0.5 rounded">
                                    col:{parsed.collection}
                                </span>
                            )}
                            <span className={isSuccess ? "text-emerald-500" : "text-rose-500 font-medium"}>
                                {parsed.status}
                            </span>
                            {parsed.error && (
                                <span className="text-rose-400/80 italic ml-1">
                                    ({parsed.error})
                                </span>
                            )}
                        </div>
                    );
                } catch {
                    return (
                        <div key={i} className="hover:bg-zinc-900/50 px-2 py-0.5 rounded transition-colors opacity-90">
                            <span className="text-zinc-500 mr-2">{new Date().toISOString().split('T')[1].split('.')[0]}</span>
                            {l}
                        </div>
                    );
                }
            })}
        </div>
    )
}
