# Muhammad Fardan Portfolio

A personal portfolio website served by a small Rust HTTP server.

## Run locally

From the repository root:

```powershell
cargo run --manifest-path .\web-portfolio\Cargo.toml
```

Then open <http://127.0.0.1:8000>.

The server accepts `HOST` and `PORT` environment variables. By default, it binds to `127.0.0.1:8000`.

## Deploy to Render

The root `render.yaml` defines a Docker-based web service for Render. To deploy:

1. Push this repository to GitHub.
2. In Render, create a new Blueprint and connect `xiorw/web-portfolio`.
3. Confirm the service settings from `render.yaml` and deploy.

Render supplies `PORT`; the container listens on `0.0.0.0` so the service can receive public traffic. The free plan may spin down when idle.
