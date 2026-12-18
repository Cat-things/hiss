//! Runs this test binary again as a child process, once normally and once
//! under a real debugger (Windows debug API), and checks what the child's
//! `debugger::check()` reports.
#![cfg(windows)]

use std::os::windows::ffi::OsStrExt;
use std::process::Command;

use hiss_core::debugger::{check, DebuggerStatus};

const CHILD_ENV: &str = "HISS_DEBUGGER_PROBE_CHILD";

/// Exit codes the child uses to report its result.
const EXIT_NOT_DETECTED: u32 = 10;
const EXIT_DETECTED: u32 = 11;
const EXIT_UNSUPPORTED: u32 = 12;

/// Child side: only does anything when launched by the tests below.
#[test]
fn probe_child() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    let code = match check() {
        DebuggerStatus::NotDetected => EXIT_NOT_DETECTED,
        DebuggerStatus::Detected => EXIT_DETECTED,
        DebuggerStatus::Unsupported => EXIT_UNSUPPORTED,
    };
    std::process::exit(code as i32);
}

fn child_args() -> Vec<String> {
    vec!["probe_child".into(), "--exact".into(), "--test-threads=1".into()]
}

#[test]
fn not_detected_without_debugger() {
    let status = Command::new(std::env::current_exe().unwrap())
        .args(child_args())
        .env(CHILD_ENV, "1")
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(EXIT_NOT_DETECTED as i32));
}

#[test]
fn detected_under_real_debugger() {
    assert_eq!(run_under_debugger(), EXIT_DETECTED);
}

/// Starts the child with DEBUG_ONLY_THIS_PROCESS and acts as its debugger
/// until it exits. Returns the child's exit code.
fn run_under_debugger() -> u32 {
    use windows_sys::Win32::Foundation::{CloseHandle, DBG_CONTINUE, DBG_EXCEPTION_NOT_HANDLED};
    use windows_sys::Win32::System::Diagnostics::Debug::{
        ContinueDebugEvent, WaitForDebugEvent, CREATE_PROCESS_DEBUG_EVENT, DEBUG_EVENT,
        EXCEPTION_DEBUG_EVENT, EXIT_PROCESS_DEBUG_EVENT, LOAD_DLL_DEBUG_EVENT,
    };
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, CREATE_UNICODE_ENVIRONMENT, DEBUG_ONLY_THIS_PROCESS, INFINITE,
        PROCESS_INFORMATION, STARTUPINFOW,
    };

    // Environment block for the child only: parent env plus the probe flag.
    // (Setting it on the parent would trigger the parent's own probe_child.)
    let mut env_block: Vec<u16> = std::env::vars_os()
        .chain([(CHILD_ENV.into(), "1".into())])
        .flat_map(|(k, v)| {
            let mut kv = k;
            kv.push("=");
            kv.push(v);
            kv.encode_wide().chain([0]).collect::<Vec<u16>>()
        })
        .collect();
    env_block.push(0);
    let exe = std::env::current_exe().unwrap();
    let mut cmdline: Vec<u16> = format!("\"{}\" {}", exe.display(), child_args().join(" "))
        .encode_utf16()
        .chain([0])
        .collect();
    let app: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();

    // SAFETY: plain Win32 debug loop; all pointers are to valid locals.
    unsafe {
        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            app.as_ptr(),
            cmdline.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            DEBUG_ONLY_THIS_PROCESS | CREATE_UNICODE_ENVIRONMENT,
            env_block.as_ptr().cast(),
            std::ptr::null(),
            &si,
            &mut pi,
        );
        assert_ne!(ok, 0, "CreateProcessW failed: {}", std::io::Error::last_os_error());

        let mut first_breakpoint_seen = false;
        let exit_code = loop {
            let mut ev: DEBUG_EVENT = std::mem::zeroed();
            assert_ne!(WaitForDebugEvent(&mut ev, INFINITE), 0);
            let mut cont = DBG_CONTINUE;
            match ev.dwDebugEventCode {
                CREATE_PROCESS_DEBUG_EVENT => {
                    CloseHandle(ev.u.CreateProcessInfo.hFile);
                }
                LOAD_DLL_DEBUG_EVENT => {
                    CloseHandle(ev.u.LoadDll.hFile);
                }
                EXCEPTION_DEBUG_EVENT => {
                    // The loader's initial breakpoint is ours to swallow;
                    // anything else goes back to the child.
                    if first_breakpoint_seen {
                        cont = DBG_EXCEPTION_NOT_HANDLED;
                    }
                    first_breakpoint_seen = true;
                }
                EXIT_PROCESS_DEBUG_EVENT => {
                    let code = ev.u.ExitProcess.dwExitCode;
                    ContinueDebugEvent(ev.dwProcessId, ev.dwThreadId, DBG_CONTINUE);
                    break code;
                }
                _ => {}
            }
            ContinueDebugEvent(ev.dwProcessId, ev.dwThreadId, cont);
        };
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        exit_code
    }
}
