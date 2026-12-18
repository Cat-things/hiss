# Sign your first build

This exercise uses a disposable folder. Run the commands in the same terminal from a fresh checkout with stable Rust and a native linker installed. The Python wheel provides the runtime adapter. Install the CLI separately.

```sh
cargo install --locked --path cli
hiss --help
mkdir hiss-lab
cd hiss-lab
mkdir assets
echo 100 > assets/health.txt
hiss keygen
hiss sign assets
hiss verify assets
```

Expect `Signed 1 files` and `Build verified`. If your shell cannot find `hiss`, use the executable in Cargo's bin directory. The working directory now contains these files.

```text
hiss-lab/
  hiss.key                    private, stays on the build machine
  hiss.key.pub                trusted public key, 64 hex characters
  assets/
    health.txt
    hiss-manifest.json        ship this alongside the signed files
```

## Make the check fail

```sh
echo 999 > assets/health.txt
echo extra > assets/bonus.txt
hiss verify assets
```

Expect two lines and exit code 1.

```text
modified  health.txt
extra  bonus.txt
```

Inspect the exit code immediately with `$LASTEXITCODE` in PowerShell or `echo $?` in a POSIX shell. For the [Python check](Pygame.md), leave the files in this state.

## Command reference

| Command | Behavior |
| --- | --- |
| `hiss keygen [private.key]` | Creates a fresh Ed25519 key pair. Appends `.pub` to the chosen path. Refuses existing keys. |
| `hiss sign <build> [private.key]` | Writes or replaces the root manifest using the current files. Defaults to `hiss.key` in the working directory. |
| `hiss verify <build> [public.key.pub]` | Checks the signature first, then compares the tree. Defaults to `hiss.key.pub` in the working directory. |

Exit codes are 0 for success, 1 for differences and 2 for errors including invalid signatures. Native callers receive a [bitmask](Checks.md) instead.

## What gets signed

Version 1 records each regular file's relative path, byte length and SHA-256 digest. The core sorts paths, uses forward slashes and excludes the root manifest. It skips symbolic links. Empty directories have no entries. Ed25519 covers the serialized version and file list.

Use a dedicated staging directory. Keep keys, logs, saves and caches elsewhere. Sign only a trusted build. Re-signing a player's modified folder would approve its current contents.

For production, embed the public key in the application or another trusted configuration. Reading an arbitrary public key beside the manifest lets someone replace both. See the [release checklist](Release.md).

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
