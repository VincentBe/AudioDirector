# AudioDirector

AudioDirector manages audio distribution across a campus, its zones, audio
players, sources, and destinations. Each service instance manages one campus.

## Repository layout

- `dev/audio_director_service/` — Rust and Axum backend service.
- `docs/` — architecture and infrastructure documents.
- `specs/` — domain and software architecture specifications.

## Run the backend

The backend uses an in-memory repository when `DATABASE_URL` is unset. To use
PostgreSQL, set `DATABASE_URL` to your PostgreSQL connection string. On startup,
the service creates the schema and inserts a default campus named `New campus`
only if no campus exists.

```powershell
cd dev/audio_director_service
cargo run
```

The service listens on port `8080` by default. See
[`dev/audio_director_service/README.md`](dev/audio_director_service/README.md)
for PostgreSQL setup details.

## License

AudioDirector is licensed under the MIT License. See [LICENSE](LICENSE).
