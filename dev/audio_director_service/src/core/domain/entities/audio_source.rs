use crate::core::domain::errors::DomainError;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioSource {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub ip_address: IpAddr,
    pub udp_port: u16,
}

impl AudioSource {
    pub fn new(
        name: String,
        description: String,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid("Audio source name is required".into()));
        }
        if udp_port == 0 {
            return Err(DomainError::Invalid(
                "UDP port must be greater than zero".into(),
            ));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            description,
            ip_address,
            udp_port,
        })
    }

    pub fn update(
        &mut self,
        name: String,
        description: String,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid("Audio source name is required".into()));
        }
        if udp_port == 0 {
            return Err(DomainError::Invalid(
                "UDP port must be greater than zero".into(),
            ));
        }
        self.name = name;
        self.description = description;
        self.ip_address = ip_address;
        self.udp_port = udp_port;
        Ok(())
    }
}
