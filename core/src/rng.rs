//! Fast non-cryptographic RNG used for value masking.
//!
//! Masking keys only need to be unpredictable to a memory scanner, not
//! cryptographically strong, so a thread-local xorshift seeded from the OS
//! RNG keeps `ProtectedI64::set` cheap enough to call every frame.

use std::cell::Cell;

thread_local! {
    static STATE: Cell<u64> = Cell::new(seed());
}

fn seed() -> u64 {
    let mut buf = [0u8; 8];
    if getrandom::getrandom(&mut buf).is_err() {
        // Fall back to address and time entropy; still fine for masking.
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let addr = &buf as *const _ as u64;
        return (t ^ addr.rotate_left(32)) | 1;
    }
    u64::from_le_bytes(buf) | 1
}

/// Returns the next pseudo-random `u64` (xorshift64*).
pub(crate) fn next_u64() -> u64 {
    STATE.with(|s| {
        let mut x = s.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        s.set(x);
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    })
}
