# syswatch

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Platform: Windows | Linux](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux-blue)](https://github.com/eliasstepanik/syswatch)

A blazingly fast, real-time terminal system monitor dashboard built in Rust with [ratatui](https://github.com/ratatui-org/ratatui). Monitor CPU, memory, GPU, processes, disk I/O, Docker containers, and LLM servers all in one responsive TUI.

## ✨ Features

- **CPU Monitoring** — Per-core gauges + overall gauge with color-coded health (green/yellow/red)
- **Memory Usage** — Real-time memory gauge with GiB labels and percentage
- **GPU Support** — NVIDIA (NVML, real-time), AMD Linux (sysfs), AMD Windows (PowerShell); GTT shared RAM display
- **Process Table** — Top 10/20 processes by CPU%, color-coded, width-responsive columns
- **Disk I/O** — Real-time read/write rates with auto-scaled units (B/s → KB/s → MB/s)
- **Docker Integration** — Live container list with CPU% and memory usage (auto-hidden when unavailable)
- **LLM Server Monitoring** — Ollama (port 11434) + llama.cpp (port 8081) with VRAM + GTT display
- **Responsive Layout** — Automatically adapts to terminal size (compact/normal/expanded modes)

## 📸 Screenshots

### Normal Layout (30–49 rows)

```
┌─ CPU ──────────────────────────────────────────────────────────────────────────────────────┐
│ Core  0  ████████████████████░░░░░░░░░░░░░░░░░░░░  42.3%  │                Total          │
│ Core  1  ██████████████████████████░░░░░░░░░░░░░░  58.1%  │  ████████████████░░░░  39.2%  │
│ Core  2  ████████████░░░░░░░░░░░░░░░░░░░░░░░░░░░░  28.7%  │                               │
│ Core  3  ██████████████████████████████░░░░░░░░░░  72.4%  │                               │
│ Core  4  ██████████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  31.5%  │                               │
│ Core  5  ████████████████████████████████░░░░░░░░  78.9%  │                               │
│ Core  6  ██████████████░░░░░░░░░░░░░░░░░░░░░░░░░░  35.2%  │                               │
│ Core  7  ██████████████████████░░░░░░░░░░░░░░░░░░  52.1%  │                               │
└────────────────────────────────────────────────────────────────────────────────────────────┘
┌─ Memory ───────────────────────────────────────────────────────────────────────────────────┐
│  ████████████████████████████████████░░░░░░░░░░░░░░░░░░░░░░  18.4 GiB / 31.2 GiB (59%)   │
└────────────────────────────────────────────────────────────────────────────────────────────┘
┌─ GPU ──────────────────────────────────────────────────────────────────────────────────────┐
│ NVIDIA RTX 4090  ████████████████████████░░░░░░░░░░░░░░░░░░  62.1%  │  VRAM: 12.8 / 24 GB │
└────────────────────────────────────────────────────────────────────────────────────────────┘
┌─ Processes (Top 10) ────────────────────────────────────────────┐  ┌─ Disk I/O ─────────┐
│ PID    Name              CPU%   MEM%                            │  │ Read:  245.3 MB/s  │
│ 2840   firefox           18.2   12.4                            │  │ Write:  89.7 MB/s  │
│ 1204   chrome            14.7    8.9                            │  │                    │
│ 3421   code              11.3    6.2                            │  │                    │
│ 5012   rust-analyzer      8.1    4.5                            │  │                    │
│ 2156   cargo              6.4    3.1                            │  │                    │
│ 4789   node               5.2    2.8                            │  │                    │
│ 1834   python             3.9    1.9                            │  │                    │
│ 3456   docker             2.1    1.2                            │  │                    │
│ 2109   systemd            1.8    0.9                            │  │                    │
└────────────────────────────────────────────────────────────────┘  └────────────────────┘
┌─ Docker Containers ────────────────────────────────┐  ┌─ LLM Servers ──────────────────┐
│ Container          Status    CPU%    MEM%          │  │ Ollama (11434)                 │
│ postgres           running   2.1     4.2           │  │  ✓ Available  VRAM: 8.2 / 24GB │
│ redis              running   0.8     1.5           │  │                                │
│ app-backend        running   5.3     3.8           │  │ llama.cpp (8081)               │
│ nginx              running   0.2     0.4           │  │  ✓ Available  VRAM: 6.1 / 24GB │
└────────────────────────────────────────────────────┘  └────────────────────────────────┘
```

### Compact Layout (<30 rows)

```
┌─ CPU ──────────────────────────────────────────────────────────────────────────────────────┐
│  ████████████████████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  39.2%  │
└────────────────────────────────────────────────────────────────────────────────────────────┘
┌─ Memory ───────────────────────────────────────────────────────────────────────────────────┐
│  ████████████████████████████████████░░░░░░░░░░░░░░░░░░░░░░  18.4 GiB / 31.2 GiB (59%)   │
└────────────────────────────────────────────────────────────────────────────────────────────┘
┌─ Summary ──────────────────────────────────────────────────────────────────────────────────┐
│ 4 Docker containers running  │  Ollama + llama.cpp online  │  Disk: 245 MB/s read        │
└────────────────────────────────────────────────────────────────────────────────────────────┘
```

### Expanded Layout (≥50 rows)

Same as Normal Layout but with **Top 20 processes** instead of Top 10, and full details for all panels.

## 🚀 Installation

### Prerequisites

- **Rust 1.70+** ([Install Rust](https://rustup.rs/))
- **Linux/Windows** with standard system libraries
- **NVIDIA GPU** (optional): NVIDIA driver with NVML support for real-time GPU monitoring

### Build from Source

```bash
git clone https://github.com/eliasstepanik/syswatch.git
cd syswatch
cargo build --release
```

The binary will be at `target/release/syswatch`.

### Run

```bash
./target/release/syswatch
```

Or directly:

```bash
cargo run --release
```

## 📖 Usage

### Keybindings

| Key | Action |
|-----|--------|
| `q` | Quit |
| `Ctrl+C` | Quit |

### Responsive Layout

syswatch automatically adapts its layout based on terminal dimensions:

- **Compact** (<30 rows): CPU (overall only), Memory, Summary line
- **Normal** (30–49 rows): CPU (per-core), Memory, GPU, Processes (top 10), Disk I/O, Docker, LLM
- **Expanded** (≥50 rows): All panels with Processes (top 20) and full details

Resize your terminal to see the layout change in real-time.

### Platform-Specific Features

| Feature | Windows | Linux |
|---------|---------|-------|
| CPU Monitoring | ✓ | ✓ |
| Memory | ✓ | ✓ |
| NVIDIA GPU (NVML) | ✓ | ✓ |
| AMD GPU (sysfs) | ✗ | ✓ |
| AMD GPU (PowerShell) | ✓ | ✗ |
| Disk I/O | ✓ | ✓ |
| Process Table | ✓ | ✓ |
| Docker | ✓ | ✓ |
| Ollama (11434) | ✓ | ✓ |
| llama.cpp (8081) | ✓ | ✓ |

## 🏗️ Architecture

### Threading Model

- **Main thread**: Refreshes CPU, memory, disk I/O, GPU every 1 second
- **Background thread**: Polls Docker and LLM servers every 2 seconds via `Arc<Mutex<RemoteData>>`

This design keeps the UI responsive while fetching remote data asynchronously.

### Data Flow

1. `App::refresh()` updates local system metrics (CPU, memory, disk, GPU)
2. Background thread updates `RemoteData` (Docker, LLM) every 2 seconds
3. `ui::draw()` renders all panels from current app state
4. Terminal redraws every 1 second or on resize

## 📦 Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `ratatui` | 0.29 | TUI framework with crossterm backend |
| `sysinfo` | 0.33 | System metrics (CPU, memory, processes, disk) |
| `nvml-wrapper` | 0.10 | NVIDIA GPU monitoring via NVML |
| `crossterm` | 0.28 | Terminal control (raw mode, events, colors) |
| `ureq` | 2 | HTTP client for Ollama/llama.cpp APIs |
| `serde_json` | 1 | JSON parsing for API responses |

## 🎨 Color Scheme

- **Green** (0–50% utilization): Healthy
- **Yellow** (50–80% utilization): Caution
- **Red** (80%+ utilization): Critical

## 📄 License

This project is licensed under the **MIT License** — see [LICENSE](LICENSE) for details.

## 🤝 Contributing

Contributions are welcome! Feel free to open issues or submit pull requests.

---

**Built with ❤️ in Rust**
