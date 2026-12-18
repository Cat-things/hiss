# Unity

The [UPM package](https://github.com/Cat-things/hiss/tree/main/adapters/unity) wraps the native library with C# P/Invoke. Start with a desktop player and a dedicated output folder.

1. [Build the native library](Native-API.md) for your player architecture. Copy it into `Assets/Plugins` and enable it for the matching target. The editor also needs a library compatible with its own architecture.
2. In Package Manager, add a package from disk and select `adapters/unity/package.json`. Use the .NET Standard 2.1 API profile. If your scripts use assembly definitions, add a reference to `Hiss`.
3. Create `HissProbe.cs`, attach it to a GameObject and enter Play mode.

```cs
using UnityEngine;

public sealed class HissProbe : MonoBehaviour
{
    private Hiss.Drift clock;
    private Hiss.ProtectedInt frames;

    void OnEnable()
    {
        clock = new Hiss.Drift();
        frames = new Hiss.ProtectedInt(0);
        Debug.Log($"Debugger status {Hiss.Checks.Debugger()}");
    }

    void Update()
    {
        frames.Value++;
        int status = clock.Tick(Time.unscaledDeltaTime);
        if (frames.Value % 120 == 0)
            Debug.Log($"Hiss drift {status}");
    }

    void OnDisable()
    {
        frames?.Dispose();
        clock?.Dispose();
    }
}
```

The log should move from warmup to normal after several seconds. `ProtectedFloat` stores a single-precision value. Read failures throw `InvalidOperationException`. Dispose each handle when its owner stops using it.

## Verify a player build

Call the following from startup code with an absolute distribution folder and the trusted public key hex. Run the check before reading signed assets. Full directory verification can take time.

```cs
string manifest = System.IO.Path.Combine(root, "hiss-manifest.json");
int flags = Hiss.Checks.Verify(root, manifest, publicKey);
```

Test the packaged player with a clean folder and then a disposable extra file. Expect 0 and 4 respectively. See [return values](Checks.md).

## Optional post-build signing

Install the [CLI](Signing.md) on the build host. Set `HISS_SIGNING_KEY` to an absolute private key path before launching the editor. The hook runs for standalone builds except macOS and skips signing if the variable is empty. If a later step changes the output, leave the hook disabled and sign after that step. On macOS sign the outer distribution directory to avoid changing a sealed bundle.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
