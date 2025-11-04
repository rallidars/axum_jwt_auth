use axum::{
    body::Body,
    extract::Request,
    http::{self, Response},
    middleware::Next,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};

use crate::app::{db::retrieve_user_by_email, ApiError, ApiResult};

struct User {
    role: Role,
}

enum Role {
    Admin,
    Stuff,
    Common,
}

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub exp: usize,
    pub iat: usize,
    pub email: String,
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    bcrypt::verify(password, hash)
}
pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)?;
    Ok(hash)
}

pub fn encode_jwt(email: String) -> ApiResult<String> {
    let secret: String = "randomStringTypicallyFromEnv".to_string();
    let now = Utc::now();
    let expire: chrono::TimeDelta = Duration::hours(24);
    let exp: usize = (now + expire).timestamp() as usize;
    let iat: usize = now.timestamp() as usize;
    let claim = Claims { iat, exp, email };

    encode(
        &Header::default(),
        &claim,
        &EncodingKey::from_secret(secret.as_ref()),
    )
    .map_err(|_| ApiError::Auth("Unable to encode token"))
}

pub fn decode_jwt(jwt_token: String) -> ApiResult<TokenData<Claims>> {
    let secret = "randomStringTypicallyFromEnv".to_string();
    let result: TokenData<Claims> = decode(
        &jwt_token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    )
    .map_err(|_| ApiError::Auth("Unable to decode token"))?;
    Ok(result)
}

pub async fn auth_middleware(mut req: Request, next: Next) -> ApiResult<Response<Body>> {
    let auth_header = req.headers_mut().get(http::header::AUTHORIZATION);

    let auth_header = match auth_header {
        Some(header) => header
            .to_str()
            .map_err(|_| ApiError::Auth("Empty header is not allowed"))?,
        None => Err(ApiError::Auth("No token found"))?,
    };
    let mut header = auth_header.split_whitespace();
    let (_bearer, token) = (header.next(), header.next());
    let token_data = decode_jwt(token.unwrap().to_string())
        .map_err(|_| ApiError::Auth("Unable to decode token"))?;
    let current_user = retrieve_user_by_email(&token_data.claims.email)
        .ok_or(ApiError::Auth("You are not authorized user"))?;
    req.extensions_mut().insert(current_user);
    Ok(next.run(req).await)
}
