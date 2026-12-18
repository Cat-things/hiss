//! Ed25519 key handling for build manifests.
//!
//! The developer keeps the signing (secret) key on the build machine and
//! embeds only the hex-encoded verifying (public) key in the shipped game.

use ed25519_dalek::{SigningKey, VerifyingKey};

use crate::error::{Error, Result};

/// Generates a fresh signing key from the OS RNG.
pub fn generate_signing_key() -> Result<SigningKey> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes)
        .map_err(|e| Error::Key(format!("OS random generator failed: {e}")))?;
    Ok(SigningKey::from_bytes(&bytes))
}

/// Encodes a signing key as 64 hex characters.
pub fn signing_key_to_hex(key: &SigningKey) -> String {
    hex::encode(key.to_bytes())
}

/// Encodes a verifying key as 64 hex characters.
pub fn verifying_key_to_hex(key: &VerifyingKey) -> String {
    hex::encode(key.to_bytes())
}

/// Parses a signing key from 64 hex characters (whitespace is trimmed).
pub fn signing_key_from_hex(s: &str) -> Result<SigningKey> {
    Ok(SigningKey::from_bytes(&decode_32(s)?))
}

/// Parses a verifying key from 64 hex characters (whitespace is trimmed).
pub fn verifying_key_from_hex(s: &str) -> Result<VerifyingKey> {
    VerifyingKey::from_bytes(&decode_32(s)?).map_err(|e| Error::Key(e.to_string()))
}

fn decode_32(s: &str) -> Result<[u8; 32]> {
    let bytes = hex::decode(s.trim()).map_err(|e| Error::Key(e.to_string()))?;
    bytes
        .try_into()
        .map_err(|_| Error::Key("expected 32 bytes (64 hex characters)".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let sk = generate_signing_key().unwrap();
        let sk2 = signing_key_from_hex(&signing_key_to_hex(&sk)).unwrap();
        assert_eq!(sk.to_bytes(), sk2.to_bytes());

        let vk = sk.verifying_key();
        let vk2 = verifying_key_from_hex(&verifying_key_to_hex(&vk)).unwrap();
        assert_eq!(vk, vk2);
    }

    #[test]
    fn rejects_bad_length() {
        assert!(verifying_key_from_hex("abcd").is_err());
        assert!(signing_key_from_hex("zz").is_err());
    }
}
