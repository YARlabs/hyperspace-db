export interface Question {
    id: number
    action: string
    text: string
    /** The user has to type this first. */
    typeToConfirm?: string
}

interface State {
    notices: { id: number; text: string }[]
    question: Question | null
}

let state: State = { notices: [], question: null }
let nextId = 1
let resolve: ((ok: boolean) => void) | null = null
const listeners = new Set<() => void>()

const update = (change: Partial<State>) => {
    state = { ...state, ...change }
    listeners.forEach((l) => l())
}

export const subscribe = (listener: () => void) => {
    listeners.add(listener)
    return () => {
        listeners.delete(listener)
    }
}

export const getDialogs = () => state

export const dismiss = (id: number) => update({ notices: state.notices.filter((n) => n.id !== id) })

/** Shows a message in the corner for a while. */
export const notify = (text: string) => {
    const id = nextId++
    update({ notices: [...state.notices.slice(-3), { id, text }] })
    setTimeout(() => dismiss(id), 8000)
}

/** Asks before doing `action`; true if the user agrees. */
export const ask = (action: string, text: string, typeToConfirm?: string): Promise<boolean> => {
    resolve?.(false)
    return new Promise((r) => {
        resolve = r
        update({ question: { id: nextId++, action, text, typeToConfirm } })
    })
}

export const answer = (ok: boolean) => {
    const done = resolve
    resolve = null
    update({ question: null })
    done?.(ok)
}
