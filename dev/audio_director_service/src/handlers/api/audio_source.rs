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
pub struct AudioSourceRequest {
    pub name: String,
    pub description: String,
    pub ip_address: IpAddr,
    pub udp_port: u16,
}

pub async fn create_audio_source(
    State(service): State<AppState>,
    Json(request): Json<AudioSourceRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let source = run_service(service, move |service| {
        service.create_audio_source(
            request.name,
            request.description,
            request.ip_address,
            request.udp_port,
        )
    })
    .await?;
    Ok((StatusCode::CREATED, Json(source)))
}

pub async fn list_audio_sources(
    State(service): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, |service| service.audio_sources()).await?,
    ))
}

pub async fn get_audio_source(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, move |service| service.audio_source(id)).await?,
    ))
}

pub async fn update_audio_source(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
    Json(request): Json<AudioSourceRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let source = run_service(service, move |service| {
        service.update_audio_source(
            id,
            request.name,
            request.description,
            request.ip_address,
            request.udp_port,
        )
    })
    .await?;
    Ok(Json(source))
}

pub async fn delete_audio_source(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    run_service(service, move |service| service.delete_audio_source(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}
