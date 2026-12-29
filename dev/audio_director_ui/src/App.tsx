import { useCallback, useEffect, useState, type FormEvent, type ReactNode } from 'react'
import {
  Badge,
  Button,
  Card,
  FluentProvider,
  Input,
  MessageBar,
  MessageBarBody,
  Skeleton,
  SkeletonItem,
  Tab,
  TabList,
  Text,
  createDarkTheme,
  createLightTheme,
} from '@fluentui/react-components'
import {
  Add24Regular,
  Apps24Regular,
  ArrowDownload24Regular,
  ArrowSync24Regular,
  ArrowUpload24Regular,
  Delete24Regular,
  DocumentBulletList24Regular,
  Edit24Regular,
  FolderOpen24Regular,
  Map24Regular,
  MoreHorizontal24Regular,
  MusicNote224Regular,
  Person24Regular,
  Play24Regular,
  Pulse24Regular,
  Save24Regular,
  Search24Regular,
  Settings24Regular,
  Speaker224Regular,
  WeatherMoon24Regular,
  WeatherSunny24Regular,
} from '@fluentui/react-icons'
import {
  BrowserRouter,
  NavLink,
  Route,
  Routes,
  useLocation,
} from 'react-router-dom'
import { api } from './api'
import { getPreviewState, setPreviewState } from './api/previewState'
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
  PreviewStatus,
  SoundAsset,
} from './types'

const brandRamp = {
  10: '#0A1E3D',
  20: '#0C2A55',
  30: '#10366D',
  40: '#144385',
  50: '#18509E',
  60: '#1C5DB6',
  70: '#2069C8',
  80: '#2A85E8',
  90: '#3B82F6',
  100: '#60A5FA',
  110: '#93BDF4',
  120: '#93BDF4',
  130: '#B4D1F8',
  140: '#D1E2FB',
  150: '#EAF3FD',
  160: '#F8FBFE',
}

const theme = createLightTheme(brandRamp)
const darkTheme = createDarkTheme(brandRamp)

type Loader<T> = () => Promise<ApiResult<T>>

function useApiData<T>(loader: Loader<T>) {
  const [result, setResult] = useState<ApiResult<T>>({ status: 'loading' })
  const refresh = useCallback(async () => setResult(await loader()), [loader])
  useEffect(() => {
    let active = true
    void loader().then((nextResult) => {
      if (active) setResult(nextResult)
    })
    return () => { active = false }
  }, [loader])
  return { result, refresh }
}

function StatusBadge({ children }: { children: string }) {
  const kind = /attention|review|maintenance|update/i.test(children)
    ? 'warning'
    : /offline|fault|error/i.test(children)
      ? 'danger'
      : /playing|streaming|ready|connected|operational/i.test(children)
        ? 'success'
        : 'neutral'
  return <Badge className={`status-badge status-badge--${kind}`} appearance="tint">{children}</Badge>
}

function DataState<T>({ result, title, children }: {
  result: ApiResult<T>
  title: string
  children: (data: T) => ReactNode
}) {
  if (result.status === 'loading') {
    return (
      <Card className="state-card" aria-label={`${title} loading`}>
        <div className="section-heading"><SkeletonItem shape="rectangle" size={24} /><SkeletonItem shape="rectangle" size={16} /></div>
        <Skeleton><SkeletonItem /><SkeletonItem /><SkeletonItem /></Skeleton>
      </Card>
    )
  }
  if (result.status === 'error') {
    return <MessageBar intent="error"><MessageBarBody><strong>{title} unavailable.</strong> {result.message}</MessageBarBody></MessageBar>
  }
  if (result.status === 'empty') {
    return (
      <Card className="empty-card">
        <FolderOpen24Regular />
        <Text weight="semibold">No {title.toLowerCase()} to show</Text>
        <Text className="muted">Try adjusting your filters or add a new record to get started.</Text>
      </Card>
    )
  }
  return <>{children(result.data)}</>
}

function PageTitle({ eyebrow, title, description, actions }: {
  eyebrow?: string
  title: string
  description: string
  actions?: ReactNode
}) {
  return (
    <div className="page-title">
      <div>
        {eyebrow && <div className="eyebrow">{eyebrow}</div>}
        <h1>{title}</h1>
        <p>{description}</p>
      </div>
      {actions && <div className="page-title__actions">{actions}</div>}
    </div>
  )
}

function SectionHeading({ title, hint, action }: { title: string; hint?: string; action?: ReactNode }) {
  return (
    <div className="section-heading">
      <h2>{title}</h2>
      {hint && <span className="muted section-hint">{hint}</span>}
      {action && <div className="section-action">{action}</div>}
    </div>
  )
}

function Kpi({ label, value, note }: { label: string; value: ReactNode; note: ReactNode }) {
  return (
    <Card className="kpi-card">
      <span className="kpi-label">{label}</span>
      <strong className="kpi-value">{value}</strong>
      <span className="kpi-note">{note}</span>
    </Card>
  )
}

