# cosmo-tui — Rust native rewrite plan

This branch (`claude/rust-tokio-tui-rewrite-KLa9i`) tracks the port of `cosmo-tui`
from Python (Textual + Rich + sgp4 + httpx) to a native Rust implementation
built on tokio + ratatui.

## Reference repos

- `irahulstomar/cosmo-tui` — the current Python implementation (this repo's
  `master` branch). NASA terminal dashboard: world map, ISS tracker, asteroids,
  space weather, APOD, sentry watch, fireballs.
- `shanebenlolo/hypersphere` — Rust + WebGPU LEO/lunar visualizer. Uses
  **ANISE** (pure-Rust astrodynamics, by Nyx Space) and CSPICE/SPK ephemeris
  kernels for high-precision planetary/lunar positions. **Does not implement
  SGP4** — for TLE-based propagation we use the `sgp4` crate directly. ANISE
  remains interesting for a future "lunar overlay" stretch goal.

## Stack

| Concern        | Choice                                    | Notes                                                  |
| -------------- | ----------------------------------------- | ------------------------------------------------------ |
| Async runtime  | `tokio` 1.x (full)                        | required                                               |
| TUI            | `ratatui` 0.29 + `crossterm` 0.28         | de-facto modern Rust TUI; immediate-mode               |
| Image (APOD)   | `ratatui-image`                           | kitty / iterm2 / sixel with ASCII fallback             |
| HTTP           | `reqwest` (rustls, json, gzip)            | tokio-native; replaces `httpx`                         |
| SGP4           | `sgp4` crate                              | pure Rust port of the reference SGP4                   |
| Geometry       | `geo` or hand-rolled                      | point-in-polygon for braille world map                 |
| Config         | `directories` + `serde_json`              | analog of Python `platformdirs`                        |
| CLI            | `clap` derive                             | mirrors `--use-demo-key`, `--reset-key`, `--refresh`   |
| Errors / log   | `color-eyre`, `thiserror`, `tracing`      | nice panics & file-based logs (TUI can't log to stdout)|

## Architecture

Elm-style: `Event → Action → Model → View`, the idiomatic ratatui+tokio pattern.

```
main → tokio::main
  ├── EventLoop task   (crossterm::EventStream + tick + render ticks → mpsc::Event)
  ├── N data tasks     (one per NASA endpoint, push Action::DataLoaded → channel)
  └── App loop         (recv → reduce → terminal.draw(|f| ui::view(&model, f)))
```

`Event`, `Action`, and `Model` are plain enums/structs. Widgets are pure render
functions over `&Model` — no reactive properties, no per-widget state cells.

## Module map (Python → Rust)

| Python                                        | Rust                                              |
| --------------------------------------------- | ------------------------------------------------- |
| `src/cosmo/main.py`                           | `src/main.rs` + `src/cli.rs`                      |
| `src/cosmo/app.py`                            | `src/app.rs` (Model + reducer) + `src/event.rs`   |
| `src/cosmo/config.py`                         | `src/config.rs` (`directories` crate)             |
| `src/cosmo/api/client.py`                     | `src/api/client.rs` (reqwest, X-RateLimit, 429)   |
| `src/cosmo/api/tle.py`                        | `src/api/tle.rs` + `src/orbit/{mod,teme}.rs`      |
| `src/cosmo/api/{eonet,neows,donki,sentry,fireball,apod}.py` | `src/api/*.rs` (serde structs)      |
| `src/cosmo/widgets/worldmap.py`               | `src/widgets/worldmap.rs`                         |
| `src/cosmo/widgets/event_list.py`             | `src/widgets/event_list.rs`                       |
| `src/cosmo/widgets/asteroid.py`               | `src/widgets/asteroid.rs`                         |
| `src/cosmo/widgets/sentry_watch.py`           | `src/widgets/sentry_watch.rs`                     |
| `src/cosmo/widgets/space_weather.py`          | `src/widgets/space_weather.rs`                    |
| `src/cosmo/widgets/apod_viewer.py`            | `src/widgets/apod_viewer.rs` (ratatui-image)      |
| `src/cosmo/widgets/status_bar.py`             | `src/widgets/status_bar.rs`                       |
| `src/cosmo/data/ne_110m_land.geojson`         | bundled via `include_str!`, parsed once at boot   |

Binary stays `cosmo`; crate stays `cosmo-tui`. CLI flags are preserved so the
Rust binary can be a drop-in replacement.

## Phased delivery

1. **Scaffold** — Cargo project, deps, `tokio::main`, `EventLoop` over
   `crossterm::EventStream` + tick + render intervals, panic-safe terminal
   restore, file-based tracing, `q` / `r` / `?` / `1-3` / `Ctrl-C` wired to the
   reducer. Empty UI placeholder. **(This commit.)**
2. **Plumbing** — `NasaClient` (reqwest, X-RateLimit tracking, 429 backoff),
   EONET fetch, `EventList` widget, `StatusBar` (countdown + rate quota).
   Validates the full data → model → view pipeline end-to-end with one panel.
3. **World map** — Port `worldmap.py` braille rasterizer + point-in-polygon
   over Natural Earth 110m land polygons. Visual diff vs. Python at matched
   terminal sizes.
4. **ISS / SGP4** — `tle.rs` (two source URLs, 1 h cache), `orbit::propagate`
   via the `sgp4` crate, port the GMST / TEME → geodetic math from
   `tle.py:25-67`. Verify lat/lon parity with Python within ~0.01°.
5. **Remaining panels** — Asteroids, Sentry Watch, Space Weather, Fireballs.
6. **APOD** — `ratatui-image` with terminal-protocol detection + ASCII
   fallback for terminals without graphics protocols.
7. **Polish & ship** — `cargo install cosmo-tui`, GitHub release artifacts
   (Linux / macOS / Windows), Homebrew tap, parity checklist vs. Python.
8. **Stretch (inspired by `hypersphere`)** — optional `anise` integration
   behind `--features lunar` for Artemis / LRO overlays; pass prediction for
   a user-set ground station; ground-track preview via batched SGP4 sweeps.

## Open decisions

- **Land mask**: parse geojson at startup (~5 ms) vs. precompute a fixed-res
  bitmap in `build.rs`. Default: runtime parse.
- **APOD fallback**: in terminals without kitty / sixel / iterm2 protocols,
  show URL + title + explanation; do not attempt ASCII art initially.
- **`anise`**: heavy dep + planetary kernels. Behind a feature flag, off by
  default.
