import { ask, notify } from "@/lib/dialogs"
import { useState } from "react"
import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query"
import { api, errorText, fetchStatus } from "@/lib/api"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Button } from "@/components/ui/button"
import { Plus, Trash2, MoreHorizontal, Database, Search, HardDrive, Cpu, Settings2, BarChart3, Moon, Zap, Layers, FlameKindling, TrendingUp, Clock, Leaf, Network, Lock, Download } from "lucide-react"
import { getCollectionStats, updateCollectionConfig, freezeCollection, unfreezeCollection, getCacheStats, clearCache, updateCacheConfig, fetchCollections, deleteCollection, grantCollectionAccess, revokeCollectionAccess, listCollectionGrants } from "@/lib/api"
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger, DialogFooter, DialogDescription } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { DropdownMenu, DropdownMenuTrigger, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator } from "@/components/ui/dropdown-menu"
import { Skeleton } from "@/components/ui/skeleton"
import { Badge } from "@/components/ui/badge"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { useNavigate } from "react-router-dom"
import { getStatusColor, cn, formatBytes } from "@/lib/utils"
import { FALLBACK_QUANTIZATION_MODES, bytesPerVector, quantizationModeLabel, needsCalibration, type QuantizationMode } from "@/lib/quantization"

export function CollectionsPage() {
    const queryClient = useQueryClient()
    const { data: collections, isLoading } = useQuery({
        queryKey: ['collections'],
        queryFn: fetchCollections,
        refetchInterval: 60000,
        refetchOnWindowFocus: false
    })

    const { data: status } = useQuery({ queryKey: ['status'], queryFn: fetchStatus })

    const isStringList = collections && collections.length > 0 && typeof collections[0] === 'string'

    const deleteMutation = useMutation({
        mutationFn: (name: string) => deleteCollection(name),
        onError: (e) => notify("Not deleted: " + errorText(e)),
        onSuccess: () => queryClient.invalidateQueries({ queryKey: ['collections'] })
    })

    return (
        <div className="space-y-6 fade-in">
            <div className="flex items-center justify-between">
                <div>
                    <h1 className="text-3xl font-bold tracking-tight">Collections</h1>
                    <p className="text-muted-foreground">Manage your vector indices</p>
                </div>
                {status && status.user?.role !== "ReadOnly" && <CreateCollectionDialog />}
            </div>

            <div className="rounded-md border bg-card">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead className="w-[260px]">Name</TableHead>
                            <TableHead>Status</TableHead>
                            <TableHead>Dimension</TableHead>
                            <TableHead>Metric</TableHead>
                            <TableHead>Vectors</TableHead>
                            <TableHead className="hidden xl:table-cell">KAG Edges</TableHead>
                            <TableHead className="hidden xl:table-cell">Queue</TableHead>
                            <TableHead className="text-right">Actions</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {isLoading ? (
                            <TableSkeleton />
                        ) : (!collections || collections.length === 0) ? (
                            <TableRow><TableCell colSpan={8} className="text-center h-32 text-muted-foreground">No collections found. Create one to get started.</TableCell></TableRow>
                        ) : (
                            collections.map((col: any) => {
                                const name = isStringList ? col : col.name
                                return (
                                    <CollectionRow key={name} collection={col} isString={isStringList} onDelete={async () => {
                                        const ok = await ask("Delete collection", `This permanently deletes '${name}' with all of its vectors. Type the name to confirm.`, name)
                                        if (ok) deleteMutation.mutate(name)
                                    }} />
                                )
                            })
                        )}
                    </TableBody>
                </Table>
            </div>
        </div>
    )
}
function CollectionSharingDialog({ collectionName }: { collectionName: string }) {
    const [open, setOpen] = useState(false)
    const [granteeId, setGranteeId] = useState("")
    const [privilege, setPrivilege] = useState("ReadOnly")

    const { data: grants, refetch } = useQuery({
        queryKey: ['grants', collectionName],
        queryFn: () => listCollectionGrants(collectionName),
        enabled: open,
    })

    const grantMutation = useMutation({
        mutationFn: () => grantCollectionAccess(collectionName, granteeId, privilege),
        onSuccess: () => {
            setGranteeId("")
            refetch()
        },
        onError: (err: any) => {
            notify("Failed to grant access: " + errorText(err))
        }
    })

    const revokeMutation = useMutation({
        mutationFn: (grantee: string) => revokeCollectionAccess(collectionName, grantee),
        onSuccess: () => refetch(),
        onError: (err: any) => {
            notify("Failed to revoke access: " + errorText(err))
        }
    })

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <DropdownMenuItem onSelect={(e) => e.preventDefault()}>
                    <Settings2 className="mr-2 h-4 w-4 text-blue-400" /> Share Collection
                </DropdownMenuItem>
            </DialogTrigger>
            <DialogContent className="sm:max-w-[480px]">
                <DialogHeader>
                    <DialogTitle>Share Collection: {collectionName}</DialogTitle>
                    <DialogDescription>
                        Grant other users read-only or read-write access to this collection.
                    </DialogDescription>
                </DialogHeader>
                <div className="space-y-4 py-4">
                    <div className="grid grid-cols-3 gap-2 items-end">
                        <div className="col-span-1.5 space-y-1">
                            <Label htmlFor="tenantId">User ID</Label>
                            <Input
                                id="tenantId"
                                placeholder="team-a"
                                value={granteeId}
                                onChange={(e) => setGranteeId(e.target.value)}
                            />
                        </div>
                        <div className="col-span-1 space-y-1">
                            <Label htmlFor="privilege">Access Privilege</Label>
                            <Select value={privilege} onValueChange={setPrivilege}>
                                <SelectTrigger id="privilege">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectItem value="ReadOnly">ReadOnly</SelectItem>
                                    <SelectItem value="ReadWrite">ReadWrite</SelectItem>
                                </SelectContent>
                            </Select>
                        </div>
                        <Button 
                            className="bg-blue-600 hover:bg-blue-500 text-white font-medium"
                            disabled={!granteeId || grantMutation.isPending}
                            onClick={() => grantMutation.mutate()}
                        >
                            Grant
                        </Button>
                    </div>

                    <div className="space-y-2">
                        <Label>Active Access Grants</Label>
                        <div className="rounded-md border bg-zinc-950/40 divide-y divide-zinc-800 max-h-[200px] overflow-y-auto">
                            {!grants || grants.length === 0 ? (
                                <div className="p-4 text-center text-xs text-muted-foreground">
                                    Not shared with any other tenants yet.
                                </div>
                            ) : (
                                grants.map((g: any) => (
                                    <div key={g.grantee_id} className="flex items-center justify-between p-3 text-sm">
                                        <div className="flex items-center gap-2">
                                            <span className="font-mono font-medium text-zinc-200">{g.grantee_id}</span>
                                            <Badge variant="secondary" className="text-[10px] px-1 py-0.5">
                                                {g.privilege}
                                            </Badge>
                                        </div>
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            className="h-7 text-xs text-red-400 hover:text-red-300 hover:bg-red-950/20"
                                            disabled={revokeMutation.isPending}
                                            onClick={() => revokeMutation.mutate(g.grantee_id)}
                                        >
                                            Revoke
                                        </Button>
                                    </div>
                                ))
                            )}
                        </div>
                    </div>
                </div>
                <DialogFooter>
                    <Button variant="secondary" onClick={() => setOpen(false)}>Done</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    )
}

