import type {
  ApiResult,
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

export interface AudioDirectorApi {
  getCampus(): Promise<ApiResult<Campus>>
  getSources(): Promise<ApiResult<AudioSource[]>>
  getZones(): Promise<ApiResult<AudioZone[]>>
  getDestinations(): Promise<ApiResult<AudioDestination[]>>
  getPlayers(): Promise<ApiResult<AudioPlayer[]>>
  getAssets(): Promise<ApiResult<SoundAsset[]>>
  getDevices(): Promise<ApiResult<Device[]>>
  getFloorMaps(): Promise<ApiResult<FloorMap[]>>
  getDashboard(): Promise<ApiResult<DashboardData>>
}
