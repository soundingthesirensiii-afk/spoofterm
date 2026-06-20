# spoofterm

A lightweight, zero-dependency Rust utility to override your session's `TERM` environment variable to `xterm-256color` for standalone commands or full shells.

Great for fixing annoying "unknown terminal type" errors when using SSH-ing or CHROOT-ing into older systems from modern terminal emulators (ex. Kitty, Alacritty.)

## Features

- **Command Spoofing:** Run one-off commands with a spoofed environment.
- **Dynamic Shell Resolution (`-s`):** Introspects the OS process table to find and spawn a new session of your current shell, preserving your working directory.
- **Clean Environment (`-i`):** Spawns your default login shell at your home directory.

## Installation

```bash
git clone [https://github.com/soundingthesirensiii-afk/spoofterm.git](https://github.com/soundingthesirensiii-afk/spoofterm.git)
cd spoofterm
cargo build --release
sudo cp target/release/spoofterm /usr/local/bin
```

## Usage

```bash
# Run a specific command
spoofterm ssh user@server

# Spawn your current shell with spoofing
spoofterm -s

# Drop into your login shell in your home directory with spoofing
spoofterm -i
```
