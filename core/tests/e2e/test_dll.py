"""End-to-end tests of the built hiss_core library through its C ABI.

Loads the real shared library with ctypes, the same way engine adapters
(C# P/Invoke, GDExtension, GameMaker extensions) will, and signs manifests
with an independent Ed25519 implementation (Python `cryptography`), so the
manifest format is checked against a second implementation.

    cargo build --release
    python -m unittest discover -s core/tests/e2e -v

Set HISS_CORE_LIB to test a different build of the library.
"""

import ctypes
import hashlib
import json
import os
import re
import sys
import tempfile
import time
import unittest
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

REPO = Path(__file__).resolve().parents[3]
CORE = REPO / "core"
LIB_NAME = {"win32": "hiss_core.dll", "darwin": "libhiss_core.dylib"}.get(
    sys.platform, "libhiss_core.so"
)
LIB_PATH = Path(os.environ.get("HISS_CORE_LIB", REPO / "target" / "release" / LIB_NAME))
MANIFEST = "hiss-manifest.json"


def header_constants():
    text = (CORE / "include" / "hiss.h").read_text()
    return {k: int(v) for k, v in re.findall(r"#define\s+(HISS_\w+)\s+(-?\d+)", text)}


def header_functions():
    text = (CORE / "include" / "hiss.h").read_text()
    return re.findall(r"\b(hiss_\w+)\s*\(", text)


H = header_constants()


def load_lib():
    lib = ctypes.CDLL(str(LIB_PATH))
    c_char_p, c_int32, c_int64, c_double, c_void_p = (
        ctypes.c_char_p, ctypes.c_int32, ctypes.c_int64, ctypes.c_double, ctypes.c_void_p,
    )
    sigs = {
        "hiss_version": ([], c_char_p),
        "hiss_last_error": ([], c_char_p),
        "hiss_verify_build": ([c_char_p, c_char_p, c_char_p], c_int32),
        "hiss_debugger_present": ([], c_int32),
        "hiss_drift_new": ([c_double], c_void_p),
        "hiss_drift_tick": ([c_void_p, c_double, ctypes.POINTER(c_double)], c_int32),
        "hiss_drift_free": ([c_void_p], None),
        "hiss_protected_new": ([c_int64], c_void_p),
        "hiss_protected_set": ([c_void_p, c_int64], c_int32),
        "hiss_protected_get": ([c_void_p, ctypes.POINTER(c_int64)], c_int32),
        "hiss_protected_free": ([c_void_p], None),
    }
    for name, (args, res) in sigs.items():
        fn = getattr(lib, name)
        fn.argtypes, fn.restype = args, res
    return lib


def sign_build(root: Path, key: Ed25519PrivateKey):
    """Independent implementation of `hiss sign`."""
    files = []
    for path in sorted(p for p in root.rglob("*") if p.is_file()):
        rel = path.relative_to(root).as_posix()
        if rel == MANIFEST:
            continue
        data = path.read_bytes()
        files.append({"path": rel, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()})
    files.sort(key=lambda f: f["path"].encode())
    body = {"version": 1, "files": files}
    signing_bytes = json.dumps(body, separators=(",", ":"), ensure_ascii=False).encode()
    manifest = dict(body, signature=key.sign(signing_bytes).hex())
    (root / MANIFEST).write_text(json.dumps(manifest, indent=2))


def pubkey_hex(key: Ed25519PrivateKey) -> bytes:
    return key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw).hex().encode()


class HissDllTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not LIB_PATH.exists():
            raise unittest.SkipTest(f"{LIB_PATH} not found; run `cargo build --release`")
        cls.lib = load_lib()

    def last_error(self) -> str:
        return self.lib.hiss_last_error().decode()

    # ---- ABI / header ------------------------------------------------------

    def test_every_header_function_is_exported(self):
        names = header_functions()
        self.assertGreaterEqual(len(names), 11)
        for name in names:
            self.assertTrue(hasattr(self.lib, name), f"{name} missing from {LIB_PATH.name}")

    def test_header_constants_match_rust(self):
        rust = (CORE / "src" / "ffi.rs").read_text()
        rust_consts = {k: int(v) for k, v in re.findall(r"pub const (HISS_\w+): i32 = (-?\d+);", rust)}
        self.assertTrue(rust_consts)
        for name, value in rust_consts.items():
            self.assertEqual(H.get(name), value, f"{name} differs between ffi.rs and hiss.h")

    def test_version(self):
        cargo = (REPO / "Cargo.toml").read_text()
        expected = re.search(r'^version = "([^"]+)"', cargo, re.M).group(1)
        self.assertEqual(self.lib.hiss_version().decode(), expected)

    # ---- Build integrity ---------------------------------------------------

    def make_build(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        (root / "Game_Data" / "Managed").mkdir(parents=True)
        (root / "Game.exe").write_bytes(b"MZ" + os.urandom(4096))
        (root / "Game_Data" / "Managed" / "Assembly-CSharp.dll").write_bytes(os.urandom(2048))
        (root / "Game_Data" / "level0").write_bytes(os.urandom(100_000))
        (root / "Game_Data" / "über ünïcode.txt").write_text("hi")
        key = Ed25519PrivateKey.generate()
        sign_build(root, key)
        return root, key

    def verify(self, root: Path, key_hex: bytes) -> int:
        return self.lib.hiss_verify_build(
            str(root).encode(), str(root / MANIFEST).encode(), key_hex
        )

    def test_intact_build_passes(self):
        root, key = self.make_build()
        self.assertEqual(self.verify(root, pubkey_hex(key)), H["HISS_OK"])

    def test_patched_assembly_is_reported(self):
        root, key = self.make_build()
        dll = root / "Game_Data" / "Managed" / "Assembly-CSharp.dll"
        data = bytearray(dll.read_bytes())
        data[100] ^= 0xFF  # same size, different content
        dll.write_bytes(bytes(data))
        self.assertEqual(self.verify(root, pubkey_hex(key)), H["HISS_VERIFY_MODIFIED"])

    def test_deleted_file_is_reported(self):
        root, key = self.make_build()
        (root / "Game_Data" / "level0").unlink()
        self.assertEqual(self.verify(root, pubkey_hex(key)), H["HISS_VERIFY_MISSING"])

    def test_proxy_dll_mod_loader_is_reported(self):
        root, key = self.make_build()
        (root / "winhttp.dll").write_bytes(b"doorstop")
        (root / "BepInEx" / "plugins").mkdir(parents=True)
        (root / "BepInEx" / "plugins" / "cheat.dll").write_bytes(b"x")
        self.assertEqual(self.verify(root, pubkey_hex(key)), H["HISS_VERIFY_EXTRA"])

    def test_all_flags_combine(self):
        root, key = self.make_build()
        (root / "Game.exe").write_bytes(b"patched")
        (root / "Game_Data" / "level0").unlink()
        (root / "version.dll").write_bytes(b"proxy")
        expected = H["HISS_VERIFY_MODIFIED"] | H["HISS_VERIFY_MISSING"] | H["HISS_VERIFY_EXTRA"]
        self.assertEqual(self.verify(root, pubkey_hex(key)), expected)

    def test_manifest_rewritten_by_cheater_fails_signature(self):
        root, key = self.make_build()
        (root / "Game.exe").write_bytes(b"patched")
        sign_build(root, Ed25519PrivateKey.generate())  # re-signed with the cheater's key
        self.assertEqual(self.verify(root, pubkey_hex(key)), H["HISS_ERR_SIGNATURE"])
        self.assertIn("signature", self.last_error())

    def test_hand_edited_manifest_fails_signature(self):
        root, key = self.make_build()
        manifest = json.loads((root / MANIFEST).read_text())
        manifest["files"][0]["sha256"] = "0" * 64
        (root / MANIFEST).write_text(json.dumps(manifest))
        self.assertEqual(self.verify(root, pubkey_hex(key)), H["HISS_ERR_SIGNATURE"])

    def test_missing_manifest_is_io_error(self):
        root, key = self.make_build()
        (root / MANIFEST).unlink()
        self.assertEqual(self.verify(root, pubkey_hex(key)), H["HISS_ERR_IO"])
        self.assertTrue(self.last_error())

    def test_bad_inputs(self):
        root, key = self.make_build()
        self.assertEqual(self.verify(root, b"not-hex"), H["HISS_ERR_KEY"])
        self.assertEqual(
            self.lib.hiss_verify_build(None, None, None), H["HISS_ERR_INVALID_ARG"]
        )
        self.assertIn("build_root", self.last_error())

    # ---- Protected values --------------------------------------------------

    def test_protected_value_round_trip(self):
        p = self.lib.hiss_protected_new(1337)
        self.addCleanup(self.lib.hiss_protected_free, p)
        out = ctypes.c_int64()
        self.assertEqual(self.lib.hiss_protected_get(p, ctypes.byref(out)), H["HISS_OK"])
        self.assertEqual(out.value, 1337)
        self.assertEqual(self.lib.hiss_protected_set(p, -5), H["HISS_OK"])
        self.lib.hiss_protected_get(p, ctypes.byref(out))
        self.assertEqual(out.value, -5)

    def test_memory_edit_through_handle_is_detected(self):
        p = self.lib.hiss_protected_new(100)
        self.addCleanup(self.lib.hiss_protected_free, p)
        raw = (ctypes.c_ubyte * 24).from_address(p)
        self.assertNotIn((100).to_bytes(8, "little"), bytes(raw))
        raw[0] ^= 0x01  # what a memory editor does
        out = ctypes.c_int64(7)
        self.assertEqual(self.lib.hiss_protected_get(p, ctypes.byref(out)), H["HISS_ERR_TAMPERED"])
        self.assertEqual(out.value, 7, "out must be untouched on tamper")

    # ---- Speedhack ---------------------------------------------------------

    def run_drift(self, speed: float, seconds: float):
        d = self.lib.hiss_drift_new(0.0)
        self.addCleanup(self.lib.hiss_drift_free, d)
        ratio = ctypes.c_double()
        status, last = H["HISS_DRIFT_WARMUP"], time.perf_counter()
        end = last + seconds
        while time.perf_counter() < end:
            time.sleep(0.016)
            now = time.perf_counter()
            status = self.lib.hiss_drift_tick(d, (now - last) * speed, ctypes.byref(ratio))
            last = now
        return status, ratio.value

    def test_honest_frames_pass_and_2x_speedhack_is_caught(self):
        status, _ = self.run_drift(1.0, 3.5)
        self.assertEqual(status, H["HISS_DRIFT_OK"])
        status, ratio = self.run_drift(2.0, 3.5)
        self.assertEqual(status, H["HISS_DRIFT_GAME_CLOCK_FAST"])
        self.assertAlmostEqual(ratio, 2.0, delta=0.15)

    def test_drift_invalid_delta(self):
        d = self.lib.hiss_drift_new(0.0)
        self.addCleanup(self.lib.hiss_drift_free, d)
        self.assertEqual(self.lib.hiss_drift_tick(d, -1.0, None), H["HISS_DRIFT_INVALID_DELTA"])
        self.assertEqual(self.lib.hiss_drift_tick(None, 0.1, None), H["HISS_ERR_INVALID_ARG"])

    # ---- Debugger ----------------------------------------------------------

    def test_no_debugger_reported_in_plain_run(self):
        self.assertEqual(self.lib.hiss_debugger_present(), 0)


if __name__ == "__main__":
    unittest.main()
