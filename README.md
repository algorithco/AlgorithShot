<p align="center">
  <img src="desktop/src-tauri/icons/logo.svg" width="112" height="112" alt="Doty logo">
</p>

<h1 align="center">Doty</h1>

<p align="center">
  A screenshot app for Windows, macOS and Linux that captures exactly what you need, finds it again by
  the text inside it, and hides private data before you share it.<br>
  Open source, offline, in English, Uzbek and Russian.
</p>

<p align="center">
  Formerly AlgorithShot. Your screenshots, library and settings are preserved.
</p>

<p align="center">
  <a href="https://github.com/algorithco/Doty/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/algorithco/Doty?label=release&labelColor=111111&color=ffd300"></a>
  <a href="https://github.com/algorithco/Doty/actions/workflows/ci.yml"><img alt="CI status" src="https://github.com/algorithco/Doty/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <img alt="Platforms: Windows, macOS, Linux X11" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20X11-111111">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-111111"></a>
</p>

<p align="center">
  <a href="https://github.com/algorithco/Doty/releases/latest"><b>Download</b></a> ·
  <a href="desktop/README.md">Desktop guide</a> ·
  <a href="doty-api/README.md">API</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="SECURITY.md">Security</a>
</p>

## Features

- **Capture exactly:** one hotkey freezes the screen. Drag a region, click a
  window, capture the full screen or a fixed size, or use a timer. Hold Ctrl to
  adjust the capture with its size in real pixels.
- **Screen tools:** copy text from anything on screen with offline OCR, scan QR
  codes and barcodes, pick colours, measure with the ruler, and pin a capture
  on top of other windows.
- **Edit and protect:** crop, annotate, blur or pixelate. A privacy check hides
  emails, phone numbers, cards, IDs, keys and faces in one go.
- **Find it again:** the library searches the text inside screenshots, the app,
  the window title or website, and the date. Latin and Cyrillic both match.
- **Private by design:** everything works offline, and nothing is uploaded.
  Screenshots are saved to your `Pictures/Doty` folder. If you already used
  AlgorithShot, your existing `Pictures/AlgorithShot` folder keeps being used
  as-is — nothing is moved or merged.
- **Signed updates:** the app tells you when a new version is out and installs
  it when you click **Update now**.

## Download

Choose the installer for your platform from the
[latest release](https://github.com/algorithco/Doty/releases/latest):

| Platform | Download | Requirements |
| --- | --- | --- |
| Windows | `*_x64-setup.exe` | Windows 10/11 x64 and WebView2 |
| macOS | `*_universal.dmg` | macOS 12+, Intel or Apple Silicon |
| Linux | `*.AppImage`, `*.deb` or `*.rpm` | x86_64, Ubuntu 24.04 or compatible, X11 desktop |

On macOS, grant Screen Recording permission for capture and Accessibility
permission for element selection and browser context. Linux's full feature set
requires an X11 session; Wayland's window and global shortcut restrictions are
outside the supported desktop configuration. See the [desktop guide](desktop/README.md).

The [Releases](https://github.com/algorithco/Doty/releases)
page has notes for every version. This repository contains the desktop app and
API source, official installers, signatures, checksums and the update feed.

Versions 0.1.2 and 0.2.0 used a retired update location. Install 0.2.1 or newer
once from this repository to restore automatic updates. Screenshots and settings
are preserved when installing over an older version.

## Repository

Doty contains a native screenshot desktop app and a separate HTTP API.

```text
Doty/
  desktop/              React + TypeScript UI and Tauri/Rust desktop app
    src/                Library, overlay, editor, quick card and pinned shots
    src-tauri/          Platform backends, capture, OCR, SQLite and installers
    dev/                Browser fixtures and installer development tools
    scripts/            Signed desktop release tooling
    docs/               Desktop product, setup and update documentation
  doty-api/             TypeScript + Fastify backend
    src/                Application, configuration and server entry point
    test/               HTTP and configuration tests
  .github/              CI, issue and pull request templates, code owners
  pnpm-workspace.yaml   Workspace packages
  pnpm-lock.yaml        Shared dependency lockfile
```

The desktop app captures, edits, indexes and searches screenshots locally. The API
runs as a separate process and can be deployed independently. Its initial endpoints
provide service information and health checks. Accounts, uploads and cloud sync
are not implemented yet; starting the API does not upload desktop screenshots.

## Development

Use Node 24.13+ and pnpm 10.29.3. The tested Node version is recorded in
`.node-version`; `rust-toolchain.toml` pins Rust 1.98.1. Native desktop builds
need Rust and your platform's native tools: MSVC and WebView2 on Windows,
Xcode Command Line Tools on macOS, or WebKitGTK and the system development
libraries on Linux. The browser UI and API need only Node and pnpm.
See [CONTRIBUTING.md](CONTRIBUTING.md) for platform setup and testing details.

Clone the repository, then run the commands from its root:

```bash
git clone https://github.com/algorithco/Doty.git
cd Doty
pnpm install --frozen-lockfile
pnpm desktop:dev       # Tauri desktop app
pnpm dev               # desktop pages in a browser, with local fake data
pnpm api:dev           # API on http://127.0.0.1:3000, with watch mode
```

Run the desktop and API in separate terminals when both are needed. Individual
package commands also work inside `desktop/` and `doty-api/`.

The API's [Swagger UI](http://localhost:3000/docs/) lists the endpoints, request
and response schemas, and lets you send requests with **Try it out**. The
[OpenAPI schema](http://localhost:3000/openapi.json) is available as JSON.

```bash
pnpm typecheck         # both projects
pnpm test              # desktop and API tests
pnpm test:release      # desktop release metadata checks
pnpm build             # desktop frontend and API production builds
pnpm api:start         # start the built API
pnpm desktop:build:local # native executable; no private signing key needed
pnpm release:build     # native release artifacts for maintainer review
cargo test --manifest-path desktop/src-tauri/Cargo.toml --lib
```

`pnpm build` builds the frontend and API. `pnpm desktop:build:local` builds a
standalone native executable under `desktop/src-tauri/target/local/release/`
(`doty.exe` on Windows, `doty` on macOS/Linux).
Use `pnpm desktop:build:local --debug` for a faster debug build. Local builds
disable update checks and create no installer or update feed. Official installers
use the separate [maintainer release process](desktop/docs/UPDATES.md).

## Documentation

- [Desktop guide](desktop/README.md): features, local storage and the code layout
- [In-app updates and releases](desktop/docs/UPDATES.md): signing and publishing a version
- [Product plan](desktop/docs/PLAN.md): what the app is for and why
- [API guide](doty-api/README.md): endpoints, configuration and language tradeoffs
- [Roadmap](ROADMAP.md): priorities and ways to help
- [Third-party notices](THIRD_PARTY_NOTICES.md): dependencies and upstream code
- [Maintainer guide](docs/MAINTAINING.md): reviews, security and releases
- [Changelog](CHANGELOG.md): changes in each release

## Contributing

Contributions are welcome: bug reports, translations, documentation, tests and
code. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request, and
follow the [code of conduct](CODE_OF_CONDUCT.md). For help, see
[SUPPORT.md](SUPPORT.md).

Report security problems privately, as described in [SECURITY.md](SECURITY.md).
Do not open public issues for them.

## License

The desktop app and API are available under the [MIT License](LICENSE).
Dependencies retain their own licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
For use of the Algorithco and Doty names and logos, see
[BRANDING.md](BRANDING.md).
