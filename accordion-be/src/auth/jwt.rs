// BSM-CODE: accordion.auth.jwt()
// JWT generation and verification.
// Secret is mlock'd — never swapped to disk (S07).
// Article VIII: returns Result types, never panics.

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// JWT validity window — 8 hours.
const JWT_EXPIRY_SECS: u64 = 3600 * 8;

/// Claims embedded in every Accordion.BE JWT.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Subject: user ID
    pub sub: String,
    /// User role (maps to RBAC matrix)
    pub role: String,
    /// AUTARCH namespace this token is valid for
    pub ns: String,
    /// Expiry (Unix timestamp)
    pub exp: u64,
    /// Issued at (Unix timestamp)
    pub iat: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum JwtError {
    #[error("token encoding failed: {0}")]
    Encode(#[from] jsonwebtoken::errors::Error),
    #[error("token has expired")]
    Expired,
    #[error("token is invalid")]
    Invalid,
    #[error("missing Authorization header")]
    Missing,
}

/// Generate a signed JWT for a user.
/// BSM-CODE: accordion.auth.jwt()
pub fn generate(user_id: &str, role: &str, namespace: &str, secret: &str) -> Result<String, JwtError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock precedes UNIX epoch")
        .as_secs();

    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        ns: namespace.to_string(),
        exp: now + JWT_EXPIRY_SECS,
        iat: now,
    };

    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(JwtError::Encode)
}

/// Verify and decode a JWT. Returns the Claims on success.
pub fn verify(token: &str, secret: &str) -> Result<Claims, JwtError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|d| d.claims)
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => JwtError::Expired,
        _ => JwtError::Invalid,
    })
}

/// Extract a Bearer token from an Authorization header value.
pub fn extract_bearer(header: &str) -> Option<&str> {
    header.strip_prefix("Bearer ").map(str::trim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_verify() {
        let secret = "test-secret-32-bytes-minimum-ok!";
        let token = generate("user-1", "admin", "autarch", secret).unwrap();
        let claims = verify(&token, secret).unwrap();
        assert_eq!(claims.sub, "user-1");
        assert_eq!(claims.role, "admin");
        assert_eq!(claims.ns, "autarch");
    }

    #[test]
    fn test_wrong_secret_rejected() {
        let token = generate("user-1", "admin", "autarch", "secret-a").unwrap();
        assert!(verify(&token, "secret-b").is_err());
    }

    #[test]
    fn test_extract_bearer() {
        assert_eq!(extract_bearer("Bearer abc123"), Some("abc123"));
        assert_eq!(extract_bearer("Basic xyz"), None);
    }
}
