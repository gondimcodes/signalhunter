use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: u64, // ID do usuário
    pub username: String,
    pub role: String, // 'admin', 'operator', 'viewer'
    pub exp: usize,   // Timestamp de expiração
    pub iat: usize,   // Timestamp de emissão
}

pub struct AuthManager {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    expiration_hours: i64,
}

impl AuthManager {
    pub fn new(secret: &str, expiration_hours: i64) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            expiration_hours,
        }
    }

    pub fn create_token(
        &self,
        user_id: u64,
        username: &str,
        role: &str,
    ) -> Result<String, Box<dyn Error + Send + Sync>> {
        let now = Utc::now();
        let exp = now + Duration::hours(self.expiration_hours);

        let claims = Claims {
            sub: user_id,
            username: username.to_string(),
            role: role.to_string(),
            exp: exp.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        let token = encode(&Header::new(Algorithm::HS384), &claims, &self.encoding_key)?;
        Ok(token)
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, Box<dyn Error + Send + Sync>> {
        let mut validation = Validation::new(Algorithm::HS384);
        validation.algorithms = vec![Algorithm::HS384, Algorithm::HS256];
        validation.validate_exp = true;
        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)?;
        Ok(token_data.claims)
    }

    pub fn hash_password(password: &str) -> Result<String, Box<dyn Error + Send + Sync>> {
        let hash = bcrypt::hash(password, 12)?;
        Ok(hash)
    }

    pub fn verify_password(password: &str, hash: &str) -> bool {
        bcrypt::verify(password, hash).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwt_uses_hs384_and_accepts_legacy_hs256() {
        let secret = "signalhunter-cnsa20-jwt-secret-384bits";
        let mgr = AuthManager::new(secret, 2);
        let token = mgr
            .create_token(10, "daemon", "admin")
            .expect("Geração de JWT HS384 deve funcionar");
        let header = jsonwebtoken::decode_header(&token).expect("Header JWT deve ser válido");
        assert_eq!(header.alg, Algorithm::HS384);

        let claims = mgr
            .verify_token(&token)
            .expect("Validação HS384 deve ter sucesso");
        assert_eq!(claims.sub, 10);
        assert_eq!(claims.username, "daemon");

        let now = Utc::now();
        let legacy_claims = Claims {
            sub: 11,
            username: "legacy_op".to_string(),
            role: "operator".to_string(),
            exp: (now + Duration::hours(2)).timestamp() as usize,
            iat: now.timestamp() as usize,
        };
        let legacy_token = encode(
            &Header::new(Algorithm::HS256),
            &legacy_claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .expect("Token legado HS256 para teste");
        let verified_legacy = mgr
            .verify_token(&legacy_token)
            .expect("Token legado HS256 deve continuar aceito na transição");
        assert_eq!(verified_legacy.sub, 11);

        let wrong_mgr = AuthManager::new("wrong-secret-key", 2);
        assert!(wrong_mgr.verify_token(&token).is_err());
    }
}