function DataTable({ headers, children, className = '' }: {
  headers: string[]
  children: ReactNode
  className?: string
}) {
  return (
    <div className={`table-wrap ${className}`}>
      <table className="data-table">
        <thead><tr>{headers.map((header) => <th key={header}>{header}</th>)}</tr></thead>
        <tbody>{children}</tbody>
      </table>
    </div>
  )
}

const navItems = [
  { to: '/', label: 'Dashboard', icon: Apps24Regular, end: true },
  { to: '/maps', label: 'Maps', icon: Map24Regular },
  { to: '/assets', label: 'Asset management', icon: Speaker224Regular },
  { to: '/system-state', label: 'System state', icon: Pulse24Regular },
  { to: '/configuration', label: 'Configuration', icon: Settings24Regular, section: 'Administration' },
]

function Shell({ darkMode, onToggleDarkMode }: {
  darkMode: boolean
  onToggleDarkMode: () => void
}) {
  const location = useLocation()
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false)

  return (
    <div className={`app-root${sidebarCollapsed ? ' app-root--collapsed' : ''}`}>
      <header className="app-header">
        <div className="header-actions">
          <Badge className="header-status" appearance="tint" color="success"><span className="status-dot" />All systems monitored</Badge>
          <span className="header-context">North Campus operations</span>
          <Button appearance="subtle" icon={darkMode ? <WeatherSunny24Regular /> : <WeatherMoon24Regular />} aria-label="Toggle dark mode" onClick={onToggleDarkMode} />
          <span className="operator"><Person24Regular /> Alex Morgan</span>
        </div>
      </header>
      <div className="app-shell">
        <aside className="sidebar">
          <Button
            className="sidebar-brand"
            appearance="subtle"
            aria-label={`${sidebarCollapsed ? 'Expand' : 'Collapse'} navigation menu`}
            aria-expanded={!sidebarCollapsed}
            aria-controls="primary-menu"
            title={sidebarCollapsed ? 'Expand navigation menu' : 'Collapse navigation menu'}
            onClick={() => setSidebarCollapsed((collapsed) => !collapsed)}
          >
            <span className="brand-mark"><MusicNote224Regular /></span>
            <span className="sidebar-brand-name">Audio Director</span>
          </Button>
          <div className="sidebar-content" id="primary-menu">
            <div className="sidebar-section">Workspace</div>
            {navItems.map(({ to, label, icon: Icon, end, section }) => (
              <div key={to}>
                {section && <div className="sidebar-section sidebar-section--spaced">{section}</div>}
                <NavLink to={to} end={end} title={label} aria-label={label} className={({ isActive }) => `nav-item${isActive ? ' nav-item--active' : ''}`}>
                  <Icon /> <span>{label}</span>
                </NavLink>
              </div>
            ))}
            <div className="sidebar-campus">
              <span className="sidebar-section">Environment</span>
              <span>North Campus · Building A</span>
              <span className="campus-online"><span className="status-dot" /> Connected</span>
            </div>
          </div>
        </aside>
        <main className="main-content" key={location.pathname}>
          <Routes>
            <Route path="/" element={<DashboardPage />} />
            <Route path="/maps" element={<MapsPage />} />
            <Route path="/assets" element={<AssetsPage />} />
            <Route path="/system-state" element={<SystemStatePage />} />
            <Route path="/configuration" element={<ConfigurationPage />} />
            <Route path="*" element={<DashboardPage />} />
          </Routes>
          <footer className="app-footer">
            <span>Audio Director · North Campus</span>
            <span>Fluent UI v9 · API Login: No</span>
          </footer>
        </main>
      </div>
      {import.meta.env.DEV && <PreviewSwitcher />}
    </div>
  )
}

function PreviewSwitcher() {
  const [state, setState] = useState<PreviewStatus>(() => getPreviewState())
  return (
    <label className="preview-switcher">
      <span>Preview state</span>
      <select value={state} onChange={(event) => {
        const nextState = event.target.value as PreviewStatus
        setState(nextState)
        setPreviewState(nextState)
      }}>
        <option value="data">Data</option>
        <option value="loading">Loading</option>
        <option value="error">Error</option>
        <option value="empty">Empty</option>
      </select>
    </label>
  )
}

