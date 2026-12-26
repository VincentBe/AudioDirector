use crate::core::domain::errors::DomainError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Campus {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

impl Campus {
    pub fn new(name: String, description: String) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid("Campus name is required".into()));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            description,
        })
    }
}
