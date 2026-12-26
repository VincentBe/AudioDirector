use super::AudioDirectorService;
use crate::core::domain::{
    entities::{AudioPlayer, AudioPlayerState},
    errors::DomainError,
};
use uuid::Uuid;

impl AudioDirectorService {
    pub fn create_audio_player(
        &self,
        name: String,
        description: String,
        data_source: String,
        audio_source_id: Uuid,
    ) -> Result<AudioPlayer, DomainError> {
        self.repository
            .lock()
            .unwrap()
            .audio_source(audio_source_id)?;
        let player = AudioPlayer::new(name, description, data_source, audio_source_id)?;
        self.repository.lock().unwrap().save_audio_player(player)
    }

    pub fn audio_players(&self) -> Result<Vec<AudioPlayer>, DomainError> {
        self.repository.lock().unwrap().audio_players()
    }

    pub fn audio_player(&self, id: Uuid) -> Result<AudioPlayer, DomainError> {
        self.repository.lock().unwrap().audio_player(id)
    }

    pub fn update_audio_player(
        &self,
        id: Uuid,
        name: String,
        description: String,
        data_source: String,
        state: AudioPlayerState,
        audio_source_id: Uuid,
    ) -> Result<AudioPlayer, DomainError> {
        let mut repository = self.repository.lock().unwrap();
        repository.audio_source(audio_source_id)?;
        let mut player = repository.audio_player(id)?;
        player.update(name, description, data_source, state, audio_source_id)?;
        repository.save_audio_player(player)
    }

    pub fn delete_audio_player(&self, id: Uuid) -> Result<(), DomainError> {
        self.repository.lock().unwrap().delete_audio_player(id)
    }
}
