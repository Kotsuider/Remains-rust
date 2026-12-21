# Remains Rust

**English** · [Русский](README.ru.md)

Remains Rust is an unofficial Rust port of ** FoE:Remains** for Windows x64. Its current focus is movement. The client reads the original game's materials and room layouts, simulates movement at 30 ticks per second and interpolates the result between ticks.

**Early prototype.** You can explore three rooms using a visible collision box. The colored shapes show the geometry used by the simulation. Original artwork, sound, combat, room transitions, saves, the campaign and DLC are still outside this build. Movement has not yet been verified tick by tick against the original.

## Roadmap

**The next milestone** is to record movement in the original AIR game and compare falls, jumps and crouching tick by tick. Then check ladders, slopes and swimming, and connect the first rooms through their exits.

### Completed

- [x] **0. Original game research.** Unpack and index the base game, trace the update loop and document the collision rules.
- [x] **Data import.** Read 67 material definitions from `pfe.swf` and decode all 658 room templates from 29 XML files in both normal and mirrored orientations.
- [x] **Simulation and client.** Run the simulation at 30 Hz with interpolated rendering. Test movement at different frame rates and provide four interactive scenarios across three rooms.
- [x] **Build tooling.** Add a Windows x64 build script, SHA-256 checksums and a GitHub Actions workflow for pre-releases.

### In progress

1. **Game data and reference recordings.** The importer reads room geometry. Next, import player parameters and build a replay tool that reports the first tick where Rust and AIR diverge.
2. **Movement and collisions.** Walking, jumping, crouching, one-way platforms, ladders, slopes and swimming work in the prototype. Verify them against AIR and add moving platforms, dashing and flight.
3. **Graphics and audio.** The client renders a diagnostic view. Bring in original textures, sprite sheets, layered character animations, weapon attachment points, camera movement and sound. Cache converted assets locally.

### Planned

4. **First playable section.** Connect rooms, run tutorial triggers, open containers, collect items and fight one enemy. Add damage, terrain destruction and save/load for this section.
5. **Game systems.** Expand weapons, magic, telekinesis, AI, loot, trading, character progression and SATS. Implement the HUD, menus and localization.
6. **Campaign and DLC.** Add level generation, challenges, quests, bosses and endings. Verify each route and support DLC resource profiles.
7. **Release readiness.** Test clean installations, cache updates and recovery, scaling, memory use and long sessions. Verify that one EXE starts the game alongside the original installation.

See the [technical plan and acceptance criteria](Docs/port.md) in Russian.

## Run a pre-release

You need the base Windows Steam installation of Remains and a DirectX 12 capable GPU. The repository and release downloads contain no original game files.

1. Open **Releases** on GitHub and download `RemainsRust.exe` from a **Pre-release**. The adjacent `SHA256SUMS.txt` contains its checksum.
2. In Steam, open the game's local files. Copy `RemainsRust.exe` next to `Remains.exe`. Keep both files.
3. Launch `RemainsRust.exe`. Press **F2** and hold **D** to try the incline.

The client locates the installation from its own executable path. It reads `application.xml`, the SWF banks and `Rooms/rooms_begin.xml` directly. You can leave the original launcher and saves untouched. No separate extraction step, Java or FFDec is required.

## Controls

| Key | Action |
| --- | --- |
| A / D or ← / → | Move left / right |
| W or ↑ | Jump, swim up or let go of a ladder |
| E | Climb or swim up |
| S or ↓ | Crouch, climb down or dive |
| S + W | Drop through a one-way platform |
| R | Reset to the current starting point |
| Space / Esc | Pause / quit |

| Scenario | Try this |
| --- | --- |
| **F1** · Tutorial | Hold S and move right through the low tunnel. Press S + W over the orange platform. |
| **F2** · Slopes | Walk up the incline to the right and back down to the left. |
| **F3** · Water | Wait until the box sinks. Hold E to surface, then S to dive. |
| **F4** · Ladder | Hold E to climb, release to stop, then hold S to descend. |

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

Change the example path to your Steam library. The first command after setting the path runs all tests, including local room and movement checks. The last command opens a window, cycles through F1–F4 and exits. Exit code 0 means all four scenarios passed. Omit `--smoke-test` to play interactively without copying the executable.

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
| [remains-data](crates/remains-data) | Shared tile and room types |
| [remains-import](crates/remains-import) | SWF string pools, material definitions and XML room decoding |
| [remains-sim](crates/remains-sim) | Fixed-step simulation and tile collisions |
| [remains-client](crates/remains-client) | Window, input and GPU rendering with winit and wgpu |

Russian development notes cover [the original engine](Docs/original.md), [architecture and milestones](Docs/port.md), [trade logic](Docs/trade-review.md) and [optional local extraction](Docs/extraction.md). Please keep game assets, decompiled files and saves out of contributions.