function DashboardPage() {
  const { result } = useApiData(api.getDashboard)
  return (
    <>
      <PageTitle title="Dashboard" description="A clear view of campus audio, device health, and live activity." actions={<Badge appearance="tint" className="neutral-badge">Campus overview</Badge>} />
      <DataState result={result} title="Dashboard data">{(data: DashboardData) => (
        <>
          <div className="kpi-row">
            <Kpi label="Zones" value={data.campus.zones} note={`Across ${data.campus.name}`} />
            <Kpi label="Audio players" value={data.campus.players} note="Campus-wide inventory" />
            <Kpi label="Active streams" value={data.activeStreams} note="Currently streaming" />
          </div>
          <section>
            <SectionHeading title="Campus systems" hint="Current configuration and health" />
            <div className="card-grid">
              {data.systems.map((system) => (
                <Card className="system-card" key={system.title}>
                  <div className="card-label"><Speaker224Regular /> {system.category}</div>
                  <h3>{system.title}</h3>
                  <p>{system.detail}</p>
                  <StatusBadge>{system.status}</StatusBadge>
                </Card>
              ))}
            </div>
          </section>
          <section>
            <SectionHeading title="Recent events" hint="Latest system activity" />
            <Card className="table-card">
              <DataTable headers={['Event', 'System', 'Status']}>
                {data.events.map((event) => <tr key={`${event.event}-${event.system}`}><td>{event.event}</td><td>{event.system}</td><td><StatusBadge>{event.status}</StatusBadge></td></tr>)}
              </DataTable>
            </Card>
          </section>
        </>
      )}</DataState>
    </>
  )
}

function FloorPlan({ mapName }: { mapName: string }) {
  return (
    <div className="floor-plan" role="img" aria-label={`${mapName} floor plan with audio routes`}>
      <div className="floorplan-room room-lobby"><strong>Lobby</strong><small>4 streams · PA + announcements</small></div>
      <div className="floorplan-room room-north"><strong>North Wing</strong><small>3 streams · room audio</small></div>
      <div className="floorplan-room room-auditorium"><strong>Auditorium</strong><small>3 streams · stage + house</small></div>
      <div className="floorplan-room room-emergency"><strong>Emergency</strong><small>2 streams · alert override</small></div>
      <div className="floorplan-room room-hall">Central Hall</div>
      <div className="floorplan-room room-east">East Entrance</div>
      <svg viewBox="0 0 760 360" preserveAspectRatio="none" aria-hidden="true">
        <path className="route route-green" d="M118 250 C180 220 225 220 282 220 S520 240 676 203" />
        <path className="route route-blue" d="M118 250 C175 190 220 160 282 150 S570 170 676 203" />
        <path className="route route-orange" d="M118 250 C180 285 220 290 282 280 S550 290 676 268" />
        <path className="route route-red" d="M118 250 C180 235 220 215 282 220 S540 280 676 268" />
      </svg>
    </div>
  )
}

function MapsPage() {
  const { result: mapResult } = useApiData(api.getFloorMaps)
  const { result: zoneResult } = useApiData(api.getZones)
  const [selected, setSelected] = useState('Ground Floor')
  const selectedMap = mapResult.status === 'data' ? mapResult.data.find((map) => map.name === selected) : undefined
  return (
    <>
      <PageTitle eyebrow="Workspace / Campus operations" title="Maps" description="Browse building zones and inspect the audio stream routes serving each space." actions={<Button appearance="secondary" icon={<ArrowDownload24Regular />} onClick={() => window.alert('Map export is ready in this demo.')}>Export map</Button>} />
      <DataState result={mapResult} title="Campus maps">{(maps: FloorMap[]) => (
        <>
          <div className="kpi-row">
            <Kpi label="Mapped zones" value="18" note={`Across ${maps.length} floor maps`} />
            <Kpi label="Active streams" value="24" note="Operational routes" />
            <Kpi label="Attention required" value="1" note="Auditorium · maintenance" />
          </div>
          <TabList className="app-tabs" selectedValue={selected} onTabSelect={(_, data) => setSelected(String(data.value))} aria-label="Building floors">
            {maps.map((map) => <Tab key={map.name} value={map.name}>{map.name}<span className="tab-count">{map.zones} zones</span></Tab>)}
          </TabList>
          <div className="map-split">
            <Card className="map-detail">
              <div className="section-heading"><h2>{selectedMap?.name ?? selected}</h2><StatusBadge>{selectedMap?.status ?? 'Operational'}</StatusBadge></div>
              <p>{selectedMap?.description}</p>
              <div className="map-metrics"><div><span className="kpi-label">Zones</span><strong>{selectedMap?.zones ?? 0}</strong></div><div><span className="kpi-label">Streams</span><strong>{selectedMap?.streams ?? 0}</strong></div></div>
              <hr />
              <SectionHeading title="Visible zones" hint="4 shown" />
              <DataState result={zoneResult} title="Zones">{(items: AudioZone[]) => (
                <div className="zone-list">{items.filter((zone) => zone.map === selected).slice(0, 4).map((zone, index) => <div key={zone.id}><span className={`zone-dot zone-dot--${index}`} /><strong>{zone.name}</strong><span>· {zone.streams} streams</span></div>)}</div>
              )}</DataState>
              <div className="card-footer"><span>Map updated</span><span>Today, 09:42</span></div>
            </Card>
            <Card className="map-canvas-card">
              <div className="section-heading"><h2>Zone &amp; stream layout</h2><span className="muted">12 streams · 4 highlighted zones</span></div>
              <FloorPlan mapName={selected} />
              <div className="card-footer"><span>Route lines indicate active audio paths</span><span>{selected} · {selectedMap?.zones ?? 0} zones total</span></div>
            </Card>
          </div>
          <section>
            <SectionHeading title="All floor maps" hint="Campus Building A" />
            <div className="card-grid">
              {maps.map((map) => <Card className="floor-card" key={map.name} onClick={() => setSelected(map.name)}>
                <div className={`floor-thumb floor-thumb--${map.name.toLowerCase().replaceAll(' ', '-')}`}><span className="floor-line" /></div>
                <div className="section-heading"><h3>{map.name}</h3><StatusBadge>{map.status}</StatusBadge></div>
                <div className="inline-meta"><span>{map.zones} zones</span><span>{map.streams} streams</span></div>
              </Card>)}
            </div>
          </section>
          <Card className="table-card">
            <SectionHeading title="Route summary" hint="Campus Building A" />
            <DataTable headers={['Floor', 'Zones', 'Streams', 'Status']}>{maps.map((map) => <tr key={map.name}><td>{map.name}</td><td>{map.zones}</td><td>{map.streams}</td><td><StatusBadge>{map.status}</StatusBadge></td></tr>)}</DataTable>
          </Card>
        </>
      )}</DataState>
    </>
  )
}

