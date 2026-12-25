import { UserError } from "./types.ts"

const RANGE = 2 ** 32

/** FNV-1a, 32 bits, over UTF-8. */
function hash(text: string): number {
    let h = 0x811c9dc5
    for (const byte of new TextEncoder().encode(text)) h = Math.imul(h ^ byte, 0x01000193)
    return h >>> 0
}

/** Gives every source id its own number, since HyperspaceDB ids are 32-bit numbers.
 *
 *  Whole numbers in range stay as they are. Anything else is hashed, and an occupied number moves
 *  on to the next free one, so two points never overwrite each other. The result depends only on
 *  the ids and their order: a repeated import gives the same numbers. */
export class IdMap {
    /** Open addressing; 0 marks a free slot, so ids are kept plus one in a Float64Array. */
    #slots = new Float64Array(1 << 12)
    #size = 0

    /** `id` as a number; `kept` tells that it is the same id. */
    assign(id: string | number): { id: number; kept: boolean } {
        const number = typeof id === "number" ? id : /^(0|[1-9]\d{0,9})$/.test(id) ? Number(id) : NaN
        const wanted = Number.isInteger(number) && number >= 0 && number < RANGE ? number : hash(String(id))
        if (this.#size >= RANGE - 1) throw new UserError("A collection holds at most 2^32 points")
        let free = wanted
        while (!this.#add(free)) free = (free + 1) % RANGE
        return { id: free, kept: free === number }
    }

    #add(id: number): boolean {
        if (this.#size * 2 >= this.#slots.length) this.#grow()
        if (!IdMap.#put(this.#slots, id)) return false
        this.#size++
        return true
    }

    #grow() {
        const next = new Float64Array(this.#slots.length * 2)
        for (const kept of this.#slots) if (kept) IdMap.#put(next, kept - 1)
        this.#slots = next
    }

    static #put(slots: Float64Array, id: number): boolean {
        const mask = slots.length - 1
        let at = (Math.imul(id, 0x9e3779b1) >>> 0) & mask
        while (slots[at]) {
            if (slots[at] === id + 1) return false
            at = (at + 1) & mask
        }
        slots[at] = id + 1
        return true
    }
}
