import "./style.css";
import { Capacitor } from "@capacitor/core";
import { App } from "@capacitor/app";
import wasmUrl from "./calc.wasm?url";
import { Engine } from "./engine";
import { CG100_CLUSTER_LEFT, CG100_CLUSTER_RIGHT, CP400_CLUSTER_LEFT, CP400_CLUSTER_RIGHT, GIII_CLUSTER_LEFT, GIII_CLUSTER_RIGHT, GIII_FKEYS, GIII_NUM, GIII_SCI, HARDWARE, type Key } from "./keys";
import { Python } from "./python";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const STORE = "abscissa";
const native = Capacitor.isNativePlatform();
const MODELS = ["fx-9860GIII", "fx-CG50", "fx-CG100", "fx-CP400"];
const THEME_COLORS = ["#eceef0", "#181b20", "#171a22", "#0f1520"];
const BEZEL_FOOT: readonly (readonly [string, string])[] = [
  ["NATURAL DISPLAY", "USB · GRAPH"],
  ["PRIZM · COLOR GRAPHIC", "NATURAL-V.P.A.M."],
  ["CLASSWIZ · COLOR GRAPHIC", "3D · PYTHON"],
  ["ClassPad II · TOUCH", "NATURAL DISPLAY · CAS"],
];
const HUB_LABEL = ["REPLAY", "REPLAY", "OK", "NAV"];
const FACE = ["#26343a", "#24508f", "#5b3e96", "#0b6e6e"];
const read = (): string => { try { return localStorage.getItem(STORE) ?? ""; } catch { return ""; } };
const write = (s: string): void => { try { localStorage.setItem(STORE, s); } catch { /* storage is unavailable: the session still works */ } };

const eng = await Engine.load(wasmUrl, read());
const py = new Python();
const lcd = $<HTMLCanvasElement>("lcd");
let changed = false;

function sheet(text: string, data: string | null, ok?: (s: string) => void): void {
  const d = $<HTMLDialogElement>("sheet"), t = $<HTMLTextAreaElement>("sheet-data");
  $("sheet-text").textContent = text;
  t.hidden = data === null; t.value = data ?? "";
  const b = $<HTMLButtonElement>("sheet-ok");
  b.hidden = !ok; b.onclick = () => { ok?.(t.value); d.close(); };
  $("sheet-close").onclick = () => d.close();
  d.showModal(); if (data !== null) t.select();
}
async function backup(): Promise<void> {
  const data = eng.save(), name = "abscissa-backup.json";
  if (native) {
    const [{ Filesystem, Directory, Encoding }, { Share }] = await Promise.all([import("@capacitor/filesystem"), import("@capacitor/share")]);
    const f = await Filesystem.writeFile({ path: name, data, directory: Directory.Cache, encoding: Encoding.UTF8 });
    await Share.share({ title: name, url: f.uri });
    return;
  }
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([data], { type: "application/json" })); a.download = name; a.click();
}
function restore(): void {
  const i = document.createElement("input");
  i.type = "file"; i.accept = ".json,application/json";
  i.onchange = async () => {
    const s = await i.files?.[0]?.text();
    if (!s) return;
    try { if (!Array.isArray(JSON.parse(s).vars)) throw 0; } catch { sheet("That file isn't an Abscissa backup.", null); return; }
    eng.restore(s); changed = true;
  };
  i.click();
}
async function serve(msg: string): Promise<void> {
  const [cmd, ...rest] = msg.split("\n");
  if (cmd === "python") {
    const [src = "", ...ans] = rest.slice(1).join("\n").split("\u0001");
    const r = await py.run(src, ans.filter((_, i) => i > 0 || ans[0] !== "" || ans.length > 1));
    eng.python(r.out, r.prompt);
  } else if (cmd === "copy") {
    const s = rest.join("\n");
    try { await navigator.clipboard.writeText(s); } catch { sheet("Copy this text:", s); }
  } else if (cmd === "export") { try { await backup(); } catch { sheet("Copy this backup text and keep it somewhere safe:", eng.save()); } }
  else if (cmd === "import") restore();
}
function press(k: string): void {
  if (py.busy && (k === "AC" || k === "EXIT")) py.stop();
  eng.key(k); changed = true;
}

