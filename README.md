# *Fallout Equestria: Remains* — Rust port

**English** · [Русский](README.ru.md)　|　[Download](https://github.com/Kotsuider/Remains-rust/releases) · [Quick start](#quick-start) · [Roadmap](#roadmap) · [Build from source](#build-from-source)

**Remains Rust** is an unofficial Windows x64 port of the original Adobe AIR game. It reads rooms, textures and character animations from your installed copy and runs the simulation in Rust at 30 ticks per second.

> **Playable prototype** · Explore 20 opening rooms and try nine movement scenarios plus a weapon and inventory scenario. Doors, combat, quests, sound and saves still need to be connected to the client.

## Port progress

**1,028 of 1,769 methods ported (58.1%)** · [Detailed metrics](Docs/metrics.md) · [AS3 → Rust map](Docs/porting-map.md)

The levels below group ActionScript methods by their dependencies. The percentage counts ported methods. A method can pass its AIR comparison before the client starts using it.

| Dependency level | Rust methods | Status | Checks against the original |
| :--- | ---: | :--- | :--- |
| [0 · Class foundations](Docs/porting-levels.md#level-0) | 32 / 32 | ✅ Complete | 408 observations |
| [1 · Base methods](Docs/level-1.md) | 525 / 525 | ✅ Complete | [461 method scenarios](Docs/level-1-air.md) and 3,126 in-game observations |
| [2 · Gameplay systems](Docs/level-2.md) | 191 / 191 | ✅ Complete | [191 method scenarios](Docs/level-2-air.md) |
| [3 · Interactions and character logic](Docs/level-3.md) | 104 / 104 | ✅ Complete | [104 method scenarios](Docs/level-3-air.md) |
| [4 · Controls, locations and weapons](Docs/level-4.md) | 69 / 69 | ✅ Complete | [69 method scenarios](Docs/level-4-air.md) |
| [5 · Interface and gameplay systems](Docs/level-5.md) | 107 / 107 | ✅ Complete | [107 method scenarios](Docs/level-5-air.md) |
| [6 · Next dependency level](Docs/porting-levels.md#level-6) | 0 / 122 | Next | Five partial implementations |

<details>
<summary><strong>What works today</strong> · Client, importer and development tools</summary>

| Area | Available now |
| :--- | :--- |
| Rooms | Cross open exits in all four directions. The importer can read 658 room templates from 29 XML files in both orientations. |
| Movement | Run, dash, crouch, jump, crawl into low passages, climb ladders and swim ashore. Dedicated scenes cover flight, moving platforms and floating crates. |
| [Game session](crates/remains-client/src/session.rs) | One runtime per scenario links the player, rooms, inventory and HUD. [Recorded method calls](Docs/client-links.txt) show which connections run in the client. |
| Inventory | Take fixed loot, switch supported guns and load or unload ammunition. The HUD shows the magazine, reserve and weapon status. |
| Rendering | Original textures, background objects, water, room tints, nine character animation clips and three camera modes. Rendering interpolates between simulation ticks. |
| Verification | Replay 2,900 movement ticks across [20 AIR scenarios](Docs/port.md#запись-движения-air). Compare individual methods and record which Rust functions run in the client. |
| Builds | Windows x64 pre-releases with SHA-256 checksums and a [GitHub Actions workflow](.github/workflows/windows.yml). |

</details>

## Quick start

You need the Windows Steam version of Remains and a DirectX 12 GPU. The port ships without the original game assets.

1. Download `RemainsRust.exe` from a [GitHub pre-release](https://github.com/Kotsuider/Remains-rust/releases). The checksum is in `SHA256SUMS.txt`.
2. In Steam, browse the game's local files. Place the new executable **next to** `Remains.exe` and keep both launchers.
3. Start `RemainsRust.exe`. Press **F7** and hold **E + D** to climb into a low passage, or press **F8** and hold **Space + D** to jump ashore.

The client reads the files in its own directory. No manual extraction, Java or FFDec is needed to play.

<details>
<summary><strong>Controls and all ten scenarios</strong></summary>

| Key | Action |
| --- | --- |
| A / D or ← / → | Move left / right |
| Shift + A / D | Run on level ground |
| X or Shift + double-tap A/D | Dash on the ground, with a 30-tick cooldown. |
| W, E or ↑ | Climb a ladder, stand up or swim up |
| Space or Z | Jump (Z without grabbing a ladder), let go or jump off with A / D |
| S or ↓ | Crouch (W / E to stand), climb down or dive |
| S + S or S + Space | Drop through a one-way platform |
| F | Take the nearest available container’s fixed contents |
| Tab · PgUp / PgDn | Toggle inventory · change page |
| Q · L / U | Cycle guns · load / unload |
| R | Restart the current scenario and clear inventory |
| F5 | Toggle between textures and the collision view |
| F6 | Cycle through follow, cover and whole-room views |
| F12 | Toggle responsiveness mode (`RESP` — jump buffer, coyote time, instant sprint start / `CLASSIC` — original input timing) |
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
| **G** · Armory | Press F twice to collect the revolver and ten rounds. Open Tab, press L to load five rounds, then U to return them. Loot persists across room exits until you restart or change scenarios. |
| **F11** · Floating box | Leave the controls idle. The player lands on a wooden box and sinks with it. F5 shows collision bounds. |

The window title shows the current support, water state, frame rate and simulation tick. Losing focus pauses the simulation.

</details>

## Roadmap

Each [dependency level](Docs/porting-levels.md) follows the same sequence. Translate the AS3 methods, compare them with AIR, rewrite them in Rust, then compare all three versions and rerun earlier checks.

| Stage | Goal |
| :--- | :--- |
| **Next · Level 6** | Group 122 methods by subsystem and port them in dependency order. Track client integration alongside the method count. |
| **First playable section** | Connect doors and tutorial triggers, containers, loot, one enemy, combat damage, destructible terrain and save/load. |
| **Presentation and controls** | Add material masks, equipment layers, weapon positioning, combat animations, sound, HUD, menus and settings. |
| **RPG systems** | Expand weapons, magic, telekinesis, S.A.T.S., enemy AI, trading and character progression. |
| **Campaign** | Add generation, quests, challenges, bosses, endings and DLC profiles. |
| **[Typed Rust architecture](Docs/port.md#нативизация-архитектуры)** | Once gameplay logic is ported, replace dynamic AS3 objects and dispatch with typed Rust. Repeat AIR comparisons and measure tick time and memory use. |
| **Release** | Test clean installs, scaling, memory use and long sessions. |

### Planned enhancements

- **RTX lighting** — Explore optional ray-traced light and shadows in 2D rooms, with a standard rendering path for other GPUs.
- **Ragdoll physics** — Explore how characters react to impacts, falls and explosions, including how they land on slopes and platforms.

Both features are planned experiments. See the [technical plan and acceptance criteria](Docs/port.md) for the base port.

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

<details>
<summary><strong>Local tests and continuous integration</strong></summary>

### Test with a local installation

Change the example path to your Steam library. The first command after setting the path runs all tests, including local room and movement checks. The last command opens a window, cycles through F1–F4, F7–F11 and G and exits. Exit code 0 means all ten scenarios passed. Omit `--smoke-test` to play interactively without copying the executable.

```powershell
$env:REMAINS_GAME = 'C:\Program Files (x86)\Steam\steamapps\common\Remains'
cargo +stable-x86_64-pc-windows-msvc test --workspace --release --locked -- --include-ignored
& .\dist\RemainsRust.exe --game-dir $env:REMAINS_GAME --smoke-test 2>&1 | Out-String
$LASTEXITCODE
```

### Continuous integration

The [Windows workflow](.github/workflows/windows.yml) runs the shared build script for pull requests targeting `main`, pushes to `main` and manual runs. All successful builds provide a downloadable artifact. Tests that require a local game installation or a GPU run separately on a developer machine.

Only a successful **push to main** publishes a GitHub pre-release. Each release points to the tested commit and includes the EXE and its SHA-256 checksum. Tags follow `ci-<run>-<attempt>-<short-commit>`. The workflow uses the built-in GitHub token and leaves the stable Latest release unchanged.

</details>

<details>
<summary><strong>Workspace and developer notes</strong></summary>

| Crate | Responsibility |
| --- | --- |
| [remains-data](crates/remains-data) | Shared tile, room and class layout types |
| [remains-import](crates/remains-import) | SWF assets, material definitions, XML room decoding and player rasterization |
| [remains-logic](crates/remains-logic) | Game logic for levels 1–5, the session runtime and reference translations for AIR comparisons |
| [remains-sim](crates/remains-sim) | Fixed-step simulation and tile collisions |
| [remains-replay](crates/remains-replay) | Tick-by-tick comparison with AIR recordings |
| [remains-client](crates/remains-client) | Window, input and GPU rendering with winit and wgpu |

Russian development notes cover [the original engine](Docs/original.md), [architecture and milestones](Docs/port.md), [trade logic](Docs/trade-review.md) and [optional local extraction](Docs/extraction.md). Please keep game assets, decompiled files and saves out of contributions.

</details>

## Related projects

- [Fallout Equestria: Remains](https://foe-remains.gitlab.io/main_en.html) — Official site of the original game.
- [h67ma/foerr](https://github.com/h67ma/foerr) — An independent rewrite in C++ and SFML.
