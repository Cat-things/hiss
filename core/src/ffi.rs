//! C ABI used by every engine adapter. Keep `core/include/hiss.h` in sync.
//!
//! Conventions:
//! - Functions return `HISS_OK` (0) or a negative `HISS_ERR_*` code;
//!   `hiss_verify_build` returns non-negative report flags on success.
//! - After an error, `hiss_last_error()` gives a message for the calling
//!   thread, valid until the next Hiss call on that thread.
//! - Handles are opaque pointers freed with their matching `*_free`.
//! - Strings are NUL-terminated UTF-8. Panics never cross the boundary.

use std::cell::RefCell;
use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use crate::debugger::{self, DebuggerStatus};
use crate::error::Error;
use crate::keys::verifying_key_from_hex;
use crate::manifest::verify_build;
use crate::protect::ProtectedI64;
use crate::timing::{DriftConfig, DriftDetector, DriftStatus};

pub const HISS_OK: i32 = 0;
pub const HISS_ERR_INVALID_ARG: i32 = -1;
pub const HISS_ERR_IO: i32 = -2;
pub const HISS_ERR_FORMAT: i32 = -3;
pub const HISS_ERR_KEY: i32 = -4;
pub const HISS_ERR_SIGNATURE: i32 = -5;
pub const HISS_ERR_TAMPERED: i32 = -6;
pub const HISS_ERR_PANIC: i32 = -99;

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::default());
}

fn set_last_error(msg: &str) {
    let c = CString::new(msg.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR.with(|e| *e.borrow_mut() = c);
}

fn error_code(e: &Error) -> i32 {
    set_last_error(&e.to_string());
    match e {
        Error::Io(_) => HISS_ERR_IO,
        Error::Format(_) => HISS_ERR_FORMAT,
        Error::Key(_) => HISS_ERR_KEY,
        Error::Signature => HISS_ERR_SIGNATURE,
        Error::Tampered => HISS_ERR_TAMPERED,
        Error::InvalidArgument(_) => HISS_ERR_INVALID_ARG,
    }
}

/// Runs `f`, turning panics into `HISS_ERR_PANIC`.
fn guard(f: impl FnOnce() -> i32) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| {
        set_last_error("internal panic");
        HISS_ERR_PANIC
    })
}

/// # Safety
/// `p` must be null or a valid NUL-terminated string.
unsafe fn str_arg<'a>(p: *const c_char, name: &str) -> Result<&'a str, i32> {
    if p.is_null() {
        set_last_error(&format!("{name} is null"));
        return Err(HISS_ERR_INVALID_ARG);
    }
    CStr::from_ptr(p).to_str().map_err(|_| {
        set_last_error(&format!("{name} is not valid UTF-8"));
        HISS_ERR_INVALID_ARG
    })
}

macro_rules! try_arg {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(code) => return code,
        }
    };
}

/// Library version as a static string.
#[no_mangle]
pub extern "C" fn hiss_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

/// Last error message for the calling thread (empty if none). Never null.
#[no_mangle]
pub extern "C" fn hiss_last_error() -> *const c_char {
    LAST_ERROR.with(|e| e.borrow().as_ptr())
}

// ---- Build integrity -------------------------------------------------------

/// Verifies the manifest signature, then the files under `build_root`.
/// Returns `0` if intact, a positive `HISS_VERIFY_*` bitmask if files were
/// modified/missing/added, or a negative error code.
///
/// # Safety
/// All arguments must be valid NUL-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn hiss_verify_build(
    build_root: *const c_char,
    manifest_path: *const c_char,
    public_key_hex: *const c_char,
) -> i32 {
    guard(|| {
        let root = try_arg!(str_arg(build_root, "build_root"));
        let manifest = try_arg!(str_arg(manifest_path, "manifest_path"));
        let key_hex = try_arg!(str_arg(public_key_hex, "public_key_hex"));
        let result = verifying_key_from_hex(key_hex)
            .and_then(|key| verify_build(Path::new(root), Path::new(manifest), &key));
        match result {
            Ok(report) => report.flags(),
            Err(e) => error_code(&e),
        }
    })
}

// ---- Debugger --------------------------------------------------------------

/// `1` if a debugger is detected, `0` if not, `-1` if unsupported here.
#[no_mangle]
pub extern "C" fn hiss_debugger_present() -> i32 {
    guard(|| match debugger::check() {
        DebuggerStatus::Detected => 1,
        DebuggerStatus::NotDetected => 0,
        DebuggerStatus::Unsupported => -1,
    })
}

// ---- Speedhack detection ---------------------------------------------------

pub const HISS_DRIFT_WARMUP: i32 = 0;
pub const HISS_DRIFT_OK: i32 = 1;
pub const HISS_DRIFT_GAME_CLOCK_FAST: i32 = 2;
pub const HISS_DRIFT_SYSTEM_CLOCK_FAST: i32 = 3;
pub const HISS_DRIFT_INVALID_DELTA: i32 = 4;

/// Opaque drift detector handle.
pub struct HissDrift(DriftDetector);

