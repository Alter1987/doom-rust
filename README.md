# DOOM in Rust

The DOOM engine (linuxdoom 1.10) rewritten in Rust for Windows, with the
original sources it was ported from.

| Folder     | What it is |
|------------|------------|
| `rdoom/`   | The Rust port. Start with [rdoom/README.md](rdoom/README.md) |
| `ldd/`     | Original linuxdoom 1.10 engine (C) |
| `sndserv/` | Original sound server (C) |
| `ipx/`     | Original IPX network driver (C) |
| `sersrc/`  | Original serial and modem driver (C) |
| `doomsrc/` | id's source release archives and GPL text |

Build: `cd rdoom` then `cargo build --release`.

No game data (WAD) is included; see `PLAY.txt` in the release zip.

Licence: GNU GPL v2 (`LICENSE.txt`) for the engine and sound server, as
released in `doomsrc/`. `ipx/` and `sersrc/` came without a licence text.
Not affiliated with id Software.
