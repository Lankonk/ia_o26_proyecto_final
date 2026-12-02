# Chess Frontend

A desktop chess board for testing UCI chess engines. It plays human vs human, human vs engine and engine vs engine,
checks every move an engine makes against its own rules, and shows what the engine says while it thinks.

The frontend is Tauri v2 (Rust shell) + React + TypeScript + Vite. The board, the pieces and the rules (move generation,
check, mate, draws, FEN, perft) are written from scratch. **No chess engine is bundled**: you choose an executable.

## On the board

- Move by clicking or dragging (a drag starts after 3 px; dropping off the board returns the piece). Touch works too.
- **Right-click** a square to draw a circle, right-drag to draw an arrow (draw it again to remove it). A left click on an
  empty square, or any move, clears them. The engine's best move is shown as a different, thicker blue arrow.
- **Premoves:** against an engine, choose a move while it is thinking. It is played as soon as it is your turn, if it is still
  legal. *Cancel premove* removes it.
- **Edit position** opens the board editor: place and remove pieces, set the side to move and castling rights, and start a
  game from the result. Illegal setups are refused with a reason.
- *Appearance* has six board color themes and the animation settings (off, or 0 to 800 ms per move). Themes are only CSS
  variables in `src/themes.css`, so adding one is a block of colors plus one line in `src/ui/settings.ts`.

## Cómo correrlo

**The engine** (`engine/`, a UCI program with no dependencies) needs only [Rust](https://rustup.rs):

```bash
cd engine
cargo build --release          # builds engine/target/release/engine
```

Or with Docker, without installing Rust. The engine speaks UCI on stdin/stdout, so run it interactively and type
UCI commands such as `uci`, `isready`, `position startpos`, `go depth 5`, `quit`:

```bash
docker compose build
docker compose run --rm engine
```

**The frontend** (the desktop board) needs [Node.js](https://nodejs.org) 22.18 or newer, Rust, and the Tauri
prerequisites for your system (on macOS: the Xcode command line tools; on Windows: the Visual Studio C++ build tools).
In *Game setup*, pick `engine/target/release/engine` (`engine.exe` on Windows) as the engine:

```bash
npm install
npm run tauri dev
```

## Try it without your engine

`mock-engine/mock-engine.ts` is a small UCI program that plays random legal moves (it is a test stub, not a real engine).
In *Game setup*, choose *Human vs engine* and enter its path (or use Browse). Its options include `Misbehave`
(`illegal`, `nullmove`, `crash`, `hang`) and `PerftBug`, which let you see how the frontend reports a faulty engine.
It starts with `#!/usr/bin/env node`, so `node` must be on the PATH of the app (start the app from a terminal).

## Use your engine

Any executable that speaks UCI over stdin/stdout works. Pick it in *Game setup*, press *Load options* to see the options it
reports (they are sent with `setoption` when a game starts), and choose a think limit: time per move, fixed depth, or a
clock with increment. If the engine plays an illegal move, crashes, or does not answer in time, the game stops and the
details (what was sent and what came back) are shown. *Debug → Perft* counts a position with the built-in move generator
and compares it with your engine's `go perft N`, move by move. See [ARCHITECTURE.md](ARCHITECTURE.md) for how the
frontend and the engine talk.

## Tests

```bash
npm test                      # rules (including perft against known counts), UCI client, clocks, license data
cd src-tauri && cargo test    # the Rust process manager
npm run licenses:check        # THIRD_PARTY.md and the Credits screen are up to date
```

## License

The code in this repository is under the [MIT license](LICENSE).

The program has no network access and bundles no font, image, sound or engine from anyone else; the piece drawings and the
app icon are original. It depends on third-party packages, all under MIT, Apache-2.0, BSD or ISC (a few permissive extras
and seven MPL-2.0 packages are named and explained). They are listed with their versions, licenses and URLs in
[THIRD_PARTY.md](THIRD_PARTY.md) and in the app's *About* screen. After changing a dependency, run `npm run licenses`.
