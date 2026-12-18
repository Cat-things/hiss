//! Signed build-integrity manifests.
//!
//! At build time `hiss sign` hashes every file in the build folder and signs
//! the list with the developer's Ed25519 key. At runtime the game checks the
//! signature with the embedded public key, then re-hashes its files and
//! reports modified, missing and extra files. Extra files matter: most mod
//! loaders get in through proxy DLLs dropped next to the executable.

use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use crate::error::{Error, Result};

/// File name of the manifest. It is skipped when hashing the build folder.
pub const MANIFEST_FILE_NAME: &str = "hiss-manifest.json";

/// Current manifest format version.
pub const MANIFEST_VERSION: u32 = 1;

/// One hashed file, with its path relative to the build root using `/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

/// The signed part of a manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestBody {
    pub version: u32,
    pub files: Vec<FileEntry>,
}

impl ManifestBody {
    /// Canonical bytes that get signed. Field order is fixed by the struct
    /// and `files` is kept sorted, so serialization is deterministic.
    fn signing_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(self)?)
    }
}

/// A manifest body plus its hex-encoded Ed25519 signature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedManifest {
    #[serde(flatten)]
    pub body: ManifestBody,
    pub signature: String,
}

impl SignedManifest {
    /// Signs `body` with `key`.
    pub fn sign(body: ManifestBody, key: &SigningKey) -> Result<Self> {
        let sig = key.sign(&body.signing_bytes()?);
        Ok(Self {
            body,
            signature: hex::encode(sig.to_bytes()),
        })
    }

    /// Checks the signature against `key`.
    pub fn verify_signature(&self, key: &VerifyingKey) -> Result<()> {
        if self.body.version != MANIFEST_VERSION {
            return Err(Error::Format(format!(
                "unsupported manifest version {}",
                self.body.version
            )));
        }
        let raw = hex::decode(&self.signature).map_err(|_| Error::Signature)?;
        let raw: [u8; 64] = raw.try_into().map_err(|_| Error::Signature)?;
        let sig = Signature::from_bytes(&raw);
        key.verify_strict(&self.body.signing_bytes()?, &sig)
            .map_err(|_| Error::Signature)
    }

    pub fn from_json(json: &str) -> Result<Self> {
        Ok(serde_json::from_str(json)?)
    }

    pub fn to_json_pretty(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn load(path: &Path) -> Result<Self> {
        Self::from_json(&fs::read_to_string(path)?)
    }
}

/// Result of comparing a build folder against a manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifyReport {
    /// Files whose size or hash differ.
    pub modified: Vec<String>,
    /// Files listed in the manifest but absent on disk.
    pub missing: Vec<String>,
    /// Files on disk that the manifest does not list.
    pub extra: Vec<String>,
}

/// Bit flags summarizing a [`VerifyReport`], shared with the C ABI.
pub mod flags {
    pub const MODIFIED: i32 = 1;
    pub const MISSING: i32 = 2;
    pub const EXTRA: i32 = 4;
}

impl VerifyReport {
    pub fn is_clean(&self) -> bool {
        self.flags() == 0
    }

    /// Combination of [`flags`] values; `0` means the build is intact.
    pub fn flags(&self) -> i32 {
        let mut f = 0;
        if !self.modified.is_empty() {
            f |= flags::MODIFIED;
        }
        if !self.missing.is_empty() {
            f |= flags::MISSING;
        }
        if !self.extra.is_empty() {
            f |= flags::EXTRA;
        }
        f
    }
}

