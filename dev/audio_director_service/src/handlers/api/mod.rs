mod audio_destination;
mod audio_player;
mod audio_source;
mod audio_zone;
mod campus;

use crate::core::application::service::AudioDirectorService;
use crate::core::domain::errors::DomainError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::sync::Arc;

pub type AppState = Arc<AudioDirectorService>;

pub async fn run_service<T, F>(service: AppState, operation: F) -> Result<T, ApiError>
where
    T: Send + 'static,
    F: FnOnce(&AudioDirectorService) -> Result<T, DomainError> + Send + 'static,
{
    tokio::task::spawn_blocking(move || operation(&service))
        .await
        .map_err(|error| {
            ApiError(DomainError::Persistence(format!(
                "Service task failed: {error}"
            )))
        })?
        .map_err(ApiError)
}

pub struct ApiError(DomainError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self.0 {
            DomainError::NotFound(_) => StatusCode::NOT_FOUND,
            DomainError::Invalid(_) => StatusCode::BAD_REQUEST,
            DomainError::Persistence(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(json!({ "error": self.0.to_string() }))).into_response()
    }
}

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        Self(error)
    }
}

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok" }))
}

pub use audio_destination::{
    create_audio_destination, delete_audio_destination, get_audio_destination,
    list_audio_destinations, update_audio_destination,
};
pub use audio_player::{
    create_audio_player, delete_audio_player, get_audio_player, list_audio_players,
    update_audio_player,
};
pub use audio_source::{
    create_audio_source, delete_audio_source, get_audio_source, list_audio_sources,
    update_audio_source,
};
pub use audio_zone::{
    create_audio_zone, delete_audio_zone, get_audio_zone, list_audio_zones, update_audio_zone,
};
pub use campus::{get_campus, set_campus};

#[cfg(test)]
mod tests {
    use super::{run_service, AppState};
    use crate::{
        adapters::memory_repository::InMemoryAudioDirectorRepository,
        core::{
            application::{repository::AudioDirectorRepository, service::AudioDirectorService},
            domain::errors::DomainError,
        },
    };
    use std::sync::{Arc, Mutex};

    #[tokio::test]
    async fn runs_sync_service_operations_outside_the_async_runtime() {
        let repository: Arc<Mutex<dyn AudioDirectorRepository>> =
            Arc::new(Mutex::new(InMemoryAudioDirectorRepository::default()));
        let service: AppState = Arc::new(AudioDirectorService::new(repository));

        let value = run_service(service, |_| {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async { Ok::<_, DomainError>(42) })
        })
        .await
        .unwrap_or_else(|_| panic!("service operation failed"));

        assert_eq!(value, 42);
    }
}