/// Creates a drift detector. Pass `max_ratio <= 0` for the default (1.10).
#[no_mangle]
pub extern "C" fn hiss_drift_new(max_ratio: f64) -> *mut HissDrift {
    let mut cfg = DriftConfig::default();
    if max_ratio > 0.0 && max_ratio.is_finite() {
        cfg.max_ratio = max_ratio;
    }
    Box::into_raw(Box::new(HissDrift(DriftDetector::new(cfg))))
}

/// Feeds one frame's unscaled delta (seconds). Returns a `HISS_DRIFT_*`
/// status. If `out_ratio` is non-null it receives the offending ratio.
///
/// # Safety
/// `drift` must come from `hiss_drift_new`; `out_ratio` may be null.
#[no_mangle]
pub unsafe extern "C" fn hiss_drift_tick(
    drift: *mut HissDrift,
    delta_secs: f64,
    out_ratio: *mut f64,
) -> i32 {
    guard(|| {
        let Some(d) = drift.as_mut() else {
            set_last_error("drift is null");
            return HISS_ERR_INVALID_ARG;
        };
        let (code, ratio) = match d.0.tick(delta_secs) {
            DriftStatus::Warmup => (HISS_DRIFT_WARMUP, 0.0),
            DriftStatus::Ok => (HISS_DRIFT_OK, 0.0),
            DriftStatus::GameClockFast { ratio } => (HISS_DRIFT_GAME_CLOCK_FAST, ratio),
            DriftStatus::SystemClockFast { ratio } => (HISS_DRIFT_SYSTEM_CLOCK_FAST, ratio),
            DriftStatus::InvalidDelta => (HISS_DRIFT_INVALID_DELTA, 0.0),
        };
        if let Some(r) = out_ratio.as_mut() {
            *r = ratio;
        }
        code
    })
}

/// Frees a drift detector. Null is ignored.
///
/// # Safety
/// `drift` must be null or come from `hiss_drift_new`, freed at most once.
#[no_mangle]
pub unsafe extern "C" fn hiss_drift_free(drift: *mut HissDrift) {
    if !drift.is_null() {
        drop(Box::from_raw(drift));
    }
}

// ---- Protected values ------------------------------------------------------

/// Opaque protected integer handle. Floats can be stored by bit pattern.
pub struct HissProtected(ProtectedI64);

#[no_mangle]
pub extern "C" fn hiss_protected_new(value: i64) -> *mut HissProtected {
    Box::into_raw(Box::new(HissProtected(ProtectedI64::new(value))))
}

/// # Safety
/// `p` must come from `hiss_protected_new`.
#[no_mangle]
pub unsafe extern "C" fn hiss_protected_set(p: *mut HissProtected, value: i64) -> i32 {
    guard(|| match p.as_mut() {
        Some(p) => {
            p.0.set(value);
            HISS_OK
        }
        None => {
            set_last_error("protected value is null");
            HISS_ERR_INVALID_ARG
        }
    })
}

/// Reads the value into `out`. Returns `HISS_ERR_TAMPERED` if it was edited
/// from outside, in which case `out` is left untouched.
///
/// # Safety
/// `p` must come from `hiss_protected_new`; `out` must be writable.
#[no_mangle]
pub unsafe extern "C" fn hiss_protected_get(p: *const HissProtected, out: *mut i64) -> i32 {
    guard(|| {
        let (Some(p), Some(out)) = (p.as_ref(), out.as_mut()) else {
            set_last_error("null argument");
            return HISS_ERR_INVALID_ARG;
        };
        match p.0.get() {
            Ok(v) => {
                *out = v;
                HISS_OK
            }
            Err(e) => error_code(&e),
        }
    })
}

/// Frees a protected value. Null is ignored.
///
/// # Safety
/// `p` must be null or come from `hiss_protected_new`, freed at most once.
#[no_mangle]
pub unsafe extern "C" fn hiss_protected_free(p: *mut HissProtected) {
    if !p.is_null() {
        drop(Box::from_raw(p));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_nul_terminated() {
        let v = unsafe { CStr::from_ptr(hiss_version()) };
        assert_eq!(v.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn null_args_are_rejected() {
        let code = unsafe { hiss_verify_build(std::ptr::null(), std::ptr::null(), std::ptr::null()) };
        assert_eq!(code, HISS_ERR_INVALID_ARG);
        let msg = unsafe { CStr::from_ptr(hiss_last_error()) };
        assert!(msg.to_str().unwrap().contains("build_root"));
    }

    #[test]
    fn protected_round_trip() {
        unsafe {
            let p = hiss_protected_new(42);
            let mut out = 0;
            assert_eq!(hiss_protected_get(p, &mut out), HISS_OK);
            assert_eq!(out, 42);
            assert_eq!(hiss_protected_set(p, -7), HISS_OK);
            assert_eq!(hiss_protected_get(p, &mut out), HISS_OK);
            assert_eq!(out, -7);
            hiss_protected_free(p);
        }
    }

    #[test]
    fn drift_handle_works() {
        unsafe {
            let d = hiss_drift_new(0.0);
            let mut ratio = -1.0;
            assert_eq!(hiss_drift_tick(d, 0.016, &mut ratio), HISS_DRIFT_WARMUP);
            assert_eq!(hiss_drift_tick(d, -1.0, std::ptr::null_mut()), HISS_DRIFT_INVALID_DELTA);
            hiss_drift_free(d);
        }
    }
}
