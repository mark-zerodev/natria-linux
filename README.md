# Natria Linux 1.0

An early, lightweight Linux distribution based on Debian Testing and GNOME 51, designed for people with ADHD.

No visual clutter or routine maintenance. The system stays clean, keeps the app menu organized, and handles updates automatically.

## Features

* **Lightweight**: 2.1 GB Live ISO. All background tools are written in pure Rust without heavy dependencies (~1 MB RAM).
* **Zero Maintenance**: Weekly automatic updates for system packages and Flatpaks, dead dependency cleanup, and log vacuuming.
* **Adaptive Colors**: Automatically syncs Colloid icons, cursors, and GTK themes with your wallpaper accent color.
* **Auto-Sorted Menu**: Keeps the GNOME application grid and folders sorted alphabetically.
* **Forgiving Terminal**: Custom `.bashrc` with typo correction (`cdspell`), prefix history search with arrow keys, and short aliases (`update`, `wall`, `sortapps`).

## Screenshots

![Desktop](screenshots/desktop.png)
![Terminal](screenshots/terminal.png)

## Rust Tools (`rust-tools/`)

* `natria-theme-sync` — background daemon (`systemd --user`) that syncs icons, cursor, and GTK themes with GNOME accent colors.
* `natria-wallpaper` — switches wallpapers from `/usr/share/backgrounds/natria` every 15 minutes without repeats.
* `natria-grid-sort` — sorts GNOME app grid items alphabetically on app install/remove.
* `natria-maintenance` — weekly background task for `apt`, `flatpak`, and `journalctl` cleanup.

## Installation

1. Download `Natria-Linux-1.0-amd64.iso` from the [Releases](../../releases) page.
2. Flash it to a USB drive using Ventoy, Fedora Media Writer, Rufus, or `dd`:
   ```bash
   sudo dd if=Natria-Linux-1.0-amd64.iso of=/dev/sdX bs=4M status=progress oflag=sync
   ```
3. Boot into the **Live session** (default `live` user password for `sudo` is `evolution`).
4. Launch **Install System** (Calamares) to install it on your drive.
