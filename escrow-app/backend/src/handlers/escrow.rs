use actix_web::{get, post, web, HttpResponse};
use sqlx::PgPool;

use crate::{
    dto::escrow::{CreateEscrowRequest, EscrowResponse},
    services::escrow::EscrowService,
};

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/escrows")
            .service(create_escrow)
            .service(list_escrows),
    );
}

#[post("")]
async fn create_escrow(
    pool: web::Data<PgPool>,
    payload: web::Json<CreateEscrowRequest>,
) -> actix_web::Result<HttpResponse> {
    let service = EscrowService::new(pool.get_ref().clone());
    let escrow = service.create(payload.into_inner()).await?;
    Ok(HttpResponse::Accepted().json(EscrowResponse::from(escrow)))
}

#[get("")]
async fn list_escrows(pool: web::Data<PgPool>) -> actix_web::Result<HttpResponse> {
    let service = EscrowService::new(pool.get_ref().clone());
    let escrows = service.list_open().await?;
    Ok(HttpResponse::Ok().json(
        escrows
            .into_iter()
            .map(EscrowResponse::from)
            .collect::<Vec<_>>(),
    ))
}
