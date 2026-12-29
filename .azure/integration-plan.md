# Audio Director Integration Plan

## Backend
- Project: `dev/audio_director_service`
- Runtime: Rust / Axum
- Run command: `cargo run --manifest-path dev/audio_director_service/Cargo.toml`
- Port: `8080` (override with `PORT`)
- Health: `GET /health`
- Build: `cargo build --manifest-path dev/audio_director_service/Cargo.toml`
- Test: `cargo test --manifest-path dev/audio_director_service/Cargo.toml`
- Production repository: PostgreSQL through `DATABASE_URL`
- Local fallback: in-memory repository

## Frontend
- Project: `dev/audio_director_ui`
- Build: `npm --prefix dev/audio_director_ui run build`
- Dev: `npm --prefix dev/audio_director_ui run dev`
- API seam: `dev/audio_director_ui/src/api/index.ts`
- Integrate should replace the mock export in `src/api/index.ts` with a live `ApiClient` implementation.
- Mock implementation: `dev/audio_director_ui/src/api/mockClient.ts`
- Preview state: `dev/audio_director_ui/src/api/previewState.ts`
- Mock datasets: `dev/audio_director_ui/src/mocks/data.ts`
- Delete mock implementation and mock datasets after the live client is proven.
- Remove the `previewState.ts` file and dev-only switcher after hand-off.
- Pages must continue importing only `api` from `src/api`; do not rewrite page call sites.

## API Routes
- `GET /health`
- `GET /campus`
- `POST /campus`
- `GET /audio-sources`
- `POST /audio-sources`
- `GET /audio-sources/{id}`
- `PUT /audio-sources/{id}`
- `DELETE /audio-sources/{id}`
- `GET /audio-zones`
- `POST /audio-zones`
- `GET /audio-zones/{id}`
- `PUT /audio-zones/{id}`
- `DELETE /audio-zones/{id}`
- `GET /audio-destinations`
- `POST /audio-destinations`
- `GET /audio-destinations/{id}`
- `PUT /audio-destinations/{id}`
- `DELETE /audio-destinations/{id}`
- `GET /audio-players`
- `POST /audio-players`
- `GET /audio-players/{id}`
- `PUT /audio-players/{id}`
- `DELETE /audio-players/{id}`

## Database
- Type: PostgreSQL
- Migration tool/directory: existing `dev/audio_director_service/migrations/` plus `src/adapters/postgres_schema.sql`
- Connection variable: `DATABASE_URL`
- Default local value: `postgresql://postgres:postgres@localhost:5432/audio_director`
- Explicit requirement: create schema migrations but no seed data.

## Frontend Data
- Campus, sources, zones, destinations, and players must map to the live backend routes.
- Assets and devices are mock-only UI data until corresponding backend routes are added.
- Shared UI types may remain frontend-local until a shared package exists.

## Services
- Essential: PostgreSQL, Blob Storage
- Enhancement: none
- Existing backend fallback: in-memory repository
