# TurboWarp and PenguinMod

The [JavaScript module](https://github.com/Cat-things/hiss/blob/main/adapters/turbowarp/hiss.mjs) verifies listed assets with Web Crypto and registers a boolean reporter. Use it in a packaged project's bootstrap where you control the loader and have access to the Scratch extension API.

## Prepare the export

1. Put the final `project.json` and assets in a dedicated `assets/` directory. [Sign that directory](Signing.md).
2. Keep `hiss.mjs` next to the bootstrap. Embed the trusted public key in the bootstrap. Use a runtime with Web Crypto Ed25519 support.
3. Run this function before starting the project. Pass the extension API and public key hex. Serve the assets on the same origin as the page.

```js
import {verifyAssets, register} from './hiss.mjs'

export async function checkProject(Scratch, publicKey) {
  const base = new URL('./assets/', import.meta.url)
  const response = await fetch(new URL('hiss-manifest.json', base))
  if (!response.ok) throw new Error('Manifest unavailable')
  const manifest = await response.json()
  const changed = await verifyAssets(manifest, publicKey, async path => {
    const name = path.split('/').map(encodeURIComponent).join('/')
    const asset = await fetch(new URL(name, base))
    return asset.ok ? asset.arrayBuffer() : null
  })
  register(Scratch, changed)
  return changed
}
```

Continue only when the returned array is empty. A rejected promise means verification could not complete. Handle that error before loading the game. A nonempty array names files with missing or mismatched bytes.

## What the block means

The **signed assets intact?** block reports the result captured at registration time. It does not monitor subsequent changes or discover extra files. Use the same verified bytes for loading where possible. Fetching them again introduces a gap between checking and use.

Single-file HTML exports need a reader that returns the original asset bytes. Re-serializing JSON can change its hash even when its meaning stays the same.

For a local test, build the CLI and run `node adapters/tests/web.mjs` with Node 24.12+. The test signs a temporary project, changes an asset and checks that a modified manifest is rejected.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
