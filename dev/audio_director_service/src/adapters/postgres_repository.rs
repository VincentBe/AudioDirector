use crate::core::application::repository::AudioDirectorRepository;
use crate::core::domain::{
    entities::{AudioDestination, AudioPlayer, AudioPlayerState, AudioSource, AudioZone, Campus},
    errors::DomainError,
};
use postgres::{Client, NoTls, Row};
use std::sync::Mutex;
use uuid::Uuid;

pub struct PostgresAudioDirectorRepository {
    client: Mutex<Client>,
}

impl PostgresAudioDirectorRepository {
    pub fn connect(connection_string: &str) -> Result<Self, DomainError> {
        let mut client = Client::connect(connection_string, NoTls).map_err(persistence_error)?;
        client
            .batch_execute(include_str!("postgres_schema.sql"))
            .map_err(persistence_error)?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

fn persistence_error(error: postgres::Error) -> DomainError {
    DomainError::Persistence(error.to_string())
}

fn not_found(entity: &str, id: Uuid) -> DomainError {
    DomainError::NotFound(format!("{entity} {id}"))
}

fn campus_from_row(row: &Row) -> Campus {
    Campus {
        id: row.get("id"),
        name: row.get("name"),
        description: row.get("description"),
    }
}

fn audio_source_from_row(row: &Row) -> AudioSource {
    AudioSource {
        id: row.get("id"),
        name: row.get("name"),
        description: row.get("description"),
        ip_address: row.get("ip_address"),
        udp_port: row.get::<_, i32>("udp_port") as u16,
    }
}

fn audio_player_from_row(row: &Row) -> Result<AudioPlayer, DomainError> {
    let state = match row.get::<_, String>("state").as_str() {
        "initialized" => AudioPlayerState::Initialized,
        "playing" => AudioPlayerState::Playing,
        "paused" => AudioPlayerState::Paused,
        value => {
            return Err(DomainError::Persistence(format!(
                "Unknown audio player state {value}"
            )))
        }
    };
    Ok(AudioPlayer {
        id: row.get("id"),
        name: row.get("name"),
        description: row.get("description"),
        data_source: row.get("data_source"),
        state,
        audio_source_id: row.get("audio_source_id"),
    })
}

fn audio_zone_from_row(row: &Row) -> AudioZone {
    AudioZone {
        id: row.get("id"),
        name: row.get("name"),
        description: row.get("description"),
        campus_id: row.get("campus_id"),
    }
}

fn audio_destination_from_row(row: &Row) -> AudioDestination {
    AudioDestination {
        id: row.get("id"),
        name: row.get("name"),
        description: row.get("description"),
        audio_zone_id: row.get("audio_zone_id"),
        ip_address: row.get("ip_address"),
        udp_port: row.get::<_, i32>("udp_port") as u16,
    }
}

fn audio_player_state_label(state: AudioPlayerState) -> &'static str {
    match state {
        AudioPlayerState::Initialized => "initialized",
        AudioPlayerState::Playing => "playing",
        AudioPlayerState::Paused => "paused",
    }
}

impl AudioDirectorRepository for PostgresAudioDirectorRepository {
    fn campus(&self) -> Result<Campus, DomainError> {
        self.client
            .lock()
            .unwrap()
            .query_opt("SELECT id, name, description FROM campuses", &[])
            .map_err(persistence_error)?
            .as_ref()
            .map(campus_from_row)
            .ok_or_else(|| DomainError::NotFound("Campus".into()))
    }

    fn save_campus(&mut self, campus: Campus) -> Result<Campus, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_one(
                "INSERT INTO campuses (id, singleton, name, description) \
                 VALUES ($1, TRUE, $2, $3) \
                 ON CONFLICT (singleton) DO UPDATE \
                 SET id = EXCLUDED.id, name = EXCLUDED.name, description = EXCLUDED.description \
                 RETURNING id, name, description",
                &[&campus.id, &campus.name, &campus.description],
            )
            .map_err(persistence_error)?;
        Ok(campus_from_row(&row))
    }

    fn audio_sources(&self) -> Result<Vec<AudioSource>, DomainError> {
        self.client
            .lock()
            .unwrap()
            .query(
                "SELECT id, name, description, ip_address, udp_port \
                 FROM audio_sources ORDER BY name, id",
                &[],
            )
            .map_err(persistence_error)
            .map(|rows| rows.iter().map(audio_source_from_row).collect())
    }

