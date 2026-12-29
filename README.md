# Abscissa

**Four iconic graphing calculators. One fast Rust engine. Everywhere.**

Abscissa brings classic graphing calculators to the web, desktop, and Android — powered by a **Rust → WebAssembly** math engine and a crisp **strict TypeScript** shell. Switch models anytime in `SYSTEM → 1:Model`, and the entire device transforms — **screen, colors, bezel, and physical keypad** — while keeping all your lists, functions, and programs intact.

---

## Pick Your Machine

| Model | Look & Feel | Highlights |
|---|---|---|
| **fx-9860GIII** | Matte white shell · mono silver-green dot-matrix LCD · silver F-keys | RUN·MAT, STAT, e·ACT, S·SHT, GRAPH, DYNA, TABLE, RECUR, CONICS, EQUA, PRGM, TVM, DIST, PYTHON |
| **fx-CG50** | Matte black PRIZM chassis · full-color LCD · chrome `REPLAY` ring | Everything above plus 3D graphs, geometry, and probability simulation |
| **fx-CG100** | Modern dark ClassWiz CW chassis · rounded pill keys · indigo accents | Color graphing, Base-N, and Math Box |
| **fx-CP400** | Sapphire-trimmed ClassPad II · tall touchscreen · compact lower keypad | Symbolic algebra (CAS `Main`), differential-equation graphs, geometry, and numeric solver |

> One shared memory underneath — your work follows you when you switch models.

---

## Features

- **Authentic model-specific UIs** — custom bezels, LCD rendering, color palettes, modifier badges, and keycap legends tailored to each calculator family.
- **Natural textbook display** — fractions, roots, exponents, and matrices rendered cleanly with intuitive cursor navigation.
- **Real Python built in** — runs [MicroPython](https://micropython.org) in a Web Worker so scripts never freeze the UI.
- **Native Android feel** — tactile haptic feedback on every button press via `HapticFeedbackConstants.KEYBOARD_TAP` (with Web Vibration API fallback on browsers).
- **Keyboard & touch friendly** — tap the screen directly in menus and graphs, drag to pan, or type straight from a hardware keyboard.
- **Offline-ready PWA** — install it to your home screen from Chrome on Android and use it anywhere without a connection.
- **Fast & tiny** — 64-bit floating-point engine compiled from Rust to WebAssembly, bundled with Vite.

---

## Get Started

### Download a release
Every push to `main` (and every `v*` tag) automatically publishes a GitHub Release containing:
- **`abscissa-android-debug.apk`** — ready to install on Android 8.0+
- **`abscissa-web.zip`** — static site ready for any web host

### Run locally
Requires **Rust** (with `wasm32-unknown-unknown`) and **Node.js 24+**.

```sh
rustup target add wasm32-unknown-unknown
cd app
npm install
npm run dev        # build WASM & start local dev server
```

Other useful commands:

```sh
# Production static site (outputs to app/dist)
cd app && npm run build

# Run the Rust engine tests (from repo root)
cargo test
```

### Build the Android APK
`app/android` is a ready Capacitor project targeting Android 8.0+ (requires **JDK 21** and the **Android SDK**).

```sh
cd app
npm run android:apk    # outputs app/android/app/build/outputs/apk/debug/app-debug.apk
npm run android:open   # open in Android Studio
```

---

## Handy Shortcuts

| Shortcut | Action |
|---|---|
| `SHIFT 4` | Open the command Catalog |
| `SHIFT MENU` | Open Set Up |
| `SHIFT F1`–`F6` | Graph tools (`Trace`, `Zoom`, `V-Win`, `Sketch`, `G-Solv`, `G↔T`) |
| `SHIFT ALPHA` | Toggle Alpha Lock |
| `S⇔D` | Toggle exact / decimal output |
| `SHIFT EXE` | Evaluate directly to a decimal |
| `▶` (Right) | Step out of an exponent, fraction, or root |
| Hardware keys | `Enter` = EXE · `Esc` = EXIT · `Delete` = AC · `Home` = MENU |

---

## Project Layout

| Path | What's inside |
|---|---|
| `engine/src/parser.rs`, `eval.rs` | Expression language & evaluator |
| `engine/src/cas.rs` | Symbolic algebra (CAS) |
| `engine/src/stats.rs`, `special.rs`, `finance.rs`, `equa.rs` | Numerical methods |
| `engine/src/cell.rs`, `gfx.rs`, `format.rs` | Natural display, bitmap font & number formatting |
| `engine/src/ui.rs`, `menus.rs` | Screen stack, key map & F-key menus |
| `engine/src/graph.rs`, `apps.rs`, `prog.rs` | Apps, BASIC interpreter & editors |
| `wasm/` | WebAssembly bindings |
| `app/src/` | Model skins, keypad layouts, canvas renderer, storage & Python worker |
| `.github/workflows/` | Automated build, test & GitHub Release pipelines |

---

## Limitations

To keep expectations honest:
- **Hardware-only features** (e-CON data logger, calc-to-calc link cable, exam mode, projector output) are not included.
- **Display extras** like Picture Plot, dual-graph screen, background pictures, screen capture, and eActivity strips are omitted.
- **CP400**: Fourier transforms, vector equations, implicit solving beyond `cas.rs`, and geometry constraints/animation are omitted.
- **Security/serial**: Program passwords and `Send` / `Receive` / `OpenComport38k` are not supported.
- **Precision**: Arithmetic uses IEEE 754 `f64` (~15–16 digits, 10 shown), so the last digit can occasionally differ from a BCD decimal calculator.

---

## Credits

Python support is powered by [MicroPython](https://micropython.org) (MIT).

*Abscissa is an independent open-source project and is not affiliated with or endorsed by CASIO. Model names describe the calculator class each mode resembles.*