function CollectionRow({ collection, isString, onDelete }: any) {
    const name = isString ? collection : collection.name
    const privilege = isString ? "Admin" : (collection.privilege || "Admin")
    const status = isString ? "active" : (collection.status || "active")
    const count = isString ? "-" : collection.count
    const schema = collection.schema
    const dim = schema ? schema.components?.map((c: any) => c.full_dimension).reduce((a: number, b: number) => a + b, 0) : collection.dimension
    const metric = schema ? schema.components?.map((c: any) => c.metric).join('+') : collection.metric
    const isMrl = Boolean(collection.is_mrl || collection.mrl_cutoff_dimension || schema?.cascade_pipeline?.mrl_layer)
    const mrlCutoff = collection.mrl_cutoff_dimension ?? schema?.cascade_pipeline?.mrl_layer?.cutoff_dimension
    const mrlTopK = collection.mrl_rerank_top_k ?? schema?.cascade_pipeline?.mrl_layer?.rerank_top_k

    const navigate = useNavigate()
    const queryClient = useQueryClient()

    const freezeMutation = useMutation({
        mutationFn: (name: string) => freezeCollection(name),
        onSuccess: () => queryClient.invalidateQueries({ queryKey: ['collections'] })
    })

    const unfreezeMutation = useMutation({
        mutationFn: (name: string) => unfreezeCollection(name),
        onSuccess: () => queryClient.invalidateQueries({ queryKey: ['collections'] })
    })

    return (
        <TableRow>
            <TableCell className="font-medium flex items-center gap-2">
                <div className="p-1.5 rounded bg-primary/10 text-primary">
                    <Database className="h-4 w-4" />
                </div>
                <div className="flex flex-col">
                    <div className="flex items-center gap-2">
                        <span className="font-semibold text-zinc-100">{name}</span>
                        {isMrl && (
                            <Badge className="bg-sky-950/70 text-sky-300 border border-sky-500/30 text-[9px] font-mono px-1.5 py-0 flex items-center gap-1 shadow-sm">
                                <Layers className="h-2.5 w-2.5 text-sky-400" />
                                MRL
                            </Badge>
                        )}
                        {(collection.encrypted || (collection as any).schema?.encrypted) && (
                            <Badge className="bg-emerald-950/70 text-emerald-300 border border-emerald-500/30 text-[9px] font-mono px-1.5 py-0 flex items-center gap-1 shadow-sm" title="Zero-Knowledge Lie Group Orthogonal Encryption Active">
                                <Lock className="h-2.5 w-2.5 text-emerald-400" />
                                ENCRYPTED
                            </Badge>
                        )}
                    </div>
                    <span className="text-[10px] text-zinc-500 font-mono">Role: {privilege}</span>
                </div>
                {collection.eco_tier && collection.eco_tier !== "None" && (
                    <div className="relative group flex items-center">
                        <Badge 
                            variant="secondary" 
                            className={cn(
                                "text-[10px] font-bold tracking-tight px-1.5 py-0.5 shadow-sm ml-2 border transition-all cursor-help select-none",
                                collection.is_eco_certified 
                                    ? "bg-emerald-950/40 text-emerald-400 border-emerald-500/30 shadow-[0_0_8px_rgba(16,185,129,0.15)] animate-pulse"
                                    : "bg-zinc-800/80 text-zinc-400 border-zinc-700/50"
                            )}
                        >
                            {collection.eco_tier === "Bronze" && "🌱"}
                            {collection.eco_tier === "Silver" && "🌿"}
                            {collection.eco_tier === "Gold" && "🌳"}
                            {collection.eco_tier === "Platinum" && "🍀"}
                        </Badge>
                        <div className="absolute bottom-full left-1/2 -translate-x-1/2 mb-1.5 px-2 py-1 bg-zinc-950 border border-white/10 text-white text-[10px] rounded shadow-lg opacity-0 pointer-events-none group-hover:opacity-100 transition-opacity duration-150 whitespace-nowrap z-50">
                            Eco Savings: {collection.eco_tier} Tier
                        </div>
                    </div>
                )}
            </TableCell>
            <TableCell>
                <div className="flex items-center gap-2">
                    <Badge variant="outline" className={getStatusColor(status)}>
                        {status}
                    </Badge>
                    {privilege === "Admin" && (
                        status === "active" ? (
                            <Button
                                variant="ghost"
                                size="icon"
                                className="h-6 w-6 text-zinc-400 hover:text-amber-500 hover:bg-amber-500/10 rounded"
                                onClick={() => freezeMutation.mutate(name)}
                                disabled={freezeMutation.isPending}
                                title="Put to Sleep (Freeze)"
                            >
                                <Moon className="h-3.5 w-3.5" />
                            </Button>
                        ) : (
                            <Button
                                variant="ghost"
                                size="icon"
                                className="h-6 w-6 text-zinc-400 hover:text-emerald-500 hover:bg-emerald-500/10 rounded animate-pulse"
                                onClick={() => unfreezeMutation.mutate(name)}
                                disabled={unfreezeMutation.isPending}
                                title="Wake Up (Activate)"
                            >
                                <Zap className="h-3.5 w-3.5 animate-bounce" style={{ animationDuration: '3s' }} />
                            </Button>
                        )
                    )}
                </div>
            </TableCell>
            <TableCell>
                {isMrl ? (
                    <div className="flex flex-col gap-1 items-start">
                        <div className="flex items-center gap-1.5">
                            <Badge variant="outline" className="font-mono">{dim}d</Badge>
                            <Badge variant="secondary" className="bg-sky-950/60 text-sky-300 border border-sky-500/30 text-[10px] font-mono px-1.5 py-0 flex items-center gap-1" title={`Fast MRL cutoff dimension: ${mrlCutoff}d`}>
                                <Layers className="h-2.5 w-2.5 text-sky-400" />
                                Cutoff: {mrlCutoff}d
                            </Badge>
                        </div>
                        <span className="text-[9px] text-zinc-500 font-mono">
                            Rerank Top {mrlTopK || 100}
                        </span>
                    </div>
                ) : (
                    <Badge variant="outline" className="font-mono">{dim}d</Badge>
                )}
            </TableCell>
            <TableCell className="capitalize">{metric}</TableCell>
            <TableCell className="font-mono">{count}</TableCell>
            <TableCell className="hidden xl:table-cell font-mono">
                <div className="flex items-center gap-1.5">
                    <Network className="h-3.5 w-3.5 text-indigo-400" />
                    <span className="text-zinc-200">
                        {collection.kag_graph?.edges != null
                            ? collection.kag_graph.edges.toLocaleString()
                            : (collection.graph_edges != null ? collection.graph_edges.toLocaleString() : '—')}
                    </span>
                </div>
            </TableCell>
            <TableCell className="hidden xl:table-cell font-mono">{collection.indexing_queue || 0}</TableCell>
            <TableCell className="text-right">
                <DropdownMenu>
                    <DropdownMenuTrigger asChild><Button variant="ghost" className="h-8 w-8 p-0"><MoreHorizontal className="h-4 w-4" /></Button></DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                        <DropdownMenuLabel>Actions</DropdownMenuLabel>
                        <DropdownMenuItem onClick={() => navigate(`/explorer?collection=${name}`)}>
                            <Search className="mr-2 h-4 w-4" /> Inspect Data
                        </DropdownMenuItem>
                        <DropdownMenuItem onClick={() => navigate(`/graph?collection=${name}`)}>
                            <Network className="mr-2 h-4 w-4 text-indigo-400" /> Graph & Induction
                        </DropdownMenuItem>
                        <CollectionStatsDialog collectionName={name} />
                        <DropdownMenuItem onClick={() => navigate(`/import-export?collection=${encodeURIComponent(name)}`)}>
                            <Download className="mr-2 h-4 w-4" /> Export
                        </DropdownMenuItem>
                        
                        {privilege === "Admin" && (
                            <>
                                <DropdownMenuSeparator />
                                <CollectionSharingDialog collectionName={name} />
                                <DropdownMenuSeparator />
                                {status === "active" ? (
                                    <DropdownMenuItem onClick={() => freezeMutation.mutate(name)} disabled={freezeMutation.isPending}>
                                        <Moon className="mr-2 h-4 w-4 text-amber-500" /> Put to Sleep (Freeze)
                                    </DropdownMenuItem>
                                ) : (
                                    <DropdownMenuItem onClick={() => unfreezeMutation.mutate(name)} disabled={unfreezeMutation.isPending}>
                                        <Zap className="mr-2 h-4 w-4 text-emerald-500" /> Wake Up (Activate)
                                    </DropdownMenuItem>
                                )}
                                <DropdownMenuItem onClick={async () => {
                                    if (await ask("Rebuild index", `Rebuilds the index of '${name}'. This takes a lot of CPU for a while; searches keep working.`)) {
                                        api.post(`/collections/${name}/rebuild`)
                                            .then(() => notify("Index rebuilt: the new graph is live."))
                                            .catch(e => notify("Failed: " + errorText(e)))
                                    }
                                }}>
                                    <Database className="mr-2 h-4 w-4" /> Rebuild Index
                                </DropdownMenuItem>
                            </>
                        )}
                        {privilege !== "ReadOnly" && (
                            <DropdownMenuItem onClick={async () => {
                                if (await ask("Flush cache", `Flush hot cache for '${name}'? Next requests will go to disk until cache warms up.`)) {
                                    clearCache(name)
                                        .then(() => notify("Cache flushed!"))
                                        .catch(e => notify("Failed: " + errorText(e)))
                                }
                            }}>
                                <FlameKindling className="mr-2 h-4 w-4 text-orange-400" /> Flush Cache
                            </DropdownMenuItem>
                        )}
                        {privilege === "Admin" && (
                            <>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem className="text-destructive focus:text-destructive" onClick={onDelete}>
                                    <Trash2 className="mr-2 h-4 w-4" /> Delete
                                </DropdownMenuItem>
                            </>
                        )}
                    </DropdownMenuContent>
                </DropdownMenu>
            </TableCell>
        </TableRow>
    )
}

