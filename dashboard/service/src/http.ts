import { UserError } from "./types.ts"

const ATTEMPTS = 6
const TIMEOUT_MS = 120_000

export class HttpError extends UserError {
    readonly status: number
    constructor(message: string, status: number) {
        super(message)
        this.status = status
    }
}

const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms))

/** Requests to one server. Every request made here may be repeated safely, so network errors, 429
 *  and 5xx answers are retried with growing pauses. */
export class Http {
    readonly #base: string
    readonly #headers: Record<string, string>
    readonly #firstPause: number

    constructor(base: string, headers: Record<string, string | undefined> = {}, firstPause = 500) {
        if (!/^https?:\/\//.test(base)) throw new UserError(`"${base}" must start with http:// or https://`)
        this.#base = base.replace(/\/+$/, "")
        this.#headers = Object.fromEntries(
            Object.entries(headers).filter((h): h is [string, string] => Boolean(h[1])),
        )
        this.#firstPause = firstPause
    }

    get<T = any>(path: string): Promise<T> {
        return this.#send("GET", path)
    }

    /** `body` is sent as it is when it is a string. */
    post<T = any>(path: string, body: unknown): Promise<T> {
        return this.#send("POST", path, typeof body === "string" ? body : JSON.stringify(body))
    }

    async #send(method: string, path: string, body?: string): Promise<any> {
        const url = this.#base + path
        const where = `${method} ${this.#base}${path.split("?")[0]}`
        for (let attempt = 1; ; attempt++) {
            let error: HttpError
            try {
                const res = await fetch(url, {
                    method,
                    body,
                    headers: { ...this.#headers, ...(body ? { "Content-Type": "application/json" } : {}) },
                    signal: AbortSignal.timeout(TIMEOUT_MS),
                })
                const text = await res.text()
                if (res.ok) {
                    try {
                        return text ? JSON.parse(text) : null
                    } catch {
                        return text
                    }
                }
                error = new HttpError(`${where}: ${res.status} ${text.slice(0, 300) || res.statusText}`, res.status)
                if (res.status !== 429 && res.status < 500) throw error
            } catch (e: any) {
                if (e instanceof HttpError) throw e
                error = new HttpError(`${where}: ${e.cause?.message || e.cause?.code || e.message}`, 0)
            }
            if (attempt === ATTEMPTS) throw error
            await pause(this.#firstPause * 2 ** (attempt - 1))
        }
    }
}
