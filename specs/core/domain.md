# DOMAIN definition

## Campus
### Description
The campus is the basis of the data tree. Each instance of the application can handle only one campus.

### Data structure
- id: Unique identifier (uuid)
- name: Campus name (string)
- description: Campus description (string)

### Functions
#### Initialize campus
This function is called at the first run of the application and create a new campus in the domain if it doesn't exists.

#### Get campus
Retrieve the campus information.

## Audio player
### Description
Defines a task that generate audio data to the network.

### Data structure
- id: Unique identifier (uuid)
- name: Audio player name (string)
- description: Audio player description (string)
- data_source: File name that contains the audio to generate (string)
- state: Audio player state (Initialized, playing, paused)
- audio_source_id: The audio source through which the audio data is sent to the network (uuid).

### Functions
#### Create
Create a new audio player.

#### Retrive
Retrieve an existing audio player by specifiing its unique identifier.

#### Update
Update an existing audio player.

#### Delete
Delete an existing audio player by specifiing its unique identifier.

#### List
List all the audio players.


## Audio source
### Description
Defines a single source of audio. All the audio comes from an audio player and emitted to one IP address and 
one UDP port.

### Data structure
- id: Unique identifier (uuid)
- name: Audio source name (string)
- description: Audio source description (string)
- ip_address: IP Address (string)
- udp_port: UDP port (uint)

### Functions
#### Create
Create a new audio source.

#### Retrive
Retrieve an existing audio source by specifiing its unique identifier.

#### Update
Update an existing audio source.

#### Delete
Delete an existing audio source by specifiing its unique identifier.

#### List
List all the audio sources.


## Audio zone
### Description
Defines an area in the campus where we play one audio source. It's also attached to many audio destination.

### Data structure
- id: Unique identifier (uuid)
- name: Audio zone name (string)
- description: Audio zone description (string)
- campus_id: Attached campus (uuid)

### Functions
#### Create
Create a new audio zone.

#### Retrive
Retrieve an existing audio zone by specifiing its unique identifier.

#### Update
Update an existing audio zone.

#### Delete
Delete an existing audio zone by specifiing its unique identifier.

#### List
List all the audio zones.

## Audio destination
### Description
The audio is emitted on the network to a specific destination. This one can be an 
unicast or multicast IP address with the specific UDP port.

### Data structure
- id: Unique identifier (uuid)
- name: Audio destination name (string)
- description: Audio destination description (string)
- audio_zone_id: Attached to the specified audio zone (uuid)
- ip_address: IP Address (string)
- udp_port: UDP port (uint)

### Functions
#### Create
Create a new audio destination.

#### Retrive
Retrieve an existing audio destination by specifiing its unique identifier.

#### Update
Update an existing audio destination.

#### Delete
Delete an existing audio destination by specifiing its unique identifier.

#### List
List all the audio destinations.
