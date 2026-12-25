import { useState } from "react"
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { Trash2 } from "lucide-react"
import { errorText, fetchLinks, linkPoints, unlinkPoints, type GraphLink } from "@/lib/api"
import { notify } from "@/lib/dialogs"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"

const RELATIONS = ["REFERENCES", "CONTAINS", "OWNS", "DEPENDS_ON", "SUPERSEDES", "AMENDS"]

/** The explicit edges of a point: what is there, and adding and removing them. */
export function PointLinks({ collection, id, onChange }: { collection: string; id: number; onChange: () => void }) {
    const queryClient = useQueryClient()
    const [target, setTarget] = useState("")
    const [relation, setRelation] = useState(RELATIONS[0])
    const [weight, setWeight] = useState("1")
    const { data, error } = useQuery({ queryKey: ["links", collection, id], queryFn: () => fetchLinks(collection, id) })
    const changed = () => {
        queryClient.invalidateQueries({ queryKey: ["links", collection] })
        onChange()
    }
    const targetId = /^\d+$/.test(target.trim()) ? Number(target) : null
    const link = useMutation({
        mutationFn: (link: GraphLink) => linkPoints(collection, link),
        onSuccess: () => { setTarget(""); changed() },
    })
    const unlink = useMutation({
        mutationFn: (link: GraphLink) => unlinkPoints(collection, link),
        onSuccess: changed,
        onError: (e) => notify(errorText(e)),
    })

    return (
        <div className="space-y-2">
            <Label className="text-[10px] font-bold uppercase text-zinc-500">Links{data ? ` (${data.total})` : ""}</Label>
            {error && <p className="text-xs text-destructive">{errorText(error)}</p>}
            {data?.total === 0 && <p className="text-xs text-zinc-500">None. While a collection has no links at all, the picture shows neighbors from the search index.</p>}
            <ul className="max-h-48 space-y-1 overflow-y-auto">
                {data?.edges.map((e) => (
                    <li key={`${e.source_id}-${e.target_id}-${e.relation}`} className="flex items-center justify-between gap-2 rounded-lg bg-white/5 px-2 py-1 font-mono text-xs">
                        <span title={`Weight ${e.weight}`}>#{e.source_id} {e.relation} → #{e.target_id}</span>
                        <button
                            type="button"
                            className="text-zinc-500 hover:text-destructive disabled:opacity-40"
                            aria-label={`Remove the link ${e.source_id} ${e.relation} ${e.target_id}`}
                            disabled={unlink.isPending}
                            onClick={() => unlink.mutate(e)}
                        >
                            <Trash2 className="h-3.5 w-3.5" />
                        </button>
                    </li>
                ))}
            </ul>
            <form
                className="grid grid-cols-2 gap-2"
                onSubmit={(e) => {
                    e.preventDefault()
                    if (targetId !== null) link.mutate({ source_id: id, target_id: targetId, relation, weight: Number(weight) })
                }}
            >
                <select
                    aria-label="Relation"
                    className="col-span-2 h-9 rounded-md border border-white/10 bg-zinc-900 px-2 text-xs text-white"
                    value={relation}
                    onChange={(e) => setRelation(e.target.value)}
                >
                    {RELATIONS.map((r) => <option key={r}>{r}</option>)}
                </select>
                <Input aria-label="Target id" placeholder="Target id" inputMode="numeric" value={target} onChange={(e) => setTarget(e.target.value)} />
                <Input aria-label="Weight" type="number" step="any" min="0" value={weight} onChange={(e) => setWeight(e.target.value)} />
                <Button type="submit" size="sm" variant="outline" className="col-span-2" disabled={targetId === null || !(Number(weight) > 0) || link.isPending}>
                    Add link from #{id}
                </Button>
            </form>
            {link.error && <p className="text-xs text-destructive">{errorText(link.error)}</p>}
        </div>
    )
}
