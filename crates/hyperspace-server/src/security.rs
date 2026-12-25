#![allow(clippy::type_complexity)]

use parking_lot::RwLock;
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserRole {
    Admin,
    ReadWrite,
    ReadOnly,
}

impl UserRole {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "admin" => Some(UserRole::Admin),
            "readwrite" | "read_write" => Some(UserRole::ReadWrite),
            "readonly" | "read_only" => Some(UserRole::ReadOnly),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::Admin => "admin",
            UserRole::ReadWrite => "ReadWrite",
            UserRole::ReadOnly => "ReadOnly",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ApiKeyInfo {
    user_id: String,
    role: UserRole,
    /// Issued through the API. Other keys come from `HYPERSPACE_API_KEY` and are replaced
    /// when it changes. (Versions before 4.3.0 stored only such keys, without this field.)
    #[serde(default)]
    issued: bool,
}

fn key_hash(key: &str) -> String {
    use sha2::Digest;
    hex::encode(sha2::Sha256::digest(key.as_bytes()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GrantEntry {
    owner: String,
    collection: String,
    role: UserRole,
}

/// Name of the database in the data directory.
pub const FILE: &str = "security.db";

const API_KEYS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("api_keys");
const GRANTS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("grants");

struct SecurityRegistry {
    db: Database,
    // key_hash -> key
    api_keys: RwLock<HashMap<String, ApiKeyInfo>>,
    // grantee -> Vec<(owner, collection, role)>
    grants: RwLock<HashMap<String, Vec<(String, String, UserRole)>>>,
}

static REGISTRY: OnceLock<Arc<SecurityRegistry>> = OnceLock::new();

impl SecurityRegistry {
    fn sync_env_key(&self, env_key: Option<&str>) -> Result<(), String> {
        let wanted = env_key.map(key_hash);
        let mut keys = self.api_keys.write();
        let stale: Vec<String> = keys
            .iter()
            .filter(|(hash, info)| !info.issued && Some(*hash) != wanted.as_ref())
            .map(|(hash, _)| hash.clone())
            .collect();
        let info = ApiKeyInfo {
            user_id: "default_admin".to_string(),
            role: UserRole::Admin,
            issued: false,
        };
        let txn = self.db.begin_write().map_err(|e| e.to_string())?;
        {
            let mut table = txn.open_table(API_KEYS_TABLE).map_err(|e| e.to_string())?;
            for hash in &stale {
                table.remove(hash.as_str()).map_err(|e| e.to_string())?;
            }
            if let Some(hash) = &wanted {
                let value = serde_json::to_string(&info).map_err(|e| e.to_string())?;
                table
                    .insert(hash.as_str(), value.as_str())
                    .map_err(|e| e.to_string())?;
            }
        }
        txn.commit().map_err(|e| e.to_string())?;
        for hash in &stale {
            keys.remove(hash);
        }
        if let Some(hash) = wanted {
            keys.insert(hash, info);
        }
        Ok(())
    }

    fn load_cache(&self) {
        // Load API Keys
        let read_txn = self.db.begin_read().unwrap();
        if let Ok(table) = read_txn.open_table(API_KEYS_TABLE) {
            let mut api_keys_guard = self.api_keys.write();
            if let Ok(mut iter) = table.iter() {
                while let Some(Ok((key, val))) = iter.next() {
                    if let Ok(info) = serde_json::from_str::<ApiKeyInfo>(val.value()) {
                        api_keys_guard.insert(key.value().to_string(), info);
                    }
                }
            }
        }

        // Load Grants
        if let Ok(table) = read_txn.open_table(GRANTS_TABLE) {
            let mut grants_guard = self.grants.write();
            if let Ok(mut iter) = table.iter() {
                while let Some(Ok((key, val))) = iter.next() {
                    if let Ok(list) = serde_json::from_str::<Vec<GrantEntry>>(val.value()) {
                        let mapped = list
                            .into_iter()
                            .map(|g| (g.owner, g.collection, g.role))
                            .collect();
                        grants_guard.insert(key.value().to_string(), mapped);
                    }
                }
            }
        }
    }
}

/// Copies the open database at `from` in a committed state.
pub fn copy_to(from: &Path, to: &Path) -> Result<(), String> {
    let copy = || crate::storage_util::copy_tree(from, to).map_err(|e| e.to_string());
    let Some(registry) = REGISTRY.get() else {
        return copy();
    };
    // Nobody else can write while this transaction is open.
    let txn = registry.db.begin_write().map_err(|e| e.to_string())?;
    let result = copy();
    txn.abort().map_err(|e| e.to_string())?;
    result
}

pub fn init(data_dir: &Path) {
    // The data directory may not exist yet (fresh container / CI): create it first.
    std::fs::create_dir_all(data_dir).expect("Failed to create data directory");
    let db_path = data_dir.join(FILE);

    // Open or create the redb v4 database.
    // A file of an older redb version cannot be read; it is kept under another name.
    let db = match Database::create(&db_path) {
        Ok(db) => db,
        Err(redb::DatabaseError::UpgradeRequired(_)) => {
            let kept = data_dir.join("security.db.old-format");
            tracing::error!(
                "security.db has an unsupported old format: moved to {}. Issue API keys and grants again",
                kept.display()
            );
            std::fs::rename(&db_path, &kept).expect("Failed to move legacy security.db");
            Database::create(&db_path)
                .expect("Failed to create fresh security database after upgrade")
        }
        Err(e) => {
            panic!("Failed to open security database: {e:?}");
        }
    };

    // Ensure tables are initialized
    {
        let write_txn = db.begin_write().unwrap();
        {
            let _ = write_txn.open_table(API_KEYS_TABLE).unwrap();
            let _ = write_txn.open_table(GRANTS_TABLE).unwrap();
        }
        write_txn.commit().unwrap();
    }

    let registry = Arc::new(SecurityRegistry {
        db,
        api_keys: RwLock::new(HashMap::new()),
        grants: RwLock::new(HashMap::new()),
    });

    registry.load_cache();

    // The environment is the source of truth for its key: a rotated or removed key stops
    // working at once.
    let env_key = std::env::var("HYPERSPACE_API_KEY")
        .ok()
        .filter(|k| !k.is_empty());
    registry
        .sync_env_key(env_key.as_deref())
        .expect("Failed to update the API key registry");

    REGISTRY.set(registry).ok();
}

/// Whether any API key exists.
pub fn has_keys() -> bool {
    REGISTRY
        .get()
        .is_some_and(|r| !r.api_keys.read().is_empty())
}

/// Owner and role of a key. Only hashes are kept in memory.
pub fn validate_raw_key(raw_key: &str) -> Option<(String, UserRole)> {
    let guard = REGISTRY.get()?.api_keys.read();
    let info = guard.get(&key_hash(raw_key))?;
    Some((info.user_id.clone(), info.role))
}

pub fn check_access(user_id: &str, owner: &str, collection: &str, required: UserRole) -> bool {
    // 1. Owner always has access
    if user_id == owner {
        return true;
    }

    // 2. Global admin always has access
    if user_id == "default_admin" {
        return true;
    }

    // 3. Check grants
    if let Some(registry) = REGISTRY.get() {
        {
            let guard = registry.grants.read();
            if let Some(list) = guard.get(user_id) {
                for (o, c, role) in list {
                    if o == owner && c == collection {
                        match (role, required) {
                            (UserRole::Admin, _) => return true,
                            (UserRole::ReadWrite, UserRole::ReadWrite) => return true,
                            (UserRole::ReadWrite, UserRole::ReadOnly) => return true,
                            (UserRole::ReadOnly, UserRole::ReadOnly) => return true,
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    false
}

/// A key as shown to administrators; the key itself is only returned when it is issued.
#[derive(Debug, Clone, Serialize)]
pub struct ApiKeySummary {
    pub id: String,
    pub user_id: String,
    pub role: &'static str,
    /// `false` for the key from `HYPERSPACE_API_KEY`.
    pub issued: bool,
}

/// Collections are stored as `{user}_{collection}`, so an underscore in a user id would let
/// two users meet in one name.
fn check_new_user(user_id: &str, role: UserRole) -> Result<(), String> {
    if user_id == "default_admin" {
        return if role == UserRole::Admin {
            Ok(())
        } else {
            Err("default_admin reaches every collection; use another user id".into())
        };
    }
    let valid = !user_id.is_empty()
        && user_id.len() <= 64
        && user_id != "default"
        && user_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.'))
        && !user_id.starts_with('.');
    if valid {
        Ok(())
    } else {
        Err("user_id must be 1-64 letters, digits, '-' or '.' (and not 'default')".into())
    }
}

/// Issues a key and returns it together with its id.
pub fn issue_api_key(user_id: &str, role: UserRole) -> Result<(String, String), String> {
    check_new_user(user_id, role)?;
    let registry = REGISTRY.get().ok_or("Security registry not initialized")?;
    let key = format!(
        "hs_{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let hash = key_hash(&key);
    let info = ApiKeyInfo {
        user_id: user_id.to_string(),
        role,
        issued: true,
    };
    let value = serde_json::to_string(&info).map_err(|e| e.to_string())?;
    let mut keys = registry.api_keys.write();
    let txn = registry.db.begin_write().map_err(|e| e.to_string())?;
    txn.open_table(API_KEYS_TABLE)
        .map_err(|e| e.to_string())?
        .insert(hash.as_str(), value.as_str())
        .map_err(|e| e.to_string())?;
    txn.commit().map_err(|e| e.to_string())?;
    let id = hash[..16].to_string();
    keys.insert(hash, info);
    Ok((id, key))
}

pub fn list_api_keys() -> Vec<ApiKeySummary> {
    let Some(registry) = REGISTRY.get() else {
        return Vec::new();
    };
    let mut keys: Vec<ApiKeySummary> = registry
        .api_keys
        .read()
        .iter()
        .map(|(hash, info)| ApiKeySummary {
            id: hash[..16].to_string(),
            user_id: info.user_id.clone(),
            role: info.role.as_str(),
            issued: info.issued,
        })
        .collect();
    keys.sort_by(|a, b| (&a.user_id, &a.id).cmp(&(&b.user_id, &b.id)));
    keys
}

/// Revokes an issued key; it stops working immediately. `false` if there is none.
pub fn revoke_api_key(id: &str) -> Result<bool, String> {
    let registry = REGISTRY.get().ok_or("Security registry not initialized")?;
    let mut keys = registry.api_keys.write();
    let Some(hash) = keys
        .iter()
        .find(|(hash, info)| info.issued && id.len() == 16 && hash.starts_with(id))
        .map(|(hash, _)| hash.clone())
    else {
        return Ok(false);
    };
    let txn = registry.db.begin_write().map_err(|e| e.to_string())?;
    txn.open_table(API_KEYS_TABLE)
        .map_err(|e| e.to_string())?
        .remove(hash.as_str())
        .map_err(|e| e.to_string())?;
    txn.commit().map_err(|e| e.to_string())?;
    keys.remove(&hash);
    Ok(true)
}

pub fn grant_access(
    owner: &str,
    collection: &str,
    grantee: &str,
    privilege: UserRole,
) -> Result<(), String> {
    let registry = REGISTRY.get().ok_or("Security registry not initialized")?;

    let write_txn = registry.db.begin_write().map_err(|e| e.to_string())?;
    let mut table = write_txn
        .open_table(GRANTS_TABLE)
        .map_err(|e| e.to_string())?;
    let mut list = if let Some(val) = table.get(grantee).map_err(|e| e.to_string())? {
        serde_json::from_str::<Vec<GrantEntry>>(val.value()).unwrap_or_default()
    } else {
        Vec::new()
    };

    // Remove existing grant if any
    list.retain(|g| !(g.owner == owner && g.collection == collection));

    list.push(GrantEntry {
        owner: owner.to_string(),
        collection: collection.to_string(),
        role: privilege,
    });

    let val_str = serde_json::to_string(&list).map_err(|e| e.to_string())?;
    table
        .insert(grantee, val_str.as_str())
        .map_err(|e| e.to_string())?;
    drop(table);
    write_txn.commit().map_err(|e| e.to_string())?;

    // Update cache
    let mapped = list
        .into_iter()
        .map(|g| (g.owner, g.collection, g.role))
        .collect();
    registry.grants.write().insert(grantee.to_string(), mapped);
    Ok(())
}

pub fn revoke_access(owner: &str, collection: &str, grantee: &str) -> Result<(), String> {
    let registry = REGISTRY.get().ok_or("Security registry not initialized")?;

    let write_txn = registry.db.begin_write().map_err(|e| e.to_string())?;
    let mut table = write_txn
        .open_table(GRANTS_TABLE)
        .map_err(|e| e.to_string())?;
    let mut list = if let Some(val) = table.get(grantee).map_err(|e| e.to_string())? {
        serde_json::from_str::<Vec<GrantEntry>>(val.value()).unwrap_or_default()
    } else {
        Vec::new()
    };

    list.retain(|g| !(g.owner == owner && g.collection == collection));

    let val_str = serde_json::to_string(&list).map_err(|e| e.to_string())?;
    if list.is_empty() {
        let _ = table.remove(grantee);
    } else {
        table
            .insert(grantee, val_str.as_str())
            .map_err(|e| e.to_string())?;
    }
    drop(table);
    write_txn.commit().map_err(|e| e.to_string())?;

    // Update cache
    if list.is_empty() {
        registry.grants.write().remove(grantee);
    } else {
        let mapped = list
            .into_iter()
            .map(|g| (g.owner, g.collection, g.role))
            .collect();
        registry.grants.write().insert(grantee.to_string(), mapped);
    }
    Ok(())
}

pub fn list_grants(owner: &str, collection: &str) -> Vec<(String, UserRole)> {
    let mut results = Vec::new();
    if let Some(registry) = REGISTRY.get() {
        {
            let guard = registry.grants.read();
            for (grantee, list) in guard.iter() {
                for (o, c, role) in list {
                    if o == owner && c == collection {
                        results.push((grantee.clone(), *role));
                    }
                }
            }
        }
    }
    results
}

pub fn list_shared_collections(grantee: &str) -> Vec<(String, String, UserRole)> {
    if let Some(registry) = REGISTRY.get() {
        {
            let guard = registry.grants.read();
            if let Some(list) = guard.get(grantee) {
                return list.clone();
            }
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry(dir: &Path) -> SecurityRegistry {
        let db = Database::create(dir.join("security.db")).unwrap();
        let txn = db.begin_write().unwrap();
        txn.open_table(API_KEYS_TABLE).unwrap();
        txn.open_table(GRANTS_TABLE).unwrap();
        txn.commit().unwrap();
        let registry = SecurityRegistry {
            db,
            api_keys: RwLock::default(),
            grants: RwLock::default(),
        };
        registry.load_cache();
        registry
    }

    #[test]
    fn rotating_the_env_key_revokes_the_old_one_only() {
        let dir = tempfile::tempdir().unwrap();
        let hashes = |r: &SecurityRegistry| {
            let mut h: Vec<String> = r.api_keys.read().keys().cloned().collect();
            h.sort();
            h
        };
        {
            let r = registry(dir.path());
            // Written by an older version: no `issued` field.
            let txn = r.db.begin_write().unwrap();
            txn.open_table(API_KEYS_TABLE)
                .unwrap()
                .insert(
                    key_hash("old").as_str(),
                    r#"{"user_id":"default_admin","role":"Admin"}"#,
                )
                .unwrap();
            txn.open_table(API_KEYS_TABLE)
                .unwrap()
                .insert(
                    key_hash("tenant").as_str(),
                    r#"{"user_id":"a","role":"ReadOnly","issued":true}"#,
                )
                .unwrap();
            txn.commit().unwrap();
            r.load_cache();
            r.sync_env_key(Some("new")).unwrap();
        }
        let r = registry(dir.path());
        let mut want = vec![key_hash("new"), key_hash("tenant")];
        want.sort();
        assert_eq!(hashes(&r), want);
        r.sync_env_key(None).unwrap();
        assert_eq!(hashes(&r), vec![key_hash("tenant")]);
    }

    #[test]
    fn user_ids_cannot_collide() {
        assert!(check_new_user("acme-1", UserRole::ReadWrite).is_ok());
        assert!(check_new_user("default_admin", UserRole::Admin).is_ok());
        for bad in ["", "a_b", "default", "../x", "a/b", "default_admin"] {
            assert!(check_new_user(bad, UserRole::ReadWrite).is_err(), "{bad}");
        }
    }
}
