//! Debugger detection.
//!
//! These checks are trivial to patch out for anyone who knows what they are
//! doing; they exist to stop casual attach-and-poke attempts and to add a
//! signal for the server.

/// Whether a debugger appears to be attached to this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebuggerStatus {
    NotDetected,
    Detected,
    /// No check is implemented for this platform yet.
    Unsupported,
}

/// Runs the platform's debugger checks.
pub fn check() -> DebuggerStatus {
    imp::check()
}

#[cfg(windows)]
mod imp {
    use super::DebuggerStatus;
    use windows_sys::Win32::Foundation::BOOL;
    use windows_sys::Win32::System::Diagnostics::Debug::{
        CheckRemoteDebuggerPresent, IsDebuggerPresent,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    pub fn check() -> DebuggerStatus {
        // SAFETY: both calls take no pointers except `remote`, which is a
        // valid local, and the current-process pseudo handle never fails.
        unsafe {
            if IsDebuggerPresent() != 0 {
                return DebuggerStatus::Detected;
            }
            let mut remote: BOOL = 0;
            if CheckRemoteDebuggerPresent(GetCurrentProcess(), &mut remote) != 0 && remote != 0 {
                return DebuggerStatus::Detected;
            }
        }
        DebuggerStatus::NotDetected
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
mod imp {
    use super::DebuggerStatus;

    pub fn check() -> DebuggerStatus {
        let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
            return DebuggerStatus::Unsupported;
        };
        parse_tracer_pid(&status)
    }

    pub(super) fn parse_tracer_pid(status: &str) -> DebuggerStatus {
        status
            .lines()
            .find_map(|l| l.strip_prefix("TracerPid:"))
            .and_then(|v| v.trim().parse::<u32>().ok())
            .map(|pid| {
                if pid != 0 {
                    DebuggerStatus::Detected
                } else {
                    DebuggerStatus::NotDetected
                }
            })
            .unwrap_or(DebuggerStatus::Unsupported)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn parses_tracer_pid() {
            assert_eq!(
                parse_tracer_pid("Name:\tgame\nTracerPid:\t0\n"),
                DebuggerStatus::NotDetected
            );
            assert_eq!(
                parse_tracer_pid("TracerPid:\t4242\n"),
                DebuggerStatus::Detected
            );
            assert_eq!(parse_tracer_pid("Name:\tgame\n"), DebuggerStatus::Unsupported);
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::DebuggerStatus;

    extern "C" {
        fn hiss_macos_traced() -> std::ffi::c_int;
    }

    pub fn check() -> DebuggerStatus {
        // SAFETY: the helper takes no pointers and owns its process info buffer.
        match unsafe { hiss_macos_traced() } {
            0 => DebuggerStatus::NotDetected,
            1 => DebuggerStatus::Detected,
            _ => DebuggerStatus::Unsupported,
        }
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux", target_os = "android")))]
mod imp {
    use super::DebuggerStatus;

    pub fn check() -> DebuggerStatus {
        DebuggerStatus::Unsupported
    }
}
