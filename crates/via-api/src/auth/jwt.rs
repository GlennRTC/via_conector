use crate::error::ApiError;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
}

pub fn encode_token(
    user_id: Uuid,
    role: &str,
    secret: &str,
    expiry_secs: u64,
) -> Result<String, ApiError> {
    let now = jsonwebtoken::get_current_timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        role: role.to_owned(),
        iat: now,
        exp: now + expiry_secs as usize,
    };
    jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| ApiError::Internal(format!("jwt encode: {e}")))
}

pub fn decode_token(token: &str, secret: &str) -> Result<Claims, ApiError> {
    let mut validation = Validation::default();
    validation.leeway = 0;
    jsonwebtoken::decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &validation)
        .map(|data| data.claims)
        .map_err(|_| ApiError::Unauthorized)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "test-secret-that-is-at-least-32-chars!!";

    #[test]
    fn encode_decode_roundtrip() {
        let id = Uuid::new_v4();
        let token = encode_token(id, "admin", SECRET, 3600).unwrap();
        let claims = decode_token(&token, SECRET).unwrap();
        assert_eq!(claims.sub, id);
        assert_eq!(claims.role, "admin");
    }

    #[test]
    fn expired_token_returns_error() {
        let id = Uuid::new_v4();
        // expiry_secs = 0 produces a token that expires immediately
        let token = encode_token(id, "admin", SECRET, 0).unwrap();
        // Give the timestamp 1 second to definitely expire
        std::thread::sleep(std::time::Duration::from_secs(1));
        let result = decode_token(&token, SECRET);
        assert!(matches!(result, Err(ApiError::Unauthorized)));
    }
}
