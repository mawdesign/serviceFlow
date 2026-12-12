<p align=center>
   <img width=50% alt="serviceFlow" src="/docs/assets/SF_Logo.png" /><br/>
</p>
<h2 align=center><em>Media & Worship presentation. Sorted.</em></h2>

[![CI](https://github.com/mawdesign/serviceFlow/actions/workflows/ci.yml/badge.svg)](https://github.com/mawdesign/serviceFlow/actions/workflows/ci.yml)
[![Code licence: MIT OR Apache-2.0](https://img.shields.io/badge/code-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Docs licence: CC BY-SA 4.0](https://img.shields.io/badge/docs%20%26%20assets-CC--BY--SA%204.0-lightgrey.svg)](LICENSE-CC-BY-SA)
[![Claude](https://img.shields.io/badge/Claude-D97757?logo=claude&logoColor=fff)](https://claude.ai)
[![stability-wip](https://img.shields.io/badge/stability-wip-lightgrey.svg)](https://github.com/mkenney/software-guides/blob/master/STABILITY-BADGES.md#work-in-progress)

## Table of Contents

* [Introduction](#introduction)
* [Key Features](#key-features)
* [Design Patterns](#design-patterns)
* [Installation](#installation)
* [Testing and Feedback](#testing-and-feedback)
* [References, Inspirations, and Acknowledgements](#references-inspirations-and-acknowledgements)
* [AI Usage](#ai-usage)
* [Licence](#licence)

## Introduction

**serviceFlow** is a lightweight, fast, cross-platform media and worship presentation engine, built in Rust.

It is the desktop and web-assembly client for the **Lyric Sanctuary** suite, designed to manage and run entire services from start to finish. Originally inspired by OpenSong, serviceFlow reimagines live presentation from the ground up, moving beyond just songs to orchestrate your entire "run of show" including sermon slides, video playback, notices, and chord sheets.

It is built natively in pure Rust, aiming for low latency, multi-screen projection, and instant web access without the footprint of legacy systems.

The project is currently in **Phase 1: file compatibility and basic functionality**. The goal of this phase is to open an existing OpenSong data folder and run a real service from it, with the same songs, sets and styles. See [ROADMAP.md](ROADMAP.md) for the phases and [docs/target-app-parity.md](docs/target-app-parity.md) for progress.

## Key Features

* **Beyond songs:** Manage the whole service timeline, from notices and pictures to sermon slides and chord charts.
* **Powered by Rust:** Fast, crash-resistant and memory-efficient. Start-up is meant to be instant, even on older church laptops.
* **Cross-platform and WASM:** Native desktop apps (macOS, Windows, Linux) and a WebAssembly client that runs in a browser.
* **Chords and transposition:** Chords above lyrics, with on-the-fly transposition and capo.
* **Dual-screen output:** An operator window plus a full-screen output on a second display.
* **OpenSong compatibility:** Reads and writes OpenSong songs, sets and settings in place, so an existing library works as it is.

## Design Patterns

serviceFlow is built in layers, and a check keeps the dependencies between them in one direction.

* **Core with no I/O:** `serviceflow-core` holds the state and the commands that change it. Everything else drives it through that seam.
* **Storage behind traits:** `serviceflow-storage` defines the traits. `storage-fs` (desktop), `storage-web` (browser) and `storage-memory` (tests) implement them.
* **OpenSong files stay canonical:** serviceFlow-only data goes in a sidecar and does not alter the OpenSong files (see `docs/adr`).
* **Own slide renderer:** `serviceflow-render` lays out slides itself so output is the same on every platform.

Run `cargo xtask layers` to check the layering.

## Installation

serviceFlow is built from source. These steps cover Windows, macOS and Linux.

1.  **Prerequisites:**
    * **Git**: [git-scm.com/downloads](https://git-scm.com/downloads)
    * **Rust 1.95 or later**, which includes `cargo`. The easiest way to install it is [rustup](https://rustup.rs):
      <details>
      <summary>On Windows...</summary>

      Download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs), or use winget:

      ```powershell
      winget install Rustlang.Rustup
      ```

      Rust on Windows needs the Microsoft C++ build tools. If rustup reports they are missing, install them with:

      ```powershell
      winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
      ```

      Then close and reopen the terminal so `cargo` is on the path.
      </details>

      <details>
      <summary>On macOS and Linux...</summary>

      ```bash
      curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
      ```

      On macOS, run `xcode-select --install` first if you have no developer tools. On Linux you also need a C compiler and the usual window system development packages (on Debian or Ubuntu: `sudo apt install build-essential pkg-config libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev`).
      </details>

    * Check the install with `cargo --version`. To update an older Rust, run `rustup update`.
    * *Browser build only:* the WebAssembly target and [Trunk](https://trunkrs.dev):
      ```bash
      rustup target add wasm32-unknown-unknown
      cargo install trunk --locked
      ```

2.  **Clone the repository:**
    ```bash
    git clone https://github.com/mawdesign/serviceFlow
    cd serviceFlow
    git checkout phase-1
    ```

3.  **Run the desktop app:**
    ```bash
    cargo run --release -p serviceflow
    ```
    The first build downloads and compiles all dependencies, so it takes a few minutes. Later runs are fast.

4.  **Choose a data root:**
    * On first run the app asks for a data root: a folder in OpenSong layout (`Songs/`, `Sets/`, `Backgrounds/`, `Settings/`).
    * Point it at a **copy** of your OpenSong data folder while testing. serviceFlow saves changes to songs and sets in place.
    * To try it without your own data, use the sample library in `tests/fixtures/opensong`.
    * The app remembers the folder. To open a different one for a single run:
      ```bash
      cargo run --release -p serviceflow -- "C:\path\to\data-root"
      ```

5.  **Run in the browser (optional):**
    ```bash
    cd app
    trunk serve
    ```
    Then open <http://127.0.0.1:8770>.

### Download a test build

To try serviceFlow on a Windows PC without installing Rust, use a build from GitHub Actions:

1.  On GitHub, open **Actions**, then **Test builds**, and pick the latest run for the branch you want.
2.  Download the artifact `serviceflow-windows` (or `serviceflow-macos`) at the bottom of the run page. You need to be signed in to GitHub.
3.  Unzip it and run `serviceflow.exe`. No other install is needed.
4.  Windows SmartScreen warns about unknown apps because the exe is unsigned: click **More info**, then **Run anyway**.
5.  Point it at a **copy** of your OpenSong data folder, because serviceFlow saves changes in place.

### Development commands

```bash
cargo test                 # tests
cargo xtask layers         # architectural layering check
cargo xtask ci             # fmt, clippy, tests, layering and wasm check, as CI runs them
```

## Testing and Feedback

While Phase 1 is being tested, please record what you find on GitHub rather than in `TODO.md`.

* **Bugs and rough edges:** open an issue at [github.com/mawdesign/serviceFlow/issues](https://github.com/mawdesign/serviceFlow/issues) with the label `needs-triage`. Say what you did, what you expected and what happened, and include the song or set involved if you can.
* **"Is this what OpenSong does?" questions:** these live in [`TODO.md`](TODO.md). Tick an item off there and note the answer, or add a new item, when you have compared against the running OpenSong.

## References, Inspirations, and Acknowledgements

* [OpenSong](https://opensong.org/development/file-formats/) is the basis for the song, set and settings formats.
* [lyricSanctuary](https://github.com/mawdesign/lyricSanctuary) is the related lyric store that serviceFlow is designed to work with.
* [craft-libs](https://github.com/storytold/craft-libs) provides the window and UI foundations (see ADR-0008).

## AI Usage

This project is an experiment with utilising AI as a coding companion. Claude (Anthropic) has been used to help write and review code and documentation.

## Licence

The code is licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Documentation and assets are licensed under [CC BY-SA 4.0](LICENSE-CC-BY-SA). See [LICENSE](LICENSE) for details.