function AssetsPage() {
  const { result } = useApiData(api.getAssets)
  const [query, setQuery] = useState('')
  const [collection, setCollection] = useState('All assets')
  const [view, setView] = useState<'table' | 'grid'>('table')
  const [activeAsset, setActiveAsset] = useState('asset-arrival')
  const [removed, setRemoved] = useState<string[]>([])
  const [renamed, setRenamed] = useState<Record<string, string>>({})
  const [playing, setPlaying] = useState(false)

  const visibleAssets = result.status === 'data'
    ? result.data.filter((asset) =>
        !removed.includes(asset.id)
        && (collection === 'All assets' || asset.folder === collection)
        && `${renamed[asset.id] ?? asset.name} ${asset.folder}`.toLowerCase().includes(query.toLowerCase()),
      )
    : []
  const currentAsset = result.status === 'data'
    ? result.data.find((asset) => asset.id === activeAsset && !removed.includes(asset.id)) ?? visibleAssets[0]
    : undefined
  const collections = ['All assets', 'Announcements', 'Emergency']

  const renameAsset = (asset: SoundAsset) => {
    const updated = window.prompt('Rename sound file', renamed[asset.id] ?? asset.name)
    if (updated?.trim()) setRenamed((current) => ({ ...current, [asset.id]: updated.trim() }))
  }
  const deleteAsset = (asset: SoundAsset) => {
    if (window.confirm(`Delete "${renamed[asset.id] ?? asset.name}"? This action cannot be undone.`)) {
      setRemoved((current) => [...current, asset.id])
    }
  }
  const importAsset = () => document.getElementById('asset-upload')?.click()

  return (
    <>
      <PageTitle eyebrow="Library / Audio assets · /assets" title="Asset management" description="Browse, organize, and manage the sound files used across your Audio Director system." actions={<Badge appearance="tint" className="neutral-badge">Fluent UI v9</Badge>} />
      <DataState result={result} title="Sound assets">{(assets: SoundAsset[]) => (
        <>
          <div className="kpi-row">
            <Kpi label="Total assets" value={248 - removed.length} note="Across 12 collections" />
            <Kpi label="Library storage" value="1.8 GB" note="of 5 GB available" />
            <Kpi label="Needs review" value={assets.filter((asset) => asset.status === 'Review' && !removed.includes(asset.id)).length} note="Check asset quality" />
          </div>
          <div className="actions-row">
            <Button appearance="secondary" icon={<ArrowDownload24Regular />} onClick={() => window.alert('Asset export is ready in this demo.')}>Export assets</Button>
            <Button appearance="primary" icon={<ArrowUpload24Regular />} onClick={importAsset}>Import asset</Button>
            <input id="asset-upload" type="file" accept="audio/*" hidden onChange={(event) => {
              const file = event.target.files?.[0]
              if (file) window.alert(`${file.name} is ready to import.`)
              event.target.value = ''
            }} />
          </div>
          <Card className="library-card">
            <SectionHeading title="Sound library" hint="Last updated just now" />
            <div className="library-toolbar">
              <label className="search-field"><span className="kpi-label">Search assets</span><Input value={query} onChange={(_, data) => setQuery(data.value)} contentBefore={<Search24Regular />} placeholder="Search by file name or collection" /></label>
              <div className="view-switch"><span className="kpi-label">View</span><div><Button appearance={view === 'table' ? 'primary' : 'secondary'} onClick={() => setView('table')}>Table</Button><Button appearance={view === 'grid' ? 'primary' : 'secondary'} onClick={() => setView('grid')}>Grid</Button></div></div>
            </div>
            <TabList className="app-tabs" selectedValue={collection} onTabSelect={(_, data) => setCollection(String(data.value))} aria-label="Asset collections">
              {collections.map((item) => <Tab key={item} value={item}>{item}{item === 'All assets' && <span className="tab-count">248</span>}</Tab>)}
            </TabList>
            {visibleAssets.length === 0
              ? <div className="empty-card compact-empty"><FolderOpen24Regular /><strong>No matching sound files</strong><span className="muted">Adjust your search or collection filter.</span></div>
              : view === 'table'
                ? <DataTable headers={['File name', 'Collection', 'Duration', 'Format', 'Status', 'Actions']}>
                    {visibleAssets.map((asset) => <tr key={asset.id}>
                      <td><div className="asset-name"><img src={asset.imageUrl} alt="" /><strong>{renamed[asset.id] ?? asset.name}</strong></div></td><td>{asset.folder}</td><td>{asset.duration}</td><td><Badge appearance="tint" className="neutral-badge">{asset.format}</Badge></td><td><StatusBadge>{asset.status}</StatusBadge></td>
                      <td><div className="row-actions"><Button appearance="subtle" icon={<Play24Regular />} aria-label={`Preview ${asset.name}`} onClick={() => { setActiveAsset(asset.id); setPlaying(!playing) }} /><Button appearance="subtle" icon={<Edit24Regular />} aria-label={`Rename ${asset.name}`} onClick={() => renameAsset(asset)} /><Button appearance="subtle" icon={<Delete24Regular />} aria-label={`Delete ${asset.name}`} onClick={() => deleteAsset(asset)} /></div></td>
                    </tr>)}
                  </DataTable>
                : <div className="asset-grid">{visibleAssets.map((asset) => <Card className="asset-grid-card" key={asset.id}><img src={asset.imageUrl} alt="" /><div className="section-heading"><strong>{renamed[asset.id] ?? asset.name}</strong><StatusBadge>{asset.status}</StatusBadge></div><span className="muted">{asset.folder} · {asset.duration}</span><div className="row-actions"><Button appearance="secondary" icon={<Play24Regular />} onClick={() => { setActiveAsset(asset.id); setPlaying(!playing) }}>Preview</Button><Button appearance="subtle" icon={<Edit24Regular />} aria-label={`Rename ${asset.name}`} onClick={() => renameAsset(asset)} /><Button appearance="subtle" icon={<Delete24Regular />} aria-label={`Delete ${asset.name}`} onClick={() => deleteAsset(asset)} /></div></Card>)}</div>}
            <div className="card-footer"><span>Showing {visibleAssets.length} of 248 assets</span><span>Page 1 of 62 · ‹ 1 2 3 … ›</span></div>
          </Card>
          <div className="two-column">
            <Card className="preview-card">
              <div className="section-heading"><h2>Quick preview</h2><Badge appearance="tint" className="neutral-badge">{currentAsset?.format ?? 'WAV'}</Badge></div>
              <div className="asset-preview-art" style={{ backgroundImage: currentAsset ? `linear-gradient(0deg, rgba(14,32,39,.63), transparent 78%), url("${currentAsset.imageUrl}")` : undefined }}><MusicNote224Regular /></div>
              <strong>{renamed[currentAsset?.id ?? ''] ?? currentAsset?.name ?? 'Arrival Chime.wav'}</strong>
              <span className="muted">{currentAsset?.duration ?? '00:08'} · {currentAsset?.folder ?? 'Announcements'}</span>
              <Button appearance="secondary" icon={<Play24Regular />} onClick={() => setPlaying(!playing)}>{playing ? 'Pause preview' : 'Preview'}</Button>
            </Card>
            <Card className="archive-card">
              <div className="section-heading"><h2>Archive</h2><span className="muted">0 items</span></div>
              <div className="empty-card"><FolderOpen24Regular /><strong>No archived sound files</strong><span className="muted">Archived assets will appear here. Add a sound file to start building your archive.</span><Button appearance="secondary" icon={<Add24Regular />} onClick={importAsset}>Add first archive</Button></div>
            </Card>
          </div>
        </>
      )}</DataState>
    </>
  )
}

