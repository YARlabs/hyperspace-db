//! Encrypted backups (`HS_BACKUP_KEY`).
//!
//! Every file becomes `<name>.enc`: a random salt, then records of `u32` length and AES-256-GCM
//! ciphertext. The key of a file is derived from the backup key and the salt, the nonce counts
//! the records, and the path is authenticated, so files cannot be exchanged, shortened or
//! reordered unnoticed. `files.enc` lists all paths: a missing file is noticed too.

use aws_lc_rs::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use aws_lc_rs::hkdf::{Salt, HKDF_SHA256};
use rand::RngCore;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path};

const MAGIC: &[u8; 8] = b"HSBKENC1";
const BLOCK: usize = 1 << 20;
const SUFFIX: &str = ".enc";
const LIST: &str = "files";

/// First byte of a decrypted record.
const DATA: u8 = 0;
/// Zeros, `u32` of them: vector files are allocated ahead of their content.
const ZEROS: u8 = 1;
const END: u8 = 2;

pub struct Key([u8; 32]);

impl Key {
    /// From `HS_BACKUP_KEY`: 64 hexadecimal digits. `None` if it is not set.
    pub fn from_env() -> Result<Option<Self>, String> {
        match std::env::var("HS_BACKUP_KEY") {
            Ok(text) if !text.trim().is_empty() => Self::parse(text.trim()).map(Some),
            _ => Ok(None),
        }
    }

    fn parse(text: &str) -> Result<Self, String> {
        let mut key = [0; 32];
        hex::decode_to_slice(text, &mut key).map_err(|_| {
            "HS_BACKUP_KEY has to be 64 hexadecimal digits (openssl rand -hex 32)".to_string()
        })?;
        Ok(Self(key))
    }

    fn of_file(&self, salt: &[u8; 32]) -> Result<LessSafeKey, String> {
        let bad = |_| "Key derivation failed".to_string();
        let mut key = [0u8; 32];
        Salt::new(HKDF_SHA256, salt)
            .extract(&self.0)
            .expand(&[b"hyperspace backup file"], HKDF_SHA256)
            .and_then(|okm| okm.fill(&mut key))
            .map_err(bad)?;
        UnboundKey::new(&AES_256_GCM, &key)
            .map(LessSafeKey::new)
            .map_err(bad)
    }
}

fn nonce(record: u64) -> Nonce {
    let mut bytes = [0; NONCE_LEN];
    bytes[..8].copy_from_slice(&record.to_le_bytes());
    Nonce::assume_unique_for_key(bytes)
}

fn encrypt(key: &Key, name: &str, from: &mut impl Read, to: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", to.display());
    let mut salt = [0; 32];
    rand::rngs::OsRng.fill_bytes(&mut salt);
    let key = key.of_file(&salt)?;
    let mut out = BufWriter::new(File::create(to).map_err(failed)?);
    out.write_all(MAGIC).map_err(failed)?;
    out.write_all(&salt).map_err(failed)?;
    let mut count = 0;
    let mut record = |mut plain: Vec<u8>| -> Result<(), String> {
        key.seal_in_place_append_tag(nonce(count), Aad::from(name.as_bytes()), &mut plain)
            .map_err(|_| "Encryption failed".to_string())?;
        count += 1;
        out.write_all(&(plain.len() as u32).to_le_bytes())
            .and_then(|()| out.write_all(&plain))
            .map_err(failed)
    };
    let mut block = Vec::with_capacity(BLOCK);
    loop {
        block.clear();
        from.by_ref()
            .take(BLOCK as u64)
            .read_to_end(&mut block)
            .map_err(|e| format!("{name}: {e}"))?;
        if block.is_empty() {
            record(vec![END])?;
            break;
        }
        let mut plain = Vec::with_capacity(block.len() + 32);
        if block.iter().all(|b| *b == 0) {
            plain.push(ZEROS);
            plain.extend((block.len() as u32).to_le_bytes());
        } else {
            plain.push(DATA);
            plain.extend(&block);
        }
        record(plain)?;
    }
    let file = out.into_inner().map_err(|e| failed(e.into_error()))?;
    file.sync_all().map_err(failed)
}

