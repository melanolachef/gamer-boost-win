# Architecture

Sections marked **planned** describe approved design that is not implemented yet.

## Overview

```mermaid
flowchart LR
  UI[React interface] <-->|Tauri commands| APP[gbw-desktop]
  APP --> CORE[gbw-core]
  CLI[gbw-cli] --> CORE
  CORE --> PLATFORM[gbw-platform]
  CORE --> DOMAIN[gbw-domain]
  PLATFORM --> DOMAIN
  PLATFORM --> WIN[Windows APIs]
```

- **`gbw-domain`** has no Windows dependency. Decision rules belong here so they can be tested with plain values.
- **`gbw-platform`** is the only crate allowed to use `unsafe`. Every block needs a `SAFETY` comment.
- **`gbw-core`** knows nothing about the interface. The CLI uses the same functions as the desktop application.
- **`gbw-desktop`** holds only the window, the tray icon and thin commands.

A metric that cannot be read is a `Reading::Unavailable` with a reason, never a zero.

## Decisions

| Decision | Reason | Alternative considered |
|---|---|---|
| One process; closing the window destroys its WebView | Low footprint while playing ([measured](FEASIBILITY.md)) | A separate service adds privileged IPC and attack surface without a current need |
| Tauri 2 with React | Rich interface with a Rust host | egui and Slint are lighter, but make the intended design harder |
| `windows` crate instead of `sysinfo` | Handles, QoS, power and GPU access are needed anyway; one source avoids conflicting data | `sysinfo` |
| No async runtime in the core | The core needs a few periodic loops, not many concurrent I/O operations | Tokio |
| No kernel driver | Security and anti-cheat risk | WinRing0, PawnIO |
| PresentMon as an optional child process (planned) | Correct frame timing is complex, and PresentMon is maintained and MIT-licensed | Custom ETW consumer |

## Planned modules

These will be added to `gbw-core` as they are implemented: detection, process manager, monitor, optimization
engine, profiles, configuration, sessions, storage and logging.

### Game detection (planned)

1. Poll the process list and react to foreground window changes. Neither needs elevation.
2. Match executable paths against installed launcher libraries and a community-maintained game list.
3. Classify launchers, anti-cheat components and crash reporters separately from the game.
4. A full-screen application with high GPU usage only leads to a question. It never activates anything.

### Change journal (planned)

1. Each optimization follows `evaluate → check safety → apply → verify → revert`.
2. The original value is committed to SQLite before the change is made.
3. Pending entries are reverted on the next start after a crash.
4. Processes are identified by id **and** creation time, because Windows reuses ids.
5. A value is restored only if it is still the one the application set, so user changes win.