// ── Keypad ──
const buttons = new Map<string, HTMLButtonElement>();
const REPEAT = new Set(["LEFT", "RIGHT", "UP", "DOWN", "DEL"]);
function haptic(): void {
  if (native && window.AbscissaHaptics) {
    window.AbscissaHaptics.tap();
    return;
  }
  navigator.vibrate?.(10);
}
function wire(b: HTMLButtonElement, name: string): HTMLButtonElement {
  let timer = 0;
  const up = () => { clearTimeout(timer); clearInterval(timer); b.classList.remove("down"); eng.release(); };
  b.addEventListener("pointerdown", (e) => {
    e.preventDefault(); b.setPointerCapture(e.pointerId); b.classList.add("down"); haptic(); press(name);
    if (REPEAT.has(name)) timer = window.setTimeout(() => { timer = window.setInterval(() => press(name), 70); }, 380);
  });
  b.addEventListener("pointerup", up); b.addEventListener("pointercancel", up); b.addEventListener("contextmenu", (e) => e.preventDefault());
  b.addEventListener("click", (e) => { if (e.detail === 0) press(name); });
  buttons.set(name, b);
  return b;
}
function legend(shift: string, alpha: string): HTMLElement {
  const i = document.createElement("i");
  if (shift) i.append(Object.assign(document.createElement("span"), { textContent: shift }));
  if (alpha) i.append(Object.assign(document.createElement("span"), { textContent: alpha, className: "a" }));
  return i;
}
function makeGiiiSlot([name, label, shift, alpha, cls]: Key): HTMLDivElement {
  const s = document.createElement("div"); s.className = "g-slot";
  const lg = legend(shift, alpha); lg.className = "g-leg";
  const b = document.createElement("button");
  b.className = `key g-key ${cls}`; b.type = "button"; b.dataset.k = name;
  b.setAttribute("aria-label", [label, shift && `shift ${shift}`, alpha && `alpha ${alpha}`].filter(Boolean).join(", "));
  b.textContent = label;
  s.append(lg, wire(b, name));
  return s;
}
function makeReplay(model: number): HTMLDivElement {
  const pad = document.createElement("div"); pad.className = "g-replay";
  const dirs: readonly [string, string, string][] = [
    ["UP", "▲", "Up"], ["DOWN", "▼", "Down"], ["LEFT", "◀", "Left"], ["RIGHT", "▶", "Right"],
  ];
  for (const [name, glyph, aria] of dirs) {
    const b = document.createElement("button");
    b.type = "button"; b.className = `g-dir g-${name.toLowerCase()}`; b.dataset.k = name;
    b.setAttribute("aria-label", aria); b.textContent = glyph;
    pad.append(wire(b, name));
  }
  const hub = document.createElement("span"); hub.className = "g-hub"; hub.setAttribute("aria-hidden", "true"); hub.textContent = HUB_LABEL[model] ?? "REPLAY";
  pad.append(hub);
  return pad;
}
function renderKeypad(model: number): void {
  const host = $("keys");
  host.replaceChildren();
  buttons.clear();
  const cLeft = model === 2 ? CG100_CLUSTER_LEFT : model === 3 ? CP400_CLUSTER_LEFT : GIII_CLUSTER_LEFT;
  const cRight = model === 2 ? CG100_CLUSTER_RIGHT : model === 3 ? CP400_CLUSTER_RIGHT : GIII_CLUSTER_RIGHT;
  const frow = document.createElement("div"); frow.className = "g-frow";
  for (const k of GIII_FKEYS) frow.append(makeGiiiSlot(k));
  const cluster = document.createElement("div"); cluster.className = "g-cluster";
  const left = document.createElement("div"); left.className = "g-cside";
  for (const k of cLeft) left.append(makeGiiiSlot(k));
  const right = document.createElement("div"); right.className = "g-cside";
  for (const k of cRight) right.append(makeGiiiSlot(k));
  cluster.append(left, makeReplay(model), right);
  const sci = document.createElement("div"); sci.className = "g-sci-grid";
  for (const row of GIII_SCI) {
    const r = document.createElement("div"); r.className = "g-row g-row6";
    for (const k of row) r.append(makeGiiiSlot(k));
    sci.append(r);
  }
  const num = document.createElement("div"); num.className = "g-num-grid";
  for (const row of GIII_NUM) {
    const r = document.createElement("div"); r.className = "g-row g-row5";
    for (const k of row) r.append(makeGiiiSlot(k));
    num.append(r);
  }
  host.append(frow, cluster, sci, num);
}
renderKeypad(eng.state.model);

