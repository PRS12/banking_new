use actix_web::{dev::ServiceRequest, Error};

pub async fn validate_jwt(req: ServiceRequest) -> Result<ServiceRequest, Error> {
    Ok(req)
}
