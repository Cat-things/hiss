//! Values that are hard to find and edit with memory scanners.
//!
//! Each value is stored XOR-masked with a key that changes on every write,
//! next to a keyed checksum. A tool like Cheat Engine cannot search for the
//! plain number, and writing over the masked bytes without updating the
//! checksum is detected on the next read.
//!
//! Known gap: restoring an earlier snapshot of all the bytes ("freezing")
//! passes the checksum, because the snapshot is self-consistent. Values that
//! matter must also be validated server-side.

use crate::error::{Error, Result};
use crate::rng;

/// Keyed checksum binding the plain value to the current key.
fn checksum(value: u64, key: u64) -> u64 {
    // splitmix64 finalizer over value and key.
    let mut z = value ^ key.rotate_left(29) ^ 0x9E37_79B9_7F4A_7C15;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A masked 64-bit integer. Reads fail with [`Error::Tampered`] if the
/// stored bytes were changed from outside.
#[derive(Debug, Clone)]
pub struct ProtectedI64 {
    masked: u64,
    key: u64,
    check: u64,
}

impl ProtectedI64 {
    pub fn new(value: i64) -> Self {
        let mut p = Self {
            masked: 0,
            key: 0,
            check: 0,
        };
        p.set(value);
        p
    }

    /// Stores `value` under a fresh key.
    pub fn set(&mut self, value: i64) {
        let key = rng::next_u64();
        let v = value as u64;
        self.key = key;
        self.masked = v ^ key;
        self.check = checksum(v, key);
    }

    /// Returns the value, or [`Error::Tampered`] if the checksum fails.
    pub fn get(&self) -> Result<i64> {
        let v = self.masked ^ self.key;
        if checksum(v, self.key) != self.check {
            return Err(Error::Tampered);
        }
        Ok(v as i64)
    }
}

/// A masked `f64`, stored through its bit pattern.
#[derive(Debug, Clone)]
pub struct ProtectedF64(ProtectedI64);

impl ProtectedF64 {
    pub fn new(value: f64) -> Self {
        Self(ProtectedI64::new(value.to_bits() as i64))
    }

    pub fn set(&mut self, value: f64) {
        self.0.set(value.to_bits() as i64);
    }

    pub fn get(&self) -> Result<f64> {
        self.0.get().map(|bits| f64::from_bits(bits as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    /// The raw bytes a memory scanner would see.
    fn raw<T>(v: &T) -> Vec<u8> {
        // SAFETY: reading the bytes of a plain-data struct we own.
        unsafe { std::slice::from_raw_parts(v as *const T as *const u8, size_of::<T>()) }.to_vec()
    }

    /// Writes `bytes` at `offset` into `v`, like a memory editor would.
    fn poke<T>(v: &mut T, offset: usize, bytes: &[u8]) {
        assert!(offset + bytes.len() <= size_of::<T>());
        // SAFETY: in bounds of a plain-data struct we own; every bit pattern is valid u64s.
        unsafe {
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                (v as *mut T as *mut u8).add(offset),
                bytes.len(),
            )
        }
    }

    fn contains(haystack: &[u8], needle: &[u8]) -> bool {
        haystack.windows(needle.len()).any(|w| w == needle)
    }

    #[test]
    fn round_trips() {
        for v in [0, 1, -1, 1337, i64::MIN, i64::MAX] {
            let mut p = ProtectedI64::new(v);
            assert_eq!(p.get().unwrap(), v);
            p.set(v.wrapping_add(5));
            assert_eq!(p.get().unwrap(), v.wrapping_add(5));
        }
        let mut f = ProtectedF64::new(-12.5);
        assert_eq!(f.get().unwrap(), -12.5);
        f.set(3.25);
        assert_eq!(f.get().unwrap(), 3.25);
    }

    #[test]
    fn scanner_cannot_find_the_value() {
        for v in [100_i64, 0, 1, 999_999, -42] {
            for _ in 0..100 {
                let p = ProtectedI64::new(v);
                let mem = raw(&p);
                assert!(!contains(&mem, &v.to_le_bytes()), "found {v} as i64");
                assert!(!contains(&mem, &(v as i32).to_le_bytes()), "found {v} as i32");
            }
        }
    }

    #[test]
    fn scanner_cannot_track_unchanged_value() {
        // "Unchanged value" scans: same value written twice must look different.
        let mut p = ProtectedI64::new(500);
        let before = raw(&p);
        p.set(500);
        let after = raw(&p);
        assert!(before.iter().zip(&after).filter(|(a, b)| a != b).count() > 8);
    }

    #[test]
    fn any_byte_edit_is_detected() {
        let len = size_of::<ProtectedI64>();
        for offset in 0..len {
            for _ in 0..20 {
                let mut p = ProtectedI64::new(250);
                let mut byte = [raw(&p)[offset]];
                byte[0] ^= 0x01;
                poke(&mut p, offset, &byte);
                assert!(matches!(p.get(), Err(Error::Tampered)), "offset {offset}");
            }
        }
    }

    #[test]
    fn freezing_old_bytes_is_a_known_gap() {
        // Cheat Engine "freeze": restore an earlier snapshot after the game
        // updates the value. The snapshot is self-consistent, so this is NOT
        // caught by the checksum; the game sees the old value instead.
        // Documented limitation: adapters must cross-check (e.g. server).
        let mut p = ProtectedI64::new(10);
        let snapshot = raw(&p);
        p.set(3);
        poke(&mut p, 0, &snapshot);
        assert_eq!(p.get().unwrap(), 10);
    }

    #[test]
    fn float_edit_is_detected() {
        let mut f = ProtectedF64::new(1.5);
        let mut byte = [raw(&f)[3]];
        byte[0] ^= 0x80;
        poke(&mut f, 3, &byte);
        assert!(matches!(f.get(), Err(Error::Tampered)));
    }
}