function CreateCollectionDialog() {
    const [name, setName] = useState("")
    const [open, setOpen] = useState(false)
    const [chosenDimension, setDimension] = useState<string | null>(null)
    const [chosenMetric, setMetric] = useState<string | null>(null)
    const [quantization, setQuantization] = useState<string>("default")
    const [enableMRL, setEnableMRL] = useState<boolean>(false)
    const [mrlCutoff, setMrlCutoff] = useState<string>("128")
    const [mrlRerankTopK, setMrlRerankTopK] = useState<string>("100")
    const [isCustomDimension, setIsCustomDimension] = useState<boolean>(false)
    const [isCustomMrlCutoff, setIsCustomMrlCutoff] = useState<boolean>(false)
    const queryClient = useQueryClient()

    // Get global config to show default values
    const { data: status } = useQuery({
        queryKey: ['status'],
        queryFn: fetchStatus
    })

    // The defaults of the server until something else is chosen
    const dimension = chosenDimension ?? status?.config?.dimension?.toString() ?? "1024"
    const metric = chosenMetric ?? status?.config?.metric ?? "l2"

    const mutation = useMutation({
        mutationFn: (data: any) => api.post("/collections", data),
        onSuccess: () => {
            setOpen(false)
            setName("")
            queryClient.invalidateQueries({ queryKey: ['collections'] })
        },
        onError: (e) => notify("Not created: " + errorText(e))
    })

    const handleCreate = () => {
        const fullDim = metric === "hybrid" ? 801 : (parseInt(dimension) || 1024);
        mutation.mutate({
            name,
            dimension: fullDim,
            metric: metric || "l2",
            mrl_cutoff_dimension: enableMRL ? (parseInt(mrlCutoff) || Math.max(Math.floor(fullDim / 8), 64)) : undefined,
            mrl_rerank_top_k: enableMRL ? (parseInt(mrlRerankTopK) || 100) : undefined,
            quantization: quantization !== "default" ? quantization : undefined,
        })
    }

    const getDimensions = () => {
        const large_base = [64, 128, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096, 8192]
        const small_base_hyper = [4, 8, 16, 32, 64, 128]

        if (metric === "lorentz") {
            // Lorentz spacetime coordinates (n spatial + 1 time: 5, 9, 17, 33, 65, 129, 257)
            return [5, 9, 17, 33, 65, 129, 257]
        }
        if (metric === "poincare") {
            return small_base_hyper
        }
        // L2 and Cosine support full range up to 8192
        return large_base
    }

    const getCutoffPresets = () => {
        const curDim = metric === "hybrid" ? 801 : (parseInt(dimension) || 1024)
        if (metric === "lorentz") {
            const presets = [5, 9, 17, 33, 65, 129, 257].filter(c => c < curDim)
            return presets.map(c => ({
                value: c.toString(),
                label: `Spacetime ${c}d (${c - 1} spatial + 1 time)`
            }))
        }
        if (metric === "poincare") {
            const presets = [4, 8, 16, 32, 64, 128].filter(c => c < curDim)
            return presets.map(c => ({
                value: c.toString(),
                label: `${c} Dimensions (Poincaré)`
            }))
        }
        const presets = [8, 16, 32, 64, 128, 256, 512, 768, 1024].filter(c => c < curDim)
        return presets.map(c => ({
            value: c.toString(),
            label: `${c} Dimensions`
        }))
    }

    const handleMetricChange = (v: string) => {
        setMetric(v)
        // Drop a quantization the new metric does not support.
        const mode = ((status?.quantization_modes as QuantizationMode[] | undefined) ?? FALLBACK_QUANTIZATION_MODES)
            .find(q => q.value === quantization)
        if (mode && !mode.metrics.includes(v)) setQuantization("default")
        setIsCustomDimension(false)
        setIsCustomMrlCutoff(false)
        if (v === "hybrid") {
            setDimension("801")
            setMrlCutoff("129")
        } else if (v === "lorentz") {
            setDimension("129")
            setMrlCutoff("33")
        } else if (v === "poincare") {
            setDimension("128")
            setMrlCutoff("32")
        } else {
            setDimension("1024")
            setMrlCutoff("128")
        }
    }

    const quantModes: QuantizationMode[] = (status?.quantization_modes as QuantizationMode[] | undefined) ?? FALLBACK_QUANTIZATION_MODES
    const effectiveDim = metric === "hybrid" ? 801 : (parseInt(dimension) || 1024)
    const selectedMode = quantModes.find(m => m.value === quantization)

    const isValid = () => {
        if (!name) return false;
        if (metric !== "hybrid") {
            const dim = parseInt(dimension);
            if (isNaN(dim) || dim <= 0) return false;
            if (enableMRL) {
                const cutoff = parseInt(mrlCutoff);
                if (isNaN(cutoff) || cutoff <= 0 || cutoff >= dim) return false;
            }
        } else {
            if (enableMRL) {
                const cutoff = parseInt(mrlCutoff);
                if (isNaN(cutoff) || cutoff <= 0 || cutoff >= 801) return false;
            }
        }
        return true;
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button><Plus className="mr-2 h-4 w-4" /> New Collection</Button>
            </DialogTrigger>
            <DialogContent className="sm:max-w-[450px]">
                <DialogHeader>
                    <DialogTitle>Create Collection</DialogTitle>
                    <DialogDescription>Add a new vector index to the system.</DialogDescription>
                </DialogHeader>
                <div className="grid gap-5 py-4">
                    <div className="space-y-2">
                        <Label htmlFor="name">Collection Name</Label>
                        <Input id="name" value={name} onChange={e => setName(e.target.value)} placeholder="e.g. user_embeddings" />
                    </div>

                    <div className="space-y-2">
                        <Label htmlFor="metric">Metric Space</Label>
                        <Select value={metric} onValueChange={handleMetricChange}>
                            <SelectTrigger id="metric">
                                <SelectValue placeholder="Select Metric" />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="l2">Euclidean (L2)</SelectItem>
                                <SelectItem value="cosine">Cosine Similarity</SelectItem>
                                <SelectItem value="poincare">Poincaré Ball (Hyperbolic)</SelectItem>
                                <SelectItem value="lorentz">Lorentz / Hyperboloid (Hyperbolic)</SelectItem>
                                <SelectItem value="hybrid">Hybrid (Lorentz + L2)</SelectItem>
                            </SelectContent>
                        </Select>
                    </div>

                    <div className="space-y-2">
                        <Label htmlFor="quantization">Quantization Level</Label>
                        <Select value={quantization} onValueChange={setQuantization}>
                            <SelectTrigger id="quantization" className="bg-zinc-900 border-white/10">
                                <SelectValue placeholder="Select Quantization Level" />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="default">Default (System HS_QUANTIZATION_LEVEL = {status?.config?.quantization ?? "scalar"})</SelectItem>
                                {quantModes.map(m => {
                                    const supported = m.metrics.includes(metric)
                                    return (
                                        <SelectItem key={m.value} value={m.value} disabled={!supported}>
                                            {m.label} — {bytesPerVector(m.value, effectiveDim).toLocaleString()} B/vec
                                            {!supported ? " (not for this metric)" : ""}
                                        </SelectItem>
                                    )
                                })}
                            </SelectContent>
                        </Select>
                        {selectedMode ? (
                            <div className="text-[10px] text-zinc-400 space-y-1">
                                <p>
                                    {selectedMode.description} · {bytesPerVector(selectedMode.value, effectiveDim).toLocaleString()} B/vec
                                    {" "}({(bytesPerVector("none", effectiveDim) / Math.max(bytesPerVector(selectedMode.value, effectiveDim), 1)).toFixed(1)}× vs f32)
                                </p>
                                {selectedMode.calibration && (
                                    <p className="text-amber-400">
                                        Trained quantizer: each shard calibrates its codebook / centroid on real data once it holds 1,024 vectors (4,096 for PQ / OPQ). “Rebuild Index” after a large ingest also rebuilds the graph on the trained codes.
                                    </p>
                                )}
                            </div>
                        ) : (
                            <p className="text-[10px] text-zinc-500">
                                Per-collection quantization level overrides system environment defaults.
                            </p>
                        )}
                    </div>

                    {metric === "hybrid" ? (
                        <div className="space-y-2 bg-blue-500/5 border border-blue-500/10 p-3 rounded-lg">
                            <Label className="text-blue-400 font-semibold">Dimension</Label>
                            <div className="text-2xl font-bold text-white tracking-wide">801</div>
                            <p className="text-[10px] text-zinc-400">
                                Fixed dimension optimized for hybrid Lorentz-Euclidean embeddings (33 spatial-time + 768 Euclidean dimensions).
                            </p>
                        </div>
                    ) : (
                        <div className="space-y-2">
                            <Label htmlFor="dimension-select">Dimension</Label>
                            <div className="flex flex-col gap-2">
                                <Select
                                    value={isCustomDimension ? "custom" : dimension}
                                    onValueChange={(v) => {
                                        if (v === "custom") {
                                            setIsCustomDimension(true)
                                        } else {
                                            setIsCustomDimension(false)
                                            setDimension(v)
                                        }
                                    }}
                                >
                                    <SelectTrigger id="dimension-select" className="bg-zinc-900 border-white/10">
                                        <SelectValue placeholder="Select Dimension" />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {getDimensions().map(d => (
                                            <SelectItem key={d} value={d.toString()}>{d} Dimensions</SelectItem>
                                        ))}
                                        <SelectItem value="custom">Custom Dimension...</SelectItem>
                                    </SelectContent>
                                </Select>

                                {isCustomDimension && (
                                    <div className="space-y-1.5 animate-in fade-in slide-in-from-top-1 duration-200">
                                        <Label htmlFor="custom-dimension-input" className="text-xs text-zinc-400">Enter Custom Dimension</Label>
                                        <Input
                                            id="custom-dimension-input"
                                            type="number"
                                            min="1"
                                            max="8192"
                                            value={dimension}
                                            onChange={(e) => setDimension(e.target.value)}
                                            placeholder="e.g. 512"
                                            className="bg-zinc-900 border-white/10"
                                        />
                                    </div>
                                )}
                            </div>
                        </div>
                    )}

                    <div className="space-y-3 pt-2 border-t border-white/5">
                        <div className="flex items-center space-x-2">
                            <input
                                type="checkbox"
                                id="mrl"
                                checked={enableMRL}
                                onChange={(e) => {
                                    setEnableMRL(e.target.checked)
                                    if (e.target.checked) {
                                        const dimVal = metric === "hybrid" ? 801 : (parseInt(dimension) || 1024)
                                        if (metric === "hybrid") setMrlCutoff("129")
                                        else if (metric === "lorentz") setMrlCutoff("33")
                                        else if (metric === "poincare") setMrlCutoff("32")
                                        else setMrlCutoff(Math.max(Math.floor(dimVal / 8), 64).toString())
                                    }
                                }}
                                className="w-4 h-4 rounded border-gray-300 text-blue-600 focus:ring-blue-500 bg-zinc-900"
                            />
                            <Label htmlFor="mrl" className="font-normal cursor-pointer text-sm">
                                Enable Matryoshka Representation Learning (MRL)
                            </Label>
                        </div>

                        {enableMRL && (
                            <div className="p-3 rounded-lg bg-emerald-950/20 border border-emerald-500/20 text-[11px] text-emerald-400 flex items-start gap-2.5 animate-in fade-in slide-in-from-top-1 duration-200">
                                <Leaf className="h-4 w-4 mt-0.5 text-emerald-400 shrink-0" />
                                <div className="space-y-0.5">
                                    <p className="font-bold">🌿 Eco-Friendly Acceleration Active</p>
                                    <p className="text-[10px] text-emerald-500/90 leading-relaxed">
                                        Matryoshka Representation Learning (MRL) stores nested embeddings. By compressing representation sizes, it reduces database RAM consumption by up to 8x and slashes carbon footprints while maintaining high-fidelity search.
                                    </p>
                                </div>
                            </div>
                        )}

                        {enableMRL && metric !== "hybrid" && (
                            <div className="grid grid-cols-2 gap-4 p-3 rounded-lg bg-blue-500/5 border border-blue-500/10 animate-in fade-in slide-in-from-top-1 duration-200">
                                <div className="space-y-2 col-span-2">
                                    <div className="flex items-center justify-between">
                                        <Label htmlFor="mrl-cutoff-select" className="text-xs">
                                            {metric === "lorentz" ? "Lorentz MRL Cutoff Dimension" : "MRL Cutoff Dimension"}
                                        </Label>
                                        <span className="text-[10px] text-zinc-400 font-mono">
                                            Full: {dimension}d
                                        </span>
                                    </div>
                                    <div className="flex flex-col gap-1.5">
                                        <Select
                                            value={isCustomMrlCutoff ? "custom" : mrlCutoff}
                                            onValueChange={(v) => {
                                                if (v === "custom") {
                                                    setIsCustomMrlCutoff(true)
                                                } else {
                                                    setIsCustomMrlCutoff(false)
                                                    setMrlCutoff(v)
                                                }
                                            }}
                                        >
                                            <SelectTrigger id="mrl-cutoff-select" className="h-8 bg-zinc-900 border-white/10 text-xs">
                                                <SelectValue placeholder="Select Cutoff" />
                                            </SelectTrigger>
                                            <SelectContent>
                                                {getCutoffPresets().map(preset => (
                                                    <SelectItem key={preset.value} value={preset.value} className="text-xs">
                                                        {preset.label}
                                                    </SelectItem>
                                                ))}
                                                <SelectItem value="custom" className="text-xs">Custom Cutoff...</SelectItem>
                                            </SelectContent>
                                        </Select>

                                        {isCustomMrlCutoff && (
                                            <Input
                                                id="mrlCutoff"
                                                type="number"
                                                min="1"
                                                max={parseInt(dimension) - 1 || 1023}
                                                value={mrlCutoff}
                                                onChange={(e) => setMrlCutoff(e.target.value)}
                                                placeholder={metric === "lorentz" ? "e.g. 17 or 33" : "e.g. 128"}
                                                className="h-8 bg-zinc-900 border-white/10 text-xs"
                                            />
                                        )}
                                    </div>
                                    <p className="text-[9px] text-zinc-400">
                                        {metric === "lorentz" 
                                            ? "Spacetime prefix boundary (spatial + timelike coordinates) for 2-stage hyperbolic search."
                                            : "Truncated dimension for fast initial candidate search phase."
                                        }
                                    </p>
                                </div>
                                <div className="space-y-2 col-span-2">
                                    <Label htmlFor="mrlRerankTopK" className="text-xs">Rerank Top K</Label>
                                    <Input
                                        id="mrlRerankTopK"
                                        type="number"
                                        min="1"
                                        value={mrlRerankTopK}
                                        onChange={(e) => setMrlRerankTopK(e.target.value)}
                                        className="h-8 bg-zinc-900 border-white/10 text-xs"
                                    />
                                    <p className="text-[9px] text-zinc-400">Number of candidate items to rerank from Fast phase.</p>
                                </div>
                            </div>
                        )}

                        {enableMRL && metric === "hybrid" && (
                            <div className="grid grid-cols-2 gap-4 p-3 rounded-lg bg-blue-500/5 border border-blue-500/10 animate-in fade-in slide-in-from-top-1 duration-200">
                                <div className="space-y-2 col-span-2">
                                    <Label htmlFor="hybrid-mrl-cutoff-select" className="text-xs">Hybrid Cutoff Dimension</Label>
                                    <div className="flex flex-col gap-1.5">
                                        <Select
                                            value={isCustomMrlCutoff ? "custom" : mrlCutoff}
                                            onValueChange={(v) => {
                                                if (v === "custom") {
                                                    setIsCustomMrlCutoff(true)
                                                } else {
                                                    setIsCustomMrlCutoff(false)
                                                    setMrlCutoff(v)
                                                }
                                            }}
                                        >
                                            <SelectTrigger id="hybrid-mrl-cutoff-select" className="h-8 bg-zinc-900 border-white/10 text-xs">
                                                <SelectValue placeholder="Select Hybrid Cascade Cutoff" />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectItem value="33" className="text-xs">Hyperbolic Only (33d) — Extreme speed</SelectItem>
                                                <SelectItem value="129" className="text-xs">Balanced Hybrid (129d) — 33 Lorentz + 96 L2</SelectItem>
                                                <SelectItem value="289" className="text-xs">Medium Hybrid (289d) — 33 Lorentz + 256 L2</SelectItem>
                                                <SelectItem value="545" className="text-xs">Deep Hybrid (545d) — 33 Lorentz + 512 L2</SelectItem>
                                                <SelectItem value="801" className="text-xs">Full Hybrid (801d) — 33 Lorentz + 768 L2</SelectItem>
                                                <SelectItem value="custom" className="text-xs">Custom Hybrid Cutoff...</SelectItem>
                                            </SelectContent>
                                        </Select>

                                        {isCustomMrlCutoff && (
                                            <Input
                                                id="mrlCutoff"
                                                type="number"
                                                min="1"
                                                max="800"
                                                value={mrlCutoff}
                                                onChange={(e) => setMrlCutoff(e.target.value)}
                                                placeholder="Enter custom cutoff (e.g. 96)"
                                                className="h-8 bg-zinc-900 border-white/10 text-xs"
                                            />
                                        )}
                                    </div>
                                    <p className="text-[9px] text-zinc-400">
                                        Select the cascade prefix boundary optimized for YAR v5 hybrid architecture.
                                    </p>
                                </div>
                                <div className="space-y-2 col-span-2">
                                    <Label htmlFor="mrlRerankTopK" className="text-xs">Rerank Top K</Label>
                                    <Input
                                        id="mrlRerankTopK"
                                        type="number"
                                        min="1"
                                        value={mrlRerankTopK}
                                        onChange={(e) => setMrlRerankTopK(e.target.value)}
                                        className="h-8 bg-zinc-900 border-white/10 text-xs"
                                    />
                                    <p className="text-[9px] text-zinc-400">Number of candidate items to rerank from Fast phase.</p>
                                </div>
                            </div>
                        )}
                    </div>

                    <div className="p-3 rounded-lg bg-amber-500/10 border border-amber-500/20 text-[11px] text-amber-600 dark:text-amber-400">
                        <p className="font-bold mb-1">Architecture Warning:</p>
                        Selected dimensions and metrics must match the capabilities of your embedding model (e.g. 129d for v5 Hybrid).
                    </div>
                </div>
                <DialogFooter>
                    <Button variant="outline" onClick={() => setOpen(false)}>Cancel</Button>
                    <Button onClick={handleCreate} disabled={!isValid() || mutation.isPending}>
                        {mutation.isPending ? "Creating..." : "Create Collection"}
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    )
}

