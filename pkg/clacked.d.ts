/* tslint:disable */
/* eslint-disable */

export class ClackedEngine {
    free(): void;
    [Symbol.dispose](): void;
    clear_keys(): void;
    constructor(canvas_id: string);
    set_key(code: string, down: boolean): void;
    set_muted(muted: boolean): void;
    set_paused(paused: boolean): void;
    start_attract(arena: number): void;
    start_match(mode: number, arena: number, time_limit: number, star_target: number, bot_difficulty: number, c0: number, c1: number, c2: number, c3: number): void;
    step_and_render(dt_sec: number, width: number, height: number): string;
    unlock_audio(): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_clackedengine_free: (a: number, b: number) => void;
    readonly clackedengine_clear_keys: (a: number) => void;
    readonly clackedengine_new: (a: number, b: number) => [number, number, number];
    readonly clackedengine_set_key: (a: number, b: number, c: number, d: number) => void;
    readonly clackedengine_set_muted: (a: number, b: number) => void;
    readonly clackedengine_set_paused: (a: number, b: number) => void;
    readonly clackedengine_start_attract: (a: number, b: number) => void;
    readonly clackedengine_start_match: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => void;
    readonly clackedengine_step_and_render: (a: number, b: number, c: number, d: number) => [number, number];
    readonly clackedengine_unlock_audio: (a: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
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
