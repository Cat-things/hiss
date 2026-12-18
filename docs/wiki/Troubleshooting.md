# Troubleshooting

Start with the exact files the player received. Work on a copy so you can reproduce the problem. Keep the original manifest and trusted public key unchanged.

## The game stops during verification

| Symptom | Check | Next action |
| --- | --- | --- |
| CLI exits 2 | Read stderr. Is this a missing file, bad key or signature error? | Check the manifest path and the public key for the same release. |
| CLI exits 1 | Read each reported path. | Compare with a known clean package. Keep mutable files outside the signed tree. |
| Native result is 5 | Bits 1 and 4 are set. | Check for a modified file and an extra file. |
| Works locally, fails after export | Check the order of signing, compression, code signing and patching. | Verify the extracted package before anyone launches it. |
| Clean on first launch, extra files on second | Check logs, caches, Python bytecode and save files. | Redirect writes or narrow the signed folder to static assets. |
| Hash mismatch on the web | Compare the response bytes with the original file. | Check URL paths, fallback HTML and JSON reformatting. |

Use the [signing lab](Signing.md) to reproduce a known good signature. A wrong public key and a changed manifest can both fail signature verification.

## The adapter cannot load

- **Python** · Run `python -m pip show hiss-anticheat` and `python -c "import hiss_pygame as h; print(h.__file__)"` from the same environment as the game. Check for a local file shadowing the package. Pass the library directory if overriding the bundled copy.
- **Unity or Godot .NET** · Check the target CPU and plugin import settings. A library for the player can be incompatible with the editor.
- **Godot** · If `HissValue` is unknown, check the extension descriptor, version and `res://bin/` filenames. Import the project before running headless tests.
- **GameMaker or Unreal** · Confirm both the native dependencies and the exported binary are Win64. The import library alone cannot run the game.

## Unexpected runtime flags

If timing never leaves warmup, check that you reuse the detector. For repeated fast-clock flags, log one input delta and compare it with the [units table](Home.md). For debugger flags, compare a standalone build with a debugging session. For protected value failures, inspect lifetime and thread ownership before attributing a cause.

## Reporting an issue

Include Hiss version, OS, CPU architecture, engine version, packaging mode, expected result, actual code and a short reproduction. Use a throwaway fixture. Remove private keys, session credentials, player data and machine-specific paths from logs before [opening an issue](https://github.com/Cat-things/hiss/issues).

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
