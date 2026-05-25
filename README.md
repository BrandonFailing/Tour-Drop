<p align="center">
  <img src="docs/images/tour-drop-mermaid-diagram-giga-reduced.png" alt="TourDrop workflow diagram" width="860">
</p>

# TourDrop

**Offline 360 Tour Launcher** for static virtual tour exports.

TourDrop is a small Windows desktop app that lets you import a zipped or unzipped 360 tour export, detect the correct tour root, and open the tour in your default browser through a local offline server.

It is built for real estate media creators, 360 tour providers, agencies, and anyone who needs to preview, archive, demo, or hand off a static tour without uploading it or running a manual command-line server.

> [!NOTE]
> TourDrop is currently packaged for Windows. The app is built with Tauri and designed with cross-platform desktop support in mind, but macOS/Linux installers are not part of the current release.

## Features

- Import `.zip` tour exports.
- Import unzipped tour folders.
- Drag and drop ZIPs or folders into the app.
- Detect the best tour root containing `index.html`.
- Prioritize CloudPano-style exports with `js/tourData.js`.
- Serve the tour from `127.0.0.1` on a random available port.
- Open the tour in the system default browser.
- Avoid common `file://` browser restrictions.
- Remember the last loaded tour.
- Stop the local server when the app closes.

## Why This Exists

Many hosted 360 tour exports are static websites, but opening `index.html` directly can break because browsers restrict local file access, module loading, asset paths, and fetch behavior.

TourDrop solves that by quietly starting a local HTTP server and launching the tour at a URL like:

```txt
http://127.0.0.1:43817/
```

Everything stays local. No hosting. No terminal. No internet required after install.

## Installation

Download the latest Windows installer from the repository's **Releases** section. Use either the `.exe` setup installer or the `.msi` package, then run the installer and launch TourDrop.

<p align="center">
  <img src="docs/images/tour-drop-installation-instructions.png" alt="TourDrop installation instructions: open releases, download the Windows installer, and run it" width="860">
</p>

## Quick Start

1. Install TourDrop on Windows.
2. Open the app.
3. Drag in a tour ZIP or folder, or use **Choose ZIP** / **Choose Folder**.
4. Wait for **Tour ready**.
5. Click **Open Tour**.

For a more detailed walkthrough, see [instructions.md](instructions.md).

<p align="center">
  <img src="docs/images/tour-drop-instructions.png" alt="TourDrop instructions: publish, locate, and open your tour" width="760">
</p>

## Supported Tour Structure

TourDrop is optimized for CloudPano-style static exports:

```txt
CloudPano Tour/
  index.html
  assets/
  images/
  js/
    main.[hash].js
    tourData.js
    viewer-*.js
  public/
```

Generic static tours can also work as long as TourDrop can find an `index.html` file and the tour assets are included locally.

## How Detection Works

TourDrop scans the imported ZIP or selected folder for `index.html` files and scores candidate folders using signals like:

- `index.html`
- `js/tourData.js`
- `js/`
- `images/`
- `public/`
- `assets/`

The highest-scoring folder becomes the local server root.

## Current Limitations

- Windows installer only for now.
- Desktop only; mobile iOS/Android is not supported.
- One tour can be served at a time.
- No in-app tour preview; tours open in the default browser.
- No tour editing, analytics, hosting, accounts, cloud sync, or batch library.
- Folder imports are served from their original location, so moved/deleted folders cannot be reopened later.
- ZIP imports are extracted into TourDrop app storage and preserved there.

## Safety Model

TourDrop is intentionally local-first:

- The server binds only to `127.0.0.1`.
- It serves only the detected tour root.
- Path traversal requests are rejected.
- ZIP extraction rejects unsafe paths such as absolute paths or `..` segments.
- Tour files are launched, not rewritten.

## Development

Prerequisites:

- Node.js
- Rust
- Tauri desktop requirements for Windows

Install dependencies:

```bash
npm install
```

Run the frontend development server:

```bash
npm run dev
```

Run the Tauri app in development:

```bash
npm run tauri -- dev
```

Build the frontend:

```bash
npm run build
```

Run Rust tests:

```bash
cd src-tauri
cargo test
```

Build the Windows installer:

```bash
npm run tauri -- build
```

Installer outputs are generated under:

```txt
src-tauri/target/release/bundle/
```

## Tech Stack

- Tauri 2
- Rust
- React
- TypeScript
- Vite
- Tailwind CSS

## Project Status

TourDrop is an MVP. The core offline launch flow is implemented and working for CloudPano-style test exports, with Windows installer generation available.
