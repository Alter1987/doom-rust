# rdoom — the DOOM source release, in Rust

A Rust port of everything in this folder:

| Original            | Rust crate   | Binary          |
|---------------------|--------------|-----------------|
| `ldd/` linuxdoom-1.10 engine | `doom/`      | `rdoom.exe`     |
| `sndserv/` sound server      | `sndserv/`   | `sndserver.exe` |
| `ipx/` IPX network driver    | `ipxsetup/`  | `ipxsetup.exe`  |
| `sersrc/` serial driver      | `sersetup/`  | `sersetup.exe`  |
| (platform FFI)               | `w32/`       | library         |

It targets Windows (Win32 window, waveOut sound, Winsock UDP, Win32 COM
ports). No external crates are used.

## Building

```bash
cargo build --release
```

Binaries land in `target\release\`.

`tools\gen_data.py` regenerates the large data tables (`info.rs`,
`tables_data.rs`, `sounds_data.rs`, `dstrings.rs`, `gamma_data.rs`, and
the sound server's `sounds_data.rs`) from the C sources:

```bash
python -I tools\gen_data.py ..\ldd doom\src
```

## Running

You need an IWAD (`doom1.wad`, `doom.wad`, `doomu.wad`, `doom2.wad`, `plutonia.wad`,
`tnt.wad`, or Freedoom renamed to one of those). rdoom looks in the folder
named by `DOOMWADDIR`. If that isn't set, it looks in the current folder,
then in the folder `rdoom.exe` is in.

The game data installed is id's free shareware DOOM v1.9
(`target\release\doom1.wad`): episode 1, nine levels. The other episodes
need a bought copy of DOOM. To use one, put its `doom.wad` in
`target\release\` (name The Ultimate DOOM's `doomu.wad`, for episode 4).
If a folder holds several IWADs, DOOM II ones win over DOOM 1 ones.

Freedoom, used for earlier testing, is in `freedoom-unused\` and is not
loaded.

To start a level directly: `rdoom.exe -warp 1 1` is E1M1 (`-warp e1m1` does
not work).

`cargo clean` deletes `doom1.wad`.

```bash
rdoom.exe
```

The command line is the same as linuxdoom's (`-warp`, `-skill`, `-file`,
`-playdemo`, `-timedemo`, `-record`, `-nomonsters`, `-respawn`, `-fast`,
`-deathmatch`, `-altdeath`, `-devparm`, `-config`, ...). Extra flags:

- `-1` `-2` `-3` `-4` set the window scale (default `-2`). The image stays
  4:3 and is letterboxed when you resize the window.
- `-grabmouse` captures the mouse for turning.
- `-sndserver` sends sound effects to `sndserver.exe` through a pipe, like
  the Linux build did, instead of mixing them in-process.

Options > More Settings in the game menu has added switches (also in the
settings file):

- **FPS Counter** (`show_fps`): frame rate in the top right corner.
- **FPS Cap (35)** (`fps_cap`): off by default. Off draws as many frames as
  possible, with in-between positions (`r_interp.rs`); the game itself still
  runs at 35 tics per second. On is the original 35 fps.
- **Full Screen** (`fullscreen`): borderless full screen. Alt+Enter also
  switches, and `-fullscreen` / `-window` override it at startup.
- **Controls** (`modern_controls`): Classic is the original keys. Modern is
  WASD to move, mouse to turn, left click to fire, E, Space or right click to
  use, always run (Shift walks), and the wheel or 1-7 for weapons. The arrow
  keys and Ctrl still work. The mouse is let go in menus and when paused.

Alt+F4 quits. The icon is `doom/res/rdoom.ico`, embedded by `doom/build.rs`.

Settings are saved in `.doomrc` in `%HOME%`, or in `%USERPROFILE%` if
`HOME` is not set.

### Network games

- **UDP, by hand** (same as linuxdoom): every player runs
  `rdoom -net <player 1-4> <other host> [<other host> ...]`. Add `-port <n>`
  to change port 5029.
- **LAN, automatic** (`ipxsetup.exe`): every player runs
  `ipxsetup -nodes <n> [doom options]`. The nodes find each other by UDP
  broadcast and pick player numbers by address, as the IPX driver did,
  then each one starts rdoom with the right `-net` line. Options:
  - `-port <n>`: shared setup and game port.
  - `-bcast <addr>`: subnet broadcast address, for machines with several
    network cards.
  - `@file`: read arguments from a response file.
- **Serial / modem** (`sersetup.exe`): each player runs one of these:
  - `sersetup -com2 -19200`: null-modem cable.
  - `sersetup -dial <number>` and `sersetup -answer`: modem. Both read
    `modem.cfg` (line 1: init string, line 2: hang-up string, line 3:
    baud rate).

  sersetup does the original handshake, then starts rdoom and relays its
  UDP packets over the COM port using the original framing. Options:
  - `-player1` / `-player2`: force the player order.
  - `-gameport` / `-relayport`: local UDP ports, default 5029 and 5030.

## How the port is written

It is a faithful, module-for-module translation, meant to be read side by
side with the C:

- Each C file is one Rust module. Exceptions:
  - The small headers and helpers are gathered in `defs.rs` and
    `m_misc_small.rs`.
  - `r_sky` lives in `r_bsp.rs`.
- Original names and global state are kept: `static mut`, raw pointers and
  `#[repr(C)]` structs. Enums are `i32` constants.
