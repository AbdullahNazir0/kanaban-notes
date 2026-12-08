# Kanaban Notes

Lightweight floating sticky-note kanban for the desktop. Each sticky is its own window so you can use your wallpaper as a map (handy on Fedora with no desktop icons).

**Stack:** Rust + iced (software renderer) + JSON on disk. No Electron / WebView.

## Features

- Floating frameless sticky windows (drag via the `::` grip)
- Colored card backgrounds + priority badges
- Date + weekday, checklist tasks, free-text notes
- Move tasks between stickies; link stickies together
- Collapse / hide / delete; overview map with link lines
- Control panel + tray menu (New sticky · Overview · Show/Hide · Quit)
- Auto-save; restart restores your full map

## Install

See **[INSTALL.md](INSTALL.md)** for Linux, macOS, and Windows — including how to **update without losing notes**.

Quick start (Linux):

```bash
git clone git@github.com:AbdullahNazir0/kanaban-notes.git
cd kanaban-notes
./scripts/install-linux.sh
kanaban-notes
```

Update later (notes stay safe):

```bash
cd kanaban-notes
./scripts/update.sh
```

## Develop

```bash
cargo run --release
```

## Data

Notes live **outside** the repo:

- Linux: `~/.local/share/kanaban-notes/state.json`
- macOS / Windows: see [INSTALL.md](INSTALL.md#data-location)

Installing or updating the app never deletes that file.

## Usage

1. Launch `kanaban-notes` — stickies restore from disk.
2. **+ New sticky** in the control panel, or **+** on a sticky, or tray → New sticky.
3. Drag by the `::` grip; resize with the bottom-right `◢` grip.
4. **Color** / priority badges cycle; edit date as `YYYY-MM-DD`.
5. **Hide** closes a window for now (still restored next launch). **Del** removes it from the map.
6. Everything auto-saves shortly after you edit.

## Resource goals

- Software renderer only (`tiny-skia`)
- Retained UI (idle when untouched)
- Single process, many native windows
- Atomic JSON writes, no database server
