# 🎮 Felixo Game Launcher

<div align="center">

[![CI](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/actions/workflows/ci.yml/badge.svg)](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?style=for-the-badge&logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8D8?style=for-the-badge&logo=tauri&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-7-3178C6?style=for-the-badge&logo=typescript&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

**The games installed on your computer, from several stores and folders, in one place.**

[Leia em português](README.md) · [Usage](#-usage) · [Limitations](#-known-limitations) · [Roadmap](docs/ESCOPO-E-ROADMAP.md) · [Contributing](#-contributing)

</div>

---

## 📋 Contents

- [About](#-about)
- [Project structure](#-project-structure)
- [Features](#-features)
- [Documentation](#-documentation)
- [Usage](#-usage)
- [Known limitations](#-known-limitations)
- [License](#-license)
- [Author](#-author)
- [Contributing](#-contributing)

---

## 📋 About

Games tend to end up scattered: one library per store, others installed by hand, some on different drives. Felixo Game Launcher looks for what is already installed, shows it in a single library and tries to start a game with one click. Everything runs on your computer, with no store login and no data sent to the internet.

It **does not install or update** games: that remains the store's job.

**Status:** in development. There is one pre-release (v0.1.0) with Steam only; the `main` branch already has Epic, GOG, standalone games and hybrid launching, with the [limitations](#-known-limitations) below.

## 📁 Project structure

```
Felixo-Game-Launcher/
├── 📁 crates/            # Rust core
│   ├── 📁 fontes/        # One source per store (Steam, Epic, GOG, standalone)
│   ├── 📁 biblioteca/    # Local SQLite library
│   └── 📁 ipc/           # Contract with the interface
├── 📁 src-tauri/         # Tauri app (boundary between interface and core)
├── 📁 ui/                # TypeScript web interface, pt-BR and en
├── 📁 docs/              # Decisions, architecture, sources and roadmap
├── 📁 scripts/           # Icons and link checking
├── 📁 tests/             # Tests for the Python scripts
├── IA.md                 # Technical memory of the project
├── start_app.py          # Entry menu
└── README.md             # Portuguese version of this file
```

## 🚀 Features

What exists in the code today:

| Feature | Status |
| --- | --- |
| Steam: lists installed games and starts them through Steam | Detection checked against a real install on Windows; launching has not been tested end to end |
| Epic Games: reads the manifests and starts games through the Epic launcher | **Not checked** against a real install |
| GOG: reads the Windows registry and starts the executable | Windows only; **not checked** against a real install |
| Standalone games: each game inside the folders you point to | Checked on Windows |
| Hybrid launching: through the launcher and, if it is missing or fails, the executable | Checked on Windows with a game that has no launcher |
| Local library with search, sorting (including by size) and refresh on start | Implemented |
| Portuguese and English interface | Implemented |

## 📖 Documentation

The documents under `docs/` are in Portuguese for now.

- [Scope and roadmap](docs/ESCOPO-E-ROADMAP.md)
- [v1 decisions](docs/DECISOES.md)
- [Game sources](docs/FONTES-DE-JOGOS.md)
- [Architecture](docs/ARQUITETURA.md)
- [Writing a source](docs/CRIANDO-UMA-FONTE.md): how to add a store or launcher
- [Development: build, test and debug](docs/DESENVOLVIMENTO.md)
- [IA.md](IA.md): current state and decision log

## 🎯 Usage

### Option 1: download the pre-release

[Release v0.1.0](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/releases/tag/v0.1.0) is a **pre-release without code signing** and **only supports Steam**.

| System | File | Status |
| --- | --- | --- |
| Windows | `Felixo.Game.Launcher_0.1.0_x64-setup.exe` or `..._x64_en-US.msi` | The executable from the `.msi` was opened and listed the Steam games. |
| Linux | `.AppImage`, `.deb` or `.rpm` | Built by CI, but nobody has opened it yet. |
| macOS (Apple Silicon) | `.dmg` | Built by CI, but nobody has opened it yet. There is no Intel Mac build. |

Without a signature, Windows may show the SmartScreen warning and macOS may ask you to open it from the context menu (right click, Open). Signing is under evaluation.

**Verify the download:** starting with the next version, each Release ships a `SHA256SUMS.txt`. Download it into the same folder as the installer and compare:

```bash
sha256sum --ignore-missing -c SHA256SUMS.txt   # Linux
shasum -a 256 <file>                           # macOS
```

```powershell
Get-FileHash <file>                            # Windows
```

On macOS and Windows, compare the output with the file's line in `SHA256SUMS.txt`.

### Option 2: run from source (includes what is new on `main`)

Requirements: Git, Node.js 22 or newer, Rust and your system's build tools, described in [Development](docs/DESENVOLVIMENTO.md) (in Portuguese).

```bash
git clone https://github.com/Felipe-Alcantara/Felixo-Game-Launcher.git
cd Felixo-Game-Launcher
npm ci
npm run tauri -- dev
```

With Python 3.11 or newer, `python start_app.py` opens an arrow-key menu: **Start** (the installed app or development mode), **Install/Setup** (checks the tools and installs the dependencies), **Configure** and **Status**. On the first run it creates a `.venv` with what it needs. Details in [Development](docs/DESENVOLVIMENTO.md#menu-de-entrada) (in Portuguese).

## 🚧 Known limitations

- The Play button has not been tested end to end with Steam, Epic or GOG.
- Epic and GOG were written from documentation and tested with fabricated data only.
- Among standalone games, launchers and tools inside the folder may show up as games, and they cannot be hidden yet.
- Riot, Ubisoft, Battle.net, Rockstar, EA, Microsoft Store, Minecraft, Roblox, osu! and emulators have no source of their own yet.
- Moving, deleting, duplicates, favorites, play history and background scanning do not exist yet.
- `main` writes the library in a newer format: after using it, v0.1.0 refuses to open that library.

## 📝 License

[MIT](LICENSE).

## 👤 Author

**Felipe Alcantara** · [@Felipe-Alcantara](https://github.com/Felipe-Alcantara)

## 🤝 Contributing

The project is open to anyone who wants to join. Some ideas: write a source for a new store, check Epic or GOG on your computer and report what you saw, open the Linux or macOS packages. Start with the [contribution guide](CONTRIBUTING.md) and the [roadmap ideas](docs/ESCOPO-E-ROADMAP.md).

---

⭐ Enjoying it? Leave a star on the repository.
