# Project Plan

**Status**: Awaiting Integration
**Created**: 2026-12-29
**Mode**: AUGMENT

---

## 1. Project Overview

**Goal**: Complete the Audio Director operator experience by replacing the React starter shell with the dashboard, maps, asset library, system-state, and configuration workflows, while preserving and integrating the existing Rust/Axum API and PostgreSQL domain model.

**App Type**: SPA + API

**API Login**: No

**Mode**: AUGMENT

**Deployment Plan**: No deployment plan found

---

## 2. Backend - Axum

| Component | Technology |
|-----------|------------|
| **Language** | Rust |
| **Runtime** | rustc / Cargo |
| **Framework** | Axum |
| **Package Manager** | Cargo |
| **Test Runner** | cargo test |
| **Mocking Library** | In-memory repository implementation |
| **Test Command** | cargo test |
| **Orchestration** | docker-compose |

Preserve the existing hexagonal Rust structure. The API will keep `/health` and the campus, audio-source, audio-zone, audio-destination, and audio-player routes. PostgreSQL remains the production repository and the in-memory repository remains a test and fallback implementation.

---

## 3. Frontend - Web App

| Component | Technology |
|-----------|------------|
| **Language** | TypeScript |
| **Framework** | React + Vite |
| **Package Manager** | npm |
| **Test Runner** | vitest |
| **Mocking Library** | vi.mock |
| **Test Command** | npm test |

---

## 4. Services Required

| Azure Service | Role in App | Environment Variable | Default Value (Local) | Classification |
|---------------|------------|---------------------|----------------------|----------------|
| PostgreSQL | Primary persistent store for campuses, zones, sources, destinations, and players | DATABASE_URL | postgresql://postgres:postgres@localhost:5432/audio_director | Essential |
| Blob Storage | Store and serve sound-file assets and asset imports/exports | STORAGE_CONNECTION_STRING | UseDevelopmentStorage=true | Essential |

---

## 5. Prerequisites

### Run

| Tool | Service(s) | Installed | Version |
|------|------------|-----------|---------|
| Node.js | audio_director_ui | ✅ | v24.18.0 |
| npm | audio_director_ui | ✅ | 12.0.1 |
| Rust | audio_director_service | ✅ | rustc 1.101.0 |
| Cargo | audio_director_service | ✅ | 1.101.0 |
| Azure CLI | * | ❓ | — |
| Azure Developer CLI | * | ❓ | — |

### Debug

| Tool | Service(s) | Installed | Version |
|------|------------|-----------|---------|
| Docker | PostgreSQL, Blob Storage | ❓ | — |
| Docker Compose | PostgreSQL, Blob Storage | ❓ | — |
| Edge | audio_director_ui | ✅ | — |
| rust-analyzer | audio_director_service | ✅ | rust-lang.rust-analyzer |

---

## 6. Design System & UI

**Component Library**: Fluent UI v9

**Style Direction**: Modern data-dense operations console with a calm industrial palette, compact card and table spacing, subtle elevation, and clear operational states.

**Typography**: Segoe UI Variable, Segoe UI, system-ui

### Color Palette

| Token | Hex | Usage |
|-------|-----|-------|
| `primary` | `#0F766E` | Primary actions, active navigation, links, and operational emphasis |
| `accent` | `#0EA5E9` | Map highlights, selected zones, and secondary indicators |
| `surface` | `#F5F7F8` | Page background and low-density console surfaces |
| `text` | `#17232B` | Main labels, headings, and data values |
| `muted` | `#657681` | Captions, metadata, timestamps, and helper text |
| `border` | `#D8E0E3` | Table rules, card boundaries, dividers, and inputs |

### Pages

| Page | Route | Purpose | Layout |
|------|-------|---------|--------|
| Dashboard | `/` | Summarize campus configuration, device health, active streams, and recent system events | header, sidebar, main, kpi-row, grid, table |
| Maps | `/maps` | Browse configured campus maps and inspect audio zones and stream routes | header, sidebar, main, tabs, split(main|two-column), grid |
| Asset management | `/assets` | Browse, import, export, preview, rename, and delete sound files | header, sidebar, main, actions, table, tabs, grid |
| System state | `/system-state` | Monitor devices, retrieve logs, and update connected system equipment | header, sidebar, main, kpi-row, table, action-bar |
| Configuration | `/configuration` | Configure campuses, sources, zones, destinations, players, users, and devices | header, sidebar, main, tabs, form, table, actions |

### Sample Content

