# Release checklist

## Before packaging

- [ ] Choose a directory of immutable files. Decide whether you need whole-build verification or checks on selected assets.
- [ ] Decide what happens when verification cannot run. A missing library, an invalid signature and modified assets need different repair messages.
- [ ] Build each native library for the game process architecture. Check the [engine table](Home.md) for what the adapter actually exposes.
- [ ] Keep the private key in restricted build storage. Embed the matching public key in the application. Keep recovery copies of private keys under the same access controls.

## Sign the final files

1. Produce a clean staging directory and finish any steps that change signed bytes, including executable code signing.
2. Run `hiss sign <directory> <private-key-path>`. Include the generated manifest in the distribution.
3. Run `hiss verify <directory> <public-key-path>`. Require exit code 0.
4. Package, extract into a fresh location and verify again. Launch the game, save, quit and repeat verification. This catches accidental writes into the signed tree.

For sealed bundles, verify the outer directory so adding a manifest leaves the sealed contents intact. For a patch, deploy the matching manifest with the changed files. Avoid running verification halfway through an update.

## Acceptance tests

Use separate disposable copies of the clean release for each test.

| Change | Expected result |
| --- | --- |
| None | CLI exits 0 and native verification returns 0 |
| Change a listed asset | Modified bit 1 |
| Move a listed file outside the root | Missing bit 2 |
| Add a regular file | Extra bit 4 on native checks |
| Verify with another valid public key | Signature error |
| Start the game without the native library | A clear load failure and a recovery path |

See [troubleshooting](Troubleshooting.md) for unexpected results.

## Trust and recovery

A signed manifest proves that the holder of a key signed that file list. An old signed build may still pass. Have the game backend enforce allowed versions and gameplay rules independently. Keep the [heartbeat demo](Heartbeats.md) on loopback.

If a signing key is exposed, stop signing with it. Generate a replacement pair on a trusted host, distribute the replacement public key through a trusted application update, sign a clean release and retire affected builds in your backend. Replacing only a public key file next to the game cannot restore trust.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
