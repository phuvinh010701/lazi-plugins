//! Makes and signs the plugin catalog (see ../README.md, "Publish"). macOS only: the signing key is
//! in the login Keychain and is never printed or written to a file.

use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use flate2::read::GzDecoder;
use keyring_core::Entry;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const PUBLIC_KEY: &str = "catalog.pub";
const PLUGINS: &str = "plugins";
const MACHINES: [(&str, &str); 4] = [
    ("macos", "aarch64"),
    ("macos", "x86_64"),
    ("linux", "aarch64"),
    ("linux", "x86_64"),
];
const USAGE: &str = "usage: lazi-catalog key
       lazi-catalog entry <plugin.json> <URL of the release files> <folder of the .gz files>
       lazi-catalog sign <new folder>";

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["key"] => key(),
        ["entry", manifest, url, files] => {
            let entry = entry(&fs::read(manifest)?, url, Path::new(files))?;
            let id = entry["manifest"]["id"].as_str().unwrap_or_default();
            let path = Path::new(PLUGINS).join(format!("{id}.json"));
            fs::create_dir_all(PLUGINS)?;
            fs::write(&path, serde_json::to_string_pretty(&entry)? + "\n")?;
            println!("{}", path.display());
            Ok(())
        }
        ["sign", out] => sign(Path::new(out)),
        _ => Err(USAGE.into()),
    }
}

fn keychain() -> Result<Entry> {
    let store = apple_native_keyring_store::keychain::Store::new()?;
    let store: std::sync::Arc<keyring_core::CredentialStore> = store;
    Ok(Entry::new_in_store(&store, "lazi-plugins", "signing-key")?)
}

/// Makes the key once. A second key would lock out every installed Lazi.
fn key() -> Result<()> {
    if Path::new(PUBLIC_KEY).exists() {
        return Err(format!("{PUBLIC_KEY} exists: this catalog already has a key").into());
    }
    let entry = keychain()?;
    let key = match entry.get_password() {
        Ok(saved) => read_key(&saved)?,
        Err(keyring_core::Error::NoEntry) => {
            let mut seed = [0; 32];
            getrandom::fill(&mut seed).map_err(|e| e.to_string())?;
            entry.set_password(&STANDARD.encode(seed))?;
            SigningKey::from_bytes(&seed)
        }
        Err(e) => return Err(e.into()),
    };
    let public = STANDARD.encode(key.verifying_key().to_bytes());
    fs::write(PUBLIC_KEY, format!("{public}\n"))?;
    println!("Public key, saved in {PUBLIC_KEY}: {public}");
    Ok(())
}

fn read_key(text: &str) -> Result<SigningKey> {
    let seed = STANDARD.decode(text.trim()).ok();
    let seed = seed.and_then(|s| <[u8; 32]>::try_from(s).ok());
    Ok(SigningKey::from_bytes(
        &seed.ok_or("the key in the Keychain is damaged")?,
    ))
}

/// One plugin of the catalog: its manifest, and the size and hash of each program.
fn entry(manifest: &[u8], url: &str, files: &Path) -> Result<Value> {
    let manifest: Value = serde_json::from_slice(manifest)?;
    let text = |key: &str| {
        manifest[key]
            .as_str()
            .ok_or(format!("plugin.json: no {key}"))
    };
    let (id, version) = (text("id")?, text("version")?);
    if !url.starts_with("https://") {
        return Err("the URL is not https".into());
    }
    let mut builds = Vec::new();
    for (os, arch) in MACHINES {
        let file = format!("{id}-{version}-{os}-{arch}.gz");
        let Ok(packed) = fs::read(files.join(&file)) else {
            println!("no {file}: not available for {os} {arch}");
            continue;
        };
        let mut program = Vec::new();
        GzDecoder::new(&packed[..]).read_to_end(&mut program)?;
        let sha256: String = Sha256::digest(&program)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        builds.push(
            json!({ "os": os, "arch": arch, "url": format!("{}/{file}", url.trim_end_matches('/')),
                            "size": program.len(), "sha256": sha256 }),
        );
    }
    if builds.is_empty() {
        return Err(format!("{}: no file of {id} {version}", files.display()).into());
    }
    Ok(json!({ "manifest": manifest, "builds": builds }))
}

fn sign(out: &Path) -> Result<()> {
    let public = STANDARD.decode(fs::read_to_string(PUBLIC_KEY)?.trim())?;
    let public =
        VerifyingKey::from_bytes(&public.try_into().map_err(|_| "catalog.pub is damaged")?)?;
    let key = read_key(&keychain()?.get_password()?)?;
    if key.verifying_key() != public {
        return Err("the key in the Keychain is not the one of catalog.pub".into());
    }
    let mut files: Vec<_> = fs::read_dir(PLUGINS)?
        .map(|f| f.map(|f| f.path()))
        .collect::<std::io::Result<_>>()?;
    files.retain(|f| f.extension().is_some_and(|e| e == "json"));
    files.sort();
    let mut plugins = Vec::new();
    for file in files {
        plugins.push(serde_json::from_slice(&fs::read(file)?)?);
    }
    let serial = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let (catalog, signature) = signed(&key, serial, &plugins)?;
    fs::create_dir_all(out)?;
    fs::write(out.join("catalog.json"), catalog)?;
    fs::write(out.join("catalog.json.sig"), signature)?;
    println!("{serial}");
    Ok(())
}

/// `serial` grows with each release: Lazi refuses an older catalog.
fn signed(key: &SigningKey, serial: u64, plugins: &[Value]) -> Result<(Vec<u8>, String)> {
    let catalog = serde_json::to_vec_pretty(&json!({ "serial": serial, "plugins": plugins }))?;
    let signature = STANDARD.encode(key.sign(&catalog).to_bytes());
    Ok((catalog, signature))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use ed25519_dalek::Signature;

    use super::*;

    #[test]
    fn the_entry_is_about_the_unpacked_program() {
        let dir = std::env::temp_dir().join(format!("lazi-catalog-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = fs::File::create(dir.join("chat-1.0.0-linux-x86_64.gz")).unwrap();
        let mut gz = flate2::write::GzEncoder::new(file, flate2::Compression::best());
        gz.write_all(b"abc").unwrap();
        gz.finish().unwrap();
        let manifest = br#"{ "id": "chat", "version": "1.0.0" }"#;
        let made = entry(manifest, "https://example.com/v1/", &dir).unwrap();
        assert_eq!(
            made["builds"],
            json!([{ "os": "linux", "arch": "x86_64",
                     "url": "https://example.com/v1/chat-1.0.0-linux-x86_64.gz", "size": 3,
                     "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" }])
        );
        assert!(entry(manifest, "http://example.com", &dir).is_err());
        assert!(
            entry(
                br#"{ "id": "chat", "version": "2.0.0" }"#,
                "https://e.com",
                &dir
            )
            .is_err()
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_signature_is_of_the_exact_bytes() {
        let key = read_key(&STANDARD.encode([7; 32])).unwrap();
        let (catalog, signature) = signed(&key, 3, &[]).unwrap();
        let signature = Signature::from_slice(&STANDARD.decode(signature).unwrap()).unwrap();
        assert!(
            key.verifying_key()
                .verify_strict(&catalog, &signature)
                .is_ok()
        );
        assert!(read_key("short").is_err());
    }
}
