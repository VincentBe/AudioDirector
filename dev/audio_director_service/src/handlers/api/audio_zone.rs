use super::{run_service, ApiError, AppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct AudioZoneRequest {
    pub name: String,
    pub description: String,
    pub campus_id: Uuid,
}

pub async fn create_audio_zone(
    State(service): State<AppState>,
    Json(request): Json<AudioZoneRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let zone = run_service(service, move |service| {
        service.create_audio_zone(request.name, request.description, request.campus_id)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(zone)))
}

pub async fn list_audio_zones(
    State(service): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, |service| service.audio_zones()).await?,
    ))
}

pub async fn get_audio_zone(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, move |service| service.audio_zone(id)).await?,
    ))
}

pub async fn update_audio_zone(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
    Json(request): Json<AudioZoneRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let zone = run_service(service, move |service| {
        service.update_audio_zone(id, request.name, request.description, request.campus_id)
    })
    .await?;
    Ok(Json(zone))
}

pub async fn delete_audio_zone(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    run_service(service, move |service| service.delete_audio_zone(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}
