# FlexJSON Parser v2.1.0

FlexJSON is a fault-tolerant, multi-extraction parser capable of ingesting **JSON-ish text**, **XML documents**, and **FIX protocol messages** and converting them into standard-compliant JSON for high-performance rendering in a virtualized tree viewer.

## 🚀 Features

- **Fault-Tolerant JSON Parsing**: Handles missing commas, unquoted keys, and mixed separators (`:`, `=`, `=>`, `->`).
- **Unquoted String Boundary Heuristic**: Intelligently parses unquoted values containing commas and quotes by looking ahead for the next key-value pair.
- **XML-to-JSON Conversion**: Parses standalone or log-embedded XML (declarations, comments, CDATA, entities, self-closing tags, attributes as `@attr`, text as `#text`, and repeated sibling elements as JSON arrays) and renders it as JSON.
- **FIX Protocol Parsing**:
  - Supports `|` and SOH (`\u0001` / `\x01`, including escaped `\u0001`, `\x01`, `^A`) field delimiters.
  - Maps numeric tags and enum codes to human-readable names from versioned FIX dictionaries (`FIX.4.0`–`FIX.4.4`, `FIX.5.0`–`FIX.5.0SP2`, and `FIXT.1.1` / `FIX.T.1.1` with `ApplVerID` tag `1128` resolution).
  - Converts FIX repeating groups (including nested repeating groups and component expansions) into nested JSON arrays of objects.
  - Toggleable display options: include tag numbers, append enum descriptions, or split into `header` / `body` / `trailer` sections.
- **FIX Dictionary Manager**:
  - **Fetch Default XML Dictionaries**: Download official QuickFIX XML specs (`FIX40.xml`–`FIX50SP2.xml`, `FIXT11.xml`) and persist them locally in IndexedDB.
  - **Upload Modified Dictionaries**: Load custom or modified QuickFIX `.xml` dictionary files with optional version overrides.
  - **Custom Fields & Repeating Groups**: Define custom proprietary tags, types, enum mappings, and `NUMINGROUP` member tags—including 1-click creation from detected unknown FIX tags.
  - **Save & Export**: Save updated dictionaries locally or download merged QuickFIX `.xml` files.
  - **Field & Message Inspector**: Search and inspect loaded tags, enums, types, and message definitions.
- **Multi-Fragment Extraction**: Scans arbitrary text (prose, logs, etc.) and extracts all valid JSON, XML, or FIX fragments.
- **High-Performance UI**: Renders 100,000+ nodes smoothly using `@tanstack/react-virtual`.
- **Cross-Platform**: Available as a Web App (WASM-powered) and a Native Desktop App (Tauri v2).

## 🛠️ Tech Stack

- **Core**: Rust (`flexjson-core`) with `logos` for lexing, plus pure-Rust XML & FIX parsers.
- **Frontend**: React 19, TypeScript, Vite.
- **Bindings**: WebAssembly via `wasm-pack` and `serde-wasm-bindgen`.
- **Desktop**: Tauri v2.
- **Styling**: Tailwind CSS + Radix UI Primitives.
- **State & Storage**: Zustand + IndexedDB (`flexjson_fix_db`).

## 📂 Project Structure

```text
flexjson/
├── crates/
│   └── flexjson-core/      # Pure Rust library (JSON, XML, FIX parsers & QuickFIX dictionaries)
├── packages/
│   ├── core-wasm/          # WASM bindings for the web & desktop frontend
│   ├── web/                # React/Vite frontend & FIX Dictionary Manager
│   └── desktop/            # Tauri v2 desktop shell
├── scripts/
│   └── run-tauri.mjs       # Auto-loads MSVC vcvars64.bat on Windows for Tauri builds
├── Cargo.toml              # Rust Workspace
├── pnpm-workspace.yaml     # JS Monorepo configuration
└── package.json            # Root scripts
```

## 🏁 Getting Started

### Prerequisites

