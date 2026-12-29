import type { PreviewStatus } from '../types'

const STORAGE_KEY = 'audio-director-preview-state'
const allowedStates: PreviewStatus[] = ['data', 'loading', 'error', 'empty']

export function getPreviewState(): PreviewStatus {
  const queryValue = new URLSearchParams(window.location.search).get('preview')
  if (queryValue && allowedStates.includes(queryValue as PreviewStatus)) {
    return queryValue as PreviewStatus
  }

  const savedValue = window.localStorage.getItem(STORAGE_KEY)
  return savedValue && allowedStates.includes(savedValue as PreviewStatus)
    ? (savedValue as PreviewStatus)
    : 'data'
}

export function setPreviewState(state: PreviewStatus): void {
  window.localStorage.setItem(STORAGE_KEY, state)
  const url = new URL(window.location.href)
  if (state === 'data') url.searchParams.delete('preview')
  else url.searchParams.set('preview', state)
  window.location.assign(url)
}
