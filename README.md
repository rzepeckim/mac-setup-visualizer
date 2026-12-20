# mac-setup-visualizer

Turn your macOS terminal config and Homebrew packages into a beautiful, shareable web page.

A CLI (`msv`) scans your Mac (Homebrew, npm and cargo globals, installed apps, hardware) and uploads the result to the API. The web app renders it as an animated starter pack at `/stack/{nickname}-{4 digits}` and lets you battle two stacks against each other.

## Run everything locally

```sh
docker compose up -d --build   # postgres, api, web
open http://localhost
```

1. Register and log in, then generate a token on the dashboard.
2. Run the command shown there, or:

```sh
cargo run -p cli -- sync --token msv_... --nickname dev_john \
  --api-url http://localhost --site-url http://localhost
```

3. Open the printed link. Use `/battle` to compare two stacks by slug.

`--dry-run` prints the payload as JSON without uploading it.

## Install the CLI

```sh
cargo install --path crates/cli   # installs `msv` into ~/.cargo/bin
```

If `msv` is reported as "command not found", `~/.cargo/bin` is missing from `PATH`:

```sh
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
msv --help
```

Without installing, use `cargo run -p cli -- sync ...` from the repo.

## Development

```sh
docker compose up -d db
DATABASE_URL=postgres://msv:msv@localhost:5432/msv cargo test --workspace
cd web && npm install && npm test
```

For hot reload run the API (`cargo run -p api`, port 3000) and `npm run dev` in `web/`; Vite proxies `/api` to it.

## Layout

- `crates/shared`: payload and response types shared by CLI and API
- `crates/api`: Axum + sqlx + JWT
- `crates/cli`: the `msv` binary
- `web`: Vite, React, TypeScript, Tailwind, Framer Motion
- `docker`: Dockerfiles and nginx config
