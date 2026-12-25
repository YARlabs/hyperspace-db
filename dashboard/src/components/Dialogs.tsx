import { useSyncExternalStore, useState } from "react"
import { X } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { answer, dismiss, getDialogs, subscribe, type Question } from "@/lib/dialogs"

/** Shows what `notify` and `ask` request. Mounted once. */
export function Dialogs() {
    const { notices, question } = useSyncExternalStore(subscribe, getDialogs)
    return (
        <>
            {question && <QuestionDialog key={question.id} question={question} />}
            <div role="status" className="fixed bottom-4 right-4 z-[100] flex w-[min(24rem,calc(100vw-2rem))] flex-col gap-2">
                {notices.map((n) => (
                    <div key={n.id} className="flex items-start gap-3 rounded-md border bg-card p-3 text-sm shadow-lg">
                        <span className="min-w-0 flex-1 break-words">{n.text}</span>
                        <button aria-label="Close" className="text-muted-foreground hover:text-foreground" onClick={() => dismiss(n.id)}>
                            <X className="h-4 w-4" />
                        </button>
                    </div>
                ))}
            </div>
        </>
    )
}

function QuestionDialog({ question }: { question: Question }) {
    const [typed, setTyped] = useState("")
    const ready = question.typeToConfirm === undefined || typed === question.typeToConfirm
    return (
        <Dialog open onOpenChange={(open) => !open && answer(false)}>
            <DialogContent className="sm:max-w-[440px]">
                <form
                    className="space-y-4"
                    onSubmit={(e) => {
                        e.preventDefault()
                        if (ready) answer(true)
                    }}
                >
                    <DialogHeader>
                        <DialogTitle>{question.action}</DialogTitle>
                        <DialogDescription>{question.text}</DialogDescription>
                    </DialogHeader>
                    {question.typeToConfirm !== undefined && (
                        <Input
                            autoFocus
                            aria-label="Name to confirm"
                            placeholder={question.typeToConfirm}
                            value={typed}
                            onChange={(e) => setTyped(e.target.value)}
                        />
                    )}
                    <DialogFooter>
                        <Button type="button" variant="outline" onClick={() => answer(false)}>Cancel</Button>
                        <Button type="submit" variant={question.typeToConfirm === undefined ? "default" : "destructive"} disabled={!ready}>
                            {question.action}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    )
}
