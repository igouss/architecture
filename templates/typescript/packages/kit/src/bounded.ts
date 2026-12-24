export interface LimitExceeded {
  readonly _tag: "LimitExceeded"
  readonly max: number
  readonly actual: number
}

export type ParseResult<A> =
  | { readonly _tag: "Ok"; readonly value: A }
  | { readonly _tag: "Err"; readonly error: LimitExceeded }

const ok = <A>(value: A): ParseResult<A> => ({ _tag: "Ok", value })
const err = (max: number, actual: number): ParseResult<never> => ({
  _tag: "Err",
  error: { _tag: "LimitExceeded", max, actual },
})

const utf8ByteLength = (text: string): number => {
  let bytes = 0
  for (let i = 0; i < text.length; i += 1) {
    const code = text.charCodeAt(i)
    if (code <= 0x7f) {
      bytes += 1
    } else if (code <= 0x7ff) {
      bytes += 2
    } else if (code >= 0xd800 && code <= 0xdbff) {
      bytes += 4
      i += 1
    } else {
      bytes += 3
    }
  }
  return bytes
}

export class BoundedString {
  readonly #value: string
  readonly #maxBytes: number

  private constructor(value: string, maxBytes: number) {
    this.#value = value
    this.#maxBytes = maxBytes
  }

  static parse(raw: string, maxBytes: number): ParseResult<BoundedString> {
    const actual = utf8ByteLength(raw)
    if (actual > maxBytes) {
      return err(maxBytes, actual)
    }
    return ok(new BoundedString(raw, maxBytes))
  }

  get value(): string {
    return this.#value
  }

  get maxBytes(): number {
    return this.#maxBytes
  }

  get byteLength(): number {
    return utf8ByteLength(this.#value)
  }
}

export class BoundedArray<T> {
  readonly #items: ReadonlyArray<T>
  readonly #maxLength: number

  private constructor(items: ReadonlyArray<T>, maxLength: number) {
    this.#items = items
    this.#maxLength = maxLength
  }

  static empty<T>(maxLength: number): BoundedArray<T> {
    return new BoundedArray<T>([], maxLength)
  }

  static parse<T>(items: ReadonlyArray<T>, maxLength: number): ParseResult<BoundedArray<T>> {
    if (items.length > maxLength) {
      return err(maxLength, items.length)
    }
    return ok(new BoundedArray<T>([...items], maxLength))
  }

  get items(): ReadonlyArray<T> {
    return this.#items
  }

  get length(): number {
    return this.#items.length
  }

  get maxLength(): number {
    return this.#maxLength
  }
}

export class BoundedMap<V> {
  readonly #entries: ReadonlyArray<readonly [string, V]>
  readonly #maxLength: number

  private constructor(entries: ReadonlyArray<readonly [string, V]>, maxLength: number) {
    this.#entries = entries
    this.#maxLength = maxLength
  }

  static parse<V>(entries: ReadonlyArray<readonly [string, V]>, maxLength: number): ParseResult<BoundedMap<V>> {
    const deduped: Array<readonly [string, V]> = []
    for (const entry of entries) {
      const idx = deduped.findIndex((existing) => existing[0] === entry[0])
      if (idx >= 0) {
        deduped[idx] = entry
      } else {
        deduped.push(entry)
      }
    }
    if (deduped.length > maxLength) {
      return err(maxLength, deduped.length)
    }
    deduped.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0))
    return ok(new BoundedMap<V>(deduped, maxLength))
  }

  get entries(): ReadonlyArray<readonly [string, V]> {
    return this.#entries
  }

  get size(): number {
    return this.#entries.length
  }

  get(key: string): V | undefined {
    const found = this.#entries.find((entry) => entry[0] === key)
    return found === undefined ? undefined : found[1]
  }
}
