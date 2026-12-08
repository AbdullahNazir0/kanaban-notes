# Install Kanaban Notes

Kanaban Notes stores **your notes separately from the app binary**.

| What | Where |
|------|--------|
| App binary | installed on your `PATH` (e.g. `~/.local/bin`) |
| Your map / notes | platform data directory (see [Data location](#data-location)) |

Updating the app only replaces the binary. **Your stickies, positions, links, and checklist data stay put.**

---

## Prerequisites

You need a Rust toolchain (`rustc` / `cargo`):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Restart the terminal (or `source ~/.cargo/env`) so `cargo` is on your `PATH`.

---

## Linux

### Dependencies

**Fedora**

```bash
sudo dnf install gcc make pkgconf openssl-devel
```

**Debian / Ubuntu**

```bash
sudo apt update
sudo apt install build-essential pkg-config libssl-dev
```

**Arch**

```bash
sudo pacman -S base-devel openssl
```

Tray uses the KSNI / StatusNotifier backend. If no tray icon appears, the **Kanaban** control window still opens with New sticky / Overview / Quit.

### Install (first time)

```bash
git clone git@github.com:AbdullahNazir0/kanaban-notes.git
cd kanaban-notes
./scripts/install-linux.sh
```

Or:

```bash
cargo install --path . --force
```

Make sure `~/.local/bin` is on your `PATH` (the install script uses that location).

Launch:

```bash
kanaban-notes
```

You should also get a desktop entry (app menu) after `./scripts/install-linux.sh`.

### Update (keep your notes)

```bash
cd kanaban-notes
git pull
./scripts/update.sh
```

Same effect:

```bash
./scripts/install-linux.sh
```

Notes file is **not** touched.

---

## macOS

### Dependencies

```bash
xcode-select --install   # Apple Command Line Tools, if missing
```

Install Rust via rustup (see Prerequisites).

### Install

```bash
git clone git@github.com:AbdullahNazir0/kanaban-notes.git
cd kanaban-notes
cargo install --path . --force
```

Launch:

```bash
kanaban-notes
```

(`cargo install` puts the binary in `~/.cargo/bin` — keep that on your `PATH`.)

Optional: create an Automator / shell alias, or wrap with a `.app` later if you want Dock integration.

### Update

```bash
cd kanaban-notes
git pull
cargo install --path . --force
```

Your notes remain in the macOS Application Support folder (see below).

---

## Windows

### Dependencies

1. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload  
   **or** a full Visual Studio install with C++ tools.
2. Install Rust via [rustup](https://rustup.rs/) (MSVC toolchain is the usual choice).

### Install (PowerShell or Git Bash)

```powershell
git clone git@github.com:AbdullahNazir0/kanaban-notes.git
cd kanaban-notes
cargo install --path . --force
```

Launch:

```powershell
kanaban-notes
```

Ensure `%USERPROFILE%\.cargo\bin` is on your user `PATH`.

### Update

```powershell
cd kanaban-notes
git pull
cargo install --path . --force
```

Notes stay under your Roaming AppData folder (see below).

---

## Data location

Do **not** put notes inside the git clone. The app already writes here:

| OS | Path |
|----|------|
| Linux | `~/.local/share/kanaban-notes/state.json` |
| macOS | `~/Library/Application Support/app.kanaban.kanaban-notes/state.json` |
| Windows | `%APPDATA%\kanaban\kanaban-notes\state.json` |

Backup = copy that `state.json` file. Restore = put it back before launching.

---

## Uninstall (keeps or removes notes)

**Remove the app only** (notes stay):

```bash
# Linux (script install)
rm -f ~/.local/bin/kanaban-notes
rm -f ~/.local/share/applications/kanaban-notes.desktop

# cargo install (Linux / macOS / Windows)
cargo uninstall kanaban-notes
```

**Also delete notes** (destructive):

```bash
# Linux
rm -rf ~/.local/share/kanaban-notes

# macOS
rm -rf ~/Library/Application\ Support/app.kanaban.kanaban-notes

# Windows (PowerShell)
Remove-Item -Recurse -Force "$env:APPDATA\kanaban\kanaban-notes"
```

---

## Develop → update loop

1. Edit code in your clone.
2. Test: `cargo run --release`
3. Install/update on this machine: `./scripts/update.sh` (Linux) or `cargo install --path . --force`
4. Commit & push when ready; on another machine `git pull` + install/update again.

Your map survives every update as long as you do not delete the data directory.
