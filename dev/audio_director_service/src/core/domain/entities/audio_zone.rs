use crate::core::domain::errors::DomainError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioZone {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub campus_id: Uuid,
}

impl AudioZone {
    pub fn new(name: String, description: String, campus_id: Uuid) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid("Audio zone name is required".into()));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            description,
            campus_id,
        })
    }

    pub fn update(
        &mut self,
        name: String,
        description: String,
        campus_id: Uuid,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid("Audio zone name is required".into()));
        }
        self.name = name;
        self.description = description;
        self.campus_id = campus_id;
        Ok(())
    }
}