// ── Touch on the screen ──
let last: [number, number] | null = null;
const at = (e: PointerEvent): [number, number] => {
  const r = lcd.getBoundingClientRect(), k = Math.min(r.width / lcd.width, r.height / lcd.height), s = eng.scale;
  return [Math.floor((e.clientX - r.left - (r.width - lcd.width * k) / 2) / k / s), Math.floor((e.clientY - r.top - (r.height - lcd.height * k) / 2) / k / s)];
};
lcd.addEventListener("pointerdown", (e) => { lcd.setPointerCapture(e.pointerId); last = at(e); eng.touch(...last, false); changed = true; });
lcd.addEventListener("pointermove", (e) => { if (!last) return; const p = at(e); if (Math.abs(p[0] - last[0]) + Math.abs(p[1] - last[1]) < 2) return; last = p; eng.touch(...p, true); });
for (const t of ["pointerup", "pointercancel"] as const) lcd.addEventListener(t, () => { last = null; });

// ── Hardware keyboard and paste ──
addEventListener("keydown", (e) => {
  if ($<HTMLDialogElement>("sheet").open || e.ctrlKey || e.metaKey) return;
  const k = e.shiftKey && e.key === "F1" ? "SHIFT" : HARDWARE[e.key];
  if (e.key === "Tab" || (k === "EXE" && document.activeElement instanceof HTMLButtonElement && document.activeElement.matches(":focus-visible"))) return;
  if (k) { e.preventDefault(); press(k); } else if ([...e.key].length === 1) { e.preventDefault(); eng.typed(e.key); changed = true; }
});
addEventListener("keyup", () => eng.release());
addEventListener("paste", (e) => { const s = e.clipboardData?.getData("text"); if (s && !$<HTMLDialogElement>("sheet").open) { eng.paste(s.replace(/\r/g, "")); changed = true; } });

// ── Frame loop ──
let shown = "";
let lastModel = eng.state.model;
let prev = 0;
function applyModel(model: number): void {
  document.documentElement.dataset.model = String(model);
  document.querySelector('meta[name="theme-color"]')?.setAttribute("content", THEME_COLORS[model] ?? "#eceef0");
  document.documentElement.style.setProperty("--accent", FACE[model] ?? FACE[0]!);
  const foot = $("bezel-foot");
  const [left, right] = BEZEL_FOOT[model] ?? BEZEL_FOOT[0]!;
  foot.children[0]!.textContent = left;
  foot.children[1]!.textContent = right;
  if (model !== lastModel) { lastModel = model; renderKeypad(model); }
}
applyModel(eng.state.model);
function frame(t: number): void {
  requestAnimationFrame(frame);
  if (t - prev < 15) return; // the engine counts 60 steps a second
  prev = t;
  if (eng.tick()) {
    eng.draw(lcd);
    const s = eng.state, tag = `${s.shift}${s.alpha}${s.lock}${s.model}`;
    if (tag !== shown) {
      shown = tag;
      applyModel(s.model);
      const mods = $("mods");
      mods.textContent = s.shift ? "SHIFT" : s.lock ? "ALPHA LOCK" : s.alpha ? "ALPHA" : "";
      mods.dataset.mode = s.shift ? "shift" : (s.alpha || s.lock) ? "alpha" : "";
      $("model").textContent = MODELS[s.model] ?? "";
      buttons.get("SHIFT")?.classList.toggle("on", s.shift); buttons.get("ALPHA")?.classList.toggle("on", s.alpha);
    }
  }
  for (let m = eng.poll(); m; m = eng.poll()) void serve(m);
}
requestAnimationFrame(frame);

const keep = () => { if (changed) { changed = false; write(eng.save()); } };
setInterval(keep, 1500);
addEventListener("pagehide", keep); document.addEventListener("visibilitychange", keep);
if (native) void App.addListener("backButton", () => press("EXIT"));
else if ("serviceWorker" in navigator && import.meta.env.PROD) navigator.serviceWorker.register("./sw.js").catch(() => { /* offline support is optional */ });
