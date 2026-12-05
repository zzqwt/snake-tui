# snake-tui

A polished Snake game for your terminal, written in Rust.

- Smooth fixed-timestep gameplay that speeds up as you score
- Wall and self collisions, with correct handling of the vacating tail
- Start, pause, game-over and win screens
- Persistent high score
- Unicode or plain ASCII graphics (`--ascii`)
- Reproducible runs with `--seed`
- Zero setup: a single static binary for Linux, macOS and Windows

## Install

### Prebuilt binary

Download the archive for your platform from the
[Releases page](https://github.com/zzqwt/snake-tui/releases), unpack it and put
`snake-tui` somewhere on your `PATH`.

### From source

```sh
cargo install --git https://github.com/zzqwt/snake-tui
```

or clone and build:

```sh
git clone https://github.com/zzqwt/snake-tui
cd snake-tui
cargo build --release
./target/release/snake-tui
```

## Usage

```sh
snake-tui              # play
snake-tui --ascii      # plain ASCII glyphs (limited fonts/terminals)
snake-tui --seed 42    # deterministic food placement
```

## Controls

| Key               | Action         |
| ----------------- | -------------- |
| Arrow keys / WASD | Move           |
| `P`               | Pause / resume |
| `R`               | Restart        |
| `Q` / `Esc`       | Quit           |

## Development

```sh
cargo test          # unit tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The game logic in `src/game.rs` is pure and completely independent of the
terminal, so it is tested headlessly. Rendering is covered by snapshot-style
tests using ratatui's `TestBackend`.

## License

MIT