function CollectionStatsDialog({ collectionName }: { collectionName: string }) {
    const navigate = useNavigate()
    const [open, setOpen] = useState(false)
    const queryClient = useQueryClient()

    const { data: stats, isLoading } = useQuery({
        queryKey: ['stats', collectionName],
        queryFn: () => getCollectionStats(collectionName),
        enabled: open,
        refetchInterval: 5000
    })
    // Width of the ANN index (server >= 4.2.5): smaller than `dimension` when the MRL prefix
    // index is active; older servers do not report it and always index the full vector.
    const indexDim: number = stats?.index_dimension ?? stats?.dimension ?? 0
    const prefixIndex = Boolean(stats?.index_dimension && stats.index_dimension < stats.dimension)

    const configMutation = useMutation({
        mutationFn: (config: any) => updateCollectionConfig(collectionName, config),
        onSuccess: () => {
            queryClient.invalidateQueries({ queryKey: ['stats', collectionName] })
            notify("Configuration updated!")
        }
    })

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <DropdownMenuItem onSelect={(e) => { e.preventDefault(); setOpen(true); }}>
                    <BarChart3 className="mr-2 h-4 w-4" /> Resource & Config
                </DropdownMenuItem>
            </DialogTrigger>
            <DialogContent className="sm:max-w-[580px] bg-zinc-950 border-white/10">
                <DialogHeader>
                    <DialogTitle className="flex items-center gap-2">
                        <Database className="h-5 w-5 text-primary" />
                        {collectionName}
                    </DialogTitle>
                    <DialogDescription>Performance stats, HNSW tuning, and Cache control.</DialogDescription>
                </DialogHeader>

                {isLoading ? (
                    <div className="py-10 flex flex-col items-center justify-center gap-3">
                        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-primary"></div>
                        <span className="text-xs text-muted-foreground">Gathering telemetry...</span>
                    </div>
                ) : stats && (
                    <Tabs defaultValue="hnsw" className="w-full">
                        <TabsList className="w-full mb-4 bg-zinc-900">
                            <TabsTrigger value="hnsw" className="flex-1 text-xs"><Settings2 className="h-3 w-3 mr-1.5" />HNSW</TabsTrigger>
                            <TabsTrigger value="kag" className="flex-1 text-xs"><Network className="h-3 w-3 mr-1.5 text-indigo-400" />KAG Graph</TabsTrigger>
                            <TabsTrigger value="cache" className="flex-1 text-xs"><Layers className="h-3 w-3 mr-1.5" />Hot Cache</TabsTrigger>
                            <TabsTrigger value="mrl" className="flex-1 text-xs">
                                <Layers className="h-3 w-3 mr-1.5 text-sky-400" />
                                MRL Cascade
                                {stats.is_mrl && (
                                    <span className="ml-1 px-1 py-0.2 rounded bg-sky-500/20 text-sky-300 text-[9px] font-mono">
                                        {stats.mrl_cutoff_dimension}d
                                    </span>
                                )}
                            </TabsTrigger>
                            <TabsTrigger value="resources" className="flex-1 text-xs"><HardDrive className="h-3 w-3 mr-1.5" />Resources</TabsTrigger>
                        </TabsList>

                        {/* ── HNSW Tab ─────────────────────────────────── */}
                        <TabsContent value="hnsw" className="space-y-4 py-1">
                            {/* Live values badge row */}
                            <div className="flex items-center gap-3 p-2 rounded-lg bg-zinc-900/60 border border-white/5 mb-2">
                                <div className="text-[10px] text-zinc-400 uppercase font-bold tracking-wider">Live values:</div>
                                <div className="flex gap-3 text-xs font-mono">
                                    <span className="text-emerald-400">EF Search: <strong>{stats.ef_search ?? '…'}</strong></span>
                                    <span className="text-sky-400">EF Const: <strong>{stats.ef_construction ?? '…'}</strong></span>
                                    <span className="text-purple-400">M: <strong>{stats.m ?? '…'}</strong></span>
                                </div>
                            </div>
                            <div className="flex items-center gap-2 text-zinc-400 border-b border-white/5 pb-2">
                                <Settings2 className="h-4 w-4" />
                                <h4 className="text-sm font-semibold">HNSW Configuration (Dynamic)</h4>
                            </div>
                            <ConfigField
                                label="EF Search"
                                description="Search depth — higher = better recall, higher latency (Hot-patchable)"
                                value={stats.indexing_queue > 0 ? "⏳ Indexing in progress..." : `Current: ${stats.ef_search ?? '?'}`}
                                onSave={(val: string) => configMutation.mutate({ ef_search: parseInt(val) })}
                            />
                            <ConfigField
                                label="EF Construction"
                                description="Build quality — affects NEW points only (not existing graph)"
                                value={`Current: ${stats.ef_construction ?? '?'}`}
                                onSave={(val: string) => configMutation.mutate({ ef_construction: parseInt(val) })}
                            />
                            <ConfigField
                                label="M (Max Connections)"
                                description="Graph degree — requires index Rebuild if changed (restart unsafe)"
                                value={`Current: ${stats.m ?? '?'}`}
                                onSave={(val: string) => configMutation.mutate({ m: parseInt(val) })}
                            />
                            <div className="p-3 rounded bg-blue-500/5 border border-blue-500/20 text-[10px] text-blue-400 leading-relaxed">
                                <strong>EF Search</strong> takes effect immediately — no restart needed.<br />
                                <strong>EF Construction &amp; M</strong> only affect vectors inserted after the change.
                                Changing M without a full rebuild leaves the existing graph at the old degree.
                            </div>
                        </TabsContent>

                        {/* ── KAG Graph Tab ────────────────────────────── */}
                        <TabsContent value="kag" className="space-y-4 py-1">
                            <div className="grid grid-cols-3 gap-3">
                                <div className="p-3 rounded-lg bg-zinc-900 border border-white/5 space-y-1">
                                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">Explicit Edges</div>
                                    <div className="text-xl font-mono font-bold text-indigo-400">
                                        {(stats.kag_graph?.edges ?? 0).toLocaleString()}
                                    </div>
                                    <div className="text-[10px] text-zinc-500">Directed Entity Links</div>
                                </div>
                                <div className="p-3 rounded-lg bg-zinc-900 border border-white/5 space-y-1">
                                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">Graph Nodes</div>
                                    <div className="text-xl font-mono font-bold text-sky-400">
                                        {(stats.kag_graph?.nodes ?? 0).toLocaleString()}
                                    </div>
                                    <div className="text-[10px] text-zinc-500">Connected Vertices</div>
                                </div>
                                <div className="p-3 rounded-lg bg-zinc-900 border border-white/5 space-y-1">
                                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">CSR Memory</div>
                                    <div className="text-xl font-mono font-bold text-emerald-400">
                                        {formatBytes(stats.kag_graph?.memory_bytes ?? 0)}
                                    </div>
                                    <div className="text-[10px] text-zinc-500">Compressed Sparse Row</div>
                                </div>
                            </div>

                            <div className="p-3.5 rounded-lg bg-zinc-900 border border-white/5 space-y-3">
                                <div className="text-xs font-semibold text-zinc-200 flex items-center justify-between">
                                    <span className="flex items-center gap-1.5">
                                        <Network className="h-3.5 w-3.5 text-indigo-400" />
                                        Native KAG Vector-Graph Engine
                                    </span>
                                    <span className="font-mono text-[10px] px-2 py-0.5 rounded bg-emerald-950 text-emerald-400 border border-emerald-500/20">
                                        5.08 µs Reachability
                                    </span>
                                </div>
                                <div className="space-y-2 text-xs">
                                    <div className="p-2.5 rounded bg-zinc-950/60 border border-white/5 space-y-1">
                                        <div className="text-zinc-200 font-medium">Declarative Metadata Induction &amp; Traversal</div>
                                        <div className="text-[10px] text-zinc-400 leading-relaxed">
                                            Graph relations are indexed in a high-speed Compressed Sparse Row (CSR) structure with 110× SIMD bitmask pre-filtering. Traversal queries fuse explicit graph hops with HNSW vector similarity search in a unified pipeline.
                                        </div>
                                    </div>
                                </div>
                                <Button
                                    size="sm"
                                    variant="outline"
                                    className="w-full text-xs font-medium border-indigo-500/30 text-indigo-300 hover:bg-indigo-500/10"
                                    onClick={() => {
                                        setOpen(false)
                                        navigate(`/graph?collection=${collectionName}`)
                                    }}
                                >
                                    <Network className="mr-2 h-3.5 w-3.5 text-indigo-400" />
                                    Open Graph Explorer &amp; Induction
                                </Button>
                            </div>
                        </TabsContent>

                        {/* ── Cache Tab ────────────────────────────────── */}
                        <TabsContent value="cache">
                            <CacheControlPanel collectionName={collectionName} formatBytes={formatBytes} />
                        </TabsContent>

                        {/* ── MRL Cascade Tab ──────────────────────────── */}
                        <TabsContent value="mrl" className="space-y-4 py-1">
                            {stats.is_mrl ? (
                                <div className="space-y-4">
                                    <div className="flex items-center justify-between p-3 rounded-lg bg-sky-950/20 border border-sky-500/20">
                                        <div className="flex items-center gap-2.5">
                                            <div className="p-1.5 rounded bg-sky-500/20 text-sky-400">
                                                <Layers className="h-4 w-4" />
                                            </div>
                                            <div>
                                                <div className="text-xs font-semibold text-sky-200">Matryoshka Representation Learning (MRL)</div>
                                                <div className="text-[10px] text-sky-400/80">Nested Dimensionality Cascade Engine</div>
                                            </div>
                                        </div>
                                        {prefixIndex ? (
                                            <Badge className="bg-sky-500/20 text-sky-300 border border-sky-500/30 text-[10px] font-mono">
                                                PREFIX INDEX
                                            </Badge>
                                        ) : (
                                            <Badge className="bg-amber-500/20 text-amber-300 border border-amber-500/30 text-[10px] font-mono">
                                                FULL INDEX
                                            </Badge>
                                        )}
                                    </div>

                                    {!prefixIndex && (
                                        <div className="p-2.5 rounded bg-amber-950/30 border border-amber-500/20 text-[11px] text-amber-200/90">
                                            A cutoff is configured, but this collection's graph indexes all {stats.dimension} dimensions
                                            (created before v4.2.5, a non-L2 / cosine or multi-component schema, or <code>HS_MRL_INDEX=0</code>).
                                            Re-create the collection to get the prefix index.
                                        </div>
                                    )}

                                    <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
                                        <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1">
                                            <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">Index Width</div>
                                            <div className="text-2xl font-mono font-bold text-sky-400">{indexDim}d</div>
                                            <div className="text-[10px] text-zinc-500">Cutoff {stats.mrl_cutoff_dimension}d · graph phase</div>
                                        </div>
                                        <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1">
                                            <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">Full Dimension</div>
                                            <div className="text-2xl font-mono font-bold text-zinc-200">{stats.dimension}d</div>
                                            <div className="text-[10px] text-zinc-500">Full Vector Space</div>
                                        </div>
                                        <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1">
                                            <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">Scan Reduction</div>
                                            <div className="text-2xl font-mono font-bold text-emerald-400">
                                                {indexDim ? (stats.dimension / indexDim).toFixed(1) : '1.0'}x
                                            </div>
                                            <div className="text-[10px] text-zinc-500">RAM / Bandwidth Ratio</div>
                                        </div>
                                        <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1">
                                            <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">Rerank Pool</div>
                                            <div className="text-2xl font-mono font-bold text-amber-400">{stats.mrl_rerank_top_k ? `≥ ${stats.mrl_rerank_top_k}` : 'k × 4'}</div>
                                            <div className="text-[10px] text-zinc-500">max(top_k × oversample, rerank_top_k)</div>
                                        </div>
                                    </div>

                                    <div className="p-3.5 rounded-lg bg-zinc-900 border border-white/5 space-y-3">
                                        <div className="text-xs font-semibold text-zinc-200 flex items-center gap-1.5">
                                            <Zap className="h-3.5 w-3.5 text-amber-400" />
                                            2-Stage Query Cascade Architecture
                                        </div>
                                        <div className="space-y-2 text-xs">
                                            <div className="flex items-start gap-2.5 p-2.5 rounded bg-zinc-950/60 border border-white/5">
                                                <span className="font-mono text-[10px] px-1.5 py-0.5 rounded bg-sky-950 text-sky-400 border border-sky-500/20 shrink-0">Stage 1</span>
                                                <div className="space-y-0.5">
                                                    <div className="font-medium text-zinc-200 text-xs">Graph Search (Prefix [0..{indexDim}])</div>
                                                    <div className="text-[10px] text-zinc-400">
                                                        {prefixIndex
                                                            ? `The HNSW graph and its codes hold only the leading ${indexDim} coordinates: ${(stats.dimension / indexDim).toFixed(1)}× less graph RAM and distance work.`
                                                            : `The graph indexes the full ${stats.dimension}d vector.`}
                                                    </div>
                                                </div>
                                            </div>
                                            <div className="flex items-start gap-2.5 p-2.5 rounded bg-zinc-950/60 border border-white/5">
                                                <span className="font-mono text-[10px] px-1.5 py-0.5 rounded bg-emerald-950 text-emerald-400 border border-emerald-500/20 shrink-0">Stage 2</span>
                                                <div className="space-y-0.5">
                                                    <div className="font-medium text-zinc-200 text-xs">High-Fidelity Rerank (Full {stats.dimension}d Space)</div>
                                                    <div className="text-[10px] text-zinc-400">
                                                        Candidates are re-scored on the complete {stats.dimension}d vector from the memory-mapped exact store, so returned distances are full-vector distances.
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            ) : (
                                <div className="py-8 text-center text-xs text-zinc-500 space-y-2">
                                    <Layers className="h-8 w-8 mx-auto opacity-30 text-zinc-400" />
                                    <p className="font-medium text-zinc-400">MRL Cascade is not enabled for this collection</p>
                                    <p className="text-[11px] text-zinc-500 max-w-sm mx-auto">
                                        This index executes queries directly across the full monolithic {stats.dimension}d vector representation without prefix truncation.
                                    </p>
                                </div>
                            )}
                        </TabsContent>

                        {/* ── Resources Tab ────────────────────────────── */}
                        <TabsContent value="resources" className="space-y-4 py-1">
                            <div className="grid grid-cols-2 gap-4">
                                <div className="p-4 rounded-lg bg-zinc-900 border border-white/5 space-y-1">
                                    <div className="flex items-center gap-2 text-zinc-400">
                                        <HardDrive className="h-3 w-3" />
                                        <span className="text-[10px] uppercase font-bold tracking-wider">Disk Usage</span>
                                    </div>
                                    <div className="text-xl font-mono font-bold text-blue-400">
                                        {formatBytes(stats.usage?.disk_bytes)}
                                    </div>
                                </div>
                                <div className="p-4 rounded-lg bg-zinc-900 border border-white/5 space-y-1">
                                    <div className="flex items-center gap-2 text-zinc-400">
                                        <Cpu className="h-3 w-3" />
                                        <span className="text-[10px] uppercase font-bold tracking-wider">RAM (Est.)</span>
                                    </div>
                                    <div className="text-xl font-mono font-bold text-purple-400">
                                        {formatBytes(stats.usage?.ram_bytes)}
                                    </div>
                                </div>
                            </div>
                            <div className="grid grid-cols-2 gap-4">
                                <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1.5">
                                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">HNSW Indexing Queue</div>
                                    <div className="text-2xl font-mono font-bold text-white">{stats.indexing_queue ?? 0}</div>
                                    <div className="text-[10px] text-zinc-500">Vectors awaiting graph integration</div>
                                </div>
                                <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1.5">
                                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400">Write Buffer Status</div>
                                    <div className="text-2xl font-mono font-bold text-emerald-400">{stats.write_buffer_size ?? 0}</div>
                                    <div className="text-[10px] text-zinc-500">Unindexed vectors available for searching</div>
                                </div>
                            </div>
                            <div className="grid grid-cols-2 gap-4">
                                <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1">
                                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400 mb-1">Quantization Mode</div>
                                    <div className="flex items-center gap-2">
                                        <span className="text-sm font-mono font-bold text-amber-400">
                                            {quantizationModeLabel(stats.quantization)}
                                        </span>
                                    </div>
                                    <div className="text-[10px] text-zinc-500">
                                        {stats.dimension}d · {stats.metric}
                                    </div>
                                    {needsCalibration(stats.quantization) && (
                                        stats.quantizer_calibrated === false ? (
                                            <div className="text-[10px] text-amber-400">
                                                Default codebook — calibrates automatically as shards grow, or run “Rebuild Index”.
                                            </div>
                                        ) : stats.quantizer_calibrated === true ? (
                                            <div className="text-[10px] text-emerald-400">
                                                Calibrated on collection data.
                                            </div>
                                        ) : (
                                            <div className="text-[10px] text-amber-400">
                                                Trained quantizer — calibrated online (server ≥ 4.2.5) or by “Rebuild Index”.
                                            </div>
                                        )
                                    )}
                                </div>
                                <div className="p-3 rounded bg-zinc-900 border border-white/5 space-y-1">
                                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400 mb-1">MRL Cascade Status</div>
                                    <div className="flex items-center gap-2">
                                        {stats.is_mrl ? (
                                            <span className="text-sm font-mono font-bold text-sky-400 flex items-center gap-1.5">
                                                <Layers className="h-3.5 w-3.5" /> Cutoff: {stats.mrl_cutoff_dimension}d
                                            </span>
                                        ) : (
                                            <span className="text-sm font-mono text-zinc-500">Disabled (Monolithic)</span>
                                        )}
                                    </div>
                                    <div className="text-[10px] text-zinc-500">
                                        {stats.is_mrl ? `Rerank Top ${stats.mrl_rerank_top_k || 100} in full ${stats.dimension}d` : `${stats.dimension}d single-phase search`}
                                    </div>
                                </div>
                            </div>
                        </TabsContent>
                    </Tabs>
                )}
            </DialogContent>
        </Dialog>
    )
}

