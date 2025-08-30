use axum::{extract::State, http::StatusCode, response::Json};
use bcrypt::{DEFAULT_COST, hash, verify};

use crate::{AppState, db::*, models::*};

pub async fn register_user(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    if request.username.trim().is_empty() || request.password.len() < 8 {
        return Ok(Json(AuthResponse {
            success: false,
            message: "Invalid username or password too short".to_string(),
            user_id: None,
            session_token: None,
        }));
    }

    let password_hash =
        hash(request.password, DEFAULT_COST).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match create_user(&state.db, &request.username, &password_hash).await {
        Ok(user_id) => {
            let session_token = create_session(&state.db, user_id)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(Json(AuthResponse {
                success: true,
                message: "User registered successfully".to_string(),
                user_id: Some(user_id),
                session_token: Some(session_token),
            }))
        }
        Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            Ok(Json(AuthResponse {
                success: false,
                message: "Username already exists".to_string(),
                user_id: None,
                session_token: None,
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn login_user(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    match get_user_by_username(&state.db, &request.username).await {
        Ok(Some((user_id, stored_hash))) => {
            if verify(&request.password, &stored_hash).unwrap_or(false) {
                let session_token = create_session(&state.db, user_id)
                    .await
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

                Ok(Json(AuthResponse {
                    success: true,
                    message: "Login successful".to_string(),
                    user_id: Some(user_id),
                    session_token: Some(session_token),
                }))
            } else {
                Ok(Json(AuthResponse {
                    success: false,
                    message: "Invalid credentials".to_string(),
                    user_id: None,
                    session_token: None,
                }))
            }
        }
        Ok(None) => Ok(Json(AuthResponse {
            success: false,
            message: "Invalid credentials".to_string(),
            user_id: None,
            session_token: None,
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
