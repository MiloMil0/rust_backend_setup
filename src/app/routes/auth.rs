use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use utoipa::{ToSchema};

#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, ToSchema)]
pub struct LoginResponse {
    pub token: String,
}

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 401, description = "Invalid credentials")
    )
)]
pub async fn login(
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    if payload.email == "test@example.com" && payload.password == "password" {
        Ok(Json(LoginResponse {
            token: "fake-jwt-token".to_string(),
        }))
    } else {
        Err((StatusCode::UNAUTHORIZED, "Invalid email or password".to_string()))
    }
}