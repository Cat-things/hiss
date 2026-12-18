# Build and test Hiss

Use a fresh checkout with stable Rust, a native linker and Python. The top-level workspace builds the core and signing CLI. Godot has a separate Cargo workspace.

```sh
git clone https://github.com/Cat-things/hiss.git
cd hiss
cargo test --locked
cargo build --release --locked
python -m pip install cryptography
python -m unittest discover -s core/tests/e2e -v
```

The Rust tests exercise core behavior and the CLI. On Windows they also launch a child under a real debugger. The Python suite loads the release library and produces independent Ed25519 signatures. Rebuild the release library after editing Rust.

## Adapter checks

Run these from the repository root after the release build. Pick the rows for your changes.

| Target | Command or guide |
| --- | --- |
| Python | Install pygame or pygame-ce and run `python -m unittest discover -s adapters/pygame -v` |
| Installed package | In a virtual environment run `python -m pip install .`, then `python -I adapters/tests/installed.py` |
| Node 24.12+ | `node --test server/test.mjs adapters/tests/web.mjs` |
| C# | `dotnet build adapters/tests`, copy the core library into `adapters/tests/bin/Debug/net9.0/`, then run `dotnet adapters/tests/bin/Debug/net9.0/Smoke.dll` |
| Godot | [Build the extension and run the headless scene test](Godot.md) |
| GameMaker | [Build the DLL and test the bridge](GameMaker.md) |
| C | [Compile the example for your platform](Native-API.md) |

A wrapper test does not exercise the engine's full export process. Run the [release checks](Release.md) against an exported game as well.

## Making changes

Reproduce the behavior with a failing public-interface test first. Keep `core/include/hiss.h` and `core/src/ffi.rs` synchronized. Guard FFI entry points, check pointers and expose errors through the existing API. Keep checks in user space and collect only the data they need.

## Python distributions

Run these commands in a development environment with Rust installed.

```sh
python -m pip install build twine
python -m build
python -m twine check --strict dist/*
```

Inspect the wheel for the Python package and matching native library. Test installation in a separate clean environment. The [distribution workflow](https://github.com/Cat-things/hiss/actions/workflows/pypi.yml) also builds platform wheels. Leave publishing unchecked for a dry run. The [CI workflow](https://github.com/Cat-things/hiss/actions/workflows/ci.yml) runs separately.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
