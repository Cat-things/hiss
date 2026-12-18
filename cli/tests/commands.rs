use std::{fs, process::Command};

#[test]
fn signed_build() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str], code| {
        let result = Command::new(env!("CARGO_BIN_EXE_hiss"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(code), "{result:?}");
    };

    let build = dir.path().join("game");
    fs::create_dir(&build).unwrap();
    fs::write(build.join("data"), "ok").unwrap();
    run(&["keygen"], 0);
    run(&["keygen"], 2);
    run(&["sign", "."], 2);
    run(&["sign", "game"], 0);
    run(&["verify", "game"], 0);

    fs::write(build.join("data"), "no").unwrap();
    run(&["verify", "game"], 1);
    fs::write(build.join("hiss-manifest.json"), "{}").unwrap();
    run(&["verify", "game"], 2);
}
