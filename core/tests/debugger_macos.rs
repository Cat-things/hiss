#![cfg(target_os = "macos")]

#[test]
fn plain_process() {
    use hiss_core::debugger::{check, DebuggerStatus};
    assert_eq!(check(), DebuggerStatus::NotDetected);
}
