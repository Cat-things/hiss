# Unreal Engine on Win64

The [runtime plugin](https://github.com/Cat-things/hiss/tree/main/adapters/unreal) exposes two Blueprint calls through a game instance subsystem. It requires a C++ build toolchain and a Win64 target.

## Install the plugin

Run `cargo build --release --locked` from the Hiss repository. Copy `adapters/unreal` into the game as `Plugins/Hiss`. Create a Native directory so the result looks like this.

```text
Plugins/Hiss/
  Hiss.uplugin
  Source/Hiss/
    Hiss.Build.cs
    Private/
    Public/
  Native/
    hiss.h
    hiss_core.dll.lib
    hiss_core.dll
```

Take the header from `core/include` and both binaries from `target/release`. The plugin build rules link the import library and stage the DLL in the target output directory. Regenerate project files, build the editor target, enable the plugin and restart the editor.

## Wire startup in Blueprint

1. Get the Hiss subsystem from the game instance during startup.
2. Call **Verify Build** with an absolute root directory and your embedded public key hex. The plugin appends `hiss-manifest.json` to the root.
3. Branch on the signed integer. A negative result means verification failed. Zero means the tree matched. Positive results are [file flags](Checks.md).
4. Call **Debugger Status** independently if you need that signal.

## Test packaged output

[Sign](Signing.md) the static directory after packaging. If you use PAK files, the verifier checks their bytes as files. It cannot inspect virtual assets inside a PAK. Keep writable Saved directories out of the signed tree.

Run the packaged game against a clean copy, then add a disposable file under the verified root. Expect 0 and 4. If the editor works but the packaged game fails at startup, confirm that the DLL was staged and that the path resolves on the target machine.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