/// SHA-256 of a file, hex encoded, streamed so large assets are fine.
pub fn hash_file(path: &Path) -> Result<String> {
    let mut reader = BufReader::with_capacity(1 << 16, File::open(path)?);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Relative `/`-separated paths of all regular files under `root`, sorted,
/// excluding the manifest itself at the root. Symlinks are not followed.
fn list_files(root: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for entry in WalkDir::new(root).follow_links(false) {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(root)
            .map_err(|e| Error::Format(e.to_string()))?;
        let rel = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        if rel == MANIFEST_FILE_NAME {
            continue;
        }
        out.push(rel);
    }
    out.sort();
    Ok(out)
}

/// Hashes every file under `root` into an unsigned manifest body.
pub fn build_manifest(root: &Path) -> Result<ManifestBody> {
    if !root.is_dir() {
        return Err(Error::InvalidArgument(format!(
            "{} is not a directory",
            root.display()
        )));
    }
    let files = list_files(root)?
        .into_iter()
        .map(|rel| {
            let path = root.join(&rel);
            Ok(FileEntry {
                size: fs::metadata(&path)?.len(),
                sha256: hash_file(&path)?,
                path: rel,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(ManifestBody {
        version: MANIFEST_VERSION,
        files,
    })
}

/// Compares the files under `root` with `body`. Does not check the signature.
pub fn verify_tree(body: &ManifestBody, root: &Path) -> Result<VerifyReport> {
    let mut report = VerifyReport::default();
    let on_disk = list_files(root)?;

    for entry in &body.files {
        let path = root.join(&entry.path);
        match fs::metadata(&path) {
            Ok(meta) if meta.is_file() => {
                // Size check first: cheap, and catches most edits without hashing.
                if meta.len() != entry.size || hash_file(&path)? != entry.sha256 {
                    report.modified.push(entry.path.clone());
                }
            }
            Ok(_) => report.missing.push(entry.path.clone()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                report.missing.push(entry.path.clone())
            }
            Err(e) => return Err(e.into()),
        }
    }

    let listed: std::collections::HashSet<&str> =
        body.files.iter().map(|f| f.path.as_str()).collect();
    report.extra = on_disk
        .into_iter()
        .filter(|p| !listed.contains(p.as_str()))
        .collect();

    Ok(report)
}

/// Full runtime check: verify the manifest signature, then the files.
pub fn verify_build(
    root: &Path,
    manifest_path: &Path,
    key: &VerifyingKey,
) -> Result<VerifyReport> {
    let manifest = SignedManifest::load(manifest_path)?;
    manifest.verify_signature(key)?;
    verify_tree(&manifest.body, root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::generate_signing_key;

    fn sample_build() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("Data/Managed")).unwrap();
        fs::write(dir.path().join("game.exe"), b"exe bytes").unwrap();
        fs::write(dir.path().join("Data/Managed/Assembly.dll"), b"dll").unwrap();
        dir
    }

    fn sign_into(dir: &Path) -> SigningKey {
        let key = generate_signing_key().unwrap();
        let signed = SignedManifest::sign(build_manifest(dir).unwrap(), &key).unwrap();
        fs::write(dir.join(MANIFEST_FILE_NAME), signed.to_json_pretty().unwrap()).unwrap();
        key
    }

    #[test]
    fn clean_build_verifies() {
        let dir = sample_build();
        let key = sign_into(dir.path());
        let report = verify_build(
            dir.path(),
            &dir.path().join(MANIFEST_FILE_NAME),
            &key.verifying_key(),
        )
        .unwrap();
        assert!(report.is_clean(), "{report:?}");
    }

    #[test]
    fn manifest_paths_use_forward_slashes() {
        let dir = sample_build();
        let body = build_manifest(dir.path()).unwrap();
        let paths: Vec<_> = body.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["Data/Managed/Assembly.dll", "game.exe"]);
    }

    #[test]
    fn detects_modified_missing_and_extra() {
        let dir = sample_build();
        let key = sign_into(dir.path());
        fs::write(dir.path().join("game.exe"), b"patched!!").unwrap();
        fs::remove_file(dir.path().join("Data/Managed/Assembly.dll")).unwrap();
        fs::write(dir.path().join("winhttp.dll"), b"proxy loader").unwrap();

        let report = verify_build(
            dir.path(),
            &dir.path().join(MANIFEST_FILE_NAME),
            &key.verifying_key(),
        )
        .unwrap();
        assert_eq!(report.modified, ["game.exe"]);
        assert_eq!(report.missing, ["Data/Managed/Assembly.dll"]);
        assert_eq!(report.extra, ["winhttp.dll"]);
        assert_eq!(
            report.flags(),
            flags::MODIFIED | flags::MISSING | flags::EXTRA
        );
    }

    #[test]
    fn same_size_edit_is_caught_by_hash() {
        let dir = sample_build();
        let key = sign_into(dir.path());
        fs::write(dir.path().join("game.exe"), b"EXE BYTES").unwrap();
        let report = verify_build(
            dir.path(),
            &dir.path().join(MANIFEST_FILE_NAME),
            &key.verifying_key(),
        )
        .unwrap();
        assert_eq!(report.modified, ["game.exe"]);
    }

    #[test]
    fn edited_manifest_fails_signature() {
        let dir = sample_build();
        let key = sign_into(dir.path());
        let path = dir.path().join(MANIFEST_FILE_NAME);
        let mut m = SignedManifest::load(&path).unwrap();
        m.body.files[0].sha256 = "00".repeat(32);
        fs::write(&path, m.to_json_pretty().unwrap()).unwrap();

        let err = verify_build(dir.path(), &path, &key.verifying_key()).unwrap_err();
        assert!(matches!(err, Error::Signature));
    }

    #[test]
    fn wrong_key_fails_signature() {
        let dir = sample_build();
        sign_into(dir.path());
        let other = generate_signing_key().unwrap();
        let err = verify_build(
            dir.path(),
            &dir.path().join(MANIFEST_FILE_NAME),
            &other.verifying_key(),
        )
        .unwrap_err();
        assert!(matches!(err, Error::Signature));
    }
}
