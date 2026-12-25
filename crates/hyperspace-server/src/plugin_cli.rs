use crate::server_args::PluginCommands;
use hyperspace_pdk::ed25519_dalek::SigningKey;
use hyperspace_pdk::package::{HspInstallResult, HspPackage, SignaturePolicy};
use std::path::{Path, PathBuf};

/// Installs a package under the server's signing policy: it must be signed by one of the
/// Ed25519 keys in `HS_PLUGIN_TRUSTED_KEYS` (comma separated, hex). A plugin is native code
/// running inside the server, so `HS_PLUGIN_ALLOW_UNSIGNED=true` is for development only.
pub fn install_package(bytes: &[u8], dir: &Path) -> Result<HspInstallResult, String> {
    let trusted = std::env::var("HS_PLUGIN_TRUSTED_KEYS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(hyperspace_pdk::package::parse_public_key)
        .collect::<Result<Vec<_>, _>>()?;
    let allow_unsigned = std::env::var("HS_PLUGIN_ALLOW_UNSIGNED")
        .is_ok_and(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"));
    let policy = if allow_unsigned {
        SignaturePolicy::Optional
    } else {
        SignaturePolicy::Required
    };
    HspPackage::unpack_with_policy(bytes, dir, &trusted, policy)
}

/// Writes a new private key, readable by its owner only, and returns the public key.
fn generate_key(path: &Path) -> Result<String, String> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let seed: [u8; 32] = rand::Rng::gen(&mut rand::rngs::OsRng);
    options
        .open(path)
        .and_then(|mut file| writeln!(file, "{}", hex::encode(seed)))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let key = SigningKey::from_bytes(&seed);
    Ok(hex::encode(key.verifying_key().as_bytes()))
}

fn read_signing_key(path: &Path) -> Result<SigningKey, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut seed = [0u8; 32];
    hex::decode_to_slice(text.trim(), &mut seed)
        .map_err(|_| format!("{}: not a plugin signing key", path.display()))?;
    Ok(SigningKey::from_bytes(&seed))
}

