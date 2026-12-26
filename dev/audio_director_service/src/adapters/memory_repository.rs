use crate::core::application::repository::AudioDirectorRepository;
use crate::core::domain::{
    entities::{AudioDestination, AudioPlayer, AudioSource, AudioZone, Campus},
    errors::DomainError,
};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Default)]
pub struct InMemoryAudioDirectorRepository {
    campus: Option<Campus>,
    audio_sources: HashMap<Uuid, AudioSource>,
    audio_players: HashMap<Uuid, AudioPlayer>,
    audio_zones: HashMap<Uuid, AudioZone>,
    audio_destinations: HashMap<Uuid, AudioDestination>,
}

impl AudioDirectorRepository for InMemoryAudioDirectorRepository {
    fn campus(&self) -> Result<Campus, DomainError> {
        self.campus
            .clone()
            .ok_or_else(|| DomainError::NotFound("Campus".into()))
    }

    fn save_campus(&mut self, campus: Campus) -> Result<Campus, DomainError> {
        self.campus = Some(campus.clone());
        Ok(campus)
    }

    fn audio_sources(&self) -> Result<Vec<AudioSource>, DomainError> {
        Ok(self.audio_sources.values().cloned().collect())
    }

    fn save_audio_source(&mut self, source: AudioSource) -> Result<AudioSource, DomainError> {
        self.audio_sources.insert(source.id, source.clone());
        Ok(source)
    }

    fn audio_source(&self, id: Uuid) -> Result<AudioSource, DomainError> {
        self.audio_sources
            .get(&id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("Audio source {id}")))
    }

    fn delete_audio_source(&mut self, id: Uuid) -> Result<(), DomainError> {
        self.audio_sources
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| DomainError::NotFound(format!("Audio source {id}")))
    }

    fn audio_players(&self) -> Result<Vec<AudioPlayer>, DomainError> {
        Ok(self.audio_players.values().cloned().collect())
    }

    fn save_audio_player(&mut self, player: AudioPlayer) -> Result<AudioPlayer, DomainError> {
        self.audio_players.insert(player.id, player.clone());
        Ok(player)
    }

    fn audio_player(&self, id: Uuid) -> Result<AudioPlayer, DomainError> {
        self.audio_players
            .get(&id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("Audio player {id}")))
    }

    fn delete_audio_player(&mut self, id: Uuid) -> Result<(), DomainError> {
        self.audio_players
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| DomainError::NotFound(format!("Audio player {id}")))
    }

    fn audio_zones(&self) -> Result<Vec<AudioZone>, DomainError> {
        Ok(self.audio_zones.values().cloned().collect())
    }

    fn save_audio_zone(&mut self, zone: AudioZone) -> Result<AudioZone, DomainError> {
        self.audio_zones.insert(zone.id, zone.clone());
        Ok(zone)
    }

    fn audio_zone(&self, id: Uuid) -> Result<AudioZone, DomainError> {
        self.audio_zones
            .get(&id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("Audio zone {id}")))
    }

    fn delete_audio_zone(&mut self, id: Uuid) -> Result<(), DomainError> {
        self.audio_zones
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| DomainError::NotFound(format!("Audio zone {id}")))
    }

    fn audio_destinations(&self) -> Result<Vec<AudioDestination>, DomainError> {
        Ok(self.audio_destinations.values().cloned().collect())
    }

    fn save_audio_destination(
        &mut self,
        destination: AudioDestination,
    ) -> Result<AudioDestination, DomainError> {
        self.audio_destinations
            .insert(destination.id, destination.clone());
        Ok(destination)
    }

    fn audio_destination(&self, id: Uuid) -> Result<AudioDestination, DomainError> {
        self.audio_destinations
            .get(&id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("Audio destination {id}")))
    }

    fn delete_audio_destination(&mut self, id: Uuid) -> Result<(), DomainError> {
        self.audio_destinations
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| DomainError::NotFound(format!("Audio destination {id}")))
    }
}
