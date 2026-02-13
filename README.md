# TUI Task Manager 2026

A modern terminal-based task manager built with Rust and Ratatui.

## Features

- **Add/Edit/Delete tasks** with title and description
- **Mark tasks complete** with spacebar
- **Priority levels** (Low, Medium, High)
- **Due dates** support
- **Persistent storage** - tasks saved locally in JSON
- **Keyboard-driven** - full TUI navigation

## Setup

### Prerequisites

- Rust (1.76+)
- Cargo

### Install Rust

```bash
# Option 1: Official installer
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Option 2: System package
sudo apt install rustc cargo
```

### Build & Run

```bash
# Clone and build
cd tui2026
cargo build --release

# Run
cargo run
# OR
./target/release/tui2026
```

## Controls

| Key | Action |
|-----|--------|
| `j` / `↓` | Move down |
| `k` / `↑` | Move up |
| `n` | New task |
| `e` | Edit selected task |
| `d` | Delete task |
| `Space` | Toggle completion |
| `h` | Toggle hide completed |
| `Enter` | Confirm input |
| `Esc` | Cancel / Go back |
| `q` | Quit |

## Data Location

Tasks are stored at:
- Linux: `~/.local/share/tui2026/tasks.json`
- macOS: `~/Library/Application Support/com.tui2026.tasks/tasks.json`
- Windows: `%APPDATA%\com.tui2026\tasks\tasks.json`

## Project Structure

```
tui2026/
├── src/
│   ├── main.rs      # Entry point
│   ├── app.rs       # App state & logic
│   ├── tasks.rs     # Task model
│   └── ui.rs        # UI rendering
├── Cargo.toml
└── README.md
```

## License

MIT
