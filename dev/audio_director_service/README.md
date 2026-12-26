# Audio Director Service

Set `DATABASE_URL` to a PostgreSQL connection string to use the PostgreSQL
repository. On startup, the service creates the required tables if they do not
already exist and inserts a default campus named `New campus` only if no campus
exists. When `DATABASE_URL` is unset, it uses the in-memory repository.

Example:

```powershell
$env:DATABASE_URL = "postgres://audio_director:password@localhost/audio_director"
cargo run
```
