# Native API for C and C++

From the repository root with stable Rust and the target's native linker installed, run `cargo build --release --locked`. The workspace builds both the CLI and the core. Include [hiss.h](https://github.com/Cat-things/hiss/blob/main/core/include/hiss.h) from the same revision as the library.

| Host | Runtime in `target/release` | Link input |
| --- | --- | --- |
| Windows MSVC | `hiss_core.dll` | `hiss_core.dll.lib` |
| Linux | `libhiss_core.so` | `-lhiss_core` |
| macOS | `libhiss_core.dylib` | `-lhiss_core` |

Match the architecture of the game process. Include the runtime in the packaged game. The Windows import library is only needed during linking.

## Run the example

The [C sample](https://github.com/Cat-things/hiss/blob/main/adapters/c/example.c) prints the version, creates a protected value, reads it back and frees it. Expect exit code zero.

**Windows x64 developer shell**

```bat
cl /Icore/include adapters/c/example.c target/release/hiss_core.dll.lib /Fotarget/example.obj /Fetarget/release/example.exe
target\release\example.exe
```

**Linux**

```sh
cc -Icore/include adapters/c/example.c -Ltarget/release -lhiss_core -o target/example
LD_LIBRARY_PATH=target/release ./target/example
```

**macOS**

```sh
cc -Icore/include adapters/c/example.c -Ltarget/release -lhiss_core -o target/example
DYLD_LIBRARY_PATH=target/release ./target/example
```

## Verify a folder

```c
#include "hiss.h"
#include <stdio.h>

int check_files(const char *root, const char *manifest, const char *key) {
    int32_t result = hiss_verify_build(root, manifest, key);
    if (result < 0) {
        fprintf(stderr, "%s\n", hiss_last_error());
        return result;
    }
    if (result & HISS_VERIFY_MODIFIED) puts("Modified files");
    if (result & HISS_VERIFY_MISSING) puts("Missing files");
    if (result & HISS_VERIFY_EXTRA) puts("Unexpected files");
    return result;
}
```

Pass NUL-terminated UTF-8 strings. The manifest argument is a file path. The key argument is the public key's hex text. See [Signing](Signing.md).

## Handle ownership

- Check `hiss_drift_new(0.0)` and `hiss_protected_new(initial)` for null. Give each handle a single owner and serialize access.
- Call `hiss_drift_tick(clock, seconds, &ratio)` once per frame. Pass NULL for the optional ratio if unused. Interpret the [status](Checks.md) before reading the ratio.
- Write with `hiss_protected_set(handle, value)`. Read with `hiss_protected_get(handle, &value)`. Only use the output on success. Copy a double's bits with `memcpy` to preserve the representation.
- Free each successful allocation exactly once using `hiss_drift_free` or `hiss_protected_free`. Never reuse a freed handle.

## Errors

Copy the message from `hiss_last_error()` immediately on the same thread. The library owns the string. The next call can invalidate it.

| Return | Meaning |
| --- | --- |
| -1 | Invalid argument, or unavailable for the debugger query |
| -2 | Filesystem or I/O error |
| -3 | Malformed data or unsupported format |
| -4 | Invalid key |
| -5 | Signature verification failed |
| -6 | Protected value failed its checksum |
| -99 | Internal panic caught at the FFI boundary |

Use `hiss_version()` when reporting issues. Include the error code and a sanitized description of the call.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