/// Decrypts into `to`, which starts empty.
fn decrypt(
    key: &Key,
    name: &str,
    from: &Path,
    to: &mut (impl Write + Seek),
) -> Result<u64, String> {
    let failed = |e: std::io::Error| format!("{}: {e}", from.display());
    let mut input = BufReader::new(File::open(from).map_err(failed)?);
    let (mut magic, mut salt) = ([0; 8], [0; 32]);
    input.read_exact(&mut magic).map_err(failed)?;
    input.read_exact(&mut salt).map_err(failed)?;
    if &magic != MAGIC {
        return Err(format!("{} is not an encrypted file", from.display()));
    }
    let key = key.of_file(&salt)?;
    let mut len = 0u64;
    let mut buffer = Vec::new();
    for count in 0.. {
        let mut size = [0; 4];
        input.read_exact(&mut size).map_err(failed)?;
        let size = u32::from_le_bytes(size) as usize;
        if size > BLOCK + 64 {
            return Err(format!("{} is damaged", from.display()));
        }
        buffer.resize(size, 0);
        input.read_exact(&mut buffer).map_err(failed)?;
        let plain = key
            .open_in_place(nonce(count), Aad::from(name.as_bytes()), &mut buffer)
            .map_err(|_| {
                format!(
                    "{}: HS_BACKUP_KEY is not the key of this backup, or the file is damaged",
                    from.display()
                )
            })?;
        match plain {
            [DATA, data @ ..] => {
                to.write_all(data).map_err(|e| format!("{name}: {e}"))?;
                len += data.len() as u64;
            }
            [ZEROS, a, b, c, d] => {
                len += u64::from(u32::from_le_bytes([*a, *b, *c, *d]));
                to.seek(SeekFrom::Start(len))
                    .map_err(|e| format!("{name}: {e}"))?;
            }
            [END] => return Ok(len),
            _ => return Err(format!("{} is damaged", from.display())),
        }
    }
    unreachable!("the loop ends with a record or an error")
}

fn collect(dir: &Path, prefix: &str, files: &mut BTreeSet<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            files.insert(format!("{name}/"));
            collect(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name);
        }
    }
    Ok(())
}

/// Writes everything in `from` encrypted to the new directory `to`.
pub fn encrypt_tree(key: &Key, from: &Path, to: &Path) -> Result<(), String> {
    let mut files = BTreeSet::new();
    collect(from, "", &mut files).map_err(|e| format!("{}: {e}", from.display()))?;
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for name in &files {
        if let Some(dir) = name.strip_suffix('/') {
            std::fs::create_dir(to.join(dir)).map_err(|e| format!("{name}: {e}"))?;
            continue;
        }
        let mut file = File::open(from.join(name)).map_err(|e| format!("{name}: {e}"))?;
        encrypt(key, name, &mut file, &to.join(format!("{name}{SUFFIX}")))?;
    }
    let list = serde_json::to_vec(&files).map_err(|e| e.to_string())?;
    let path = to.join(format!("{LIST}{SUFFIX}"));
    encrypt(key, LIST, &mut list.as_slice(), &path)?;
    for dir in files.iter().filter(|n| n.ends_with('/')) {
        hyperspace_store::wal::sync_dir(&to.join(dir)).map_err(|e| format!("{dir}: {e}"))?;
    }
    hyperspace_store::wal::sync_dir(to).map_err(|e| format!("{}: {e}", to.display()))
}

