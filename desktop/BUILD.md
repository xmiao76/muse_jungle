# Desktop shell — build, run, package (Windows)

The desktop app is the Tauri shell in `desktop/` hosting the shared UI in
`ui/` with the Rust engine at native speed. All game/UI logic is covered by
host tests (run anywhere) and JS tests; only the final bundle needs Windows.

## Prerequisites (Windows 10/11, 64-bit)

- Rust stable with the `x86_64-pc-windows-msvc` target (default install) and
  Microsoft C++ build tools (Visual Studio Build Tools, "Desktop development
  with C++"). WebView2 ships with Windows — nothing to install for it.
- `cargo install tauri-cli --version 2 --locked` (pin the exact version in
  this file after the first successful build).

## First build (also locks versions)

```powershell
cd desktop
cargo generate-lockfile
cargo build
git add Cargo.lock   # commit it: this pins every dependency version
```

If the bundler complains about icons, regenerate from the repo art once:

```powershell
cargo tauri icon ..\assets\icon\app.png
```

## Dev run (hot UI, Rust backend)

```powershell
cd desktop
cargo tauri dev
```

## Package the .exe

```powershell
cd desktop
cargo tauri build
```

Outputs (NSIS target): `target/release/bundle/nsis/Jungle_*_x64-setup.exe`
plus the portable `target/release/jungle-desktop.exe`. Copy the deliverable
into `release/` with the README per the release checklist.

## Logic tests (any host, no Tauri needed)

```sh
# Rust host logic (also covered by tools/build_rust.sh):
sh tools/build_rust.sh desktop
# Shared UI logic + full-app smoke (needs Node):
node --test "tests/js/*.test.mjs"
```

## Post-packaging validation (Windows, required)

1. Headless smoke: `release\Jungle.exe --smoke`? Not applicable to the new
   shell — instead: launch, start a human-vs-AI game, play 5 moves.
   (A `--smoke` equivalent for the new shell is Phase 5 work.)
2. GUI launch at each DPI/scaling cell below; confirm no clipped controls,
   distorted board, overlapping elements, or unreadable text:

   | Scale | 1280×720 | 1920×1080 | 2560×1440 |
   |---|---|---|---|
   | 100% | ☐ | ☐ | ☐ |
   | 125% | ☐ | ☐ | — |
   | 150% | ☐ | ☐ | ☐ |
   | 200% | — | ☐ | ☐ |

3. Play one full game vs AI on Medium to a terminal state.

## Troubleshooting

- **SmartScreen "Windows protected your PC"**: unsigned build — More info →
  Run anyway (same as the legacy exe).
- **WebView2 missing** (rare, unpatched Win10): install the evergreen
  WebView2 runtime from Microsoft.
- **`tauri-cli` version drift**: the committed `Cargo.lock` governs library
  versions; keep the CLI major in sync with `desktop/Cargo.toml`.
