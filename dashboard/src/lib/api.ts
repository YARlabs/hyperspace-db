import axios from "axios"

export const api = axios.create({
    baseURL: "/api",
})

export const setAuthToken = (token: string) => {
    if (token) {
        api.defaults.headers.common["x-api-key"] = token
    } else {
        delete api.defaults.headers.common["x-api-key"]
    }
}

api.interceptors.response.use(
    (response) => response,
    (error) => {
        if (error.response?.status === 401) {
            // Only clear if we're not on login page already
            if (localStorage.getItem("hyperspace_api_key") && !window.location.pathname.includes("/login")) {
                localStorage.removeItem("hyperspace_api_key")
                window.location.href = "/login"
            }
        }
        return Promise.reject(error)
    }
)

const token = localStorage.getItem("hyperspace_api_key")
if (token) setAuthToken(token)

export const fetchStatus = async () => {
    const res = await api.get("/status")
    return res.data
}

/** `host:port` of the gRPC API, as seen from this browser. */
export const grpcAddress = (status?: { grpc_port?: number }) =>
    `${window.location.hostname}:${status?.grpc_port ?? 50051}`

export const fetchHealth = async () => {
    const res = await api.get("/health")
    return res.data
}

export const fetchMetrics = async () => {
    const res = await api.get("/metrics")
    return res.data
}

export const fetchCollections = async () => {
    const res = await api.get("/collections")
    return res.data
}

export const insertVector = async (name: string, data: any) => {
    const res = await api.post(`/collections/${name}/insert`, data)
    return res.data
}

export const searchCollection = async (name: string, payload: any) => {
    const res = await api.post(`/collections/${name}/search`, payload)
    return res.data
}

export const searchBatch = async (name: string, payload: any) => {
    const res = await api.post(`/collections/${name}/search/batch`, payload)
    return res.data
}

export const searchMulti = async (payload: any) => {
    const res = await api.post(`/search/multi`, payload)
    return res.data
}

export const scrollCollection = async (name: string, payload: any) => {
    const res = await api.post(`/collections/${name}/scroll`, payload)
    return res.data
}

export const countFiltered = async (name: string, payload: any) => {
    const res = await api.post(`/collections/${name}/count`, payload)
    return res.data
}

export const updatePayload = async (name: string, id: number, metadata: any, typed_metadata?: any) => {
    const res = await api.post(`/collections/${name}/payload`, { id, metadata, typed_metadata })
    return res.data
}

export const getCollectionStats = (name: string) => api.get(`/collections/${name}/stats`).then(r => r.data)

export const updateCollectionConfig = (name: string, config: any) => api.patch(`/collections/${name}/config`, config)

// Cache management — L0 Hot Tier
export const getCacheStats = (name: string) => api.get(`/collections/${name}/cache/stats`).then(r => r.data)

export const clearCache = (name: string) => api.post(`/collections/${name}/cache/clear`).then(r => r.data)

export const updateCacheConfig = (name: string, policy: string, annThreshold?: number | null) =>
    api.post(`/collections/${name}/cache/config`, {
        policy,
        ann_threshold: annThreshold ?? undefined
    }).then(r => r.data)

export const freezeCollection = async (name: string) => {
    const res = await api.post(`/collections/${name}/freeze`)
    return res.data
}

export const unfreezeCollection = async (name: string) => {
    const res = await api.post(`/collections/${name}/unfreeze`)
    return res.data
}

export const getPoints = async (name: string, ids: number[]) => {
    const res = await api.get(`/collections/${name}/points`, { params: { ids: ids.join(',') } })
    return res.data
}

export const deletePoint = async (name: string, id: number) => {
    const res = await api.delete(`/collections/${name}/points/${id}`)
    return res.data
}

export const fetchAgentRuns = async () => {
    const res = await api.get("/admin/runs")
    return res.data
}

export const fetchAgentRunById = async (sessionId: string) => {
    const res = await api.get(`/admin/runs/${sessionId}`)
    return res.data
}

/** `vectors` is the JSON text of the list. */
export const insertBatch = async (name: string, vectors: string) => {
    await api.post(`/collections/${name}/insert/batch`, `{"vectors":${vectors}}`, {
        headers: { "Content-Type": "application/json" },
    })
}

export const createCollection = async (name: string, dimension: number, metric: string) => {
    await api.post("/collections", { name, dimension, metric })
}

export interface ApiKey {
    id: string
    user_id: string
    role: string
    /** Created here; the other key comes from HYPERSPACE_API_KEY and cannot be revoked. */
    issued: boolean
}

export const fetchApiKeys = async (): Promise<ApiKey[]> => (await api.get("/admin/keys")).data

export const issueApiKey = async (userId: string, role: string): Promise<{ id: string; key: string }> =>
    (await api.post("/admin/keys", { user_id: userId, role })).data

export const revokeApiKey = async (id: string) => {
    await api.delete(`/admin/keys/${id}`)
}

export interface TenantUsage {
    collection_count: number
    vector_count: number
    disk_usage_bytes: number
}

export const fetchUsage = async (): Promise<Record<string, TenantUsage>> => (await api.get("/admin/usage")).data

export interface StorageStatus {
    storage: {
        data_dir: string
        format: number | null
        written_by: string | null
        backup: string | null
        backup_bytes: number
    }
    tiering_compiled: boolean
    backend: string
}

export const fetchStorage = async (): Promise<StorageStatus> => (await api.get("/admin/storage")).data

