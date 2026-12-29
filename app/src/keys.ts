/** [engine name, legend, SHIFT legend, ALPHA legend, style] */
export type Key = readonly [name: string, label: string, shift: string, alpha: string, cls: string];
export const ROWS: readonly (readonly Key[])[] = [
  [["F1", "F1", "Trace", "", "fk"], ["F2", "F2", "Zoom", "", "fk"], ["F3", "F3", "V-Win", "", "fk"], ["F4", "F4", "Sketch", "", "fk"], ["F5", "F5", "G-Solv", "", "fk"], ["F6", "F6", "G↔T", "", "fk"]],
  [["SHIFT", "SHIFT", "", "", "sh txt"], ["ALPHA", "ALPHA", "Lock", "", "al txt"], ["OPTN", "OPTN", "Undo", "", "txt"], ["VARS", "VARS", "PRGM", "", "txt"], ["MENU", "MENU", "Set up", "", "txt"], ["EXIT", "EXIT", "Quit", "", "txt"]],
  [["LEFT", "◀", "", "", "arrow"], ["DOWN", "▼", "", "", "arrow"], ["UP", "▲", "", "", "arrow"], ["RIGHT", "▶", "", "", "arrow"], ["SQ", "x²", "√", "r", ""], ["POW", "xʸ", "ˣ√", "θ", ""]],
  [["X", "X,θ,T", "∠", "A", "txt"], ["LOG", "log", "10ˣ", "B", ""], ["LN", "ln", "eˣ", "C", ""], ["SIN", "sin", "sin⁻¹", "D", ""], ["COS", "cos", "cos⁻¹", "E", ""], ["TAN", "tan", "tan⁻¹", "F", ""]],
  [["FRAC", "a⁄b", "", "G", ""], ["SD", "S⇔D", "a b/c", "H", "txt"], ["LP", "(", "³√", "I", ""], ["RP", ")", "x⁻¹", "J", ""], ["COMMA", ",", ":", "K", ""], ["STO", "→", "", "L", ""]],
  [["7", "7", "≈", "M", "num"], ["8", "8", "Clip", "N", "num"], ["9", "9", "Paste", "O", "num"], ["DEL", "DEL", "Undo", "", "stop txt"], ["AC", "AC", "", "", "stop txt"]],
  [["4", "4", "Catalog", "P", "num"], ["5", "5", "x!", "Q", "num"], ["6", "6", "%", "R", "num"], ["MUL", "×", "{", "S", "op"], ["DIV", "÷", "}", "T", "op"]],
  [["1", "1", "List", "U", "num"], ["2", "2", "Mat", "V", "num"], ["3", "3", "Vct", "W", "num"], ["ADD", "+", "[", "X", "op"], ["SUB", "−", "]", "Y", "op"]],
  [["0", "0", "i", "Z", "num"], ["DOT", ".", "=", "SPC", "num"], ["EXP", "×10ˣ", "π", "\"", "num txt"], ["NEG", "(−)", "Ans", "", "num txt"], ["EXE", "EXE", "≈", "", "go txt"]],
];
export const HARDWARE: Readonly<Record<string, string>> = { Enter: "EXE", Escape: "EXIT", Backspace: "DEL", Delete: "AC", ArrowLeft: "LEFT", ArrowRight: "RIGHT", ArrowUp: "UP", ArrowDown: "DOWN", F1: "F1", F2: "F2", F3: "F3", F4: "F4", F5: "F5", F6: "F6", Home: "MENU" };

