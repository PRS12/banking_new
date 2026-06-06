use actix_web::{web, App, HttpServer};
use escrow_backend::{config::Config, db, handlers};

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .json()
        .init();

    let config = Config::from_env()?;
    let pool = db::connect(&config.database_url).await?;
    let bind_addr = format!("{}:{}", config.app_host, config.app_port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(config.clone()))
            .app_data(web::Data::new(pool.clone()))
            .service(handlers::health)
            .configure(handlers::escrow::routes)
            .configure(handlers::auth::routes)
    })
    .bind(bind_addr)?
    .run()
    .await?;

    Ok(())
}
