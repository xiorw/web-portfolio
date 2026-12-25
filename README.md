# Muhammad Fardan Portfolio

A personal portfolio website served by a small Rust HTTP server.

## Run locally

From the repository root:

```powershell
cargo run --manifest-path .\web-portfolio\Cargo.toml
```

Then open <http://127.0.0.1:8000>.

The server accepts `HOST` and `PORT` environment variables. By default, it binds to `127.0.0.1:8000`.

## Deploy to Vercel

The root `vercel.json` publishes `web-portfolio/static` and copies the local image assets into its `assets` folder during the build.

1. Import `xiorw/web-portfolio` in Vercel.
2. Keep the repository root as the project root so Vercel can read `vercel.json`.
3. Deploy the `main` branch. Later pushes to `main` deploy automatically.

The portfolio is a static site, so its navigation, links, and contact actions work without a server runtime. The Rust server is used for local preview.
