use axum::Json;
use serde::Deserialize;

use crate::app::{
    auth::{encode_jwt, verify_password},
    db::retrieve_user_by_email,
    ApiError, ApiResult,
};

#[derive(Deserialize)]
pub struct SignInData {
    pub email: String,
    pub password: String,
}

pub async fn sign_in(Json(user_data): Json<SignInData>) -> ApiResult<Json<String>> {
    let user =
        retrieve_user_by_email(&user_data.email).ok_or(ApiError::Auth("Invalid user data"))?;

    if !verify_password(&user_data.password, &user.password_hash)
        .map_err(|_| ApiError::Auth("Invalid user data"))?
    {
        return Err(ApiError::Auth("Invalid user data")); // Password verification failed, return unauthorized status
    }

    let token = encode_jwt(user.email)?; // Handle JWT encoding errors

    Ok(Json(token))
}
