use crate::core::application::repository::AudioDirectorRepository;
use std::sync::{Arc, Mutex};

mod audio_destination;
mod audio_player;
mod audio_source;
mod audio_zone;
mod campus;

pub struct AudioDirectorService {
    repository: Arc<Mutex<dyn AudioDirectorRepository>>,
}

impl AudioDirectorService {
    pub fn new(repository: Arc<Mutex<dyn AudioDirectorRepository>>) -> Self {
        Self { repository }
    }
}