- The zone allocator, WAD loading and the renderer are line-for-line
  ports.
- Integer overflow wraps like C (`overflow-checks = false`), which matters
  for fixed-point math and demo sync.
- C string helpers (`c!`, `sprintf!`, `strcpy`, ...) live in `clib.rs`.

## Deliberate differences from the C code

Platform:

- Video: a Win32 window with an 8-bit DIB, replacing X11/MIT-SHM.
- Sound: in-process mixing to waveOut, replacing `/dev/dsp`.
- Music: the WAD's MUS songs play on the default Windows MIDI device
  (`i_music.rs`). linuxdoom had no music. `-nomusic` turns it off. Songs in
  other formats (MIDI, OGG, MP3), as in Freedoom and many mods, are skipped.
- Networking: `std::net::UdpSocket`, with the same wire format and byte
  order.
- The IPX and serial drivers became launchers: they start rdoom and talk
  to it over UDP, instead of hooking an interrupt vector.
  - IPX does not exist on modern Windows, so node discovery uses UDP
    broadcast.
  - The serial driver uses Win32 COM-port calls rather than programming
    the UART directly.
  - These DOS-only options are accepted and ignored: `-vector`, `-port`
    and `-irq` for the serial driver, and `-8250`.
  - Drones are not supported, because rdoom's UDP driver has no drone mode
    (linuxdoom's didn't either).
- `-statcopy` (a DOS external-statistics pointer) is not supported.

64-bit fixes:

- Zone blocks are 8-byte aligned.
- WAD structures are read unaligned.
- Blockmap and linedef indices are read as unsigned 16-bit.
- Savegames are not compatible with DOS/Linux saves:
  - The buffer is 1 MB.
  - The format stores 64-bit-sized structures.
  - `mobj->tracer` is cleared on load.

Bug fixes. These are crashes or obvious mistakes in the release that don't
affect demo sync:

- `R_CheckPlane` raises the "no more visplanes" error instead of writing
  past the array.
- `spechit` overflow is kept from corrupting memory.
- `AM_clipMline` guards against division by zero.
- `if (french)` / `if (commercial)` (always true) became `language ==
  french` / `gamemode == commercial` in `hu_stuff`, `wi_stuff` and
  `WI_drawAnimatedBack`.
- Linked sound effects (e.g. the chaingun pistol sound) were silent
  because of a length bug in `i_sound.c` and `soundsrv`. Now fixed.
- Switch "button" sounds now play from the right place
  (`P_UpdateSpecials`).

## Status

- Everything builds warning-free.
- Tested with shareware DOOM v1.9:
  - E1M1 starts from the menu, and all nine levels start.
  - Its three built-in demos run to the end.
- Tested with Freedoom 0.13.0:
  - All 8 built-in demos in `freedoom1.wad` and `freedoom2.wad` play to
    the end with `-timedemo`, including the multiplayer ones.
  - The title screen, attract loop and in-game view render correctly.
  - `-sndserver` starts the sound server.
- v1.9 demos (version byte 109) are accepted alongside 1.10 demos.
- Not tested yet:
  - Savegames, and real network/serial games between machines.
  - Whether demos stay in sync (there was no reference engine to compare
    against).
