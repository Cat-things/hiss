# Engine setup

Run `cargo build --release` in the repository root. Native callers use `target/release/hiss_core.dll`, `libhiss_core.so` or `libhiss_core.dylib` for their target platform. Use a matching architecture. Pass an absolute build directory and the trusted public key as hex.

Native verification returns zero for a clean build or a combination of modified (1), missing (2) and extra (4). Handle negative errors before checking bits. Debugger status is 0 for absent, 1 for detected or -1 for unavailable.

## Unity

Install [package.json](unity/package.json) as a local package. Put the native library in your project's `Assets/Plugins` folder and enable it for the matching desktop target. Use the .NET Standard 2.1 API profile.

```cs
using var score = new Hiss.ProtectedInt(100);
score.Value += 10;
int flags = Hiss.Checks.Verify(root, System.IO.Path.Combine(root, "hiss-manifest.json"), publicKey);
```

Keep a single `Hiss.Drift` per session. Call `Tick(Time.unscaledDeltaTime)` once per frame. Dispose handles when the session ends. See [the header](../core/include/hiss.h) for status codes.

To enable the desktop post-build hook, install the CLI on the build host and set `HISS_SIGNING_KEY` to an absolute private key path before launching Unity. Use a dedicated output directory. Leave the variable unset if another step modifies the build afterward. In that case run `hiss sign` once the files are final. For macOS, sign the outer distribution directory separately to avoid modifying a sealed app bundle.

## Godot 4.5

Run `cargo build --release --manifest-path adapters/godot/Cargo.toml`. Copy the resulting shared library from `adapters/godot/target/release` to `res://bin/` and [hiss.gdextension](godot/hiss.gdextension) to the project root. Add [monitor.gd](godot/monitor.gd) as an autoload named Hiss. Restart the editor after installing the extension.

```gdscript
var score = HissValue.new()
score.set_value(100)
var value = score.get_value() # null on checksum failure
var status = Hiss.debugger_status()
```

Use a real filesystem path with `Hiss.verify_build(root, key)`. The verifier cannot enumerate virtual paths inside a PCK. To test the sample project, place the library in `adapters/godot/bin`, import the project and run `godot --headless --path adapters/godot --script test.gd`.

For Godot .NET you can instead copy [HissMonitor.cs](godot/HissMonitor.cs) and [Hiss.cs](unity/Runtime/Hiss.cs) into the project, deploy the native core next to the executable and autoload the monitor.

## Pygame

With Python 3.10+, install [Hiss from PyPI](https://pypi.org/project/hiss-anticheat/) alongside pygame or pygame-ce.

```sh
python -m pip install hiss-anticheat
```

Wheels bundle the native library. To build from a checkout, install Rust and run `python -m pip install .` from the repository root.

The distribution name is `hiss-anticheat`. Import it as `hiss_pygame`. The default `Hiss()` loads the bundled library. Pass a directory to override its location.

```python
import pygame
from hiss_pygame import Hiss, Drift

pygame.display.init()
screen = pygame.display.set_mode((640, 360))
clock = pygame.time.Clock()
with Hiss() as game:
    score = game.protect(0)
    while True:
        status = game.tick(clock.tick(60))
        if status not in (Drift.WARMUP, Drift.OK):
            print(status.name)
        if any(event.type == pygame.QUIT for event in pygame.event.get()):
            break
        score.value += 1
        pygame.display.set_caption(f"Frames: {score.value}")
        pygame.display.flip()
pygame.quit()
```

Pass the raw milliseconds from your existing clock once per frame. Create protected integers or floats once and update their `.value` on the game thread. The context releases all handles on exit.

Use `game.verify("assets", public_key_hex)` on a signed asset folder before loading it. It returns a `Build` bitmask and raises `HissError` on verification errors, including invalid signatures. `game.debugger_present()` returns a boolean or `None` if unsupported.

After building the release binaries, run `python -m unittest discover -s adapters/pygame -v` with either pygame distribution installed.

## TurboWarp and PenguinMod

Sign the folder containing the unpacked project and assets. Run the module in a trusted bootstrap with Web Crypto Ed25519 support before loading those assets. Provide the Scratch extension API explicitly.

```js
import {verifyAssets, register} from './hiss.mjs'
const changed = await verifyAssets(manifest, publicKey, async path => {
  const url = path.split('/').map(encodeURIComponent).join('/')
  const response = await fetch('./assets/' + url)
  return response.ok ? response.arrayBuffer() : null
})
register(Scratch, changed)
```

Stop loading on a rejected promise. The block reports the result at registration time. Only listed assets are checked. Embedded single-file exports need a custom reader for the original bytes. See [the Node test](tests/web.mjs).

## GameMaker (Windows x64)

In an x64 Visual Studio developer shell, run from the repo root.

```bat
cl /Icore/include /LD adapters/gamemaker/bridge.c target/release/hiss_core.dll.lib /Fetarget/release/hiss_gm.dll
python adapters/tests/native.py
```

Ship both DLLs beside the executable. Add [hiss.gml](gamemaker/hiss.gml) as a script asset. Call `hiss_debugger()` or `hiss_verify(root, manifest_path, public_key_hex)`.

## Unreal Engine (Win64)

Copy [unreal](unreal) into `Plugins/Hiss`. Create `Plugins/Hiss/Native` and copy in `core/include/hiss.h`, `target/release/hiss_core.dll.lib` and `target/release/hiss_core.dll`. Regenerate project files, build the C++ project and enable Hiss. Get the Hiss game instance subsystem in Blueprint and call **Verify Build** or **Debugger Status**.

## C and C++

Include [hiss.h](../core/include/hiss.h) and link the native library. On Linux, run the [example](c/example.c) from the repository root.

```sh
cc -Icore/include adapters/c/example.c -Ltarget/release -lhiss_core -o target/example
LD_LIBRARY_PATH=target/release ./target/example
```
