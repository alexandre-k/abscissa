/// <reference types="vite/client" />
declare module "@micropython/micropython-webassembly-pyscript/micropython.mjs" {
  interface MicroPython { FS: { writeFile(path: string, data: string): void }; globals: { get(k: string): unknown; set(k: string, v: unknown): void }; runPython(src: string): unknown }
  export function loadMicroPython(o: { url: string; heapsize?: number; linebuffer?: boolean; stdout?: (s: string) => void }): Promise<MicroPython>;
}
interface Window {
  AbscissaHaptics?: { tap(): void };
}
