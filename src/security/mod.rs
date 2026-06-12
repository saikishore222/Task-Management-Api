use bcrypt::{DEFAULT_COST, hash, verify};
use sha2::{Digest, Sha256};

use crate::errors::{AppError, AppResult};

pub fn hash_password(password: &str) -> AppResult<String> {
    hash(password, DEFAULT_COST).map_err(|e| AppError::Internal(format!("password hash failed: {e}")))
}

pub fn verify_password(password: &str, password_hash: &str) -> AppResult<bool> {
    Ok(verify(password, password_hash).unwrap_or(false))
}

pub fn hash_verification_code(code: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(code.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn verify_verification_code(code: &str, code_hash: &str) -> bool {
    hash_verification_code(code) == code_hash
}

pub fn generate_verification_code() -> String {
    format!("{:06}", rand::random_range(0..1_000_000))
}