function SystemStatePage() {
  const { result, refresh } = useApiData(api.getDevices)
  const [selected, setSelected] = useState<string[]>([])
  const [notification, setNotification] = useState('')
  const [retryMessage, setRetryMessage] = useState('')
  const toggleDevice = (id: string) => setSelected((items) => items.includes(id) ? items.filter((item) => item !== id) : [...items, id])
  return (
    <>
      <PageTitle eyebrow="Operations / Device health" title="System state" description="Monitor connected equipment, retrieve device logs, and keep your audio network up to date." actions={<span className="muted">Last checked today, 14:32</span>} />
      <div className="kpi-row">
        <Kpi label="Devices online" value="24" note="All monitored locations" />
        <Kpi label="Updates available" value="3" note="Ready to install" />
        <Kpi label="Critical faults" value="0" note="System operating normally" />
      </div>
      {retryMessage && <MessageBar intent="error"><MessageBarBody>{retryMessage}</MessageBarBody></MessageBar>}
      <DataState result={result} title="Connected devices">{(devices: Device[]) => (
        <>
          <section>
            <SectionHeading title="Connected devices" hint={`Showing ${devices.length} of 24 devices`} action={<Button appearance="secondary" icon={<ArrowSync24Regular />} onClick={() => { setRetryMessage(''); void refresh() }}>Refresh</Button>} />
            <Card className="table-card">
              <DataTable headers={['Select', 'Device', 'Type', 'Location', 'Status', 'Last seen', 'Actions']}>
                {devices.map((device) => <tr key={device.id}>
                  <td><input type="checkbox" checked={selected.includes(device.id)} onChange={() => toggleDevice(device.id)} aria-label={`Select ${device.name}`} /></td>
                  <td><strong>{device.name}</strong></td><td>{device.type}</td><td>{device.zone}</td><td><StatusBadge>{device.state}</StatusBadge></td><td>{device.lastCheck}</td>
                  <td><Button appearance="subtle" icon={<MoreHorizontal24Regular />} aria-label={`More actions for ${device.name}`} onClick={() => setNotification(`Actions for ${device.name} are ready.`)} /></td>
                </tr>)}
              </DataTable>
            </Card>
          </section>
          <div className="actions-row actions-row--end">
            <Button appearance="secondary" icon={<DocumentBulletList24Regular />} onClick={() => setNotification('Device logs retrieved for the selected system.')}>Retrieve logs</Button>
            <Button appearance="primary" icon={<ArrowDownload24Regular />} disabled={selected.length === 0} onClick={() => setNotification(`Update queued for ${selected.length} selected device${selected.length === 1 ? '' : 's'}.`)}>Update selected devices</Button>
          </div>
          {notification && <MessageBar intent="success"><MessageBarBody>{notification}</MessageBarBody></MessageBar>}
        </>
      )}</DataState>
    </>
  )
}

