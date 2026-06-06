use actix_web::{post, web, HttpResponse, Scope};

use crate::dto::auth::LoginRequest;

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/api/auth").service(login));
}

#[post("/login")]
async fn login(payload: web::Json<LoginRequest>) -> actix_web::Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "wallet_address": payload.wallet_address,
        "token": "dev-token"
    })))
}

#[allow(dead_code)]
fn _scope() -> Scope {
    web::scope("/api/auth")
}
