/* tslint:disable */
/* eslint-disable */

/**
 * A redaction session. Keeps the placeholder ↔ value map in WASM memory;
 * call `free()` (or let it be garbage-collected) to zero it.
 */
export class Session {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Zero and forget the mapping.
     */
    clear(): void;
    /**
     * Real value for one placeholder, or `undefined`.
     */
    lookup(placeholder: string): string | undefined;
    constructor(options: any);
    /**
     * Redact and return only the text (no per-entity objects): the fast path.
     */
    redactText(text: string): string;
    /**
     * `{ text, entities: [{ type, start, end, placeholder }] }`
     */
    redact(text: string): object;
    /**
     * Put real values back; tolerant of `CARD_1`, `[card_1]`, `[CARD 1]`.
     */
    restore(text: string): string;
    /**
     * A restorer for a streamed response. Feed chunks with `push`, then call `finish`.
     */
    streamRestorer(): StreamRestorer;
    /**
     * Number of distinct values held.
     */
    readonly size: number;
}

export class StreamRestorer {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Flush the held-back tail at the end of the stream.
     */
    finish(): string;
    /**
     * Returns the text that is safe to show now (may be empty).
     */
    push(chunk: string): string;
}

/**
 * Detect PII without a session: `[{ type, start, end }]`.
 */
export function detect(text: string, options: any): Array<any>;

/**
 * Compile the regexes now instead of on the first call (~ms).
 */
export function warmUp(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_session_free: (a: number, b: number) => void;
    readonly __wbg_streamrestorer_free: (a: number, b: number) => void;
    readonly detect: (a: number, b: number, c: any) => [number, number, number];
    readonly session_clear: (a: number) => void;
    readonly session_lookup: (a: number, b: number, c: number) => [number, number];
    readonly session_new: (a: any) => [number, number, number];
    readonly session_redact: (a: number, b: number, c: number) => any;
    readonly session_redactText: (a: number, b: number, c: number) => [number, number];
    readonly session_restore: (a: number, b: number, c: number) => [number, number];
    readonly session_size: (a: number) => number;
    readonly session_streamRestorer: (a: number) => number;
    readonly streamrestorer_finish: (a: number) => [number, number];
    readonly streamrestorer_push: (a: number, b: number, c: number) => [number, number];
    readonly warmUp: () => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
