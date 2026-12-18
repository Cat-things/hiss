# Hiss: notes for coding agents

Hiss is an open-source, user-mode anticheat for Unity, Godot, GameMaker,
Unreal and packaged TurboWarp/PenguinMod projects. See `PLAN.md` for the
roadmap. Repo: github.com/Cat-things/hiss.

## What exists

- `core/` (Rust crate `hiss-core`, builds `hiss_core.dll/.so/.dylib`):
  - `manifest.rs`: signed (Ed25519) build manifests; reports modified, missing and extra files
  - `keys.rs`: key generation and hex encoding
  - `protect.rs`: XOR-masked values with a keyed checksum (memory editors get caught)
  - `timing.rs`: speedhack detection by clock drift (game vs monotonic vs wall clock, 5 s sliding window; `Clock` trait for tests)
  - `debugger.rs`: debugger detection (Windows, Linux; macOS is a TODO)
  - `ffi.rs`: the C ABI every adapter uses; `core/include/hiss.h` mirrors it

## Next up (not started)

- `cli/`: a `hiss` binary with `keygen`, `sign <build>` (writes `hiss-manifest.json`), `verify`
- Engine adapters under `adapters/<engine>/`, in PLAN.md order
- Verification server under `server/`
- macOS debugger check, CI for win/linux/mac

## Rules

- Any change to `ffi.rs` must update `core/include/hiss.h` in the same change
- FFI functions: no panics across the boundary (wrap in `guard`), check null pointers, set `hiss_last_error`
- Client checks can be bypassed. Don't claim otherwise in docs; anything that matters must also be checked server-side
- No kernel drivers, and no collecting data beyond what a check needs
- Tests first: write the test, watch it fail for the right reason, then implement
- Test behavior from the outside (raw memory, real clocks, real debugger, the built DLL), not private fields
- Before finishing, run all of:
  - `cargo test` (unit tests + `core/tests/debugger_real.rs`, which launches the test binary under a real debugger)
  - `cargo build --release && python -m unittest discover -s core/tests/e2e -v` (loads the real DLL via ctypes and signs manifests with Python `cryptography`, an independent Ed25519 implementation; needs `pip install cryptography`)

## Known gaps (documented, not bugs)

- Protected values: restoring an old byte snapshot ("freezing") passes the checksum
- Speedhack: a hook that slows or speeds every clock equally is invisible in-process; the server must time heartbeats
- Debugger check: Windows and Linux only; Linux path has no real-tracer test yet

## Git workflow

After the required checks pass, automatically commit and push major changes to the current branch on origin. Include only files relevant to the task. Never force-push.
