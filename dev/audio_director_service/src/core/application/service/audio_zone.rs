use super::AudioDirectorService;
use crate::core::domain::{entities::AudioZone, errors::DomainError};
use uuid::Uuid;

impl AudioDirectorService {
    pub fn create_audio_zone(
        &self,
        name: String,
        description: String,
        campus_id: Uuid,
    ) -> Result<AudioZone, DomainError> {
        let repository = self.repository.lock().unwrap();
        let campus = repository.campus()?;
        if campus.id != campus_id {
            return Err(DomainError::Invalid(
                "Audio zone must belong to the configured campus".into(),
            ));
        }
        drop(repository);
        let zone = AudioZone::new(name, description, campus_id)?;
        self.repository.lock().unwrap().save_audio_zone(zone)
    }

    pub fn audio_zones(&self) -> Result<Vec<AudioZone>, DomainError> {
        self.repository.lock().unwrap().audio_zones()
    }

    pub fn audio_zone(&self, id: Uuid) -> Result<AudioZone, DomainError> {
        self.repository.lock().unwrap().audio_zone(id)
    }

    pub fn update_audio_zone(
        &self,
        id: Uuid,
        name: String,
        description: String,
        campus_id: Uuid,
    ) -> Result<AudioZone, DomainError> {
        let mut repository = self.repository.lock().unwrap();
        let campus = repository.campus()?;
        if campus.id != campus_id {
            return Err(DomainError::Invalid(
                "Audio zone must belong to the configured campus".into(),
            ));
        }
        let mut zone = repository.audio_zone(id)?;
        zone.update(name, description, campus_id)?;
        repository.save_audio_zone(zone)
    }

    pub fn delete_audio_zone(&self, id: Uuid) -> Result<(), DomainError> {
        self.repository.lock().unwrap().delete_audio_zone(id)
    }
}
