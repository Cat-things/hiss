use hiss_core::{
    keys,
    manifest::{self, SignedManifest, MANIFEST_FILE_NAME},
};
use std::{fs, io::Write, path::Path, process::ExitCode};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str = "hiss keygen [private.key]
hiss sign <build> [private.key]
hiss verify <build> [public.key.pub]";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("hiss: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<u8> {
    match args.first().map(String::as_str) {
        Some("keygen") if args.len() <= 2 => {
            keygen(args.get(1).map_or("hiss.key", String::as_str))?;
        }
        Some(op @ ("sign" | "verify")) if (2..=3).contains(&args.len()) => {
            let root = fs::canonicalize(&args[1])?;
            if !root.is_dir() {
                return Err("expected a build directory".into());
            }
            let key = args.get(2).map(String::as_str);
            if op == "sign" {
                sign(&root, key.unwrap_or("hiss.key"))?;
            } else {
                return verify(&root, key.unwrap_or("hiss.key.pub"));
            }
        }
        Some("--help" | "-h") => println!("{USAGE}"),
        _ => return Err(USAGE.into()),
    }
    Ok(0)
}

fn keygen(path: &str) -> Result<()> {
    let public = format!("{path}.pub");
    if Path::new(&public).try_exists()? {
        return Err("public key already exists".into());
    }
    let key = keys::generate_signing_key()?;
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut secret = options.write(true).create_new(true).open(path)?;
    secret.write_all(keys::signing_key_to_hex(&key).as_bytes())?;
    fs::File::create_new(&public)?
        .write_all(keys::verifying_key_to_hex(&key.verifying_key()).as_bytes())?;
    println!("Created {path} and {public}");
    Ok(())
}

fn sign(root: &Path, private: &str) -> Result<()> {
    let path = fs::canonicalize(private)?;
    if path.starts_with(root) {
        return Err("keep the private key outside the build".into());
    }
    let key = keys::signing_key_from_hex(&fs::read_to_string(path)?)?;
    let signed = SignedManifest::sign(manifest::build_manifest(root)?, &key)?;
    let file = root.join(MANIFEST_FILE_NAME);
    if file.is_symlink() {
        return Err("manifest is a symbolic link".into());
    }
    fs::write(file, signed.to_json_pretty()?)?;
    println!("Signed {} files", signed.body.files.len());
    Ok(())
}

fn verify(root: &Path, public: &str) -> Result<u8> {
    let key = keys::verifying_key_from_hex(&fs::read_to_string(public)?)?;
    let report = manifest::verify_build(root, &root.join(MANIFEST_FILE_NAME), &key)?;
    for (label, paths) in [
        ("modified", &report.modified),
        ("missing", &report.missing),
        ("extra", &report.extra),
    ] {
        for path in paths {
            println!("{label}  {path}");
        }
    }
    if !report.is_clean() {
        return Ok(1);
    }
    println!("Build verified");
    Ok(0)
}
