# Plan: Hiss, an open-source cross-engine anticheat ("Hiss")

**Repo:** github.com/Cat-things/hiss

**Core premise:** an open-source client can always be patched, so the design leans on server-side checks, heuristics and tamper *evidence*. Client checks raise the cost of cheating; they can't make it impossible. No kernel driver, user-mode only.

## Architecture
- **Native core (Rust, C ABI `hiss_core.dll/.so/.dylib`):** integrity hashing, debugger/injection detection, memory value guards, a signed event log
- **Engine adapters:** thin wrappers that call the core and expose an idiomatic API for each engine
- **Optional verification server (Rust or TS):** checks session tokens, replays the event log, runs stat heuristics, keeps a ban list
- **Protocol:** versioned, signed JSON/CBOR heartbeat messages (session id, file hashes, flags, input stats)

## Engine adapters (in priority order)
1. **Unity:** UPM package (C# P/Invoke into the core), plus `ProtectedInt/Float` types and an IL2CPP build hook
2. **Godot 4:** GDExtension, an autoload singleton and protected variable resources
3. **TurboWarp/PenguinMod packaged (Electron/NW.js/HTML):** JS module that checks the project.json/asset hash, freezes the VM's sensitive APIs, catches devtools and extension injection; a PenguinMod extension for block access
4. **GameMaker:** native extension (DLL) with GML wrapper functions
5. **Unreal:** C++ plugin (UGameInstanceSubsystem) plus Blueprint nodes
6. **Generic "others":** plain C header + example for raylib/SDL/Love2D through FFI

## Detection features (MVP first)
- MVP: build-file integrity manifest (signed at build time by a CLI), speedhack/timescale drift check, protected memory values (XOR + checksum), debugger detection, server heartbeat
- Later: input anomaly heuristics (aim snap, impossible APM), module/DLL injection scan, overlay detection, replay validation

## Tooling
- `hiss` CLI: `hiss sign <build>` makes the manifest, `hiss keygen`, `hiss verify`
- Monorepo: `core/`, `adapters/<engine>/`, `server/`, `cli/`, `examples/`, `docs/`
- CI: GitHub Actions builds the core for win/linux/mac and runs adapter tests with headless engines where possible

## Milestones
1. Core + CLI + Unity adapter + demo server (proves the full loop)
2. Godot + TurboWarp/PenguinMod adapters
3. GameMaker + Unreal adapters, heuristics module
4. Docs site, threat model doc, MIT/Apache-2.0 dual license

## Open questions
- License: MIT/Apache, or GPL to keep forks open?
- Is the server part of the MVP, or client-only to start?
- Which engine does your own game use? That one goes first.
