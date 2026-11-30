# Packaging

## Linux

### Per-user install

```sh
./packaging/install-linux.sh
```

This installs the binary as `~/.local/bin/kyanote`, the icon into the hicolor theme, and the
`.desktop` entry into `~/.local/share/applications`. Use `PREFIX=/usr/local` for a system-wide
install (with the right permissions).

The `.png` is the same icon the app uses at runtime. For a distribution package, generate the
16–512 px sizes as well; for macOS, an `.icns` is still pending.

### AppImage

```sh
./scripts/build-appimage.sh
# dist/Kyanote-x86_64.AppImage
```

The AppImage can be run directly. To register it in the desktop menu/dock, use
**AppImageLauncher** or **Gearlever**, or install the `.desktop` entry manually with
`./packaging/install-linux.sh`.

An AppImage shows its icon in the file manager, but **the window it opens does not inherit that
icon automatically**. On GNOME/Wayland the compositor associates the window with an installed
`.desktop` entry, not with the embedded icon. The app declares
`StartupWMClass=dev.kyanote.app`, so the window of the AppImage matches that entry; note that the
`Exec` line of the `.desktop` file points to `kyanote`, not to the AppImage.

On X11 the window icon (`_NET_WM_ICON`) is used directly; KDE/Wayland also supports
`xdg-toplevel-icon-v1`. GNOME needs the desktop-entry integration above.

### The icon changed in the app grid but not in the dock (GNOME)

On GNOME/Wayland the dock does not read the window's embedded icon. It resolves the icon by
`app id` (`dev.kyanote.app`) through the `.desktop` entry and caches the texture for the GNOME
Shell session. Replacing the PNG updates the app grid, but the dock can keep showing the previous
icon until the session restarts. Check that the entry points to the new PNG:

```sh
grep '^Icon=' ~/.local/share/applications/dev.kyanote.app.desktop
```

If the path is correct and the file already has the new icon, log out and back in (on Wayland,
restarting only the app is not enough). On X11 you can also reload GNOME Shell with `Alt+F2`, `r`.
With an AppImage integration, the extracted icon usually lives in
`~/.local/share/cachyos-pi/appimage-icons/` (CachyOS) or in AppImageLauncher/Gearlever's cache;
removing that entry and re-integrating the AppImage forces the new path.

## Windows

The `.exe` is cross-built with `cargo-xwin`:

```sh
./scripts/build-windows.sh
# dist/Kyanote.exe
```

The binary embeds the icon (`assets/kyanote.ico`), version information, and a DPI-awareness
manifest. Release builds use the GUI subsystem, so no console window opens.

To build the MSI installer (installs into `Program Files\Kyanote` and creates Start Menu and
desktop shortcuts):

```sh
# Linux: requires msitools (wixl)
./scripts/build-msi.sh
# dist/Kyanote-<version>-x64.msi
```

On Windows you can open the MSI directly, or build it with WiX Toolset (`candle` + `light`) or
`msitools` on Linux. `WIXL=/path/to/wixl` selects a local `wixl` binary.

## macOS

There is no packaged `.app` yet. Build from source with `cargo run --release`.

## Single instance

The app uses a socket in `$XDG_RUNTIME_DIR` (Linux/macOS) or a loopback port (Windows). Running it
again normally focuses the existing window; `--new-instance` opens another one for real.
