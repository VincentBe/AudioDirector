use crate::core::domain::errors::DomainError;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioDestination {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub audio_zone_id: Uuid,
    pub ip_address: IpAddr,
    pub udp_port: u16,
}

impl AudioDestination {
    pub fn new(
        name: String,
        description: String,
        audio_zone_id: Uuid,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid(
                "Audio destination name is required".into(),
            ));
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
            audio_zone_id,
            ip_address,
            udp_port,
        })
    }

    pub fn update(
        &mut self,
        name: String,
        description: String,
        audio_zone_id: Uuid,
        ip_address: IpAddr,
        udp_port: u16,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::Invalid(
                "Audio destination name is required".into(),
            ));
        }
        if udp_port == 0 {
            return Err(DomainError::Invalid(
                "UDP port must be greater than zero".into(),
            ));
        }
        self.name = name;
        self.description = description;
        self.audio_zone_id = audio_zone_id;
        self.ip_address = ip_address;
        self.udp_port = udp_port;
        Ok(())
    }
}