function ConfigField({ label, description, value, onSave }: any) {
    const [inputValue, setInputValue] = useState("")

    return (
        <div className="flex items-center justify-between gap-4">
            <div className="flex-1">
                <div className="text-sm font-medium">{label}</div>
                <div className="text-[11px] text-muted-foreground">{description}</div>
                <div className="text-[10px] font-mono text-zinc-500 mt-0.5">{value}</div>
            </div>
            <div className="flex items-center gap-2">
                <Input
                    className="h-8 w-20 text-xs bg-zinc-900 border-white/10"
                    placeholder="New val"
                    value={inputValue}
                    onChange={(e) => setInputValue(e.target.value)}
                />
                <Button variant="outline" size="sm" className="h-8 px-2 text-[10px]" onClick={() => onSave(inputValue)}>Set</Button>
            </div>
        </div>
    )
}

// ─── Cache Control Panel ────────────────────────────────────────────────────

function CacheControlPanel({ collectionName, formatBytes }: { collectionName: string; formatBytes: (b: number) => string }) {
    const queryClient = useQueryClient()
    const [policy, setPolicy] = useState("lru")
    const [annThreshold, setAnnThreshold] = useState("")
    const [ttlSeconds] = useState("300")
    const [copied, setCopied] = useState(false)

    const { data: cache, isLoading } = useQuery({
        queryKey: ['cache-stats', collectionName],
        queryFn: () => getCacheStats(collectionName),
        refetchInterval: 3000,
        retry: false,
    })

    const clearMutation = useMutation({
        mutationFn: () => clearCache(collectionName),
        onSuccess: () => queryClient.invalidateQueries({ queryKey: ['cache-stats', collectionName] })
    })

    const configMutation = useMutation({
        mutationFn: ({ p, t }: { p: string; t: string }) =>
            updateCacheConfig(collectionName, p, t ? parseFloat(t) : null),
        onSuccess: () => queryClient.invalidateQueries({ queryKey: ['cache-stats', collectionName] })
    })

    const hitRateBar = (r: number) => (
        <div className="flex items-center gap-2">
            <div className="flex-1 h-1.5 rounded-full bg-zinc-800 overflow-hidden">
                <div
                    className={`h-full rounded-full transition-all duration-500 ${r >= 0.8 ? "bg-emerald-500" : r >= 0.5 ? "bg-amber-500" : "bg-red-500"
                        }`}
                    style={{ width: `${Math.min(r * 100, 100)}%` }}
                />
            </div>
            <span className={`text-xs font-mono font-bold ${r >= 0.8 ? "text-emerald-400" : r >= 0.5 ? "text-amber-400" : "text-red-400"
                }`}>{(r * 100).toFixed(1)}%</span>
        </div>
    )

    if (isLoading) return <div className="py-8 text-center text-xs text-zinc-500">Loading cache stats...</div>

    if (!cache) return (
        <div className="py-6 rounded-lg border border-dashed border-zinc-700 text-center text-xs text-zinc-500 space-y-1">
            <Layers className="h-6 w-6 mx-auto mb-2 opacity-40" />
            <p>Cache disabled or collection not active.</p>
            <p className="text-zinc-600">Set <code className="text-zinc-500">HYPERSPACE_CACHE_ENABLED=true</code> to enable.</p>
        </div>
    )

    return (
        <div className="space-y-4 py-1">
            {/* Live Stats */}
            <div className="grid grid-cols-2 gap-3">
                <div className="rounded-lg bg-zinc-900 border border-white/5 p-3 space-y-2">
                    <div className="flex items-center gap-1.5 text-zinc-400">
                        <TrendingUp className="h-3 w-3" />
                        <span className="text-[10px] uppercase font-bold tracking-wider">L1 Hit Rate</span>
                    </div>
                    {hitRateBar(cache.l1_hit_rate ?? 0)}
                    <div className="text-[10px] text-zinc-500">{(cache.l1_size ?? 0).toLocaleString()} vectors in L1</div>
                </div>
                <div className="rounded-lg bg-zinc-900 border border-white/5 p-3 space-y-2">
                    <div className="flex items-center gap-1.5 text-zinc-400">
                        <TrendingUp className="h-3 w-3" />
                        <span className="text-[10px] uppercase font-bold tracking-wider">L2 Hit Rate</span>
                    </div>
                    {hitRateBar(cache.l2_hit_rate ?? 0)}
                    <div className="text-[10px] text-zinc-500">{(cache.l2_index_size ?? 0).toLocaleString()} in ANN graph</div>
                </div>
                <div className="rounded-lg bg-zinc-900 border border-white/5 p-3">
                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400 mb-1">Cache RAM</div>
                    <div className="text-lg font-mono font-bold text-purple-400">{formatBytes(cache.estimated_memory_bytes ?? 0)}</div>
                    <div className="text-[10px] text-zinc-500">L1 hot tier</div>
                </div>
                <div className="rounded-lg bg-zinc-900 border border-white/5 p-3">
                    <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400 mb-1">Tombstones / Pending</div>
                    <div className="text-lg font-mono font-bold">
                        <span className={cache.tombstone_count > 0 ? "text-amber-400" : "text-zinc-500"}>{cache.tombstone_count ?? 0}</span>
                        <span className="text-zinc-600 mx-1">/</span>
                        <span className={cache.pending_rebuild > 0 ? "text-sky-400" : "text-zinc-500"}>{cache.pending_rebuild ?? 0}</span>
                    </div>
                    <div className="text-[10px] text-zinc-500">cleanup / rebuild queue</div>
                </div>
            </div>

            {/* Hot Controls */}
            <div className="border-t border-white/5 pt-3 space-y-3">
                <div className="text-[10px] uppercase font-bold tracking-wider text-zinc-400 flex items-center gap-1.5">
                    <Settings2 className="h-3 w-3" /> Hot Reconfiguration
                </div>

                <div className="grid grid-cols-2 gap-3">
                    <div className="space-y-1.5">
                        <Label className="text-[11px] text-zinc-400">Eviction Policy</Label>
                        <Select value={policy} onValueChange={setPolicy}>
                            <SelectTrigger className="h-8 text-xs bg-zinc-900 border-white/10">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="lru" className="text-xs">LRU — Least Recently Used</SelectItem>
                                <SelectItem value="lfu" className="text-xs">LFU — Least Frequently Used</SelectItem>
                                <SelectItem value="ttl" className="text-xs">TTL — Time-based expiry</SelectItem>
                            </SelectContent>
                        </Select>
                    </div>
                    <div className="space-y-1.5">
                        <Label className="text-[11px] text-zinc-400">ANN Threshold <span className="text-zinc-600">(blank = disable L2)</span></Label>
                        <Input
                            className="h-8 text-xs bg-zinc-900 border-white/10"
                            placeholder="e.g. 0.15"
                            value={annThreshold}
                            onChange={e => setAnnThreshold(e.target.value)}
                        />
                    </div>
                </div>

                <div className="flex gap-2">
                    <Button
                        size="sm"
                        className="flex-1 h-8 text-xs"
                        onClick={() => configMutation.mutate({ p: policy, t: annThreshold })}
                        disabled={configMutation.isPending}
                    >
                        Apply Config
                    </Button>
                    <Button
                        size="sm"
                        variant="destructive"
                        className="h-8 text-xs px-3"
                        onClick={async () => {
                            if (await ask("Flush cache", `Flush hot cache for '${collectionName}'? Next requests will hit disk until warmed.`)) {
                                clearMutation.mutate()
                            }
                        }}
                        disabled={clearMutation.isPending}
                    >
                        <FlameKindling className="h-3.5 w-3.5 mr-1.5" />
                        Flush Cache
                    </Button>
                </div>
            </div>

            {/* TTL Guide */}
            <div className="rounded-lg bg-amber-500/5 border border-amber-500/15 p-3 space-y-2">
                <div className="flex items-center gap-1.5 text-amber-400 text-[10px] uppercase font-bold tracking-wider">
                    <Clock className="h-3 w-3" /> Per-Vector TTL
                </div>
                <p className="text-[10px] text-zinc-400 leading-relaxed">
                    TTL is set per-vector at insert time via the <code className="text-amber-300/80">__ttl</code> metadata key
                    (value in seconds). The cache automatically evicts expired vectors every 100 ms.
                </p>
                <div className="rounded bg-zinc-900 border border-white/5 p-2">
                    <code className="text-[10px] text-emerald-400 font-mono block">
                        {`insert(id=42, vector=[...], metadata={"__ttl": "300"})`}
                    </code>
                    <div className="text-[9px] text-zinc-500 mt-1">→ expires in 5 minutes</div>
                </div>
                <Button
                    variant="ghost"
                    size="sm"
                    className="h-6 px-2 text-[10px] text-zinc-500 hover:text-zinc-300"
                    onClick={() => {
                        navigator.clipboard.writeText(`insert(id=42, vector=[...], metadata={"__ttl": "${ttlSeconds || 300}"})`)
                        setCopied(true)
                        setTimeout(() => setCopied(false), 1500)
                    }}
                >
                    {copied ? "✓ Copied!" : "Copy snippet"}
                </Button>
            </div>
        </div>
    )
}

function TableSkeleton() {
    return Array(3).fill(0).map((_, i) => (
        <TableRow key={i}><TableCell><Skeleton className="h-4 w-20" /></TableCell><TableCell><Skeleton className="h-4 w-12" /></TableCell><TableCell><Skeleton className="h-4 w-10" /></TableCell><TableCell><Skeleton className="h-4 w-10" /></TableCell><TableCell><Skeleton className="h-4 w-10" /></TableCell><TableCell><Skeleton className="h-4 w-10" /></TableCell><TableCell><Skeleton className="h-4 w-8" /></TableCell></TableRow>
    ))
}
