# ARGVUS Files

ARGVUS Files has two parts. Both are written in Rust with GTK 4, and both run on your computer only.

- **The file manager**, `argvus-files`: a window to browse, open and change files and folders.
- **The file chooser**, `xdg-desktop-portal-argvus`: the window that applications show to open or save files. It is the `org.freedesktop.impl.portal.FileChooser` backend of `xdg-desktop-portal`.

[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

ARGVUS Files is an independent project. It works without the ARGVUS desktop. With the `argvus` package, it uses the ARGVUS theme and language, and `argvus files` starts the file manager.

The user guide is [docs/en/index.md](docs/en/index.md). Its other languages are kept under `docs/`, one folder for each locale.

## File manager

Open ARGVUS Files from the application menu, or run `argvus-files` in a terminal. Each command starts its own window.

### Features

- Tabs, and two panes side by side.
- A list of places: recent files, usual folders, favorites and devices.
- List view with sortable columns, and grid view. The view has five sizes.
- Hidden files, and folders first.
- Preview (`Space`) of text, images and folders. A text file shows its first 128 KiB. Other files show their icon and kind.
- Properties: facts about the file, the owner, the permissions, and a SHA-256 sum when you ask for it.
- Search in the folder, or below it. A search shows at most 5000 files.
- A path typed by hand.
- Open with another application, or open a terminal in the folder.
- Copy, cut, paste, paste as links, duplicate and copy the path. The clipboard uses the formats of the GNOME and KDE file managers.
- Move to the trash, delete for good, restore from the trash and empty the trash. Deleting for good and emptying the trash ask first.
- Rename one file, or several files at once with find and replace and a name template (`{name}` is the old name, `{n}` is a number).
- New folder and new file.
- Compress to `zip`, `tar.zst`, `tar.gz`, `tar.xz` or `7z`. Extract any archive that `bsdtar` can read.
- Undo and redo. Each stack keeps up to 100 steps while the window is open.
- Favorite folders, in the same list as GTK applications.
- Own drawings for files and folders: colored ones for dark and light themes, and symbolic ones in the theme color for the side list and the buttons. Folders with usual names (such as Documents, Downloads, `.git` or Projects) have their own drawing, and a folder you cannot read shows a lock. When a drawing is missing, the icon of the system theme is used.
- Colors for folders (see [Folder colors](#folder-colors)).
- An optional "Reopen the last tabs" switch in the window menu. When it is on and no folder is given on the command line, the folders of the tabs of the last window open again, as far as they still exist.
- A list of all commands with their keys (`F1` or `Ctrl+Shift+P`).

Copies, moves, deletes and the other operations run one after another in a queue. Each one shows its progress and a button to cancel it. Closing a window while work runs asks first.

When a name is already taken, the manager asks what to do: replace, skip, keep both, or cancel. A folder can be joined with another folder instead. Choose "Do the same for the next ones" to use the same answer for the rest.

When one file fails, a short message shows the reason. When several files fail, a page lists each file and its reason.

### Keys of the manager

The keys that act on files (for example `Enter`, `Space`, `Ctrl+C` or `Delete`) do nothing while a text field (the path, the search or a name) has the keyboard. The other keys always work.

Open and look:

| Key | Action |
|---|---|
| `Enter` | Opens the selected items (the list has the focus) |
| `Ctrl+Enter` | Opens in a new tab |
| `Shift+Enter` | Opens in a new window |
| `Alt+Enter` | Properties |
| `Ctrl+O` | Opens with another application |
| `Space` | Preview (the list has the focus) |
| `F4` | Opens a terminal in the folder |
| `F1` or `Ctrl+Shift+P` | Command list |
| `Ctrl+H` | Shows or hides hidden files |
| `Ctrl+G` | Switches between list and grid |
| `Ctrl+Plus`, `Ctrl+Minus`, `Ctrl+0` | Zoom in, zoom out, reset the zoom |
| `F9` | Shows or hides the places |
| `F5` or `Ctrl+R` | Reads the folder again |

Move around:

| Key | Action |
|---|---|
| `Alt+Left`, `Alt+Right` | Back and forward |
| `Alt+Up` | Opens the folder above |
| `Alt+Home` | Opens the home folder |
| `Ctrl+L` | Types a path |
| `Ctrl+F` | Searches in the folder |
| `Ctrl+Shift+F` | Searches below the folder |

Tabs, windows and panes:

| Key | Action |
|---|---|
| `Ctrl+T` | New tab |
| `Ctrl+W` | Closes the tab |
| `Ctrl+Shift+T` | Reopens the closed tab |
| `Ctrl+Tab` or `Ctrl+Page_Down` | Next tab |
| `Ctrl+Shift+Tab` or `Ctrl+Page_Up` | Previous tab |
| `Ctrl+N` | New window |
| `F3` | Splits the window into two panes |
| `F6` | Moves to the other pane |
| `Shift+F5`, `Shift+F6` | Copies or moves the selected files to the other pane |

Create:

| Key | Action |
|---|---|
| `Ctrl+Shift+N` | New folder |
| `Ctrl+Alt+N` | New file |

Files:

| Key | Action |
|---|---|
| `F2` | Rename |
| `Ctrl+C`, `Ctrl+X`, `Ctrl+V` | Copy, cut, paste |
| `Ctrl+Shift+V` | Paste as links |
| `Ctrl+Shift+D` | Duplicate |
| `Ctrl+Shift+C` | Copy the path |
| `Ctrl+D` | Adds or removes from the favorites the selected folder, or the open folder when no single folder is selected |
| `Delete` | Moves to the trash |
| `Shift+Delete` | Deletes for good (asks first) |
| `Ctrl+Alt+C` | Compress |
| `Ctrl+Alt+E` | Extract |
| `Ctrl+Z` | Undo |
| `Ctrl+Shift+Z` or `Ctrl+Y` | Redo |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Select all, select none, invert the selection |

The list of files also has these keys:

| Key | Action |
|---|---|
| `Backspace` | Opens the folder above |
| `/` or `~` | Starts a path that you type |
| `Menu` or `Shift+F10` | Opens the context menu |
| `Down` (in the search) | Moves to the files found |
| `Escape` | Closes the question, the page, the path or the search. Then it hides the message, and then it clears the selection |

Some keys also work with the keypad, for example `KP_Enter`. In the command list, type to filter the commands, press `Enter` to run the selected one, and press `Down` to move from the search into the list.

### Usage

```sh
argvus-files                      # the home folder
argvus-files ~/Documents          # a folder, in a tab
argvus-files ~/Downloads/a.pdf    # the folder of a file, with the file chosen
argvus-files --select FILE        # the folder of FILE, with FILE chosen
argvus-files --split DIR1 DIR2    # the first two folders, side by side
argvus-files 'sftp://host/dir'    # an address that is not a path of this computer
argvus-files --completions zsh    # print the completion script of a shell
argvus-files --help
```

Each folder opens in a tab. With no folder, the home folder opens, or, when "Reopen the last tabs" is on, the saved folders of the last window (only those that still exist). If none of them exists, the home folder opens. Without `--split`, the folders open as tabs.

### Folder colors

"Color of this folder" changes the color of the chosen folders. It is in the context menu of one or more folders, and in the command list (`F1`). "Color of all folders" changes the color of every folder that has no color of its own. It is in the window menu, and in the command list. Both offer the theme color, ten colors and Default.

A folder is shown in the first of these that is set: its own color, the color of all folders, and its drawn color. Default removes the choice. The colors are saved in `$XDG_STATE_HOME/argvus/files/folder-colors.toml`.

A color follows a folder that is renamed or moved in ARGVUS Files, and undo takes the color back with it. If another program moves or renames the folder, it goes back to the color of all folders. Other open windows show a change when they open again.

## File chooser

The window that applications show to open or save files. It runs only when an application asks for a file through the portal, so there is no window to start by hand.

### Features

- Open one file or several files or folders. Save one file with a name, or save several files at once.
- A save to a name that is already taken asks before it replaces the file. `SaveFiles` gives a number to a taken name instead, for example `name (1)`.
- Filters by pattern and by media type, and extra choices that the application adds under the files, such as checkboxes and menus.
- Read-only option when the application opens files.
- Folder list that follows the changes of the folder, with hidden files, sort by name, size or date, and list or grid view with thumbnails.
- The same drawings and folder colors as the file manager.
- Search in the folder by typing a name, recent files, bookmarks from `gtk-3.0/bookmarks`, mounted devices, and a path typed by hand.
- New folder, and the folders above the open one click away.
- Keyboard and mouse. The keys are listed in [Keys of the chooser](#keys-of-the-chooser).

### Keys of the chooser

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

### Activation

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

### Usage

```sh
/usr/lib/xdg-desktop-portal-argvus --help      # the options
/usr/lib/xdg-desktop-portal-argvus --version   # the version
```

Open a file in any application that uses the portal, for example a browser or a Flatpak application, to see the chooser.

## Architecture

The Rust workspace has five crates:

| Crate | Package | Role |
|---|---|---|
| `crates/core` | `argvus-files-core` | What a folder holds and its order, the filters and names, the requests of the chooser, the operations (copy, move, link, delete), the undo history, search, batch rename, the saved preferences and the translated texts. No GTK |
| `crates/platform` | `argvus-files-platform` | Work on files through GIO, run on a thread (jobs): the trash, bookmarks, devices, archives through `bsdtar`, other applications and terminals. No GTK |
| `crates/widgets` | `argvus-files-widgets` | GTK 4 parts that show folders: the file list and grid, the places, the path bar, thumbnails and prompts |
| `crates/app` | `argvus-files` | The file manager: its window, tabs, panes, commands, keys, menus and pages |
| `crates/portal` | `argvus-files-portal` (binary `xdg-desktop-portal-argvus`) | The file chooser: the D-Bus service and its window |

The `core` and `platform` crates do not depend on GTK. A text interface could reuse them without the windows.

## Dependencies

Runtime (from the Arch Linux package): `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` and `xdg-desktop-portal`.

Optional:

- `argvus`: the ARGVUS theme and language, and the `argvus files` command.
- `gvfs`: the trash, devices and network places.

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

The package installs:

- `/usr/bin/argvus-files`, the file manager, and its bash, zsh and fish completions;
- `/usr/share/applications/org.argvus.Files.desktop`, the icons under `/usr/share/icons/hicolor/`, and `/usr/share/metainfo/org.argvus.Files.metainfo.xml`;
- `/usr/lib/xdg-desktop-portal-argvus`, the file chooser, with its D-Bus service file `org.freedesktop.impl.portal.desktop.argvus.service`, the systemd user unit `xdg-desktop-portal-argvus.service` and the portal description `argvus.portal`;
- the drawings of files and folders under `/usr/share/argvus/files/icons/` (`dark`, `light` and `symbolic`), with the `CREDITS` file of their third-party marks;
- the interface catalogs under `/usr/share/argvus/i18n/<locale>/files.json`.

Nothing is started by hand for the chooser: `xdg-desktop-portal` starts it through D-Bus when an application asks for a file.

To use the chooser, a portal configuration must prefer it. `argvus-portal` provides that configuration in the ARGVUS desktop. Outside it, see [Activation](#activation).

## Integration with ARGVUS

- `argvus files` starts the file manager. It needs the `argvus` package.
- Superfile stays the default file manager. To use ARGVUS Files for folders, choose it in Control Center > Default Apps.
- ARGVUS Files does not register `org.freedesktop.FileManager1`. Applications cannot ask it to show a file. `argvus-files --select FILE` shows a file in its folder.

## Data location

```text
$XDG_STATE_HOME/argvus/files/manager.toml   (default: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml   (default: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml (default: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks          (default: ~/.config/gtk-3.0/bookmarks)
```

The file manager keeps its view, the hidden-files choice, folders first, the zoom, the places and their width, the sort order, the last folders of the tabs, and the option to show the last tabs again when no folder is given. It writes the file when you change a setting and when the window closes. Favorite folders are added to and removed from `gtk-3.0/bookmarks`, the file that GTK applications share. The folder colors are kept in `folder-colors.toml`, which both the file manager and the file chooser read.

The file chooser keeps the view, the hidden-files choice, the sort order and the last folder in `chooser.toml`. It is written when the user changes the view, the hidden files or the sort, and when a file is chosen. The chooser writes nothing else. It creates a folder only when the user asks for a new folder, and the application writes the file it saved.

## Limits

- The window size is not saved, because the compositor decides the size of the window.
- Undo of a copy moves the copies to the trash, so it needs a location with a trash. Deleting for good cannot be undone. The undo history is kept only while the window is open.
- The trash, the devices and the network places need `gvfs`.
- Applications that do not use the portal keep their own dialog.
- If the chooser process fails while a request is open, that request is cancelled, and the next request starts the process again. The GTK chooser is used only when the ARGVUS chooser is not installed.

## Development

See [DEVELOPMENT.md](DEVELOPMENT.md) for the layout, the process model, the flow of the commands, the translations, the tests and the release process. Contributions are described in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

SPDX: `GPL-3.0-only`. See [LICENSE](LICENSE).
