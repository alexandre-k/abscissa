/** Typed wrapper around the WebAssembly calculator engine. */
interface Exports {
  memory: WebAssembly.Memory;
  buf(len: number): number; init(len: number): void; key(len: number): void; typed(len: number): void; paste(len: number): void;
  release(): void; touch(x: number, y: number, drag: number): void; tick(): number;
  width(): number; height(): number; scale(): number; state(): number; render(): number; save(): number; poll(): number; python(len: number, need: number): void;
}
export class Engine {
  private enc = new TextEncoder();
  private dec = new TextDecoder();
  private constructor(private x: Exports) {}
  static async load(url: string, saved: string): Promise<Engine> {
    const bytes = await (await fetch(url)).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    const e = new Engine(instance.exports as unknown as Exports);
    e.x.init(e.put(saved));
    return e;
  }
  private put(s: string): number {
    const b = this.enc.encode(s);
    const p = this.x.buf(b.length);
    new Uint8Array(this.x.memory.buffer, p, b.length).set(b);
    return b.length;
  }
  private take(n: number): string { return n ? this.dec.decode(new Uint8Array(this.x.memory.buffer, this.x.buf(0), n)) : ""; }
  key(k: string): void { this.x.key(this.put(k)); }
  typed(s: string): void { this.x.typed(this.put(s)); }
  paste(s: string): void { this.x.paste(this.put(s)); }
  restore(s: string): void { this.x.init(this.put(s)); }
  release(): void { this.x.release(); }
  touch(x: number, y: number, drag: boolean): void { this.x.touch(x, y, drag ? 1 : 0); }
  tick(): boolean { return this.x.tick() !== 0; }
  save(): string { return this.take(this.x.save()); }
  poll(): string { return this.take(this.x.poll()); }
  python(out: string, prompt?: string): void { this.x.python(this.put(prompt === undefined ? out : `${out}\u0001${prompt}`), prompt === undefined ? 0 : 1); }
  get scale(): number { return this.x.scale(); }
  get state(): { shift: boolean; alpha: boolean; lock: boolean; model: number } { const s = this.x.state(); return { shift: !!(s & 1), alpha: !!(s & 2), lock: !!(s & 4), model: s >> 4 }; }
  draw(cv: HTMLCanvasElement): void {
    const w = this.x.width(), h = this.x.height();
    if (cv.width !== w || cv.height !== h) { cv.width = w; cv.height = h; }
    const p = this.x.render();
    const px = new Uint8ClampedArray(this.x.memory.buffer, p, w * h * 4).slice();
    cv.getContext("2d")!.putImageData(new ImageData(px, w, h), 0, 0);
  }
}
