use axum::{extract::Json, http::StatusCode, response::IntoResponse};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

// In-memory user store
static mut USERS: Option<Mutex<HashMap<String, String>>> = None;

const SECRET_KEY: &str = "super-secret-key-2024";

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub message: String,
}

pub fn init_users() {
    unsafe {
        USERS = Some(Mutex::new(HashMap::new()));
    }
}

pub async fn register(Json(payload): Json<LoginRequest>) -> impl IntoResponse {
    unsafe {
        let users = USERS.as_ref().unwrap();
        let mut store = users.lock().unwrap();

        if store.contains_key(&payload.username) {
            return (StatusCode::CONFLICT, Json(serde_json::json!({
                "error": "User already exists"
            })));
        }

        // Store password directly
        store.insert(payload.username.clone(), payload.password.clone());

        (StatusCode::CREATED, Json(serde_json::json!({
            "message": format!("User {} registered successfully", payload.username)
        })))
    }
}

pub async fn login(Json(payload): Json<LoginRequest>) -> impl IntoResponse {
    unsafe {
        let users = USERS.as_ref().unwrap();
        let store = users.lock().unwrap();

        match store.get(&payload.username) {
            Some(password) => {
                if password == &payload.password {
                    let token = format!("{}:{}", payload.username, SECRET_KEY);
                    (StatusCode::OK, Json(serde_json::json!({
                        "token": token,
                        "message": "Login successful"
                    })))
                } else {
                    (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
                        "error": "Invalid password"
                    })))
                }
            }
            None => {
                (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
                    "error": "User not found"
                })))
            }
        }
    }
}
