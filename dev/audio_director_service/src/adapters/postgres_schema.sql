CREATE TABLE IF NOT EXISTS campuses (
    id UUID PRIMARY KEY,
    singleton BOOLEAN NOT NULL UNIQUE DEFAULT TRUE CHECK (singleton),
    name TEXT NOT NULL,
    description TEXT NOT NULL
);

INSERT INTO campuses (id, name, description)
VALUES (gen_random_uuid(), 'New campus', '')
ON CONFLICT (singleton) DO NOTHING;

CREATE TABLE IF NOT EXISTS audio_sources (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    ip_address INET NOT NULL,
    udp_port INTEGER NOT NULL CHECK (udp_port BETWEEN 1 AND 65535)
);

CREATE TABLE IF NOT EXISTS audio_players (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    data_source TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('initialized', 'playing', 'paused')),
    audio_source_id UUID NOT NULL REFERENCES audio_sources(id)
);

CREATE TABLE IF NOT EXISTS audio_zones (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    campus_id UUID NOT NULL REFERENCES campuses(id) ON UPDATE CASCADE
);

CREATE TABLE IF NOT EXISTS audio_destinations (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    audio_zone_id UUID NOT NULL REFERENCES audio_zones(id),
    ip_address INET NOT NULL,
    udp_port INTEGER NOT NULL CHECK (udp_port BETWEEN 1 AND 65535)
);
