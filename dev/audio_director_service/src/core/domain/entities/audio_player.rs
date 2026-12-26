use crate::core::domain::errors::DomainError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AudioPlayerState {
    Initialized,
    Playing,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioPlayer {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub data_source: String,
    pub state: AudioPlayerState,
    pub audio_source_id: Uuid,
}

impl AudioPlayer {
    pub fn new(
        name: String,
        description: String,
        data_source: String,
        audio_source_id: Uuid,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid("Audio player name is required".into()));
        }
        if data_source.trim().is_empty() {
            return Err(DomainError::Invalid(
                "Audio player data source is required".into(),
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            description,
            data_source,
            state: AudioPlayerState::Initialized,
            audio_source_id,
        })
    }

    pub fn update(
        &mut self,
        name: String,
        description: String,
        data_source: String,
        state: AudioPlayerState,
        audio_source_id: Uuid,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid("Audio player name is required".into()));
        }
        if data_source.trim().is_empty() {
            return Err(DomainError::Invalid(
                "Audio player data source is required".into(),
            ));
        }
        self.name = name;
        self.description = description;
        self.data_source = data_source;
        self.state = state;
        self.audio_source_id = audio_source_id;
        Ok(())
    }
}
