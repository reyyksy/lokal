use hex;
use rand::RngCore;
use scrypt::{scrypt, Params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;

pub const SESSION_TTL_MS: u64 = 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRecord {
    pub username: String,
    pub salt: String,
    pub hash: String,
    pub role: String,
    #[serde(rename = "allowedDirs", default)]
    pub allowed_dirs: Vec<String>,
    #[serde(rename = "createdAt", default)]
    pub created_at: Option<String>,
    #[serde(rename = "updatedAt", default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UserInfo {
    pub username: String,
    pub role: String,
    pub allowed_dirs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub username: String,
    pub created_at: u64,
    pub expires_at: u64,
}

pub enum AuthResult {
    Success(UserInfo),
    Blocked(String),
    Invalid,
}

pub struct AuthStore {
    pub users_file: PathBuf,
    sessions: Mutex<HashMap<String, Session>>,
}

impl AuthStore {
    pub fn new(users_file: PathBuf) -> Self {
        Self {
            users_file,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    pub fn hash_password(password: &str, salt_opt: Option<&str>) -> (String, String) {
        let salt = match salt_opt {
            Some(s) => s.to_string(),
            None => {
                let mut bytes = [0u8; 16];
                rand::thread_rng().fill_bytes(&mut bytes);
                hex::encode(bytes)
            }
        };
        // Node.js crypto.scryptSync default: N=16384 (log_n=14), r=8, p=1, dkLen=64
        let params = Params::new(14, 8, 1, 64).expect("valid scrypt params");
        let mut output = [0u8; 64];
        scrypt(password.as_bytes(), salt.as_bytes(), &params, &mut output)
            .expect("scrypt hashing failed");
        (salt, hex::encode(output))
    }

    pub fn verify_password(password: &str, salt: &str, stored_hash: &str) -> bool {
        let (_, computed_hex) = Self::hash_password(password, Some(salt));
        let Ok(computed_bytes) = hex::decode(&computed_hex) else {
            return false;
        };
        let Ok(stored_bytes) = hex::decode(stored_hash) else {
            return false;
        };
        if computed_bytes.len() != stored_bytes.len() {
            return false;
        }
        computed_bytes.ct_eq(&stored_bytes).into()
    }

    pub fn load_users(&self) -> Vec<UserRecord> {
        if !self.users_file.exists() {
            return Vec::new();
        }
        match fs::read_to_string(&self.users_file) {
            Ok(data) => serde_json::from_str::<Vec<UserRecord>>(&data).unwrap_or_default(),
            Err(e) => {
                eprintln!("Gagal membaca users.json: {}", e);
                Vec::new()
            }
        }
    }

    pub fn save_users(&self, users: &[UserRecord]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(users).map_err(|e| e.to_string())?;
        fs::write(&self.users_file, json).map_err(|e| e.to_string())
    }

    pub fn ensure_default_admin(&self) {
        if self.users_file.exists() {
            let existing = self.load_users();
            if !existing.is_empty() {
                return;
            }
        }
        let _ = self.add_user("admin", "admin123", "admin", Vec::new());
    }

    pub fn get_user_by_username(&self, username: &str) -> Option<UserRecord> {
        let target = username.trim().to_lowercase();
        self.load_users()
            .into_iter()
            .find(|u| u.username.to_lowercase() == target)
    }

    pub fn authenticate_user(&self, username: &str, password: &str) -> AuthResult {
        let Some(user) = self.get_user_by_username(username) else {
            return AuthResult::Invalid;
        };
        if user.role == "blocked" {
            return AuthResult::Blocked("Akun Anda telah dinonaktifkan / diblokir.".to_string());
        }
        if Self::verify_password(password, &user.salt, &user.hash) {
            AuthResult::Success(UserInfo {
                username: user.username,
                role: user.role,
                allowed_dirs: user.allowed_dirs,
            })
        } else {
            AuthResult::Invalid
        }
    }

    pub fn create_session(&self, username: &str) -> String {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        let token = hex::encode(bytes);
        let now = Self::now_ms();
        let mut map = self.sessions.lock().unwrap();
        map.insert(
            token.clone(),
            Session {
                username: username.to_string(),
                created_at: now,
                expires_at: now + SESSION_TTL_MS,
            },
        );
        token
    }

    pub fn get_session(&self, token: &str) -> Option<Session> {
        if token.is_empty() {
            return None;
        }
        let mut map = self.sessions.lock().unwrap();
        let session = map.get(token)?.clone();
        if Self::now_ms() > session.expires_at {
            map.remove(token);
            return None;
        }
        Some(session)
    }

    pub fn destroy_session(&self, token: &str) {
        if !token.is_empty() {
            let mut map = self.sessions.lock().unwrap();
            map.remove(token);
        }
    }

    pub fn add_user(
        &self,
        username: &str,
        password: &str,
        role: &str,
        allowed_dirs: Vec<String>,
    ) -> Result<UserRecord, String> {
        let clean_username = username.trim();
        if clean_username.is_empty() {
            return Err("Username tidak boleh kosong".to_string());
        }
        if password.len() < 4 {
            return Err("Password minimal 4 karakter".to_string());
        }
        let valid_roles = [
            "admin",
            "read_only",
            "dir_read_only",
            "dir_read_write",
            "read_all_write_dir",
            "blocked",
        ];
        if !valid_roles.contains(&role) {
            return Err("Role akses tidak valid".to_string());
        }
        let mut users = self.load_users();
        if users
            .iter()
            .any(|u| u.username.to_lowercase() == clean_username.to_lowercase())
        {
            return Err(format!("Username \"{}\" sudah digunakan", clean_username));
        }
        let (salt, hash) = Self::hash_password(password, None);
        let cleaned_dirs: Vec<String> = allowed_dirs
            .into_iter()
            .map(|d| normalize_rel_path(&d))
            .filter(|d| !d.is_empty())
            .collect();
        let new_user = UserRecord {
            username: clean_username.to_string(),
            salt,
            hash,
            role: role.to_string(),
            allowed_dirs: cleaned_dirs,
            created_at: Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)),
            updated_at: None,
        };
        users.push(new_user.clone());
        self.save_users(&users)?;
        Ok(new_user)
    }

    pub fn update_user_role(
        &self,
        username: &str,
        new_role: &str,
        allowed_dirs: Vec<String>,
    ) -> Result<(), String> {
        let clean_username = username.trim();
        let valid_roles = [
            "admin",
            "read_only",
            "dir_read_only",
            "dir_read_write",
            "read_all_write_dir",
            "blocked",
        ];
        if !valid_roles.contains(&new_role) {
            return Err("Role akses tidak valid".to_string());
        }
        let mut users = self.load_users();
        let Some(user) = users
            .iter_mut()
            .find(|u| u.username.to_lowercase() == clean_username.to_lowercase())
        else {
            return Err(format!("User \"{}\" tidak ditemukan", clean_username));
        };
        user.role = new_role.to_string();
        user.allowed_dirs = allowed_dirs
            .into_iter()
            .map(|d| normalize_rel_path(&d))
            .filter(|d| !d.is_empty())
            .collect();
        user.updated_at = Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
        self.save_users(&users)
    }

    pub fn change_password(&self, username: &str, new_password: &str) -> Result<(), String> {
        let clean_username = username.trim();
        if new_password.len() < 4 {
            return Err("Password minimal 4 karakter".to_string());
        }
        let mut users = self.load_users();
        let Some(user) = users
            .iter_mut()
            .find(|u| u.username.to_lowercase() == clean_username.to_lowercase())
        else {
            return Err(format!("User \"{}\" tidak ditemukan", clean_username));
        };
        let (salt, hash) = Self::hash_password(new_password, None);
        user.salt = salt;
        user.hash = hash;
        user.updated_at = Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
        self.save_users(&users)
    }

    pub fn change_username(&self, old_username: &str, new_username: &str) -> Result<(), String> {
        let old_clean = old_username.trim();
        let new_clean = new_username.trim();
        if new_clean.is_empty() {
            return Err("Username baru tidak boleh kosong".to_string());
        }
        let mut users = self.load_users();
        if users.iter().any(|u| {
            u.username.to_lowercase() == new_clean.to_lowercase()
                && u.username.to_lowercase() != old_clean.to_lowercase()
        }) {
            return Err(format!("Username \"{}\" sudah digunakan", new_clean));
        }
        let Some(user) = users
            .iter_mut()
            .find(|u| u.username.to_lowercase() == old_clean.to_lowercase())
        else {
            return Err(format!("User \"{}\" tidak ditemukan", old_clean));
        };
        user.username = new_clean.to_string();
        user.updated_at = Some(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
        self.save_users(&users)
    }

    pub fn delete_user(&self, username: &str) -> Result<(), String> {
        let clean_username = username.trim();
        let mut users = self.load_users();
        let orig_len = users.len();
        users.retain(|u| u.username.to_lowercase() != clean_username.to_lowercase());
        if users.len() == orig_len {
            return Err(format!("User \"{}\" tidak ditemukan", clean_username));
        }
        self.save_users(&users)
    }
}

pub fn normalize_rel_path(sub_path: &str) -> String {
    sub_path
        .replace('\\', "/")
        .trim_matches('/')
        .to_string()
}

pub fn is_sub_path_or_equal(target: &str, allowed: &str) -> bool {
    let t = normalize_rel_path(target);
    let a = normalize_rel_path(allowed);
    if a.is_empty() {
        return true;
    }
    if t == a {
        return true;
    }
    t.starts_with(&(a + "/"))
}

pub fn is_ancestor_of(target: &str, allowed: &str) -> bool {
    let t = normalize_rel_path(target);
    let a = normalize_rel_path(allowed);
    if t.is_empty() {
        return false;
    }
    a.starts_with(&(t + "/"))
}

pub fn check_user_permission(user: &UserInfo, target_sub_path: &str, action: &str) -> bool {
    if user.role == "blocked" {
        return false;
    }
    let target = normalize_rel_path(target_sub_path);
    let allowed_dirs: Vec<String> = user
        .allowed_dirs
        .iter()
        .map(|d| normalize_rel_path(d))
        .filter(|d| !d.is_empty())
        .collect();

    match user.role.as_str() {
        "admin" => true,
        "read_only" => action == "read",
        "dir_read_only" => {
            if action != "read" {
                return false;
            }
            if target.is_empty() {
                return !allowed_dirs.is_empty();
            }
            allowed_dirs
                .iter()
                .any(|dir| is_sub_path_or_equal(&target, dir) || is_ancestor_of(&target, dir))
        }
        "dir_read_write" => {
            if action == "read" {
                if target.is_empty() {
                    return !allowed_dirs.is_empty();
                }
                return allowed_dirs
                    .iter()
                    .any(|dir| is_sub_path_or_equal(&target, dir) || is_ancestor_of(&target, dir));
            }
            if action == "write" {
                if target.is_empty() {
                    return false;
                }
                return allowed_dirs
                    .iter()
                    .any(|dir| is_sub_path_or_equal(&target, dir));
            }
            false
        }
        "read_all_write_dir" => {
            if action == "read" {
                return true;
            }
            if action == "write" {
                if target.is_empty() {
                    return false;
                }
                return allowed_dirs
                    .iter()
                    .any(|dir| is_sub_path_or_equal(&target, dir));
            }
            false
        }
        _ => false,
    }
}

pub fn resolve_shared_dir(app_dir: &Path) -> PathBuf {
    if let Ok(env_dir) = std::env::var("SHARED_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    app_dir.join("shared")
}
