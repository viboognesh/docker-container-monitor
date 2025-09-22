# Docker TUI Monitor

A real-time terminal user interface (TUI) dashboard for monitoring running Docker containers. This application displays live CPU and memory usage statistics for each container, built using:

* Rust
* [`bollard`](https://docs.rs/bollard/) - Docker client for Rust
* [`ratatui`](https://docs.rs/ratatui/) - TUI rendering library
* [`crossterm`](https://docs.rs/crossterm/) - Cross-platform terminal control

---

## Features

* Live CPU and memory usage display for Docker containers
* Auto-refreshing dashboard (updates every second)
* Clean, responsive TUI layout using `ratatui`
* Asynchronous Docker stats streaming with `tokio`
* Keyboard interaction (press `q` to quit)

---

## Prerequisites

* Rust (version 1.70 or later recommended)
* Docker installed and running
* Linux system (requires access to Docker's Unix socket)

---

## Installation

1. Clone this repository:

   ```bash
   git clone https://github.com/your-username/docker-tui-monitor.git
   cd docker-tui-monitor
   ```

2. Build and run the application:

   ```bash
   cargo run --release
   ```

The TUI dashboard will open in your terminal. Press `q` at any time to exit.

---

## Usage

This application connects to the local Docker daemon and streams statistics for all currently running containers. It displays:

* Container name(s)
* CPU usage percentage
* Memory usage (current / limit, percentage)

Example display:

```
+------------------------------------------------+
|                 Docker Stats                   |
+-------------------+--------+-------------------+
| Name              | CPU %  | Memory Usage      |
+-------------------+--------+-------------------+
| web_app           | 1.32%  | 89.5 MB / 2.00 GB  |
| redis_cache       | 0.12%  | 5.3 MB / 2.00 GB   |
+-------------------+--------+-------------------+
```

---

## How It Works

* Uses `bollard` to fetch real-time container statistics
* Spawns a task for each container to stream its stats
* Aggregates data in a shared `HashMap` using `Arc<Mutex<>>`
* Renders output every second using `ratatui`
* Listens for key events to allow exiting cleanly

---
