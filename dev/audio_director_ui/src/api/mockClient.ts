import type { ApiResult, PreviewStatus } from '../types'
import type { AudioDirectorApi } from './types'
import { getPreviewState } from './previewState'
import {
  assets,
  campus,
  dashboard,
  destinations,
  devices,
  floorMaps,
  players,
  sources,
  zones,
} from '../mocks/data'

function response<T>(data: T, state: PreviewStatus = getPreviewState()): ApiResult<T> {
  if (state === 'loading') return { status: 'loading' }
  if (state === 'error') return { status: 'error', message: 'The Audio Director service is temporarily unavailable. Retry to check again.' }
  if (state === 'empty') return { status: 'empty' }
  return { status: 'data', data }
}

async function mock<T>(data: T): Promise<ApiResult<T>> {
  await new Promise((resolve) => window.setTimeout(resolve, 180))
  return response(data)
}

export const mockClient: AudioDirectorApi = {
  getCampus: () => mock(campus),
  getSources: () => mock(sources),
  getZones: () => mock(zones),
  getDestinations: () => mock(destinations),
  getPlayers: () => mock(players),
  getAssets: () => mock(assets),
  getDevices: () => mock(devices),
  getFloorMaps: () => mock(floorMaps),
  getDashboard: () => mock(dashboard),
}
