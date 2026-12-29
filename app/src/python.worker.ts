import { loadMicroPython } from "@micropython/micropython-webassembly-pyscript/micropython.mjs";
interface Job { src: string; answers: string[]; seed: number; wasm: string }

/** input() replays earlier answers; the first unanswered call ends the run and asks the calculator. */
const PRELUDE = `
import sys, builtins, random
class _Need(BaseException): pass
_i = [0]
def input(p=""):
  k = _i[0]
  if k < len(_answers):
    _i[0] = k + 1
    print(str(p) + _answers[k])
    return _answers[k]
  raise _Need(str(p))
builtins.input = input
`;
const PLOT = `
_p = {}
_t = []
shown = [False]
def _c(c):
  return (int(c[0]) << 16) | (int(c[1]) << 8) | int(c[2])
def set_pixel(x, y, color=(0, 0, 0)):
  if 0 <= x < 384 and 0 <= y < 256: _p[(int(x), int(y))] = _c(color)
def get_pixel(x, y):
  v = _p.get((int(x), int(y)), 0xFFFFFF)
  return (v >> 16, v >> 8 & 255, v & 255)
def draw_string(x, y, s, color=(0, 0, 0), size="medium"):
  _t.append((int(x), int(y), _c(color), str(s)))
def clear_screen():
  _p.clear(); _t.clear()
def show_screen():
  shown[0] = True
def _dump():
  for k in _p: print("\\x02%d,%d,%d" % (k[0], k[1], _p[k]))
  for k in _t: print("\\x02T%d,%d,%d,%s" % k)
`;
self.onmessage = async (e: MessageEvent<Job>) => {
  const { src, answers, seed, wasm } = e.data;
  const lines: string[] = [];
  let size = 0;
  try {
    const py = await loadMicroPython({ url: wasm, heapsize: 8 * 1024 * 1024, linebuffer: true, stdout: (s: string) => { if ((size += s.length) < 4_000_000) lines.push(s); } });
    py.FS.writeFile("/casioplot.py", PLOT);
    py.globals.set("_src", src);
    py.runPython(`_answers = ${JSON.stringify(answers)}`);
    py.runPython(PRELUDE);
    py.runPython(`
if not '/' in sys.path: sys.path.append('/')
random.seed(${seed})
_ask = None
try:
  exec(_src, {'__name__': '__main__'})
except _Need as e:
  _ask = e.args[0]
except SystemExit:
  pass
except BaseException as e:
  print()
  sys.print_exception(e, sys.stdout)
print()
if 'casioplot' in sys.modules and _ask is None:
  sys.modules['casioplot']._dump()
`);
    const ask = py.globals.get("_ask") as string | null | undefined;
    const out = lines.join("\n").replace(/\n+$/, "");
    self.postMessage(ask === null || ask === undefined ? { out } : { out, prompt: ask });
  } catch (err) {
    self.postMessage({ out: `${lines.join("\n")}\n${String(err)}` });
  }
};
