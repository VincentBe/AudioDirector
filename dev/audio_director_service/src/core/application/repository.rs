use crate::core::domain::{
    entities::{AudioDestination, AudioPlayer, AudioSource, AudioZone, Campus},
    errors::DomainError,
};
use uuid::Uuid;

pub trait AudioDirectorRepository: Send + Sync {
    fn campus(&self) -> Result<Campus, DomainError>;
    fn save_campus(&mut self, campus: Campus) -> Result<Campus, DomainError>;

    fn audio_sources(&self) -> Result<Vec<AudioSource>, DomainError>;
    fn save_audio_source(&mut self, source: AudioSource) -> Result<AudioSource, DomainError>;
    fn audio_source(&self, id: Uuid) -> Result<AudioSource, DomainError>;
    fn delete_audio_source(&mut self, id: Uuid) -> Result<(), DomainError>;

    fn audio_players(&self) -> Result<Vec<AudioPlayer>, DomainError>;
    fn save_audio_player(&mut self, player: AudioPlayer) -> Result<AudioPlayer, DomainError>;
    fn audio_player(&self, id: Uuid) -> Result<AudioPlayer, DomainError>;
    fn delete_audio_player(&mut self, id: Uuid) -> Result<(), DomainError>;

    fn audio_zones(&self) -> Result<Vec<AudioZone>, DomainError>;
    fn save_audio_zone(&mut self, zone: AudioZone) -> Result<AudioZone, DomainError>;
    fn audio_zone(&self, id: Uuid) -> Result<AudioZone, DomainError>;
    fn delete_audio_zone(&mut self, id: Uuid) -> Result<(), DomainError>;

    fn audio_destinations(&self) -> Result<Vec<AudioDestination>, DomainError>;
    fn save_audio_destination(
        &mut self,
        destination: AudioDestination,
    ) -> Result<AudioDestination, DomainError>;
    fn audio_destination(&self, id: Uuid) -> Result<AudioDestination, DomainError>;
    fn delete_audio_destination(&mut self, id: Uuid) -> Result<(), DomainError>;
}
