//! Native core of Hiss, an open-source cross-engine anticheat.
//!
//! Engine adapters (Unity, Godot, GameMaker, Unreal, packaged Scratch
//! projects, ...) call into this crate through the C ABI in [`ffi`]; the
//! matching header lives in `core/include/hiss.h`.
//!
//! Every client-side check here can be bypassed by a determined attacker with
//! access to the binary. The goal is to raise the cost of casual cheating and
//! to produce evidence a server can act on, not to be unbreakable.

pub mod debugger;
pub mod error;
pub mod ffi;
pub mod keys;
pub mod manifest;
pub mod protect;
mod rng;
pub mod timing;

pub use error::{Error, Result};

/// Crate version, also exposed through `hiss_version()`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