    fn save_audio_source(&mut self, source: AudioSource) -> Result<AudioSource, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_one(
                "INSERT INTO audio_sources (id, name, description, ip_address, udp_port) \
                 VALUES ($1, $2, $3, $4, $5) \
                 ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, \
                 description = EXCLUDED.description, ip_address = EXCLUDED.ip_address, \
                 udp_port = EXCLUDED.udp_port \
                 RETURNING id, name, description, ip_address, udp_port",
                &[
                    &source.id,
                    &source.name,
                    &source.description,
                    &source.ip_address,
                    &(source.udp_port as i32),
                ],
            )
            .map_err(persistence_error)?;
        Ok(audio_source_from_row(&row))
    }

    fn audio_source(&self, id: Uuid) -> Result<AudioSource, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_opt(
                "SELECT id, name, description, ip_address, udp_port \
                 FROM audio_sources WHERE id = $1",
                &[&id],
            )
            .map_err(persistence_error)?
            .ok_or_else(|| not_found("Audio source", id))?;
        Ok(audio_source_from_row(&row))
    }

    fn delete_audio_source(&mut self, id: Uuid) -> Result<(), DomainError> {
        delete_by_id(&self.client, "audio_sources", "Audio source", id)
    }

    fn audio_players(&self) -> Result<Vec<AudioPlayer>, DomainError> {
        self.client
            .lock()
            .unwrap()
            .query(
                "SELECT id, name, description, data_source, state, audio_source_id \
                 FROM audio_players ORDER BY name, id",
                &[],
            )
            .map_err(persistence_error)?
            .iter()
            .map(audio_player_from_row)
            .collect()
    }

    fn save_audio_player(&mut self, player: AudioPlayer) -> Result<AudioPlayer, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_one(
                "INSERT INTO audio_players \
                 (id, name, description, data_source, state, audio_source_id) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, \
                 description = EXCLUDED.description, data_source = EXCLUDED.data_source, \
                 state = EXCLUDED.state, audio_source_id = EXCLUDED.audio_source_id \
                 RETURNING id, name, description, data_source, state, audio_source_id",
                &[
                    &player.id,
                    &player.name,
                    &player.description,
                    &player.data_source,
                    &audio_player_state_label(player.state),
                    &player.audio_source_id,
                ],
            )
            .map_err(persistence_error)?;
        audio_player_from_row(&row)
    }

    fn audio_player(&self, id: Uuid) -> Result<AudioPlayer, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_opt(
                "SELECT id, name, description, data_source, state, audio_source_id \
                 FROM audio_players WHERE id = $1",
                &[&id],
            )
            .map_err(persistence_error)?
            .ok_or_else(|| not_found("Audio player", id))?;
        audio_player_from_row(&row)
    }

    fn delete_audio_player(&mut self, id: Uuid) -> Result<(), DomainError> {
        delete_by_id(&self.client, "audio_players", "Audio player", id)
    }

    fn audio_zones(&self) -> Result<Vec<AudioZone>, DomainError> {
        self.client
            .lock()
            .unwrap()
            .query(
                "SELECT id, name, description, campus_id FROM audio_zones ORDER BY name, id",
                &[],
            )
            .map_err(persistence_error)
            .map(|rows| rows.iter().map(audio_zone_from_row).collect())
    }

    fn save_audio_zone(&mut self, zone: AudioZone) -> Result<AudioZone, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_one(
                "INSERT INTO audio_zones (id, name, description, campus_id) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, \
                 description = EXCLUDED.description, campus_id = EXCLUDED.campus_id \
                 RETURNING id, name, description, campus_id",
                &[&zone.id, &zone.name, &zone.description, &zone.campus_id],
            )
            .map_err(persistence_error)?;
        Ok(audio_zone_from_row(&row))
    }

    fn audio_zone(&self, id: Uuid) -> Result<AudioZone, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_opt(
                "SELECT id, name, description, campus_id FROM audio_zones WHERE id = $1",
                &[&id],
            )
            .map_err(persistence_error)?
            .ok_or_else(|| not_found("Audio zone", id))?;
        Ok(audio_zone_from_row(&row))
    }

    fn delete_audio_zone(&mut self, id: Uuid) -> Result<(), DomainError> {
        delete_by_id(&self.client, "audio_zones", "Audio zone", id)
    }

    fn audio_destinations(&self) -> Result<Vec<AudioDestination>, DomainError> {
        self.client
            .lock()
            .unwrap()
            .query(
                "SELECT id, name, description, audio_zone_id, ip_address, udp_port \
                 FROM audio_destinations ORDER BY name, id",
                &[],
            )
            .map_err(persistence_error)
            .map(|rows| rows.iter().map(audio_destination_from_row).collect())
    }

    fn save_audio_destination(
        &mut self,
        destination: AudioDestination,
    ) -> Result<AudioDestination, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_one(
                "INSERT INTO audio_destinations \
                 (id, name, description, audio_zone_id, ip_address, udp_port) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, \
                 description = EXCLUDED.description, audio_zone_id = EXCLUDED.audio_zone_id, \
                 ip_address = EXCLUDED.ip_address, udp_port = EXCLUDED.udp_port \
                 RETURNING id, name, description, audio_zone_id, ip_address, udp_port",
                &[
                    &destination.id,
                    &destination.name,
                    &destination.description,
                    &destination.audio_zone_id,
                    &destination.ip_address,
                    &(destination.udp_port as i32),
                ],
            )
            .map_err(persistence_error)?;
        Ok(audio_destination_from_row(&row))
    }

    fn audio_destination(&self, id: Uuid) -> Result<AudioDestination, DomainError> {
        let row = self
            .client
            .lock()
            .unwrap()
            .query_opt(
                "SELECT id, name, description, audio_zone_id, ip_address, udp_port \
                 FROM audio_destinations WHERE id = $1",
                &[&id],
            )
            .map_err(persistence_error)?
            .ok_or_else(|| not_found("Audio destination", id))?;
        Ok(audio_destination_from_row(&row))
    }

    fn delete_audio_destination(&mut self, id: Uuid) -> Result<(), DomainError> {
        delete_by_id(&self.client, "audio_destinations", "Audio destination", id)
    }
}

fn delete_by_id(
    client: &Mutex<Client>,
    table: &str,
    entity: &str,
    id: Uuid,
) -> Result<(), DomainError> {
    let statement = format!("DELETE FROM {table} WHERE id = $1");
    let rows = client
        .lock()
        .unwrap()
        .execute(&statement, &[&id])
        .map_err(persistence_error)?;
    if rows == 0 {
        return Err(not_found(entity, id));
    }
    Ok(())
}
