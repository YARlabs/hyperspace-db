import { useMutation, useQuery } from "@tanstack/react-query"
import { api, errorText, fetchStorage, triggerVacuum } from "@/lib/api"
import { BackupsCard } from "@/components/BackupsCard"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"

function Row({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <div className="flex flex-wrap justify-between gap-2 border-b border-border/40 py-2 text-sm last:border-0">
            <span className="text-muted-foreground">{label}</span>
            <span className="break-all font-mono">{children}</span>
        </div>
    )
}

export function StorageTab() {
    const { data, error } = useQuery({ queryKey: ["storage"], queryFn: fetchStorage })
    const flush = useMutation({ mutationFn: () => api.post("/admin/snapshot") })
    const release = useMutation({ mutationFn: triggerVacuum })
    const storage = data?.storage
    const tiered = data?.backend.toLowerCase() === "s3"

    return (
        <div className="grid gap-6 lg:grid-cols-2">
            <BackupsCard />

            <Card>
                <CardHeader>
                    <CardTitle>Data directory</CardTitle>
                    <CardDescription>Data of earlier releases is copied, then upgraded at the first start.</CardDescription>
                </CardHeader>
                <CardContent>
                    {error && <p className="text-sm text-destructive">{errorText(error)}</p>}
                    {storage && (
                        <>
                            <Row label="Path">{storage.data_dir}</Row>
                            <Row label="Format">
                                {storage.format ? `${storage.format} (written by ${storage.written_by})` : "upgrade not finished, see the server log"}
                            </Row>
                            <Row label="Copy from before the upgrade">
                                {storage.backup ? `${storage.backup} (${(storage.backup_bytes / 2 ** 30).toFixed(2)} GB)` : "none"}
                            </Row>
                            <Row label="Chunks are kept">
                                {tiered && data?.tiering_compiled ? "locally and in S3" : "locally"}
                            </Row>
                            {tiered && !data?.tiering_compiled && (
                                <p className="mt-2 text-sm text-amber-400">
                                    HS_STORAGE_BACKEND=s3 has no effect: this server was built without the s3-tiering feature.
                                </p>
                            )}
                            {storage.backup && (
                                <p className="mt-3 text-sm text-muted-foreground">
                                    To return to the earlier release, stop the server and run <code>hyperspace-server data rollback</code>.
                                    Once you do not need that any more, delete the copy to free the space.
                                </p>
                            )}
                        </>
                    )}
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>Maintenance</CardTitle>
                    <CardDescription>Neither is needed in normal operation.</CardDescription>
                </CardHeader>
                <CardContent className="space-y-4 text-sm">
                    <div>
                        <Button variant="outline" disabled={flush.isPending} onClick={() => flush.mutate()}>Checkpoint all collections</Button>
                        <p className="mt-1 text-muted-foreground">Writes the current state to disk, so that the next start has less log to replay. This is not a backup.</p>
                        {flush.isSuccess && <p className="text-emerald-400">Done.</p>}
                        {flush.error && <p className="text-destructive">{errorText(flush.error)}</p>}
                    </div>
                    <div>
                        <Button variant="outline" disabled={release.isPending} onClick={() => release.mutate()}>Release unused memory</Button>
                        <p className="mt-1 text-muted-foreground">Returns freed memory to the operating system.</p>
                        {release.isSuccess && <p className="text-emerald-400">Done.</p>}
                        {release.error && <p className="text-destructive">{errorText(release.error)}</p>}
                    </div>
                </CardContent>
            </Card>
        </div>
    )
}
