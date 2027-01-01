<p align="center">
  <img src="docs/assets/banner.png" alt="UmaHowa Banner" width="100%" />
</p>

# UmaHowa

**UmaHowa** is a lightweight, local-first desktop companion and **Team Trials analytics** application for *Umamusume: Pretty Derby* (Global Steam), built with **Tauri v2**, **Rust**, **React 19**, and **SQLite**.

It pairs seamlessly with **[Howa](https://github.com/Zennisch/Howa)** — a read-only, 100% offline Rust telemetry DLL — to turn raw Team Trials match captures into clear, actionable squad and Uma insights without SaaS bloat or spreadsheets.

---

## Features

- **Squad Overview (5 Distance Lanes)**:
  - Tracks your active 15-Uma lineup across Sprint, Mile, Medium, Long, and Dirt with normalized score parity (fair opponent & support bonus scaling without Ace bias).
  - Visualizes recent form, P10–P90 spread capsules, and lineup-epoch history (`A → B → A` stints preserved separately).
- **Uma & Archetype Deep-Dive**:
  - **Score Trend & Consistency**: Dynamic 12-bin distribution separating Unique-procced vs missed runs, P10 floor, P90 ceiling, and swing %.
  - **Current Build Skill Audit & Archetype Playbook**: Real proc rates per skill alongside historical style/distance playbook benchmarks.
  - **Automated Snapshot Diff**: Compares your current trained Uma against top historical snapshots of the same character, distance, and running style.
  - **Interactive Skill Hover Tooltip**: Supports both **Natural** human-readable conditions and **Raw DSL** trigger conditions, synced globally across the app.
- **1-Click `Howa` Manager**:
  - Auto-detects your Steam installation (`libraryfolders.vdf`), protects third-party `version.dll` loaders via read-only PE VersionInfo inspection, and detects **Hachimi Edge** coexistence (`winhttp.dll` / Cellar).
  - Enforces **Informed Consent**, **SHA-256** verification against `Zennisch/Howa` releases, a non-executing **Windows Smart App Control (SAC)** pre-flight probe, and running-game guards before modifying files.
- **Low-RAM System Tray**:
  - Closing the window in `System Tray` mode destroys the WebView2 instance (`< 25 MB` RAM) while keeping the SQLite database and realtime capture watcher running in the background.

---

## Ecosystem

| Repository | Role |
| --- | --- |
| **[Zennisch/UmaHowa](https://github.com/Zennisch/UmaHowa)** | Desktop companion app (Tauri v2 + Rust + React) |
| **[Zennisch/Howa](https://github.com/Zennisch/Howa)** | Read-only, 100% offline Rust DLL capture runtime (`version.dll` proxy) |
| **[Zennisch/uma-howa-data](https://github.com/Zennisch/uma-howa-data)** | Static catalog & skill dictionary hub hosted on GitHub Pages |

---

## Installation (Windows x64)

1. Download `UmaHowa_<version>_x64-setup.exe` and `SHA256SUMS.txt` from the [Releases](https://github.com/Zennisch/UmaHowa/releases) page.
2. Verify the installer's SHA-256 checksum in PowerShell:
   ```powershell
   Get-FileHash .\UmaHowa_*_x64-setup.exe -Algorithm SHA256
   ```
   Confirm the hash matches `SHA256SUMS.txt`.
3. Run the installer.
   > **Note on Windows SmartScreen:** Release binaries are currently unsigned open-source builds. If Windows SmartScreen displays *"Windows protected your PC"*, click **More info → Run anyway** after verifying the SHA-256 checksum.
4. Launch **UmaHowa**, click **Setup Howa** in the top bar, review the Informed Consent notice, and click **Install Howa (1-Click)**.

Captures are stored locally under:
```text
%LOCALAPPDATA%\UmaHowa\captures\Team trials\TT-YYYYMMDD_HHMMSS_mmm.json
```

---

## Building from Source

### Prerequisites
- **Node.js 22+** and **pnpm**
- **Rust stable** (`x86_64-pc-windows-msvc`, Rust 2024 edition)
- **Visual Studio Build Tools** (MSVC linker + Windows SDK)
- **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 10/11)

### Development & Production Commands
```powershell
# Install frontend dependencies
pnpm install

# Launch Tauri desktop app in dev mode
pnpm tauri dev

# Type-check & build frontend bundle
pnpm exec tsc --noEmit
pnpm build

# Rust checks & tests
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets

# Build Windows NSIS installer
cd ..
pnpm tauri build --bundles nsis
```

---

## Privacy, Safety & Disclaimer

- **100% Local Data & Zero PII**: All match history, snapshots, and preferences stay on your machine in `%LOCALAPPDATA%\UmaHowa\umahowa.db`. Account-identifying fields are stripped by `Howa` before files are written.
- **No Copyrighted Game Assets in Repo**: Character portraits and skill icons are never committed to this repository; UmaHowa fetches and caches them locally from `uma-howa-data` at runtime.
- **Disclaimer**: `UmaHowa` and `Howa` are independent open-source projects and are **not affiliated with, endorsed by, or associated with Cygames, Inc.** While `Howa` only reads match telemetry passively in memory for personal offline analysis, loading any third-party DLL into a game process may technically violate the game's Terms of Service. You use this software at your own discretion and responsibility.