type ConfigTab = 'Campus' | 'Sources' | 'Zones' | 'Destinations' | 'Players' | 'Devices' | 'Users'

function ConfigurationPage() {
  const [tab, setTab] = useState<ConfigTab>('Zones')
  const [saved, setSaved] = useState('')
  const [formName, setFormName] = useState('Lobby')
  const [formDescription, setFormDescription] = useState('Main reception area')
  const { result: campusResult } = useApiData(api.getCampus)
  const { result: zonesResult } = useApiData(api.getZones)
  const { result: sourcesResult } = useApiData(api.getSources)
  const { result: destinationsResult } = useApiData(api.getDestinations)
  const { result: playersResult } = useApiData(api.getPlayers)
  const { result: devicesResult } = useApiData(api.getDevices)
  const tabs: ConfigTab[] = ['Campus', 'Sources', 'Zones', 'Destinations', 'Players', 'Devices', 'Users']
  const sourceData = sourcesResult.status === 'data' ? sourcesResult.data : []
  const destinationData = destinationsResult.status === 'data' ? destinationsResult.data : []
  const playerData = playersResult.status === 'data' ? playersResult.data : []
  const activePlayer = playerData[0]

  const saveConfiguration = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    setSaved(`${tab} configuration saved.`)
  }

  return (
    <>
      <PageTitle eyebrow="Administration / Audio system" title="Configuration" description="Manage the places, audio routes, playback devices, and access that make up your system." actions={<Badge appearance="tint" className="neutral-badge">API Login: No</Badge>} />
      <DataState result={campusResult} title="Campus configuration">{(campusData: Campus) => (
        <div className="kpi-row config-kpis">
          <Kpi label="Campus" value={campusData.name} note={campusData.description} />
          <Kpi label="Audio source" value={sourceData[0]?.name ?? 'North Wing FM'} note={`UDP · ${sourceData[0]?.endpoint ?? '239.10.1.20:5004'}`} />
          <Kpi label="Active player" value={activePlayer?.name ?? 'AP-01 Lobby'} note={<><StatusBadge>{activePlayer?.state ?? 'Playing'}</StatusBadge> · {activePlayer?.source ?? 'North Wing FM'}</>} />
          <Kpi label="Managed resources" value="3 zones · 4 devices" note="2 users with configuration access" />
        </div>
      )}</DataState>
      <TabList className="app-tabs config-tabs" selectedValue={tab} onTabSelect={(_, data) => { setTab(data.value as ConfigTab); setSaved('') }} aria-label="Configuration categories">
        {tabs.map((item) => <Tab value={item} key={item}>{item}</Tab>)}
      </TabList>
      {saved && <MessageBar intent="success"><MessageBarBody>{saved}</MessageBarBody></MessageBar>}
      <div className="config-layout">
        <section>
          <div className="section-heading"><div><h2>Edit {tab.toLowerCase().replace(/s$/, '')}</h2><span className="muted">Update details and system assignments.</span></div><Badge appearance="tint" className="neutral-badge">{tab === 'Zones' ? 'Zone ZN-001' : `${tab} settings`}</Badge></div>
          <Card className="config-form-card">
            <form className="config-form" onSubmit={saveConfiguration}>
              {tab === 'Campus' && <><Field label="Campus name"><Input value={campusResult.status === 'data' ? campusResult.data.name : 'North Campus'} /></Field><Field label="Description"><Input value={campusResult.status === 'data' ? campusResult.data.description : 'Main corporate and event campus'} /></Field></>}
              {tab === 'Zones' && <>
                <Field label="Zone name"><Input required value={formName} onChange={(_, data) => setFormName(data.value)} /><small><StatusBadge>Check</StatusBadge> Zone names must be unique within a campus.</small></Field>
                <Field label="Campus"><select defaultValue="North Campus"><option>North Campus</option><option>South Campus</option></select></Field>
                <Field label="Description"><textarea value={formDescription} onChange={(event) => setFormDescription(event.target.value)} /></Field>
                <Field label="Destination"><select defaultValue="Lobby Speakers">{destinationData.map((item) => <option key={item.id}>{item.name}</option>)}</select></Field>
                <div className="endpoint-note">ⓘ <span>Destination endpoint: <strong>{destinationData[0]?.endpoint ?? '192.168.20.41:5004'}</strong></span></div>
              </>}
              {tab === 'Sources' && <><Field label="Source name"><Input defaultValue={sourceData[0]?.name ?? 'North Wing FM'} /></Field><Field label="Protocol"><select defaultValue="UDP multicast"><option>UDP multicast</option><option>RTP</option></select></Field><Field label="Endpoint"><Input defaultValue={sourceData[0]?.endpoint ?? '239.10.1.20:5004'} /></Field></>}
              {tab === 'Destinations' && <><Field label="Destination name"><Input defaultValue={destinationData[0]?.name ?? 'Lobby Speakers'} /></Field><Field label="Zone"><select defaultValue="Lobby"><option>Lobby</option><option>North Wing</option><option>Auditorium</option></select></Field><Field label="Endpoint"><Input defaultValue={destinationData[0]?.endpoint ?? '192.168.20.41:5004'} /></Field></>}
              {tab === 'Players' && <><Field label="Player name"><Input defaultValue={playerData[0]?.name ?? 'AP-01 Lobby'} /></Field><Field label="Data source"><select defaultValue="North Wing FM">{sourceData.map((item) => <option key={item.id}>{item.name}</option>)}</select></Field><Field label="State"><select defaultValue="Playing"><option>Playing</option><option>Paused</option><option>Stopped</option></select></Field></>}
              {tab === 'Devices' && <DataState result={devicesResult} title="Devices">{(items: Device[]) => <div className="device-settings-list">{items.map((device) => <div key={device.id}><strong>{device.name}</strong><span className="muted">{device.type} · {device.zone}</span><StatusBadge>{device.state}</StatusBadge></div>)}</div>}</DataState>}
              {tab === 'Users' && <div className="device-settings-list"><div><strong>Alex Morgan</strong><span className="muted">Administrator · Configuration access</span><StatusBadge>Operational</StatusBadge></div><div><strong>Jamie Chen</strong><span className="muted">Operator · Configuration access</span><StatusBadge>Operational</StatusBadge></div></div>}
              <div className="form-actions"><Button appearance="secondary" type="reset" onClick={() => setSaved('')}>Cancel</Button><Button appearance="primary" type="submit" icon={<Save24Regular />}>Save configuration</Button></div>
            </form>
          </Card>
        </section>
        <section className="config-list-column">
          <ConfigRecords tab={tab} zonesResult={zonesResult} sourcesResult={sourcesResult} destinationsResult={destinationsResult} playersResult={playersResult} devicesResult={devicesResult} />
          <Card className="assigned-source">
            <div className="section-heading"><h2>Assigned audio source</h2><StatusBadge>Connected</StatusBadge></div>
            <strong>{sourceData[0]?.name ?? 'North Wing FM'}</strong>
            <span className="muted">UDP multicast · {sourceData[0]?.endpoint ?? '239.10.1.20:5004'}</span>
          </Card>
        </section>
      </div>
    </>
  )
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return <label className="form-field"><span>{label}{label === 'Zone name' && <b> *</b>}</span>{children}</label>
}

