/** Runs scripts in MicroPython inside a worker, so a runaway loop can be stopped. */
import wasmUrl from "@micropython/micropython-webassembly-pyscript/micropython.wasm?url";
export interface PyResult { out: string; prompt?: string }
export class Python {
  private worker?: Worker;
  private done?: (r: PyResult) => void;
  private seed = 1;
  get busy(): boolean { return !!this.done; }
  run(src: string, answers: string[]): Promise<PyResult> {
    this.stop();
    if (!answers.length) this.seed = (Math.random() * 2 ** 30) | 0;
    this.worker ??= new Worker(new URL("./python.worker.ts", import.meta.url), { type: "module" });
    return new Promise((resolve) => {
      this.done = resolve;
      this.worker!.onmessage = (e: MessageEvent<PyResult>) => { this.done = undefined; resolve(e.data); };
      this.worker!.onerror = (e) => { this.done = undefined; this.worker = undefined; resolve({ out: `Python could not start: ${e.message || "worker blocked"}` }); };
      this.worker!.postMessage({ src, answers, seed: this.seed, wasm: new URL(wasmUrl, location.href).href });
    });
  }
  stop(): void {
    if (!this.done) return;
    this.worker?.terminate(); this.worker = undefined;
    const d = this.done; this.done = undefined; d({ out: "KeyboardInterrupt" });
  }
}