pub async fn handle_plugin_cli(
    action: &PluginCommands,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match action {
        PluginCommands::Keygen { out } => {
            let public = generate_key(out)?;
            println!("🔑 Private key: {} (keep it secret)", out.display());
            println!("Public key, for HS_PLUGIN_TRUSTED_KEYS on servers:\n{public}");
        }
        PluginCommands::Pack { dir, out, sign_key } => {
            let sign_key = sign_key.as_deref().map(read_signing_key).transpose()?;
            if sign_key.is_none() {
                println!("⚠️ Unsigned package: servers refuse it by default (see --sign-key)");
            }
            let manifest_path = dir.join("plugin.toml");
            if !manifest_path.exists() {
                eprintln!("❌ Error: 'plugin.toml' not found in '{}'", dir.display());
                std::process::exit(1);
            }

            let target_arch = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
            let out_path = out.clone().unwrap_or_else(|| {
                let dir_name = dir.file_name().and_then(|s| s.to_str()).unwrap_or("plugin");
                PathBuf::from(format!("{dir_name}-{target_arch}.hsp"))
            });

            println!(
                "📦 Packing plugin from {} to {}...",
                dir.display(),
                out_path.display()
            );
            match HspPackage::pack_dir(dir, &out_path, sign_key.as_ref()) {
                Ok(created_file) => {
                    let meta = std::fs::metadata(&created_file)?;
                    println!(
                        "✅ Successfully created package: {} ({} bytes)",
                        created_file.display(),
                        meta.len()
                    );
                }
                Err(e) => {
                    eprintln!("❌ Packing failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        PluginCommands::Install {
            target,
            dir,
            offline,
        } => {
            std::fs::create_dir_all(dir)?;
            let path = Path::new(target);
            if path.exists() && path.is_file() {
                println!(
                    "📦 Installing local .hsp package: {} into {}...",
                    target,
                    dir.display()
                );
                match std::fs::read(path)
                    .map_err(|e| e.to_string())
                    .and_then(|bytes| install_package(&bytes, dir))
                {
                    Ok(res) => {
                        println!(
                            "✅ Successfully installed '{}' v{} into {}",
                            res.name,
                            res.version,
                            dir.display()
                        );
                        println!("💡 Binary unpacked at: {}", res.library_path.display());
                        println!("💡 Tip: If server is running, load it hot with POST /v1/extensions/upload or restart hyperspace-server.");
                    }
                    Err(e) => {
                        eprintln!("❌ Installation failed: {e}");
                        std::process::exit(1);
                    }
                }
            } else if *offline {
                eprintln!(
                    "❌ Error: File '{}' not found and --offline flag is set.",
                    target
                );
                std::process::exit(1);
            } else {
                println!(
                    "🌐 Fetching plugin '{}' from Hyperspace Hub (https://the.yar.ink)...",
                    target
                );
                let url = hub_download_url("https://the.yar.ink", target, "latest");
                let client = reqwest::Client::builder().use_rustls_tls().build()?;
                let resp = client.get(&url).send().await?;
                if !resp.status().is_success() {
                    eprintln!(
                        "❌ Hub returned HTTP error {}: failed to download {}",
                        resp.status(),
                        target
                    );
                    std::process::exit(1);
                }
                let bytes = resp.bytes().await?;
                match install_package(&bytes, dir) {
                    Ok(res) => {
                        println!(
                            "✅ Successfully installed '{}' v{} into {}",
                            res.name,
                            res.version,
                            dir.display()
                        );
                        println!("💡 Binary unpacked at: {}", res.library_path.display());
                        println!("💡 Tip: If server is running, load it hot with POST /v1/extensions/upload or restart hyperspace-server.");
                    }
                    Err(e) => {
                        eprintln!("❌ Installation failed: {e}");
                        std::process::exit(1);
                    }
                }
            }
        }
    }
    Ok(())
}

/// Where the hub serves a plugin for this platform. Without `api_version` the hub assumes a 4.2
/// server and answers with a package this one refuses.
pub(crate) fn hub_download_url(hub_url: &str, plugin: &str, version: &str) -> String {
    format!(
        "{}/v1/hub/download/{plugin}/{version}/{}-{}?api_version={}",
        hub_url.trim_end_matches('/'),
        std::env::consts::OS,
        std::env::consts::ARCH,
        hyperspace_pdk::PDK_API_VERSION
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_requests_name_the_plugin_abi() {
        let url = hub_download_url("http://hub.test/", "science", "latest");
        assert!(url.starts_with("http://hub.test/v1/hub/download/science/latest/"));
        assert!(url.ends_with(&format!("?api_version={}", hyperspace_pdk::PDK_API_VERSION)));
    }

    #[test]
    fn packages_signed_with_a_generated_key_install() {
        let dir = tempfile::tempdir().unwrap();
        let key_file = dir.path().join("key");
        let public = generate_key(&key_file).unwrap();
        assert!(generate_key(&key_file).is_err(), "must not overwrite a key");
        let key = read_signing_key(&key_file).unwrap();
        let trusted = hyperspace_pdk::package::parse_public_key(&public).unwrap();

        let plugin = dir.path().join("demo");
        std::fs::create_dir(&plugin).unwrap();
        std::fs::write(
            plugin.join("plugin.toml"),
            "[plugin]\nname = \"demo\"\nversion = \"0.1.0\"\nabi_version = 40300\n",
        )
        .unwrap();
        let library = format!("libdemo.{}", std::env::consts::DLL_EXTENSION);
        std::fs::write(plugin.join(library), b"code").unwrap();

        for (key, installs) in [(Some(&key), true), (None, false)] {
            let package = dir.path().join("demo.hsp");
            HspPackage::pack_dir(&plugin, &package, key).unwrap();
            let bytes = std::fs::read(&package).unwrap();
            let target = tempfile::tempdir().unwrap();
            let result = HspPackage::unpack_with_policy(
                &bytes,
                target.path(),
                &[trusted],
                SignaturePolicy::Required,
            );
            assert_eq!(result.is_ok(), installs, "{:?}", result.err());
        }
    }
}