```
Dashboard — Primary records:
| Record | Value | Status |
| North Campus | 18 zones, 24 audio players | Operational |
| Lobby PA | 6 active streams | Streaming |
| Maintenance devices | 3 devices awaiting update | Attention |

Maps — Campus map:
| Map | Zones | Active streams | Status |
| Ground Floor | 8 | 12 | Operational |
| First Floor | 6 | 9 | Operational |
| Auditorium | 4 | 3 | Maintenance |

Asset management — Sound file:
| Asset | Folder | Duration | Format | Status |
| Arrival Chime.wav | Announcements | 00:08 | WAV | Ready |
| Morning Briefing.mp3 | Broadcasting | 02:14 | MP3 | Ready |
| Evacuation Message.wav | Emergency | 00:21 | WAV | Review |
| Lobby Ambience.mp3 | Ambience | 04:32 | MP3 | Streaming |

System state — Device:
| Device | Type | Zone | State | Last check |
| AP-01 Lobby | Audio player | Lobby | Playing | 14:32:08 |
| SRC-North-FM | Audio source | North Wing | Initialized | 14:31:52 |
| AMP-A3 | Amplifier | Auditorium | Paused | 14:29:44 |
| ZN-Emergency | Zone controller | Emergency | Update available | 14:25:10 |

Configuration — Settings:
Campus: North Campus · Campus description: Main corporate and event campus
Source: North Wing FM · UDP: 239.10.1.20:5004
Zone: Lobby · Campus: North Campus · Destination: Lobby Speakers · 192.168.20.41:5004
Player: AP-01 Lobby · Data source: North Wing FM · State: playing
```

---

## 7. Project Structure

```
dev/
  audio_director_ui/
    src/
      App.tsx
      components/
      pages/
      services/
      index.css
  audio_director_service/
    src/
      adapters/
      core/
        application/
        domain/
      handlers/
      infra/
      main.rs
    migrations/
    Cargo.toml
azure/
  main.bicep
.azure/
  project-plan.md
  requirements.json
```

---

## 8. Route Definitions

| # | Method | Path | Description | Request Body | Response Body | Status Codes |
|---|--------|------|-------------|--------------|---------------|--------------|
| 1 | GET | `/health` | Health check | — | `{ status }` | 200 |
| 2 | GET | `/campus` | Retrieve the singleton campus | — | Campus object | 200, 404, 500 |
| 3 | POST | `/campus` | Create or replace the singleton campus | Campus fields | Campus object | 200, 400, 500 |
| 4 | GET | `/audio-sources` | List audio sources | — | Array of audio-source objects | 200, 500 |
| 5 | POST | `/audio-sources` | Create an audio source | Audio-source fields | Audio-source object | 200, 400, 500 |
| 6 | GET | `/audio-sources/{id}` | Retrieve an audio source | — | Audio-source object | 200, 404, 500 |
| 7 | PUT | `/audio-sources/{id}` | Update an audio source | Audio-source fields | Audio-source object | 200, 400, 404, 500 |
| 8 | DELETE | `/audio-sources/{id}` | Delete an audio source | — | — | 204, 404, 500 |
| 9 | GET | `/audio-zones` | List audio zones | — | Array of audio-zone objects | 200, 500 |
| 10 | POST | `/audio-zones` | Create an audio zone | Audio-zone fields | Audio-zone object | 200, 400, 500 |
| 11 | GET | `/audio-zones/{id}` | Retrieve an audio zone | — | Audio-zone object | 200, 404, 500 |
| 12 | PUT | `/audio-zones/{id}` | Update an audio zone | Audio-zone fields | Audio-zone object | 200, 400, 404, 500 |
| 13 | DELETE | `/audio-zones/{id}` | Delete an audio zone | — | — | 204, 404, 500 |
| 14 | GET | `/audio-destinations` | List audio destinations | — | Array of audio-destination objects | 200, 500 |
| 15 | POST | `/audio-destinations` | Create an audio destination | Audio-destination fields | Audio-destination object | 200, 400, 500 |
| 16 | GET | `/audio-destinations/{id}` | Retrieve an audio destination | — | Audio-destination object | 200, 404, 500 |
| 17 | PUT | `/audio-destinations/{id}` | Update an audio destination | Audio-destination fields | Audio-destination object | 200, 400, 404, 500 |
| 18 | DELETE | `/audio-destinations/{id}` | Delete an audio destination | — | — | 204, 404, 500 |
| 19 | GET | `/audio-players` | List audio players | — | Array of audio-player objects | 200, 500 |
| 20 | POST | `/audio-players` | Create an audio player | Audio-player fields | Audio-player object | 200, 400, 500 |
| 21 | GET | `/audio-players/{id}` | Retrieve an audio player | — | Audio-player object | 200, 404, 500 |
| 22 | PUT | `/audio-players/{id}` | Update an audio player | Audio-player fields | Audio-player object | 200, 400, 404, 500 |
| 23 | DELETE | `/audio-players/{id}` | Delete an audio player | — | — | 204, 404, 500 |

---

## 9. Next Steps

1. Run **azure-project-scaffold** to execute this plan
2. Run **azure-project-integrate** to wire the frontend to live data, smoke-test the backend, and create the migrations
3. Run **azure-debug-plan** → **azure-debug-generate** for Docker emulators and VS Code debugging
4. Run the **azure-deploy** agent when ready; it uses **azure-app-onboard** for architecture, cost estimation, IaC generation, provisioning, and health verification
