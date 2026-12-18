# GameMaker on Windows x64

The [bridge](https://github.com/Cat-things/hiss/tree/main/adapters/gamemaker) converts native results into the real numbers GML expects. The bridge and core are separate DLLs.

## Build and test

Use an x64 Visual Studio developer shell with the C++ build tools, Rust and Python available. From the repository root run these commands.

```bat
cargo build --release --locked
cl /Icore/include /LD adapters/gamemaker/bridge.c target/release/hiss_core.dll.lib /Fetarget/release/hiss_gm.dll
python adapters/tests/native.py
```

The test calls the bridge directly. A successful run exits without an assertion error. The import library `hiss_core.dll.lib` is used at link time.

## Add it to the game

1. Place `hiss_gm.dll` and `hiss_core.dll` from `target/release` beside the exported executable.
2. Add `adapters/gamemaker/hiss.gml` as a script asset. Its functions cache their external declarations.
3. [Sign](Signing.md) a static asset directory. Pass an absolute path without a trailing separator and a trusted 64-character public key to the function below.

```gml
function check_assets(_root, _key) {
    var _result = hiss_verify(_root, _root + "/hiss-manifest.json", _key);
    if (_result < 0) {
        show_debug_message("Could not verify the manifest");
        return false;
    }
    return _result == 0;
}
```

Call this from a startup controller before loading the assets. In an exported test build, verify a clean directory, then add a file to a copy. Expect true and then false. Log the numeric result for [diagnostics](Checks.md).

Use `hiss_debugger()` separately. A value of -1 means unavailable. If Windows cannot load the bridge, check both DLLs and the runner architecture before investigating the manifest.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
