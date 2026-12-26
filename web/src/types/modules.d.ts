// The two engines are plain JavaScript modules without declarations. These are the parts the
// workers of src/engine use, as their sources document them.

declare module "sbmlsim-core" {
  /** The table of a simulation: `nRows` rows of the columns, in row major order. */
  export interface Table {
    columns: string[];
    nRows: number;
    values: Float64Array;
  }
  export interface PreparedSimulation {
    close(): void;
  }
  export interface Instance {
    prepare(request: object): PreparedSimulation;
    simulatePrepared(plan: PreparedSimulation, values?: number[], point?: number): Table;
    /** The counters of the last simulation: its steps are the firings of a stochastic one. */
    stats(): { steps: number };
  }
  export interface Runtime {
    instantiate(model: BufferSource | WebAssembly.Module, description: string): Promise<Instance>;
  }
  export function createRuntime(modules: {
    engine: BufferSource | WebAssembly.Module;
    mathlib: BufferSource | WebAssembly.Module;
  }): Promise<Runtime>;
}

declare module "sbmlsim-core/compile" {
  export interface Compiler {
    compile(sbml: string): { wasm: Uint8Array; description: Record<string, unknown> };
  }
  export function createCompiler(modules: {
    compiler: BufferSource | WebAssembly.Module;
  }): Promise<Compiler>;
}

declare module "efect-core" {
  export interface Efect {
    /** One request to the module: an operation of `crates/wasm/src/lib.rs` with its numbers. */
    request(request: object, data?: Float64Array): unknown;
  }
  export function load(source: BufferSource | WebAssembly.Module | URL | string): Promise<Efect>;
}
