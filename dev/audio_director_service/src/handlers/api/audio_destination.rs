use super::{run_service, ApiError, AppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use std::net::IpAddr;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct AudioDestinationRequest {
    pub name: String,
    pub description: String,
    #[serde(alias = "audio_zone")]
    pub audio_zone_id: Uuid,
    pub ip_address: IpAddr,
    pub udp_port: u16,
}

pub async fn create_audio_destination(
    State(service): State<AppState>,
    Json(request): Json<AudioDestinationRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let destination = run_service(service, move |service| {
        service.create_audio_destination(
            request.name,
            request.description,
            request.audio_zone_id,
            request.ip_address,
            request.udp_port,
        )
    })
    .await?;
    Ok((StatusCode::CREATED, Json(destination)))
}

pub async fn list_audio_destinations(
    State(service): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, |service| service.audio_destinations()).await?,
    ))
}

pub async fn get_audio_destination(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, move |service| service.audio_destination(id)).await?,
    ))
}

pub async fn update_audio_destination(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
    Json(request): Json<AudioDestinationRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let destination = run_service(service, move |service| {
        service.update_audio_destination(
            id,
            request.name,
            request.description,
            request.audio_zone_id,
            request.ip_address,
            request.udp_port,
        )
    })
    .await?;
    Ok(Json(destination))
}

pub async fn delete_audio_destination(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    run_service(service, move |service| service.delete_audio_destination(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}
