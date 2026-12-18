<p align="center">
  <img src="docs/hiss.svg" width="100%" alt="Hiss">
</p>

<h3 align="center">Open-source anti-cheat for games that run in user space.</h3>

<p align="center">
  <a href="https://github.com/Cat-things/hiss/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Cat-things/hiss/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://pypi.org/project/hiss-anticheat/"><img alt="PyPI version" src="https://img.shields.io/pypi/v/hiss-anticheat?style=flat-square&amp;color=41ecad&amp;labelColor=132529"></a>
  <img alt="Stage: experimental" src="https://img.shields.io/badge/stage-experimental-ceff70?style=flat-square&amp;labelColor=132529">
  <a href="core/include/hiss.h"><img alt="Rust with C ABI" src="https://img.shields.io/badge/Rust-C_ABI-41ecad?style=flat-square&amp;labelColor=132529"></a>
  <a href="LICENSE"><img alt="Apache 2.0" src="https://img.shields.io/badge/license-Apache_2.0-effff6?style=flat-square&amp;labelColor=132529"></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> ·
  <a href="https://github.com/Cat-things/hiss/wiki">Wiki</a> ·
  <a href="#sign-and-verify-a-build">Signing CLI</a> ·
  <a href="#engine-support">Engines</a> ·
  <a href="core/include/hiss.h">C API</a> ·
  <a href="server/README.md">Heartbeat protocol</a> ·
  <a href="PLAN.md">Roadmap</a>
</p>

Hiss lets you sign a game build, spot files that changed after release, and check for suspicious behavior while the game runs. The Rust core runs inside your game. It needs no kernel driver and makes no network requests.

The [developer guide](docs/wiki/Home.md) walks through signing a build, connecting each engine, testing heartbeats and diagnosing failed checks.

## Quickstart

### Python and pygame

Install [hiss-anticheat from PyPI](https://pypi.org/project/hiss-anticheat/) with Python 3.10 or newer. Prebuilt wheels include the native library. If pip builds from source, you'll need Rust and a native linker.

```sh
python -m pip install hiss-anticheat
```

Try a protected score without opening a game window.

```python
from hiss_pygame import Hiss

with Hiss() as game:
    score = game.protect(100)
    score.value += 25
    print(score.value)  # 125
```

Already using pygame or pygame-ce? The [game loop example](adapters/README.md#pygame) shows how to check clock drift with `Clock.tick()`.

### Sign and verify a build

The signing CLI is a separate Rust tool.

With stable Rust installed, run this from the repository root in a fresh checkout. The sample uses a throwaway game folder so you can see exactly what Hiss catches.

```sh
cargo build --release
mkdir demo
echo 100 > demo/health.txt

cargo run -p hiss -- keygen
cargo run -p hiss -- sign demo
cargo run -p hiss -- verify demo
```

Now edit one file and add another.

```sh
echo 999 > demo/health.txt
echo extra > demo/bonus.txt
cargo run -p hiss -- verify demo
```

```text
modified  health.txt
extra  bonus.txt
```

The CLI exits with `0` for success, `1` for a file mismatch and `2` for errors such as a bad signature. Run `cargo install --path cli` to use `hiss` directly.

> [!IMPORTANT]
> Keep **hiss.key** on the signing machine. Embed the contents of **hiss.key.pub** in your game and ship **hiss-manifest.json** with the build. Store saves, logs and other writable data outside the signed folder.

## What Hiss checks

| Signal | How it works | What to watch for |
| --- | --- | --- |
| [Build integrity](core/src/manifest.rs) | Verifies an Ed25519 signature, then compares file sizes and SHA-256 hashes. | A missing asset, modified assembly or unexpected DLL. Symlinks are skipped. |
| [Protected values](core/src/protect.rs) | Masks integers and floating-point values and checks a keyed checksum on read. | Direct memory edits. Restoring an old valid snapshot can still pass. |
| [Clock drift](core/src/timing.rs) | Compares unscaled game time, monotonic time and wall time over five seconds. | Sustained acceleration. A hook affecting every clock equally can evade this check. |
| [Debugger](core/src/debugger.rs) | Checks whether the current process is being traced on Windows, Linux or macOS. | A debugger may also mean a developer is testing a build. |

## Engine support

These integrations are experimental. See the [adapter guide](adapters/README.md) for build and installation steps.

| Target | Integration | Coverage |
| --- | --- | --- |
| [Unity](adapters/unity) | UPM package and desktop signing hook | Build checks, debugger, protected values, drift |
| [Godot 4.5](adapters/godot) | Rust GDExtension and GDScript autoload | Build checks, debugger, protected integer resource |
| [Pygame and pygame-ce](adapters/README.md#pygame) | Python module using ctypes and `Clock.tick()` | Build checks, debugger, protected values, drift |
| [TurboWarp and PenguinMod](adapters/turbowarp) | JavaScript module and reporter block | Signed assets supplied by the packager |
| [GameMaker](adapters/gamemaker) | Windows DLL and GML functions | Build checks and debugger |
| [Unreal Engine](adapters/unreal) | Win64 game instance subsystem | Blueprint nodes for build checks and debugger |
| [C and C++](adapters/c) | Shared library and [header](core/include/hiss.h) | Full native API |

## What belongs on the server

A player controls the client and can patch any check. Validate movement, inventory, scores and rewards against authoritative game state. Treat a flag as a reason to investigate. A single flag is poor evidence for a ban.

The [local demo](server/README.md) checks signed heartbeats, sequence numbers and elapsed game time against the server clock. It runs separately from the native library.

## Contributing

Start with a failing test that exercises the public interface. Keep [hiss.h](core/include/hiss.h) in sync with the Rust FFI and run the checks below. The Python suite loads the release library and produces its own Ed25519 signatures.

```sh
cargo test
cargo build --release
python -m pip install cryptography
python -m unittest discover -s core/tests/e2e -v
node --test server/test.mjs adapters/tests/web.mjs
```

See [AGENTS.md](AGENTS.md) for project conventions and [LICENSE](LICENSE) for the repository license.
