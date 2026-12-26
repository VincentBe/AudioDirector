use super::{run_service, ApiError, AppState};
use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CampusRequest {
    pub name: String,
    pub description: String,
}

pub async fn set_campus(
    State(service): State<AppState>,
    Json(request): Json<CampusRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let campus = run_service(service, move |service| {
        service.set_campus(request.name, request.description)
    })
    .await?;
    Ok((StatusCode::OK, Json(campus)))
}

pub async fn get_campus(State(service): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, |service| service.campus()).await?,
    ))
}