export interface Backup {
    name: string
    /** Unix time, seconds. */
    created_at: number
    version: string
    bytes: number
    encrypted: boolean
    collections: { name: string; vectors: number }[]
}

export interface Backups {
    directory: string
    running: boolean
    last_error: string | null
    backups: Backup[]
}

export const fetchBackups = async (): Promise<Backups> => (await api.get("/admin/backups")).data

/** Starts one; `fetchBackups` tells when it is done. */
export const createBackup = async () => {
    await api.post("/admin/backups")
}

export const deleteBackup = async (name: string) => {
    await api.delete(`/admin/backups/${name}`)
}

export const restoreFromBackup = async (backup: string, collection: string, newName: string) => {
    await api.post(`/admin/backups/${backup}/restore`, { collection, new_name: newName })
}

export interface GraphLink {
    source_id: number
    target_id: number
    relation: string
    weight: number
}

export const fetchLinks = async (name: string, id: number): Promise<{ total: number; edges: GraphLink[] }> =>
    (await api.get(`/collections/${name}/graph/links`, { params: { id } })).data

export const linkPoints = async (name: string, link: GraphLink) => {
    await api.post(`/collections/${name}/graph/link`, link)
}

export const unlinkPoints = async (name: string, link: GraphLink) => {
    await api.delete(`/collections/${name}/graph/link`, { data: link })
}

/** The server's own words where it sent any. */
export const errorText = (e: any): string => {
    const data = e?.response?.data
    if (typeof data === "string" && data) return data
    if (data?.message || data?.error) return String(data.message || data.error)
    if (e?.response?.status === 403) return "Your API key does not allow this"
    return e?.message ?? String(e)
}

export const deleteCollection = async (name: string) => {
    const res = await api.delete(`/collections/${name}`)
    return res.data
}

export const triggerVacuum = async () => {
    const res = await api.post("/admin/vacuum")
    return res.data
}

export const fetchEcoMetrics = async (range: string) => {
    const res = await api.get(`/eco/metrics`, { params: { range } })
    return res.data
}

export const fetchEsgReportBlob = async (range: string, format: "json" | "csv") => {
    const res = await api.get(`/eco/esg-report`, {
        params: { range, format },
        responseType: 'blob'
    })
    return res.data
}

export const fetchLogs = async () => {
    const res = await api.get("/logs")
    return res.data
}

export const grantCollectionAccess = async (name: string, granteeId: string, privilege: string) => {
    const res = await api.post(`/collections/${name}/grant`, { grantee_id: granteeId, privilege })
    return res.data
}

export const revokeCollectionAccess = async (name: string, granteeId: string) => {
    const res = await api.post(`/collections/${name}/revoke`, { grantee_id: granteeId })
    return res.data
}

export const listCollectionGrants = async (name: string) => {
    const res = await api.get(`/collections/${name}/grants`)
    return res.data
}

// Hyperspace PDK Extensions & Plugins Management
export interface ExtensionProcedureSchema {
    name: string
    description: string
    requires_collection: boolean
    input_schema: Record<string, any>
    output_schema: Record<string, any>
}

export interface ExtensionManifest {
    name: string
    version: string
    author: string
    description: string
    runtime: string
    enabled: boolean
    source: string
    hooks: string[]
    procedures: ExtensionProcedureSchema[]
    custom_metrics: Array<{
        name: string
        description: string
        is_symmetric: boolean
        preserves_unit_norm: boolean
    }>
}

export interface ExtensionsCatalogResponse {
    pdk_version: string
    pdk_api_version: number
    plugins_dir: string
    supported_metrics: string[]
    extensions: ExtensionManifest[]
}

export const fetchExtensionsCatalog = async (): Promise<ExtensionsCatalogResponse> => {
    const res = await api.get("/extensions")
    return res.data
}

export const enableExtension = async (plugin: string) => {
    const res = await api.post(`/extensions/${plugin}/enable`)
    return res.data
}

export const disableExtension = async (plugin: string) => {
    const res = await api.post(`/extensions/${plugin}/disable`)
    return res.data
}

export const reloadExtensions = async () => {
    const res = await api.post("/extensions/reload")
    return res.data
}

export const callExtensionProcedure = async (
    plugin: string,
    method: string,
    args: Record<string, any>,
    collection?: string
) => {
    if (collection && collection.trim() !== "") {
        const res = await api.post(`/collections/${collection.trim()}/ext/${plugin}/${method}`, args)
        return res.data
    }
    const res = await api.post(`/ext/${plugin}/${method}`, args)
    return res.data
}

export const uploadExtensionHsp = async (file: File) => {
    const formData = new FormData()
    formData.append("file", file)
    const res = await api.post("/extensions/upload", formData, {
        headers: {
            "Content-Type": "multipart/form-data",
        },
    })
    return res.data
}

export const installFromHub = async (pluginName: string, version?: string) => {
    const res = await api.post("/hub/install", {
        plugin_name: pluginName,
        version: version || "latest",
        hub_url: "https://the.yar.ink",
    })
    return res.data
}

export interface HubPluginCard {
    name: string
    version: string
    author: string
    description: string
    category: string
    downloads: number
    license: string
    is_official: boolean
    tags: string[]
}

/** The public plugin list. Fails without internet access; packages can then be uploaded by hand. */
export const fetchHubCatalog = async (): Promise<HubPluginCard[]> => {
    const res = await fetch("https://the.yar.ink/v1/hub/catalog", { signal: AbortSignal.timeout(5000) })
    if (!res.ok) throw new Error(`The plugin hub answered ${res.status}`)
    return res.json()
}
