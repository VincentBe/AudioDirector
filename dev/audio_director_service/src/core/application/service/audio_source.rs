use super::AudioDirectorService;
use crate::core::domain::{entities::AudioSource, errors::DomainError};
use std::net::IpAddr;
use uuid::Uuid;

impl AudioDirectorService {
    pub fn create_audio_source(
        &self,
        name: String,
        description: String,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<AudioSource, DomainError> {
        let source = AudioSource::new(name, description, ip_address, udp_port)?;
        self.repository.lock().unwrap().save_audio_source(source)
    }

    pub fn audio_sources(&self) -> Result<Vec<AudioSource>, DomainError> {
        self.repository.lock().unwrap().audio_sources()
    }

    pub fn audio_source(&self, id: Uuid) -> Result<AudioSource, DomainError> {
        self.repository.lock().unwrap().audio_source(id)
    }

    pub fn update_audio_source(
        &self,
        id: Uuid,
        name: String,
        description: String,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<AudioSource, DomainError> {
        let mut repository = self.repository.lock().unwrap();
        let mut source = repository.audio_source(id)?;
        source.update(name, description, ip_address, udp_port)?;
        repository.save_audio_source(source)
    }

    pub fn delete_audio_source(&self, id: Uuid) -> Result<(), DomainError> {
        self.repository.lock().unwrap().delete_audio_source(id)
    }
}
