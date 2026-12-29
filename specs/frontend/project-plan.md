# Audio Director UI Project Plan

**Status**: Approved
**Created**: 2026-12-28
**Mode**: Standard

## 1. Project Overview

Create a minimal React + TypeScript starter shell named `audio_director_ui` under `dev/audio_director_ui`.

This plan creates only the frontend shell. It does not implement campus, player, audio source, zone, or destination workflows, and it does not modify the existing Rust/Axum backend.

## 2. Requirements

- Frontend framework: React
- Frontend language: TypeScript
- Project location: `dev/audio_director_ui`
- Initial scope: starter shell only
- Authentication: No
- Existing backend: `audio_director_service`, written in Rust with Axum
- Data store: PostgreSQL remains an existing backend concern; no new UI datastore is required

## 3. Architecture

The UI is a standalone Vite-based single-page application in `dev/audio_director_ui`.

- Entry point: `src/main.tsx`
- Root component: `src/App.tsx`
- Styling: `src/index.css`
- Build configuration: Vite with TypeScript
- Package metadata: `package.json`

The shell should be independent of domain API calls in this first version. It may later connect to the existing backend on port `8080`.

## 4. Implementation Plan

1. Scaffold the React + TypeScript project in `dev/audio_director_ui`.
2. Create a minimal application shell with a root heading and short description.
3. Keep the implementation free of campus-domain feature screens and mock API data.
4. Add standard npm scripts for development, build, and preview.
5. Add a brief project README covering local startup.
6. Verify TypeScript compilation and production build.

## 5. Prerequisites

- Node.js with npm available locally
- No database setup required for the starter shell
- No authentication configuration required
- Existing `audio_director_service` remains unchanged

## 6. Design System & UI

**Component Library**: None (plain CSS)

- Render a clean, minimal starter layout.
- Use semantic HTML with plain CSS for the basic shell elements.
- Avoid domain-specific navigation, forms, tables, or dashboards.
- Provide a responsive root container and basic page title.

## 7. Data and API

- No UI datastore is required.
- No API calls are required for the starter shell.
- Backend integration is deferred until a later approved UI feature plan.

## 8. Testing and Verification

- Install dependencies.
- Run the TypeScript/Vite production build.
- Start the local development server and confirm the starter page loads.
- Confirm that only the requested shell is created and no backend files are modified.
