use super::{run_service, ApiError, AppState};
use crate::core::domain::entities::AudioPlayerState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct AudioPlayerRequest {
    pub name: String,
    pub description: String,
    pub data_source: String,
    #[serde(alias = "audio_source")]
    pub audio_source_id: Uuid,
    pub state: Option<AudioPlayerState>,
}

pub async fn create_audio_player(
    State(service): State<AppState>,
    Json(request): Json<AudioPlayerRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let player = run_service(service, move |service| {
        service.create_audio_player(
            request.name,
            request.description,
            request.data_source,
            request.audio_source_id,
        )
    })
    .await?;
    Ok((StatusCode::CREATED, Json(player)))
}

pub async fn list_audio_players(
    State(service): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, |service| service.audio_players()).await?,
    ))
}

pub async fn get_audio_player(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(
        run_service(service, move |service| service.audio_player(id)).await?,
    ))
}

pub async fn update_audio_player(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
    Json(request): Json<AudioPlayerRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let player = run_service(service, move |service| {
        let state = match request.state {
            Some(state) => state,
            None => service.audio_player(id)?.state,
        };
        service.update_audio_player(
            id,
            request.name,
            request.description,
            request.data_source,
            state,
            request.audio_source_id,
        )
    })
    .await?;
    Ok(Json(player))
}

pub async fn delete_audio_player(
    State(service): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    run_service(service, move |service| service.delete_audio_player(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}