#### Core & Web App
- [Rust](https://rustup.rs/) (latest stable, with the `wasm32-unknown-unknown` target):
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- [Node.js](https://nodejs.org/) (v18+)
- [pnpm](https://pnpm.io/) (v8+)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)

#### Desktop App (Tauri v2)
- **Windows**:
  - **Visual Studio Build Tools** (2019 / 2022 / 2026) with the **Desktop development with C++** workload:
    - **MSVC C++ x64/x86 build tools** (`cl.exe`, `link.exe`)
    - **Windows 10/11 SDK** (provides `kernel32.lib`, `advapi32.lib`, `bcrypt.lib`, etc.)
  - **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11; [download](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if on Windows 10)
  - *Note*: `pnpm desktop:dev` and `pnpm desktop:build` run via [scripts/run-tauri.mjs](scripts/run-tauri.mjs), which automatically locates `vcvars64.bat` and loads the MSVC + Windows SDK environment so you don't need to open a Visual Studio Developer Prompt manually.
  - *Installers*: Tauri automatically downloads WiX / NSIS tools on first `pnpm desktop:build` to produce `.msi` and `-setup.exe` installers.
- **macOS**:
  - Xcode Command Line Tools (`xcode-select --install`)
- **Linux (Debian/Ubuntu)**:
  - `build-essential`, `libwebkit2gtk-4.1-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` (see [Tauri v2 Prerequisites](https://v2.tauri.app/start/prerequisites/))

### Installation

1. Clone the repository.
2. Install JS dependencies:
   ```bash
   pnpm install
   ```
3. Build the WASM core:
   ```bash
   cd packages/core-wasm
   wasm-pack build --target bundler
   ```

### Development

- **Run Web App**:
  ```bash
  pnpm web:dev
  ```
- **Run Desktop App**:
  ```bash
  pnpm desktop:dev
  ```

## 📦 Releases & Distribution

FlexJSON uses [Tauri v2](https://v2.tauri.app/) to package the application into native executables for major operating systems.

### Build Commands

To generate a production-ready installer for your current OS, run:

```bash
pnpm desktop:build
```

### Supported Formats

| Platform | Output Formats |
|---|---|
| **Windows** | `.exe` (NSIS installer), `.msi` (WiX) |
| **macOS** | `.dmg` (Disk Image), `.app` bundle |
| **Linux** | `.deb`, `.AppImage`, `.rpm` |

### Automated Releases (GitHub Actions)

Both workflows are **manual-only** (`workflow_dispatch`) so builds never run automatically on pushes or releases:

1. **Release** ([`.github/workflows/release.yml`](.github/workflows/release.yml)) — Go to **Actions → Release → Run workflow**:
   - **`bump`**: `patch`, `minor`, `major`, or `custom`
   - **`custom_tag`**: Required when `bump` is `custom` (e.g. `2.2.0-beta.1` or `v3.0.0`)
   - **`draft`** / **`prerelease`**: Release visibility flags (semver prerelease suffixes like `-beta.1` auto-enable `prerelease`)
   - **`build_binaries`**: Defaults to `false` to save Actions minutes; check it to immediately build and attach binaries
   - **`platforms`**: `all`, `windows`, `macos`, or `linux` (only used when `build_binaries` is checked)
   - Runs [`scripts/bump-version.mjs`](scripts/bump-version.mjs) to update `Cargo.toml` manifests, `tauri.conf.json`, `packages/web/package.json`, `packages/web/src/App.tsx`, and `README.md`, commits and tags `vX.Y.Z`, and creates the GitHub Release with auto-generated release notes.

2. **Build Binaries** ([`.github/workflows/build.yml`](.github/workflows/build.yml)) — Go to **Actions → Build Binaries → Run workflow**:
   - **`ref`**: Tag, branch, or commit SHA to build (e.g. `v2.1.1`)
   - **`platforms`**: `all`, `windows` (`.msi`, `.exe`), `macos` (universal `.dmg`), or `linux` (`.AppImage`, `.deb`, `.rpm`)
   - **`release_tag`**: Optional existing GitHub Release tag to attach the binaries and `SHA256SUMS.txt` to (leave empty to upload workflow artifacts only for 14 days)

You can preview version bumps locally with:

```bash
node scripts/bump-version.mjs --mode patch --dry-run
```

## ⌨️ Key Bindings (Tree Viewer)

| Action | Binding |
|---|---|
| **Toggle Node** | `Space` or `Enter` |
| **Recursive Expand/Collapse** | `Alt + Click` |
| **Parse Input** | `Ctrl + Enter` |

## 🧪 Testing

Run core parser tests:
```bash
cargo test -p flexjson-core
```

## 📜 License

MIT
