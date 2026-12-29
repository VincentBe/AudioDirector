export type OperationalStatus = 'Operational' | 'Streaming' | 'Attention' | 'Maintenance'

export interface Campus {
  id: string
  name: string
  description: string
  zones: number
  players: number
  status: OperationalStatus
}

export interface AudioSource {
  id: string
  name: string
  protocol: string
  endpoint: string
  status: 'Connected' | 'Initialized' | 'Offline'
}

export interface AudioZone {
  id: string
  name: string
  campus: string
  description: string
  destination: string
  players: string[]
  streams: number
  map: string
}

export interface AudioDestination {
  id: string
  name: string
  endpoint: string
  zone: string
  status: string
}

export interface AudioPlayer {
  id: string
  name: string
  source: string
  zone: string
  state: 'Playing' | 'Paused' | 'Stopped'
}

export interface SoundAsset {
  id: string
  name: string
  folder: string
  duration: string
  format: 'WAV' | 'MP3'
  status: 'Ready' | 'Review' | 'Streaming'
  imageUrl: string
}

export interface Device {
  id: string
  name: string
  type: string
  zone: string
  state: string
  lastCheck: string
}

export interface DashboardData {
  campus: Campus
  activeStreams: number
  systems: Array<{ title: string; category: string; detail: string; status: string }>
  events: Array<{ event: string; system: string; status: string }>
}

export interface FloorMap {
  name: string
  zones: number
  streams: number
  status: 'Operational' | 'Maintenance'
  description: string
}

export type PreviewStatus = 'loading' | 'error' | 'empty' | 'data'

export type ApiResult<T> =
  | { status: 'data'; data: T }
  | { status: 'loading' }
  | { status: 'empty' }
  | { status: 'error'; message: string }
