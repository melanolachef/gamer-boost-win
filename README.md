<div align="center">

<img src="apps/desktop/src-tauri/icons/icon.svg" alt="Gamer Boost Win logo (placeholder)" width="96" />

# Gamer Boost Win

**An evidence-based, reversible game optimizer for Windows, written in Rust.**

[![CI](https://github.com/melanolachef/gamer-boost-win/actions/workflows/ci.yml/badge.svg)](https://github.com/melanolachef/gamer-boost-win/actions/workflows/ci.yml)
[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2022H2%20%7C%2011-0078D4)
![Status](https://img.shields.io/badge/status-pre--alpha-orange)

</div>

> [!IMPORTANT]
> **Pre-alpha.** The application can only *read* system information today. It does not detect games or
> optimize anything yet. This page labels every capability as **implemented** or **planned**.

## Overview

Gamer Boost Win aims to notice when a game starts, work out what is limiting its performance, apply only the
optimizations that make sense in that situation, and undo them when the game ends.

It is designed to differ from traditional game boosters in four ways:

- **Diagnosis first.** If the GPU is the bottleneck, the right answer is "nothing to do", and the application
  will say so.
- **Evidence over promises.** An optimization stays experimental, and off by default, until a reproducible
  benchmark shows a benefit.
- **Reversible by design.** The original value is saved before any setting is changed.
- **No invented numbers.** A metric that cannot be read is shown as unavailable, with the reason.

## Key Features

| Feature | Status |
|---|---|
| Memory, power scheme, process count and GPU temperature | Implemented |
| Desktop window with tray icon and low background footprint | Implemented |
| Diagnostic command-line tool | Implemented |
| CPU, GPU and VRAM usage monitoring | Planned (Phase 2) |
| Automatic game detection and game library | Planned (Phase 2) |
| Intelligent process management | Planned (Phase 3) |
| Per-game profiles and automatic restoration | Planned (Phase 3) |
| Adaptive optimization based on the bottleneck | Planned (Phase 4) |
| Benchmark comparisons | Planned (Phase 5) |

## Screenshots

| Screen | Preview |
|---|---|
| Dashboard (early build) | ![Early dashboard showing memory, power scheme, processes and GPU temperature](docs/images/dashboard.png) |
| Games | *Placeholder: planned for Phase 2* |
| Optimizations | *Placeholder: planned for Phase 3* |
| Monitoring | *Placeholder: planned for Phase 2* |
| Settings | *Placeholder: planned for Phase 2* |

## How It Works

This is the **planned** workflow. Only the reading of system state exists today.

```mermaid
flowchart LR
  A[Game starts] --> B[Detect and identify]
  B --> C[Analyze the bottleneck]
  C --> D{Applicable<br/>optimization?}
  D -- No --> F[Monitor only]
  D -- Yes --> E[Save original state,<br/>then apply]
  E --> F
  F --> G[Game ends]
  G --> H[Restore and save session]
```

## Technology Stack

| Area | Technology |
|---|---|
| Core and Windows integration | Rust, [`windows`](https://crates.io/crates/windows) |
| Desktop shell | Tauri 2 (WebView2) |
| Interface | React, TypeScript, Vite |
| Shared types | `serde`, `ts-rs` |
| Command line | `clap` |
| Persistence (planned) | SQLite |
| Frame-time capture (planned) | Intel PresentMon |

## System Requirements

| | |
|---|---|
| Operating system | Windows 10 22H2 or Windows 11, 64-bit. Development so far has only been tested on Windows 11. |
| Hardware | Minimum and recommended specifications will be published once measured on more machines. |
| Runtime | [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/), included with Windows 11 |
| Permissions | Standard user. Administrator rights are not required. |

## Installation

There are no released versions yet. To try the project, build it from source.

### Prerequisites

- [Rust](https://rustup.rs/) 1.100 or later, MSVC toolchain
- Visual Studio Build Tools with **Desktop development with C++**
- [Node.js](https://nodejs.org/) 26 (the version used in CI)

### Build

```powershell
git clone https://github.com/melanolachef/gamer-boost-win.git
cd gamer-boost-win/apps/desktop
npm ci
npx tauri build --no-bundle
```

The executable is written to `target/release/gbw-desktop.exe`.

## Development Setup

No environment variables are needed. After cloning:

```powershell
cd apps/desktop
npm ci
npm run build        # creates dist/, which the Rust build needs
npx tauri dev        # run the application with hot reload
```

From the repository root:

```powershell
cargo test --workspace                                  # tests; also regenerates the TypeScript types
cargo clippy --workspace --all-targets -- -D warnings   # lints
cargo run -p gbw-cli -- report                          # system report, add --json for JSON
cargo run --release -p gbw-cli -- bench-scan            # cost of a process scan
```

## Project Architecture

```text
crates/
  gbw-domain/      Pure types and rules, no Windows dependency
  gbw-platform/    Safe wrappers around Windows APIs; the only crate with unsafe code
  gbw-core/        Application core, independent of any interface
  gbw-cli/         Command-line front end
apps/desktop/
  src/             React interface
  src-tauri/       Tauri host: window, tray and commands
docs/              Architecture, optimization catalog and measurements
```

The interface calls Rust through Tauri commands. The TypeScript types in `apps/desktop/src/generated` are
generated from the Rust types, and CI fails if they are out of date. See
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Optimization Engine

**Status: planned. No optimization is implemented.**

Every optimization will need a technical justification, conditions, a safety check, a way to revert it, and a
log entry. Planned categories are background processes, memory pressure, power, GPU preference and
configuration advice. Original values will be written to disk before a change, so they can also be restored
after a crash.

The project will not include RAM "cleaners", realtime priority, mass service removal, or anything that weakens
Windows security. The [optimization catalog](docs/OPTIMIZATIONS.md) explains each decision.

## Performance & Benchmarking

**Status: planned.** No performance improvement is claimed.

| Metric | Source | Status |
|---|---|---|
| Memory | `GetPerformanceInfo` | Implemented |
| GPU temperature | Graphics kernel; depends on the display driver | Implemented |
| CPU, GPU and VRAM usage | Windows performance counters | Planned |
| Average FPS, 1% low, frame time | PresentMon, requires opt-in permission | Planned |
| CPU temperature | Needs a kernel driver, which the project will not ship | Not supported |

Comparisons will alternate sessions with and without optimizations, report uncertainty, and accept
"inconclusive" as a result. The application's own footprint is documented in
[docs/FEASIBILITY.md](docs/FEASIBILITY.md).

## Security & Privacy

- **Windows interaction:** the current version is read-only and runs as a standard user.
- **Processes:** the current version lists processes; the `bench-scan` diagnostic also opens them with the
  most limited query right. Nothing is suspended, closed or reprioritized.
- **Anti-cheat:** the project will never inject code, hook games or draw overlays inside them.
- **Data:** nothing is saved by the application itself. WebView2 keeps its own cache in the user's local
  application data folder.
- **Telemetry:** there is none. The application makes no network requests of its own.

Please report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## Roadmap

- [x] **Phase 1: Foundation**
  - [x] Workspace, continuous integration and documentation
  - [x] Feasibility measurements
- [ ] **Phase 2: Read-only MVP**
  - [ ] CPU, GPU and VRAM monitoring
  - [ ] Game detection and library
  - [ ] Dashboard, monitoring and settings screens
- [ ] **Phase 3: Optimization engine**
  - [ ] Change journal and crash recovery
  - [ ] Process protection rules
  - [ ] First optimizations and per-game profiles
  - [ ] Basic frame-time capture
- [ ] **Phase 4: Adaptive intelligence**
  - [ ] Bottleneck classification
  - [ ] Explained recommendations
- [ ] **Phase 5: Benchmarking**
  - [ ] Session history and comparison reports
- [ ] **Phase 6: Release**
  - [ ] Signed installer and testing on varied hardware

## Contributing

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) covers branch names, commit messages, pull
requests, code quality and tests. Results from NVIDIA, Intel, laptop and Windows 10 machines are especially
useful. Participants are expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Bug Reports & Feature Requests

Use the [issue forms](../../issues/new/choose). For bugs, include the output of
`cargo run -p gbw-cli -- report`. Do not report vulnerabilities in public issues.

## License

Licensed under the [GNU General Public License v3.0 only](LICENSE).

## Acknowledgments

Built with [Rust](https://www.rust-lang.org/), [windows-rs](https://github.com/microsoft/windows-rs),
[Tauri](https://tauri.app/), [React](https://react.dev/), [Vite](https://vite.dev/) and
[ts-rs](https://github.com/Aleph-Alpha/ts-rs). [PresentMon](https://github.com/GameTechDev/PresentMon) is the
planned source of frame-time data.
