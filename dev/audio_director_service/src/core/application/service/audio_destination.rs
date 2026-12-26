use super::AudioDirectorService;
use crate::core::domain::{entities::AudioDestination, errors::DomainError};
use std::net::IpAddr;
use uuid::Uuid;

impl AudioDirectorService {
    pub fn create_audio_destination(
        &self,
        name: String,
        description: String,
        audio_zone_id: Uuid,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<AudioDestination, DomainError> {
        self.repository.lock().unwrap().audio_zone(audio_zone_id)?;
        let destination =
            AudioDestination::new(name, description, audio_zone_id, ip_address, udp_port)?;
        self.repository
            .lock()
            .unwrap()
            .save_audio_destination(destination)
    }

    pub fn audio_destinations(&self) -> Result<Vec<AudioDestination>, DomainError> {
        self.repository.lock().unwrap().audio_destinations()
    }

    pub fn audio_destination(&self, id: Uuid) -> Result<AudioDestination, DomainError> {
        self.repository.lock().unwrap().audio_destination(id)
    }

    pub fn update_audio_destination(
        &self,
        id: Uuid,
        name: String,
        description: String,
        audio_zone_id: Uuid,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<AudioDestination, DomainError> {
        let mut repository = self.repository.lock().unwrap();
        repository.audio_zone(audio_zone_id)?;
        let mut destination = repository.audio_destination(id)?;
        destination.update(name, description, audio_zone_id, ip_address, udp_port)?;
        repository.save_audio_destination(destination)
    }

    pub fn delete_audio_destination(&self, id: Uuid) -> Result<(), DomainError> {
        self.repository.lock().unwrap().delete_audio_destination(id)
    }
}
