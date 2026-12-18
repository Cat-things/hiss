"""Hiss bindings for pygame and pygame-ce. Use one context per game session."""
import ctypes as c
import struct
import sys
from contextlib import ExitStack
from enum import IntEnum, IntFlag
from pathlib import Path


class Build(IntFlag):
    CLEAN = 0
    MODIFIED = 1
    MISSING = 2
    EXTRA = 4


class Drift(IntEnum):
    WARMUP = 0
    OK = 1
    GAME_CLOCK_FAST = 2
    SYSTEM_CLOCK_FAST = 3
    INVALID_DELTA = 4


class HissError(RuntimeError):
    pass


def _load(directory):
    name = {"win32": "hiss_core.dll", "darwin": "libhiss_core.dylib"}.get(
        sys.platform, "libhiss_core.so"
    )
    lib = c.CDLL(str(Path(directory).resolve() / name))
    ptr, text, status = c.c_void_p, c.c_char_p, c.c_int32

    def bind(function, result, *args):
        function.restype = result
        function.argtypes = args

    bind(lib.hiss_last_error, text)
    bind(lib.hiss_debugger_present, status)
    bind(lib.hiss_verify_build, status, text, text, text)
    bind(lib.hiss_drift_new, ptr, c.c_double)
    bind(lib.hiss_drift_tick, status, ptr, c.c_double, c.POINTER(c.c_double))
    bind(lib.hiss_drift_free, None, ptr)
    bind(lib.hiss_protected_new, ptr, c.c_int64)
    bind(lib.hiss_protected_set, status, ptr, c.c_int64)
    bind(lib.hiss_protected_get, status, ptr, c.POINTER(c.c_int64))
    bind(lib.hiss_protected_free, None, ptr)
    return lib


class Hiss:
    """Use on the game thread. Native handles live until the context exits."""

    def __init__(self, directory=Path(__file__).parent, max_ratio=0.0):
        self._lib = _load(directory)
        self._resources = ExitStack()
        self._clock = self._allocate(self._lib.hiss_drift_new(max_ratio),
                                     self._lib.hiss_drift_free)

    def _allocate(self, handle, free):
        if not handle:
            self._check(-1)
        self._resources.callback(free, handle)
        return handle

    def _check(self, status):
        if status < 0:
            message = self._lib.hiss_last_error() or b"Hiss operation failed"
            raise HissError(message.decode("utf-8", "replace"))
        return status

    def _ensure_open(self):
        if self._clock is None:
            raise RuntimeError("Hiss session closed")

    def __enter__(self):
        self._ensure_open()
        return self

    def __exit__(self, *exc):
        self.close()

    def close(self):
        self._clock = None
        self._resources.close()

    def debugger_present(self):
        self._ensure_open()
        status = self._lib.hiss_debugger_present()
        return None if status == -1 else bool(self._check(status))

    def verify(self, root, public_key):
        self._ensure_open()
        root = Path(root).resolve()
        if "\0" in public_key:
            raise ValueError("Invalid public key")
        result = self._lib.hiss_verify_build(
            str(root).encode(), str(root / "hiss-manifest.json").encode(),
            public_key.strip().encode()
        )
        return Build(self._check(result))

    def tick(self, milliseconds):
        """Pass the return value of pygame.time.Clock.tick once per frame."""
        self._ensure_open()
        result = self._lib.hiss_drift_tick(self._clock, milliseconds / 1000, None)
        return Drift(self._check(result))

    def protect(self, value):
        self._ensure_open()
        return _Protected(self, value)


class _Protected:
    def __init__(self, session, value):
        self._session = session
        self._float = isinstance(value, float)
        lib = session._lib
        self._handle = session._allocate(
            lib.hiss_protected_new(self._encode(value)), lib.hiss_protected_free
        )

    def _encode(self, value):
        if self._float:
            return struct.unpack("=q", struct.pack("=d", value))[0]
        if not isinstance(value, int):
            raise TypeError("Expected an integer")
        if not -(2**63) <= value < 2**63:
            raise OverflowError("Expected a signed 64-bit integer")
        return value

    @property
    def value(self):
        session = self._session
        session._ensure_open()
        out = c.c_int64()
        session._check(session._lib.hiss_protected_get(self._handle, c.byref(out)))
        if self._float:
            return struct.unpack("=d", struct.pack("=q", out.value))[0]
        return out.value

    @value.setter
    def value(self, value):
        session = self._session
        session._ensure_open()
        session._check(session._lib.hiss_protected_set(self._handle, self._encode(value)))
