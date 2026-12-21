# Remains Rust

**English** · [Русский](README.ru.md)

Remains Rust is an unofficial Rust port of ** FoE:Remains** for Windows x64. Its current focus is movement. The client reads the original game's materials and room layouts, simulates movement at 30 ticks per second and interpolates the result between ticks.

**Early prototype.** The client loads 20 rooms from `rooms_begin.xml`, displays original material textures and lets you cross open edges between adjacent rooms. The client builds player animations from the local `pfe.swf`. Press F5 to inspect collision bounds. Doors, scripts, sound, combat, saves, the campaign and DLC are still planned.

## Roadmap

Twenty [AIR scenarios](Docs/port.md#запись-движения-air) check 2,900 movement ticks. The next step is to connect moving supports to room objects.

### Completed

- [x] **0. Original game research.** Unpack and index the base game, trace the update loop and document the collision rules.
- [x] **Data import.** Read 67 material definitions from `pfe.swf` and decode all 658 room templates from 29 XML files in both normal and mirrored orientations.
- [x] **Simulation and client.** Run the simulation at 30 Hz with interpolated rendering. Test movement at different frame rates and provide nine interactive scenarios across four rooms.
- [x] **Room transitions and textures.** Test open exits in all four directions and load foreground and background material textures from `texture.swf`.
- [x] **Player.** Load nine `visualPlayer` clips for standing and crouching, trotting, running, moving uphill and downhill, crawling, jumping, climbing and swimming.
- [x] **Scenery and camera.** Load background objects from `texture1.swf`, ladder, stair and water clips, room color presets and three camera modes.
- [x] **Port tracking.** Link AS3 methods to Rust functions in the [porting map](Docs/porting-map.md). The generator reads a local FFDec export to build [dependency levels](Docs/porting-levels.md).
- [x] **Build tooling.** Add a Windows x64 build script, SHA-256 checksums and a GitHub Actions workflow for pre-releases.

### In progress

1. **Game data and references.** Base littlepip stats are imported. Run `./tools/trace-air.ps1 -Game C:\Remains` with Java and FFDec to compare movement. Pers models speed, encumbrance and flight eligibility.
2. **Movement and collisions.** The client supports sprinting, dashing, jumping, crouching, ladders, slopes and swimming. Test moving platforms and flight in F9 and F10.
3. **Graphics and audio.** Add material masks, sprite sheets, equipment layers and combat animations, weapon attachment points, aim tracking and sound. Cache converted assets locally.

### Planned

4. **First playable section.** Implement doors, run tutorial triggers, open containers, collect items and fight one enemy. Add damage, terrain destruction and save/load for this section.
5. **Game systems.** Expand weapons, magic, telekinesis, AI, loot, trading, character progression and SATS. Implement the HUD, menus and localization.
6. **Campaign and DLC.** Add level generation, challenges, quests, bosses and endings. Verify each route and support DLC resource profiles.
7. **Release readiness.** Test clean installations, cache updates and recovery, scaling, memory use and long sessions. Verify that one EXE starts the game alongside the original installation.

See the [technical plan and acceptance criteria](Docs/port.md) in Russian.

## Run a pre-release

You need the base Windows Steam installation of Remains and a DirectX 12 capable GPU. The repository and release downloads contain no original game files.

1. Open **Releases** on GitHub and download `RemainsRust.exe` from a **Pre-release**. The adjacent `SHA256SUMS.txt` contains its checksum.
2. In Steam, open the game's local files. Copy `RemainsRust.exe` next to `Remains.exe`. Keep both files.
3. Launch `RemainsRust.exe`. Press **F2** and hold **E + D** to try the incline.

The client locates the installation from its own executable path. It reads `application.xml`, the SWF banks and `Rooms/rooms_begin.xml` directly. You can leave the original launcher and saves untouched. No separate extraction step, Java or FFDec is required.

## Controls

| Key | Action |
| --- | --- |
| A / D or ← / → | Move left / right |
| Shift + A / D | Run on level ground |
| X or Shift + double-tap A/D | Dash on the ground, with a 30-tick cooldown. |
| W, E or ↑ | Climb a ladder, stand up or swim up |
| Space or Z | Jump (Z without grabbing a ladder), let go or jump off with A / D |
| S or ↓ | Crouch (W / E to stand), climb down or dive |
| S + S or S + Space | Drop through a one-way platform |
| R | Reset to the current starting point |
| F5 | Toggle between textures and the collision view |
| F6 | Cycle through follow, cover and whole-room views |
| F12 | Toggle responsiveness mode (`RESP` — jump buffer, coyote time, instant sprint start / `CLASSIC` — 1:1 with AIR) |
| P / Esc | Pause / quit |

| Scenario | Try this |
| --- | --- |
| **F1** · Tutorial | Hold A to enter `room_0_0` from `room_1_0`, then D to return. Hold S to walk right through the low tunnel. |
| **F2** · Slopes | Hold E + D to climb, then A to descend. D alone takes the lower path. |
| **F3** · Water | Wait until the character is underwater. Hold E to surface, then S to dive. |
| **F4** · Ladder | Hold W, ↑ or E to reach the landing. Release to stop or hold S to descend. |
| **F7** · Crawlspace | Hold E + D to climb the ledge and crouch. Keep moving right. Use E + A from the other side. |
| **F8** · Shore | Hold Space + D to jump onto the right bank. E or W alone swims to the surface. |
| **F9** · Platform | Land on the moving platform above the pool. Jump with Space or Z, or drop through with S + S or S + Space. |
| **F10** · Flight | Tap Space or Z in midair to toggle flight. From the ground, jump first and release. Fly up with W/E, down with S and sideways with A or D. |
| **F11** · Floating box | Leave the controls idle. The player lands on a wooden box and sinks with it. F5 shows collision bounds. |

The window title shows the current support, water state, frame rate and simulation tick. Losing focus pauses the simulation.

## Build from source

Use Windows x64, [Rust via rustup](https://rustup.rs/), Visual Studio Build Tools with **Desktop development with C++** (MSVC and Windows SDK), and PowerShell 7. Open a terminal in the repository root. Building and running the default tests requires no game files.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal --component rustfmt --component clippy
pwsh -NoProfile -File ./tools/build.ps1
```

The [build script](tools/build.ps1) checks formatting, runs Clippy and tests, then builds the release executable with the MSVC runtime linked statically. Outputs are `dist/RemainsRust.exe` and `dist/SHA256SUMS.txt`. To build just the executable, use the following command. Its output is `target/release/RemainsRust.exe`.

```powershell
cargo +stable-x86_64-pc-windows-msvc rustc --release --locked -p remains-client --bin RemainsRust -- -C target-feature=+crt-static
```

### Test with a local installation

Change the example path to your Steam library. The first command after setting the path runs all tests, including local room and movement checks. The last command opens a window, cycles through F1–F4 and F7–F11 and exits. Exit code 0 means all nine scenarios passed. Omit `--smoke-test` to play interactively without copying the executable.

```powershell
$env:REMAINS_GAME = 'C:\Program Files (x86)\Steam\steamapps\common\Remains'
cargo +stable-x86_64-pc-windows-msvc test --workspace --release --locked -- --include-ignored
& .\dist\RemainsRust.exe --game-dir $env:REMAINS_GAME --smoke-test 2>&1 | Out-String
$LASTEXITCODE
```

## Continuous integration

The [Windows workflow](.github/workflows/windows.yml) runs the shared build script for pull requests targeting `main`, pushes to `main` and manual runs. All successful builds provide a downloadable artifact. Tests that require a local game installation or a GPU run separately on a developer machine.

Only a successful **push to main** publishes a GitHub pre-release. Each release points to the tested commit and includes the EXE and its SHA-256 checksum. Tags follow `ci-<run>-<attempt>-<short-commit>`. The workflow uses the built-in GitHub token and leaves the stable Latest release unchanged.

## Project layout

| Crate | Responsibility |
| --- | --- |
| [remains-data](crates/remains-data) | Shared tile, room and class layout types |
| [remains-import](crates/remains-import) | SWF assets, material definitions, XML room decoding and player rasterization |
| [remains-logic](crates/remains-logic) | Idiomatic Rust implementations of 461 level-one methods (`native/`), `generated/` parity oracle and session `Runtime` |
| [remains-sim](crates/remains-sim) | Fixed-step simulation and tile collisions |
| [remains-replay](crates/remains-replay) | Tick-by-tick comparison with AIR recordings |
| [remains-client](crates/remains-client) | Window, input and GPU rendering with winit and wgpu |

Russian development notes cover [the original engine](Docs/original.md), [architecture and milestones](Docs/port.md), [trade logic](Docs/trade-review.md) and [optional local extraction](Docs/extraction.md). Please keep game assets, decompiled files and saves out of contributions.