function ConfigRecords({ tab, zonesResult, sourcesResult, destinationsResult, playersResult, devicesResult }: {
  tab: ConfigTab
  zonesResult: ApiResult<AudioZone[]>
  sourcesResult: ApiResult<AudioSource[]>
  destinationsResult: ApiResult<AudioDestination[]>
  playersResult: ApiResult<AudioPlayer[]>
  devicesResult: ApiResult<Device[]>
}) {
  if (tab === 'Campus') return <DataState result={zonesResult} title="Campus resources">{(items: AudioZone[]) => <><SectionHeading title="Campus resources" hint="North Campus" /><DataTable headers={['Name', 'Description', 'Status']}><tr><td>North Campus</td><td>Main corporate and event campus</td><td><StatusBadge>Operational</StatusBadge></td></tr><tr><td>{items.length} configured zones</td><td>Campus audio coverage</td><td><StatusBadge>Operational</StatusBadge></td></tr></DataTable></>}</DataState>
  if (tab === 'Zones') return <DataState result={zonesResult} title="Zones">{(items: AudioZone[]) => <><SectionHeading title="Zones" hint={`${items.length} configured`} /><DataTable headers={['Zone', 'Campus', 'Destination', 'Players']}>{items.slice(0, 3).map((zone) => <tr key={zone.id}><td><strong>{zone.name}</strong><small>{zone.description}</small></td><td>{zone.campus}</td><td>{zone.destination}<small>{zone.id === 'ZN-001' ? '192.168.20.41:5004' : ''}</small></td><td>{zone.players[0] ?? '—'}{zone.id === 'ZN-001' && <small><StatusBadge>Playing</StatusBadge></small>}</td></tr>)}</DataTable></>}</DataState>
  if (tab === 'Sources') return <DataState result={sourcesResult} title="Sources">{(items: AudioSource[]) => <><SectionHeading title="Sources" hint={`${items.length} configured`} /><DataTable headers={['Source', 'Protocol', 'Endpoint', 'Status']}>{items.map((item) => <tr key={item.id}><td>{item.name}</td><td>{item.protocol}</td><td>{item.endpoint}</td><td><StatusBadge>{item.status}</StatusBadge></td></tr>)}</DataTable></>}</DataState>
  if (tab === 'Destinations') return <DataState result={destinationsResult} title="Destinations">{(items: AudioDestination[]) => <><SectionHeading title="Destinations" hint={`${items.length} configured`} /><DataTable headers={['Destination', 'Zone', 'Endpoint', 'Status']}>{items.map((item) => <tr key={item.id}><td>{item.name}</td><td>{item.zone}</td><td>{item.endpoint}</td><td><StatusBadge>{item.status}</StatusBadge></td></tr>)}</DataTable></>}</DataState>
  if (tab === 'Players') return <DataState result={playersResult} title="Players">{(items: AudioPlayer[]) => <><SectionHeading title="Players" hint={`${items.length} configured`} /><DataTable headers={['Player', 'Zone', 'Data source', 'State']}>{items.map((item) => <tr key={item.id}><td>{item.name}</td><td>{item.zone}</td><td>{item.source}</td><td><StatusBadge>{item.state}</StatusBadge></td></tr>)}</DataTable></>}</DataState>
  if (tab === 'Devices') return <DataState result={devicesResult} title="Devices">{(items: Device[]) => <><SectionHeading title="Devices" hint={`${items.length} connected`} /><DataTable headers={['Device', 'Type', 'Zone', 'State']}>{items.map((item) => <tr key={item.id}><td>{item.name}</td><td>{item.type}</td><td>{item.zone}</td><td><StatusBadge>{item.state}</StatusBadge></td></tr>)}</DataTable></>}</DataState>
  return <><SectionHeading title="Users" hint="2 with configuration access" /><DataTable headers={['User', 'Role', 'Access']}><tr><td>Alex Morgan</td><td>Administrator</td><td>Configuration</td></tr><tr><td>Jamie Chen</td><td>Operator</td><td>Configuration</td></tr></DataTable></>
}

export default function App() {
  const [darkMode, setDarkMode] = useState(() => localStorage.getItem('audio-director-dark') === 'true')

  useEffect(() => {
    document.documentElement.dataset.theme = darkMode ? 'dark' : 'light'
    localStorage.setItem('audio-director-dark', String(darkMode))
  }, [darkMode])

  return (
    <FluentProvider theme={darkMode ? darkTheme : theme}>
      <BrowserRouter><Shell darkMode={darkMode} onToggleDarkMode={() => setDarkMode((current) => !current)} /></BrowserRouter>
    </FluentProvider>
  )
}
