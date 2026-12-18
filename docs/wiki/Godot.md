# Godot 4.5

The GDExtension links the Rust core directly. Its library has **godot** in the filename. The separate .NET option below uses the ordinary core library.

## Install the GDExtension

Run from the Hiss repository root.

```sh
cargo build --release --locked --manifest-path adapters/godot/Cargo.toml
```

Copy the matching file from `adapters/godot/target/release/` into your project's `res://bin/`.

| Target | Filename |
| --- | --- |
| Windows x86-64 | `hiss_godot.dll` |
| Linux x86-64 | `libhiss_godot.so` |
| macOS | `libhiss_godot.dylib` built for the target CPU |

Copy [hiss.gdextension and monitor.gd](https://github.com/Cat-things/hiss/tree/main/adapters/godot) to the project root. Add `monitor.gd` as an autoload named `Hiss`. Restart the editor so it discovers the extension.

## Test a resource

Attach this script to a Node and run the scene.

```gdscript
extends Node

var score = HissValue.new()

func _ready():
    score.set_value(100)
    var current = score.get_value()
    if current == null:
        push_error("Could not verify score")
        return
    print(current)
    print(Hiss.debugger_status())
```

Expect 100 and a [debugger status](Checks.md). Check for null explicitly because zero is a valid score.

## Check an export

Use `Hiss.verify_build(root, public_key_hex)` on a real directory. The autoload globalizes the path and the native verifier reads the filesystem. To verify a PCK, sign the folder containing the final PCK and pass that folder. Files inside the virtual archive cannot be enumerated individually. This adapter collapses verification errors to -1. Use the [CLI](Signing.md) for details.

To test the repository's sample project, copy the library into `adapters/godot/bin/`, import that project in the editor, close it and run this command.

```sh
godot --headless --path adapters/godot --script test.gd
```

Look for `Hiss Godot OK`.

## Godot .NET

Copy `adapters/godot/HissMonitor.cs` and `adapters/unity/Runtime/Hiss.cs` into a .NET project. Deploy the [core library](Native-API.md) beside the executable and autoload the monitor. Call `Verify(root, key)`, `DebuggerStatus()` and `Tick(unscaledSeconds)` after the node is ready. The monitor disposes its clock when it exits the tree.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
