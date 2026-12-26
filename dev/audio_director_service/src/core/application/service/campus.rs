use super::AudioDirectorService;
use crate::core::domain::{entities::Campus, errors::DomainError};

impl AudioDirectorService {
    pub fn set_campus(&self, name: String, description: String) -> Result<Campus, DomainError> {
        let campus = Campus::new(name, description)?;
        self.repository.lock().unwrap().save_campus(campus)
    }

    pub fn campus(&self) -> Result<Campus, DomainError> {
        self.repository.lock().unwrap().campus()
    }
}
