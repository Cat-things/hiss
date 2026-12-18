use godot::prelude::*;
use hiss_core::{debugger, keys, manifest, protect::ProtectedI64};
use std::path::PathBuf;

struct Hiss;

#[gdextension]
unsafe impl ExtensionLibrary for Hiss {}

#[derive(GodotClass)]
#[class(base=Resource)]
struct HissValue {
    value: ProtectedI64,
}

#[godot_api]
impl IResource for HissValue {
    fn init(_: Base<Resource>) -> Self {
        Self { value: ProtectedI64::new(0) }
    }
}

#[godot_api]
impl HissValue {
    #[func]
    fn set_value(&mut self, value: i64) {
        self.value.set(value);
    }

    #[func]
    fn get_value(&self) -> Variant {
        self.value.get().map(|n| n.to_variant()).unwrap_or_default()
    }
}

#[derive(GodotClass)]
#[class(base=RefCounted, init)]
struct HissChecks {}

#[godot_api]
impl HissChecks {
    #[func]
    fn debugger_status() -> i32 {
        match debugger::check() {
            debugger::DebuggerStatus::NotDetected => 0,
            debugger::DebuggerStatus::Detected => 1,
            debugger::DebuggerStatus::Unsupported => -1,
        }
    }

    #[func]
    fn verify(root: GString, public_key: GString) -> i32 {
        let path = PathBuf::from(root.to_string());
        let file = path.join(manifest::MANIFEST_FILE_NAME);
        keys::verifying_key_from_hex(&public_key.to_string())
            .and_then(|key| manifest::verify_build(&path, &file, &key))
            .map(|report| report.flags())
            .unwrap_or(-1)
    }
}
