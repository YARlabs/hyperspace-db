import { ask, notify } from "@/lib/dialogs"
import { useState } from "react"
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { Copy } from "lucide-react"
import { errorText, fetchApiKeys, fetchUsage, issueApiKey, revokeApiKey } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"

export function ApiKeysTab() {
    const queryClient = useQueryClient()
    const [user, setUser] = useState("")
    const [role, setRole] = useState("readwrite")
    const { data: keys, error } = useQuery({ queryKey: ["api-keys"], queryFn: fetchApiKeys })
    const { data: usage } = useQuery({ queryKey: ["usage"], queryFn: fetchUsage })
    const refresh = () => queryClient.invalidateQueries({ queryKey: ["api-keys"] })

    const issue = useMutation({
        meta: { inline: true },
        mutationFn: () => issueApiKey(user.trim(), role),
        onSuccess: () => {
            setUser("")
            refresh()
        },
    })
    const revoke = useMutation({
        mutationFn: revokeApiKey,
        onSuccess: refresh,
        onError: (e) => notify("Not revoked: " + errorText(e)),
    })

    return (
        <div className="space-y-6">
            <Card>
                <CardHeader>
                    <CardTitle>API keys</CardTitle>
                    <CardDescription>
                        Every user has their own collections. The key from HYPERSPACE_API_KEY is replaced when that variable changes.
                    </CardDescription>
                </CardHeader>
                <CardContent className="space-y-4">
                    <form
                        className="flex flex-wrap items-end gap-3"
                        onSubmit={(e) => {
                            e.preventDefault()
                            issue.mutate()
                        }}
                    >
                        <div className="space-y-1">
                            <Label htmlFor="key-user">User</Label>
                            <Input id="key-user" value={user} onChange={(e) => setUser(e.target.value)} placeholder="team-search" />
                        </div>
                        <div className="space-y-1">
                            <Label htmlFor="key-role">Role</Label>
                            <Select value={role} onValueChange={setRole}>
                                <SelectTrigger id="key-role" className="w-40"><SelectValue /></SelectTrigger>
                                <SelectContent>
                                    <SelectItem value="readonly">Read only</SelectItem>
                                    <SelectItem value="readwrite">Read and write</SelectItem>
                                    <SelectItem value="admin">Admin</SelectItem>
                                </SelectContent>
                            </Select>
                        </div>
                        <Button type="submit" disabled={!user.trim() || issue.isPending}>Create key</Button>
                    </form>
                    {issue.error && <p className="text-sm text-destructive">{errorText(issue.error)}</p>}
                    {issue.data && (
                        <div className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-sm">
                            <p className="mb-2">Copy the key now: it is stored only as a hash and cannot be shown again.</p>
                            <div className="flex items-center gap-2">
                                <code className="break-all">{issue.data.key}</code>
                                <Button variant="ghost" size="icon" aria-label="Copy key" onClick={() => navigator.clipboard.writeText(issue.data.key)}>
                                    <Copy className="h-4 w-4" />
                                </Button>
                            </div>
                        </div>
                    )}
                    {error && <p className="text-sm text-destructive">{errorText(error)}</p>}
                    <Table>
                        <TableHeader>
                            <TableRow><TableHead>User</TableHead><TableHead>Role</TableHead><TableHead>Key ID</TableHead><TableHead /></TableRow>
                        </TableHeader>
                        <TableBody>
                            {keys?.length === 0 && (
                                <TableRow><TableCell colSpan={4} className="text-muted-foreground">
                                    No keys: this server only accepts connections from its own machine. The first key you create will be required from everyone, so create an admin key first.
                                </TableCell></TableRow>
                            )}
                            {keys?.map((key) => (
                                <TableRow key={key.id}>
                                    <TableCell>{key.user_id}</TableCell>
                                    <TableCell><Badge variant="secondary">{key.role}</Badge></TableCell>
                                    <TableCell className="font-mono text-xs">{key.id}</TableCell>
                                    <TableCell className="text-right">
                                        {key.issued ? (
                                            <Button
                                                variant="ghost" size="sm" className="text-destructive" disabled={revoke.isPending}
                                                onClick={async () => {
                                                    if (await ask("Revoke key", `Clients using this key of '${key.user_id}' stop working at once.`)) revoke.mutate(key.id)
                                                }}
                                            >
                                                Revoke
                                            </Button>
                                        ) : (
                                            <span className="text-xs text-muted-foreground">from the environment</span>
                                        )}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>Usage by user</CardTitle>
                    <CardDescription>Vectors are counted for collections that are loaded.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Table>
                        <TableHeader>
                            <TableRow><TableHead>User</TableHead><TableHead>Collections</TableHead><TableHead>Vectors</TableHead><TableHead>Disk</TableHead></TableRow>
                        </TableHeader>
                        <TableBody>
                            {Object.entries(usage ?? {}).map(([name, u]) => (
                                <TableRow key={name}>
                                    <TableCell>{name}</TableCell>
                                    <TableCell>{u.collection_count}</TableCell>
                                    <TableCell>{u.vector_count.toLocaleString()}</TableCell>
                                    <TableCell>{(u.disk_usage_bytes / 2 ** 20).toFixed(1)} MB</TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </div>
    )
}
