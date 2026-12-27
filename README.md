# ARGVUS Files

The file chooser of the ARGVUS desktop: the window that applications show to open or save files, served as the `org.freedesktop.impl.portal.FileChooser` backend of `xdg-desktop-portal`. It is written in Rust with GTK 4, and it runs on your computer only.

[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

ARGVUS Files is an independent project. It works without the ARGVUS desktop. With the `argvus` package, it uses the ARGVUS theme and language.

It is not a file manager. The window only chooses files and folders for an application; the application reads or writes the file. The shared crates are meant to be reused by other ARGVUS applications.

## Features

- Open one file or several files, or a folder; save one file with a name, or save several files at once.
- A save to a name that is already taken asks before it replaces the file. `SaveFiles` gives a number to a taken name instead, for example `name (1)`.
- Filters by pattern and by media type, and extra choices that the application adds under the files, such as checkboxes and menus.
- Read-only option when the application opens files.
- Folder list that follows the changes of the folder, with hidden files, sort by name, size or date, and list or grid view with thumbnails.
- Search in the folder by typing a name, recent files, bookmarks from `gtk-3.0/bookmarks`, mounted devices, and a path typed by hand.
- New folder, and the folders above the open one click away.
- Keyboard and mouse. The keys are listed in [Keys](#keys).

## Architecture

The Rust workspace has three crates:

| Crate | Package | Role |
|---|---|---|
| `crates/core` | `argvus-files-core` | What a folder holds and its order, the filters and names, the requests, the preferences and the translated texts. No GTK |
| `crates/widgets` | `argvus-files-widgets` | GTK 4 parts that show folders: the file list and grid, the side list of places, the path bar and thumbnails |
| `crates/portal` | `xdg-desktop-portal-argvus` | The D-Bus service and the chooser window. It answers the portal calls |

## Keys

The window handles these keys. Keys that the focused list uses for its own navigation are not listed here.

| Key | Action |
|---|---|
| `Escape` | Closes the open question or path entry first, then clears the search, then closes the window |
| `Ctrl+Enter` | Chooses the selected files |
| `Ctrl+L` | Types a path by hand |
| `Ctrl+F` | Searches in the folder |
| `Ctrl+H` | Shows or hides hidden files |
| `Ctrl+G` | Switches between list and grid |
| `Ctrl+Shift+N` | Creates a new folder |
| `Alt+Up` | Opens the folder above |
| `Alt+Left` / `Alt+Right` | Goes back or forward in the places visited |
| `Alt+Home` | Opens the home folder |
| `Backspace` | Opens the folder above, while the list has the focus |
| `/` and `~` | Start a path typed by hand, while the list has the focus |
| `F5` | Reads the folder again |
| `Down` | Leaves the search for the list of files it found |

Letters typed over the list look for a name.

## Dependencies

Runtime (from the Arch Linux package): `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `pango` and `xdg-desktop-portal`. Optional: `argvus` (ARGVUS theme and language) and `gvfs` (devices in the list of places).

Build time: `cargo`, `gtk4-layer-shell` and `pkgconf`.

## Build

ARGVUS Files uses shared ARGVUS crates through relative paths (`../argvus/crates/...`). Check out the `argvus` repository next to this one:

```sh
cargo build --workspace --locked
```

See [DEVELOPMENT.md](DEVELOPMENT.md) for the checks, the local package and the release process.

## Installation

Install the package on Arch Linux:

```sh
make install     # builds the local package and installs it with pacman
```

The package installs `/usr/lib/xdg-desktop-portal-argvus`, the D-Bus service file `org.freedesktop.impl.portal.desktop.argvus.service`, the systemd user unit `xdg-desktop-portal-argvus.service`, the portal description `argvus.portal` and the interface catalogs under `/usr/share/argvus/i18n/`. Nothing is started by hand: `xdg-desktop-portal` starts it through D-Bus when an application asks for a file.

To use it, a portal configuration must prefer it. `argvus-portal` provides that configuration in the ARGVUS desktop. Outside it, see [Activation](#activation).

## Usage

```sh
/usr/lib/xdg-desktop-portal-argvus --help      # the options
/usr/lib/xdg-desktop-portal-argvus --version   # the version
```

There is no window to run by hand. Open a file in any application that uses the portal, for example a browser or a Flatpak application.

## Activation

`xdg-desktop-portal` reads a `portals.conf` file to choose the backend of each interface. The ARGVUS desktop prefers this chooser and keeps the GTK one as the fallback:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

To go back to the GTK chooser, a user creates `~/.config/xdg-desktop-portal/hyprland-portals.conf`. That file replaces the system one, so it must contain the whole content:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Then restart the portal with `systemctl --user restart xdg-desktop-portal`.

## Data location

```text
$XDG_STATE_HOME/argvus/files/chooser.toml   (default: ~/.local/state/argvus/files/chooser.toml)
```

The chooser keeps the view, the hidden-files choice, the sort order and the last folder in this file. It is written when the user changes the view, the hidden files or the sort, and when a file is chosen. The chooser writes nothing else. It creates a folder only when the user asks for a new folder, and the application writes the file it saved.

## Limits

- Applications that do not use the portal keep their own dialog.
- If the process fails while a request is open, that request is cancelled, and the next request starts the process again. The GTK chooser is used only when this one is not installed.

## Development

See [DEVELOPMENT.md](DEVELOPMENT.md) for the layout, the process model, the translations, the tests and the release process. Contributions are described in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

SPDX: `GPL-3.0-only`. See [LICENSE](LICENSE).
