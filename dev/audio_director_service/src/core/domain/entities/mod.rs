mod audio_destination;
mod audio_player;
mod audio_source;
mod audio_zone;
mod campus;

pub use audio_destination::AudioDestination;
pub use audio_player::{AudioPlayer, AudioPlayerState};
pub use audio_source::AudioSource;
pub use audio_zone::AudioZone;
pub use campus::Campus;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::errors::DomainError;
    use uuid::Uuid;

    #[test]
    fn campus_requires_a_name() {
        let result = Campus::new(" ".into(), "Main campus".into());
        assert_eq!(
            result,
            Err(DomainError::Invalid("Campus name is required".into()))
        );
    }

    #[test]
    fn audio_source_starts_with_valid_udp_port() {
        let result = AudioSource::new(
            "Lobby".into(),
            String::new(),
            "127.0.0.1".parse().unwrap(),
            0,
        );
        assert!(matches!(result, Err(DomainError::Invalid(_))));
    }

    #[test]
    fn audio_player_starts_initialized() {
        let player = AudioPlayer::new(
            "Welcome loop".into(),
            String::new(),
            "welcome.wav".into(),
            Uuid::new_v4(),
        )
        .unwrap();
        assert_eq!(player.state, AudioPlayerState::Initialized);
    }
}
