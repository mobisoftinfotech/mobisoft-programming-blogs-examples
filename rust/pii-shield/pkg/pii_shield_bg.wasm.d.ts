/* tslint:disable */
/* eslint-disable */
export const memory: WebAssembly.Memory;
export const __wbg_session_free: (a: number, b: number) => void;
export const __wbg_streamrestorer_free: (a: number, b: number) => void;
export const detect: (a: number, b: number, c: any) => [number, number, number];
export const session_clear: (a: number) => void;
export const session_lookup: (a: number, b: number, c: number) => [number, number];
export const session_new: (a: any) => [number, number, number];
export const session_redact: (a: number, b: number, c: number) => any;
export const session_redactText: (a: number, b: number, c: number) => [number, number];
export const session_restore: (a: number, b: number, c: number) => [number, number];
export const session_size: (a: number) => number;
export const session_streamRestorer: (a: number) => number;
export const streamrestorer_finish: (a: number) => [number, number];
export const streamrestorer_push: (a: number, b: number, c: number) => [number, number];
export const warmUp: () => void;
export const __wbindgen_malloc: (a: number, b: number) => number;
export const __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
export const __wbindgen_free: (a: number, b: number, c: number) => void;
export const __wbindgen_exn_store: (a: number) => void;
export const __externref_table_alloc: () => number;
export const __wbindgen_externrefs: WebAssembly.Table;
export const __externref_table_dealloc: (a: number) => void;
export const __wbindgen_start: () => void;