/// Restores what [`encrypt_tree`] wrote to `from`, or only its directory `part`, to `to`.
pub fn decrypt_tree(key: &Key, from: &Path, part: Option<&str>, to: &Path) -> Result<(), String> {
    let mut list = std::io::Cursor::new(Vec::new());
    decrypt(key, LIST, &from.join(format!("{LIST}{SUFFIX}")), &mut list)?;
    let files: BTreeSet<String> =
        serde_json::from_slice(list.get_ref()).map_err(|e| format!("List of files: {e}"))?;
    let prefix = part.map_or_else(String::new, |p| format!("{p}/"));
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for name in &files {
        let Some(target) = name.strip_prefix(&prefix).filter(|t| !t.is_empty()) else {
            continue;
        };
        let plain = Path::new(target)
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
        if !plain {
            return Err(format!("'{}' is not a file name", name.escape_debug()));
        }
        let failed = |e: std::io::Error| format!("{name}: {e}");
        // Sorted, so a directory comes before what is in it.
        if target.ends_with('/') {
            std::fs::create_dir(to.join(target)).map_err(failed)?;
            continue;
        }
        let mut out = BufWriter::new(File::create(to.join(target)).map_err(failed)?);
        let len = decrypt(key, name, &from.join(format!("{name}{SUFFIX}")), &mut out)?;
        let file = out.into_inner().map_err(|e| failed(e.into_error()))?;
        file.set_len(len).map_err(failed)?;
        file.sync_all().map_err(failed)?;
    }
    hyperspace_store::wal::sync_dir(to).map_err(|e| format!("{}: {e}", to.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn key(digit: char) -> Key {
        Key::parse(&digit.to_string().repeat(64)).unwrap()
    }

    /// A tree with an empty file, one with holes and one of exactly two blocks.
    fn tree() -> (tempfile::TempDir, Vec<(&'static str, Vec<u8>)>) {
        let mut holes = vec![0; 3 * BLOCK + 5];
        holes[BLOCK + 7] = 9;
        let files = vec![
            ("empty", vec![]),
            ("a/holes", holes),
            ("a/b/two", vec![7; 2 * BLOCK]),
            ("secret.json", b"plain secret".to_vec()),
        ];
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("plain/a/b")).unwrap();
        for (name, content) in &files {
            fs::write(dir.path().join("plain").join(name), content).unwrap();
        }
        let encrypted = dir.path().join("encrypted");
        encrypt_tree(&key('1'), &dir.path().join("plain"), &encrypted).unwrap();
        (dir, files)
    }

    #[test]
    fn files_come_back() {
        let (dir, files) = tree();
        let (from, to) = (dir.path().join("encrypted"), dir.path().join("back"));
        let hidden = fs::read(from.join("secret.json.enc")).unwrap();
        assert!(!hidden.windows(6).any(|w| w == b"secret"));
        assert!(fs::metadata(from.join("a/holes.enc")).unwrap().len() < 2 * BLOCK as u64);
        decrypt_tree(&key('1'), &from, None, &to).unwrap();
        for (name, content) in &files {
            assert!(&fs::read(to.join(name)).unwrap() == content, "{name}");
        }
        let part = dir.path().join("part");
        decrypt_tree(&key('1'), &from, Some("a"), &part).unwrap();
        assert!(part.join("b/two").exists() && !part.join("empty").exists());
    }

    #[test]
    fn changes_are_noticed() {
        let (dir, _) = tree();
        let from = dir.path().join("encrypted");
        let fails = |key: &Key| {
            let to = tempfile::tempdir().unwrap();
            decrypt_tree(key, &from, None, to.path()).unwrap_err()
        };
        assert!(fails(&key('2')).contains("HS_BACKUP_KEY"));
        let secret = from.join("secret.json.enc");
        let original = fs::read(&secret).unwrap();
        // One bit, a cut end, another file of the same backup, nothing at all.
        let mut bit = original.clone();
        bit[60] ^= 1;
        fs::write(&secret, bit).unwrap();
        fails(&key('1'));
        fs::write(&secret, &original[..original.len() - 21]).unwrap();
        fails(&key('1'));
        fs::copy(from.join("empty.enc"), &secret).unwrap();
        fails(&key('1'));
        fs::remove_file(&secret).unwrap();
        fails(&key('1'));
        assert!(Key::parse("abc").is_err());
    }
}