/** Authentic Casio fx-9860GIII keypad grouping (used when model === 0). */
export const GIII_FKEYS: readonly Key[] = [
  ["F1", "F1", "Trace", "", "g-fk"],
  ["F2", "F2", "Zoom", "", "g-fk"],
  ["F3", "F3", "V-Win", "", "g-fk"],
  ["F4", "F4", "Sketch", "", "g-fk"],
  ["F5", "F5", "G-Solv", "", "g-fk"],
  ["F6", "F6", "G↔T", "", "g-fk"],
];
export const GIII_CLUSTER_LEFT: readonly Key[] = [
  ["SHIFT", "SHIFT", "", "", "g-shift"],
  ["ALPHA", "ALPHA", "Lock", "", "g-alpha"],
  ["OPTN", "OPTN", "Undo", "", "g-ctrl"],
  ["VARS", "VARS", "PRGM", "", "g-ctrl"],
];
export const GIII_CLUSTER_RIGHT: readonly Key[] = [
  ["SQ", "x²", "√", "r", "g-sci"],
  ["POW", "xʸ", "ˣ√", "θ", "g-sci"],
  ["MENU", "MENU", "Set up", "", "g-ctrl"],
  ["EXIT", "EXIT", "Quit", "", "g-ctrl"],
];
export const GIII_SCI: readonly (readonly Key[])[] = [
  [["X", "X,θ,T", "∠", "A", "g-sci g-txt"], ["LOG", "log", "10ˣ", "B", "g-sci"], ["LN", "ln", "eˣ", "C", "g-sci"], ["SIN", "sin", "sin⁻¹", "D", "g-sci"], ["COS", "cos", "cos⁻¹", "E", "g-sci"], ["TAN", "tan", "tan⁻¹", "F", "g-sci"]],
  [["FRAC", "a⁄b", "", "G", "g-sci"], ["SD", "S⇔D", "a b/c", "H", "g-sci g-txt"], ["LP", "(", "³√", "I", "g-sci"], ["RP", ")", "x⁻¹", "J", "g-sci"], ["COMMA", ",", ":", "K", "g-sci"], ["STO", "→", "", "L", "g-sci"]],
];
export const GIII_NUM: readonly (readonly Key[])[] = [
  [["7", "7", "≈", "M", "g-num"], ["8", "8", "Clip", "N", "g-num"], ["9", "9", "Paste", "O", "g-num"], ["DEL", "DEL", "Undo", "", "g-del"], ["AC", "AC/ON", "", "", "g-ac"]],
  [["4", "4", "Catalog", "P", "g-num"], ["5", "5", "x!", "Q", "g-num"], ["6", "6", "%", "R", "g-num"], ["MUL", "×", "{", "S", "g-op"], ["DIV", "÷", "}", "T", "g-op"]],
  [["1", "1", "List", "U", "g-num"], ["2", "2", "Mat", "V", "g-num"], ["3", "3", "Vct", "W", "g-num"], ["ADD", "+", "[", "X", "g-op"], ["SUB", "−", "]", "Y", "g-op"]],
  [["0", "0", "i", "Z", "g-num"], ["DOT", ".", "=", "SPC", "g-num"], ["EXP", "×10ˣ", "π", "\"", "g-num g-exp"], ["NEG", "(−)", "Ans", "", "g-num g-exp"], ["EXE", "EXE", "≈", "", "g-exe"]],
];

/** ClassWiz-style fx-CG100 keypad grouping (model === 2). */
export const CG100_CLUSTER_LEFT: readonly Key[] = [
  ["SHIFT", "SHIFT", "", "", "g-shift"],
  ["ALPHA", "ALPHA", "Lock", "", "g-alpha"],
  ["OPTN", "TOOLS", "Undo", "", "g-ctrl"],
  ["VARS", "VAR", "PRGM", "", "g-ctrl"],
];
export const CG100_CLUSTER_RIGHT: readonly Key[] = [
  ["SQ", "x²", "√", "r", "g-sci"],
  ["POW", "xʸ", "ˣ√", "θ", "g-sci"],
  ["MENU", "HOME", "Set up", "", "g-ctrl"],
  ["EXIT", "BACK", "Quit", "", "g-ctrl"],
];

/** ClassPad II fx-CP400 compact lower keypad grouping (model === 3). */
export const CP400_CLUSTER_LEFT: readonly Key[] = [
  ["SHIFT", "Shift", "", "", "g-shift"],
  ["ALPHA", "Alpha", "Lock", "", "g-alpha"],
  ["OPTN", "Optn", "Undo", "", "g-ctrl"],
  ["VARS", "Vars", "Prgm", "", "g-ctrl"],
];
export const CP400_CLUSTER_RIGHT: readonly Key[] = [
  ["SQ", "x²", "√", "r", "g-sci"],
  ["POW", "xʸ", "ˣ√", "θ", "g-sci"],
  ["MENU", "Menu", "Setup", "", "g-ctrl"],
  ["EXIT", "Esc", "Quit", "", "g-ctrl"],
];
