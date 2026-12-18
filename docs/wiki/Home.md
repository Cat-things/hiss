# Hiss developer guide

Hiss checks the files and runtime state of a game from inside its process. Start with one signal you can reproduce. For example, sign a folder, edit a level, and check that your game refuses to load the changed level.

## Pick a starting point

| I want to… | Start here | What you'll see |
| --- | --- | --- |
| Try Hiss without building anything | [Python and pygame](Pygame.md) | A protected score that prints 125 |
| Check a release before loading assets | [Sign your first build](Signing.md) | A clean report followed by a deliberate mismatch |
| Call Hiss from another language | [Native API](Native-API.md) | A compiled C example and all return codes |
| Check game time against a separate clock | [Heartbeat server](Heartbeats.md) | An accepted request followed by a rejected replay |
| Diagnose a failed check | [Troubleshooting](Troubleshooting.md) | A path from symptom to a specific test |

## Choose your integration

| Game | Files | Debugger | Protected values | Clock drift |
| --- | --- | --- | --- | --- |
| [Pygame and pygame-ce](Pygame.md) | Yes | Yes | Integer, float | Milliseconds |
| [Unity](Unity.md) | Yes | Yes | Integer, float | Seconds |
| [Godot 4.5](Godot.md) | Yes | Yes | Integer resource | .NET adapter only |
| [TurboWarp and PenguinMod](Web.md) | Listed assets only | No | No | No |
| [GameMaker](GameMaker.md) | Yes | Yes | No | No |
| [Unreal Engine](Unreal.md) | Yes | Yes | No | No |
| [C and C++](Native-API.md) | Yes | Yes | 64-bit values | Seconds |

## How the pieces fit

1. **Build machine** · The CLI hashes the final files, signs their manifest and keeps the private key off the client.
2. **Game** · The adapter verifies the manifest using your embedded public key. It can also report runtime signals. The native library makes no network requests.
3. **Game backend** · Your own code decides which reports to send and validates gameplay independently. A patched client can fabricate reports.

Read [Interpreting checks](Checks.md) before acting on a flag. Use the [release checklist](Release.md) before shipping and [development guide](Development.md) when changing Hiss.

[Source code](https://github.com/Cat-things/hiss) · [Python package](https://pypi.org/project/hiss-anticheat/) · [Report a problem](https://github.com/Cat-things/hiss/issues)
