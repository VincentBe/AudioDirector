use crate::{
    adapters::{
        memory_repository::InMemoryAudioDirectorRepository,
        postgres_repository::PostgresAudioDirectorRepository,
    },
    core::{
        application::{repository::AudioDirectorRepository, service::AudioDirectorService},
        domain::errors::DomainError,
    },
    handlers::api,
};
use axum::{routing::get, Router};
use std::sync::{Arc, Mutex};

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let repository: Arc<Mutex<dyn AudioDirectorRepository>> =
        if let Ok(connection_string) = std::env::var("DATABASE_URL") {
            if connection_string.trim().is_empty() {
                return Err(
                    DomainError::Invalid("DATABASE_URL must not be empty when set".into()).into(),
                );
            }
            let repository = tokio::task::spawn_blocking(move || {
                PostgresAudioDirectorRepository::connect(&connection_string)
            })
            .await??;
            Arc::new(Mutex::new(repository))
        } else {
            Arc::new(Mutex::new(InMemoryAudioDirectorRepository::default()))
        };
    let service = Arc::new(AudioDirectorService::new(repository));

    let app = Router::new()
        .route("/health", get(api::health))
        .route("/campus", get(api::get_campus).post(api::set_campus))
        .route(
            "/audio-sources",
            get(api::list_audio_sources).post(api::create_audio_source),
        )
        .route(
            "/audio-sources/{id}",
            get(api::get_audio_source)
                .put(api::update_audio_source)
                .delete(api::delete_audio_source),
        )
        .route(
            "/audio-zones",
            get(api::list_audio_zones).post(api::create_audio_zone),
        )
        .route(
            "/audio-zones/{id}",
            get(api::get_audio_zone)
                .put(api::update_audio_zone)
                .delete(api::delete_audio_zone),
        )
        .route(
            "/audio-destinations",
            get(api::list_audio_destinations).post(api::create_audio_destination),
        )
        .route(
            "/audio-destinations/{id}",
            get(api::get_audio_destination)
                .put(api::update_audio_destination)
                .delete(api::delete_audio_destination),
        )
        .route(
            "/audio-players",
            get(api::list_audio_players).post(api::create_audio_player),
        )
        .route(
            "/audio-players/{id}",
            get(api::get_audio_player)
                .put(api::update_audio_player)
                .delete(api::delete_audio_player),
        )
        .with_state(service);

    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let address = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("Audio Director service listening on http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}
