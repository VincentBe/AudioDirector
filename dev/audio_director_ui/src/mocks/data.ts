import type {
  AudioDestination,
  AudioPlayer,
  AudioSource,
  AudioZone,
  Campus,
  DashboardData,
  Device,
  FloorMap,
  SoundAsset,
} from '../types'

export const campus: Campus = {
  id: 'campus-north',
  name: 'North Campus',
  description: 'Main corporate and event campus',
  zones: 18,
  players: 24,
  status: 'Operational',
}

export const sources: AudioSource[] = [
  { id: 'src-north-fm', name: 'North Wing FM', protocol: 'UDP multicast', endpoint: '239.10.1.20:5004', status: 'Connected' },
  { id: 'src-announcements', name: 'Campus Announcements', protocol: 'RTP', endpoint: '239.10.1.21:5004', status: 'Connected' },
  { id: 'src-emergency', name: 'Emergency Broadcast', protocol: 'UDP multicast', endpoint: '239.10.1.99:5004', status: 'Initialized' },
]

export const destinations: AudioDestination[] = [
  { id: 'dst-lobby', name: 'Lobby Speakers', endpoint: '192.168.20.41:5004', zone: 'Lobby', status: 'Operational' },
  { id: 'dst-north', name: 'North Wing Ceiling', endpoint: '192.168.20.42:5004', zone: 'North Wing', status: 'Operational' },
  { id: 'dst-auditorium', name: 'Auditorium PA', endpoint: '192.168.20.43:5004', zone: 'Auditorium', status: 'Maintenance' },
]

export const players: AudioPlayer[] = [
  { id: 'AP-01', name: 'AP-01 Lobby', source: 'North Wing FM', zone: 'Lobby', state: 'Playing' },
  { id: 'AP-02', name: 'AP-02 North', source: 'North Wing FM', zone: 'North Wing', state: 'Paused' },
  { id: 'AP-03', name: 'AP-03 Events', source: 'Campus Announcements', zone: 'Auditorium', state: 'Playing' },
]

export const zones: AudioZone[] = [
  { id: 'ZN-001', name: 'Lobby', campus: 'North Campus', description: 'Main reception area', destination: 'Lobby Speakers', players: ['AP-01 Lobby'], streams: 4, map: 'Ground Floor' },
  { id: 'ZN-002', name: 'North Wing', campus: 'North Campus', description: 'Office and corridor', destination: 'North Wing Ceiling', players: ['AP-02 North'], streams: 3, map: 'Ground Floor' },
  { id: 'ZN-003', name: 'Auditorium', campus: 'North Campus', description: 'Main event hall', destination: 'Auditorium PA', players: ['AP-03 Events'], streams: 3, map: 'Auditorium' },
  { id: 'ZN-004', name: 'Emergency', campus: 'North Campus', description: 'Emergency alert coverage', destination: 'Lobby Speakers', players: [], streams: 2, map: 'Ground Floor' },
  { id: 'ZN-005', name: 'Central Hall', campus: 'North Campus', description: 'Central circulation space', destination: 'North Wing Ceiling', players: [], streams: 2, map: 'Ground Floor' },
  { id: 'ZN-006', name: 'East Entrance', campus: 'North Campus', description: 'Main east entrance', destination: 'Lobby Speakers', players: [], streams: 1, map: 'Ground Floor' },
]

export const assets: SoundAsset[] = [
  { id: 'asset-arrival', name: 'Arrival Chime.wav', folder: 'Announcements', duration: '00:08', format: 'WAV', status: 'Ready', imageUrl: 'https://images.unsplash.com/photo-1511379938547-c1f69419868d?auto=format&fit=crop&w=960&q=80' },
  { id: 'asset-morning', name: 'Morning Briefing.mp3', folder: 'Broadcasting', duration: '02:14', format: 'MP3', status: 'Ready', imageUrl: 'https://images.unsplash.com/photo-1478737270239-2f02b77fc618?auto=format&fit=crop&w=960&q=80' },
  { id: 'asset-evacuation', name: 'Evacuation Message.wav', folder: 'Emergency', duration: '00:21', format: 'WAV', status: 'Review', imageUrl: 'https://images.unsplash.com/photo-1506157786151-b8491531f063?auto=format&fit=crop&w=960&q=80' },
  { id: 'asset-lobby', name: 'Lobby Ambience.mp3', folder: 'Ambience', duration: '04:32', format: 'MP3', status: 'Streaming', imageUrl: 'https://images.unsplash.com/photo-1517248135467-4c7edcad34c4?auto=format&fit=crop&w=960&q=80' },
]

export const devices: Device[] = [
  { id: 'device-ap01', name: 'AP-01 Lobby', type: 'Audio player', zone: 'Lobby', state: 'Playing', lastCheck: '14:32:08' },
  { id: 'device-srcnorth', name: 'SRC-North-FM', type: 'Audio source', zone: 'North Wing', state: 'Initialized', lastCheck: '14:31:52' },
  { id: 'device-ampa3', name: 'AMP-A3', type: 'Amplifier', zone: 'Auditorium', state: 'Paused', lastCheck: '14:29:44' },
  { id: 'device-emergency', name: 'ZN-Emergency', type: 'Zone controller', zone: 'Emergency', state: 'Update available', lastCheck: '14:25:10' },
]

export const floorMaps: FloorMap[] = [
  { name: 'Ground Floor', zones: 8, streams: 12, status: 'Operational', description: 'Building A · Ground level' },
  { name: 'First Floor', zones: 6, streams: 9, status: 'Operational', description: 'Building A · First level' },
  { name: 'Auditorium', zones: 4, streams: 3, status: 'Maintenance', description: 'Main event hall' },
]

export const dashboard: DashboardData = {
  campus,
  activeStreams: 6,
  systems: [
    { title: 'North Campus', category: 'Campus configuration', detail: '18 zones · 24 audio players', status: 'Operational' },
    { title: 'Lobby PA', category: 'Active streams', detail: '6 audio streams in progress', status: 'Streaming' },
    { title: 'Maintenance', category: 'Device health', detail: '3 devices need attention', status: 'Attention' },
  ],
  events: [
    { event: 'Started', system: 'Lobby PA', status: 'Streaming' },
    { event: 'Update complete', system: 'North Campus', status: 'Operational' },
    { event: 'Update available', system: 'Maintenance', status: 'Attention' },
  ],
}
