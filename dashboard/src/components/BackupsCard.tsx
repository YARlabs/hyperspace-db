import { useState } from "react"
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { createBackup, deleteBackup, errorText, fetchBackups, restoreFromBackup, type Backup } from "@/lib/api"
import { ask, notify } from "@/lib/dialogs"
import { formatBytes } from "@/lib/utils"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"

/** `default_admin_docs` is shown as the collection `docs` of `default_admin`. */
const shortName = (internal: string) => internal.replace(/^default_admin_/, "")

function RestoreDialog({ backup, onClose }: { backup: Backup; onClose: () => void }) {
    const queryClient = useQueryClient()
    const [collection, setCollection] = useState(backup.collections[0]?.name ?? "")
    const [name, setName] = useState("")
    const restore = useMutation({
        mutationFn: () => restoreFromBackup(backup.name, collection, name.trim()),
        onSuccess: () => {
            queryClient.invalidateQueries({ queryKey: ["collections"] })
            notify(`Restored as "${name.trim()}"`)
            onClose()
        },
    })

    return (
        <Dialog open onOpenChange={(open) => !open && onClose()}>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>Restore a collection</DialogTitle>
                    <DialogDescription>
                        It is added under a new name; the existing collection stays as it is. To replace all data, stop the
                        server and run <code>hyperspace-server data restore {backup.name}</code>.
                    </DialogDescription>
                </DialogHeader>
                <form className="space-y-4" onSubmit={(e) => { e.preventDefault(); restore.mutate() }}>
                    <div className="space-y-2">
                        <Label htmlFor="restore-collection">Collection</Label>
                        <select
                            id="restore-collection"
                            className="h-9 w-full rounded-md border border-input bg-background px-3 text-sm"
                            value={collection}
                            onChange={(e) => setCollection(e.target.value)}
                        >
                            {backup.collections.map((c) => (
                                <option key={c.name} value={c.name}>
                                    {shortName(c.name)} ({c.vectors.toLocaleString()} vectors)
                                </option>
                            ))}
                        </select>
                    </div>
                    <div className="space-y-2">
                        <Label htmlFor="restore-name">New name</Label>
                        <Input id="restore-name" value={name} onChange={(e) => setName(e.target.value)} placeholder={`${shortName(collection)}_restored`} />
                    </div>
                    {restore.error && <p className="text-sm text-destructive">{errorText(restore.error)}</p>}
                    <Button type="submit" disabled={!collection || !name.trim() || restore.isPending}>
                        {restore.isPending ? "Restoring…" : "Restore"}
                    </Button>
                </form>
            </DialogContent>
        </Dialog>
    )
}

export function BackupsCard() {
    const queryClient = useQueryClient()
    const refresh = () => queryClient.invalidateQueries({ queryKey: ["backups"] })
    const { data, error } = useQuery({
        queryKey: ["backups"],
        queryFn: fetchBackups,
        refetchInterval: (query) => (query.state.data?.running ? 1000 : 15000),
    })
    const create = useMutation({ mutationFn: createBackup, onSettled: refresh })
    const remove = useMutation({ mutationFn: deleteBackup, onSettled: refresh, onError: (e) => notify(errorText(e)) })
    const [restoring, setRestoring] = useState<Backup | null>(null)
    const busy = create.isPending || !!data?.running

    const askAndDelete = async (backup: Backup) => {
        if (await ask("Delete", `Delete the backup ${backup.name}? It cannot be brought back.`)) remove.mutate(backup.name)
    }

    return (
        <Card className="lg:col-span-2">
            <CardHeader className="flex flex-row items-start justify-between gap-3 space-y-0">
                <div className="space-y-1.5">
                    <CardTitle>Backups</CardTitle>
                    <CardDescription>
                        Complete copies made while the server runs{data && <>, in <code className="break-all">{data.directory}</code></>}.
                        For protection against a broken disk keep them on another one (HS_BACKUP_DIR).
                    </CardDescription>
                </div>
                <Button className="shrink-0" disabled={busy} onClick={() => create.mutate()}>{busy ? "Backing up…" : "Back up now"}</Button>
            </CardHeader>
            <CardContent className="space-y-3">
                {(error || create.error) && <p className="text-sm text-destructive">{errorText(error ?? create.error)}</p>}
                {data?.last_error && <p className="text-sm text-destructive">The last backup failed: {data.last_error}</p>}
                {data?.backups.length === 0 && !busy && <p className="text-sm text-muted-foreground">There are no backups yet.</p>}
                {data?.backups.map((b) => (
                    <div key={b.name} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border/40 p-3 text-sm">
                        <div>
                            <div className="flex items-center gap-2">
                                <span className="font-medium">{new Date(b.created_at * 1000).toLocaleString()}</span>
                                {b.encrypted && <Badge variant="secondary">encrypted</Badge>}
                            </div>
                            <div className="text-muted-foreground">
                                <span className="font-mono">{b.name}</span> · {b.collections.length} collections ·{" "}
                                {b.collections.reduce((sum, c) => sum + c.vectors, 0).toLocaleString()} vectors · {formatBytes(b.bytes)} · version {b.version}
                            </div>
                        </div>
                        <div className="flex gap-2">
                            <Button size="sm" variant="outline" disabled={!b.collections.length} onClick={() => setRestoring(b)}>Restore…</Button>
                            <Button size="sm" variant="outline" disabled={remove.isPending} onClick={() => askAndDelete(b)}>Delete</Button>
                        </div>
                    </div>
                ))}
            </CardContent>
            {restoring && <RestoreDialog backup={restoring} onClose={() => setRestoring(null)} />}
        </Card>
    )
}
