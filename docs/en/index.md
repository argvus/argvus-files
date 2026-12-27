---
title: ARGVUS Files
description: Browse, open and change files and folders, choose files for applications, and give folders their own colors.
---

# ARGVUS Files

ARGVUS Files is the file manager of the ARGVUS desktop. It also provides the file chooser, the window that applications show when they open or save a file. Both run on your computer only.

ARGVUS Files is an independent project. It works without the ARGVUS desktop. With the `argvus` package, it uses the ARGVUS theme and language, and `argvus files` starts it.

The package has two programs:

- **The file manager**, `argvus-files`. Each start opens its own window.
- **The file chooser**, `xdg-desktop-portal-argvus`. You do not start it. An application starts it when it asks for a file.

## Start the file manager

Open **ARGVUS Files** from the application menu, or run one of these in a terminal:

```bash
argvus-files                      # the home folder
argvus files                      # the same, with the argvus package
```

Other options are in [Command line](#command-line).

## The window

- **Side list**: in this order, **Recent**, **Home**, the usual folders that exist (**Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**), **Trash**, then the heading **Favorites** and the heading **Devices**. **File system** is the first entry under **Devices**, followed by the mounted volumes. Press `F9` (**Side list**) to show or hide it.
- **Favorites**: `Ctrl+D` (**Add to or remove from favorites**) acts on the selected folder, or on the open folder when no single folder is selected. The favorites are shared with GTK applications.
- **Path bar**: `Alt+Left` and `Alt+Right` go back and forward, `Alt+Up` goes to the **Folder above**, and `Alt+Home` goes home.
- **Tabs**: `Ctrl+T` (**New tab**), `Ctrl+W` (**Close the tab**), `Ctrl+Shift+T` (**Reopen the closed tab**). `Ctrl+Tab` and `Ctrl+Page_Down` go to the next tab, `Ctrl+Shift+Tab` and `Ctrl+Page_Up` to the previous one.
- **Two panes**: `F3` (**Two panes**) splits the window, and `F6` (**Other pane**) moves between the panes. `Shift+F5` and `Shift+F6` copy or move the selected files to the other pane.
- **Status line**: shows **Items: {count}**, **Selected: {count}** and the free space of the disk.

### List, grid, sorting and zoom

- `Ctrl+G` switches between the list and the grid.
- The list has the columns **Name**, **Size**, **Type** and **Modified**. A search adds **Location**. Click a column heading to sort by it.
- The view has five zoom sizes. `Ctrl+Plus` (**Larger**), `Ctrl+Minus` (**Smaller**) and `Ctrl+0` (**Normal size**) change it.
- `Ctrl+H` (**Hidden files**) shows or hides hidden files. **Folders first** is a switch in the window menu.

### Window menu, context menu and command list

The window menu has **New tab**, **New window**, **New folder**, **New file**, **Undo**, **Redo**, the view switches, the zoom items, **Color of all folders**, **Open a terminal here**, **Commands and shortcuts** and **About**. The switch **Reopen the last tabs** is also there.

Right-click a file or folder, or press `Menu` or `Shift+F10`, to open the context menu. It shows the commands that fit the selection. A folder shows **Open in a new tab**, **Open in a new window** and **Color of this folder**. An item in the trash shows **Restore**, **Delete permanently** and **Properties**.

Press `F1` or `Ctrl+Shift+P` for the command list. Type to filter it, `Enter` runs the selected command, and `Down` moves from the search into the list.

## Open, preview and inspect

- **Open**: `Enter` opens the selected items. `Ctrl+Enter` opens a folder in a new tab, and `Shift+Enter` in a new window.
- **Open with**: `Ctrl+O`. Pick an application from the list of applications for this type of file.
- **Open a terminal here**: `F4`. ARGVUS Files uses the first terminal it finds, in this order: `argvus terminal`, `xdg-terminal-exec`, `kitty`, `foot`, `alacritty`, `ghostty`, `wezterm`, `gnome-terminal`, `konsole` and `xterm`.
- **Preview**: select a file and press `Space`. A text file shows its first 128 KiB. A folder shows its number of files, its number of folders and its size.
- **Properties**: press `Alt+Enter`. The page shows the facts and dates of the item. For a file it also shows **Owner and group** and **Permissions**, split into **Read**, **Write** and **Execute** for **Owner**, **Group** and **Others**. Press **Calculate** to get the **SHA-256** sum.

### Search and typed path

- `Ctrl+F` searches the open folder. `Ctrl+Shift+F` searches the folder and its subfolders.
- A search shows at most 5000 files. Write more of the name when it reports too many results.
- `Ctrl+L` types a path. While the list has the focus, `/` or `~` starts one too.

## Create, rename and copy

- **New folder**: `Ctrl+Shift+N`, then the **Folder name:**. **New file**: `Ctrl+Alt+N`, then the **File name:**.
- A name that cannot be used shows **This name cannot be used**. A taken name shows **This name is already in use**.
- **Rename**: `F2`. For one file, type the **New name:**.

### Rename several files

Select several files and press `F2`. The page has three fields:

- **Find**: the text to look for in each name.
- **Replace with**: the text that replaces it.
- **New name**: a template. `{name}` is the old name without the extension, and `{n}` is the number of the file, from 1. Repeat the `n` to pad the number: `{nnn}` gives `001`.

The extension stays. The page shows the new name of each file before you apply it. A name that cannot be used, or that two files would share, is refused and not applied.

### Copy, cut, paste and links

- **Copy** `Ctrl+C`, **Cut** `Ctrl+X`, **Paste** `Ctrl+V`.
- **Paste as a link**: `Ctrl+Shift+V`. **Duplicate**: `Ctrl+Shift+D`. **Copy the path**: `Ctrl+Shift+C`.
- The clipboard uses the formats of the GNOME and KDE file managers.

### Name conflicts

When the target folder already has a file with the same name, the page **“{name}” already exists in this folder** offers **Replace**, **Skip**, **Keep both** (the new file gets a name such as `name (1)`) and **Cancel**. When a folder has the same name, the choice is **Join**, which merges the two. Tick **Do the same for the next ones** to use the answer for the rest.

## Operations, errors and the queue

Copies, moves, deletes and similar work run one after another in a queue. Each one has a row with its progress and a button to cancel it.

Closing a window with unfinished work asks **Operations not finished: {count}. Stop them and close the window?** first.

One failed file shows a short message with the reason, such as **There is not enough space** or **You do not have permission**. Several failed files open the page **Files with problems**, which lists each file and its reason.

## Trash

- **Move to the trash**: `Delete`. The files stay in the trash until you empty it.
- **Trash** in the side list shows the trash. Select an item and choose **Restore** to put it back in its place.
- **Empty the trash** asks first: **Delete the items in the trash permanently ({count})? This cannot be undone.**
- **Delete permanently**: `Shift+Delete`. It asks **Delete “{name}” permanently? This cannot be undone.** first.

## Undo and redo

- `Ctrl+Z` (**Undo**) and `Ctrl+Shift+Z` or `Ctrl+Y` (**Redo**). The history keeps 100 steps while the window is open.
- Undo of a move or a rename puts the files back. Undo of a copy, a link, a compression or an extraction moves the new files to the trash. Undo of a move to the trash restores them.
- A permanent delete and **Empty the trash** cannot be undone.

## Compress and extract

- **Compress**: `Ctrl+Alt+C`, for files in one folder. Type the **Archive name:**. The name must end with `zip`, `tar.zst`, `tar.gz`, `tar.xz` or `7z`. It is not available in a search across subfolders.
- **Extract here**: `Ctrl+Alt+E`. It is available when every selected file is an archive. ARGVUS Files reads archives with `bsdtar` (from `libarchive`). A one-item archive places its item in the folder. Other archives are extracted into a folder named after the archive. A taken name gets a number, such as `name (1)`.

## Icons

ARGVUS Files has its own drawings, stored in `/usr/share/argvus/files/icons/` in three sets:

- **dark** and **light** colored drawings. A light theme background uses the light set, and a dark one uses the dark set.
- **symbolic** drawings for the side list and the buttons. The side list draws them in the accent color of the theme, and the buttons in the text color. Both follow the theme.

Folders get a drawing from their name:

- Your home folder has its own drawing, and so do **Desktop**, **Documents**, **Downloads**, **Pictures**, **Music**, **Videos**, **Templates** and **Public**, in the language of your system.
- Usual names have their own drawing. `Projects` shows `folder-projects`, `.git` shows `folder-git`, `Scripts` or `bin` shows `folder-scripts`, `Notes` shows `folder-notes`, and `Backups` shows `folder-backup`.
- A folder you cannot read shows a lock. A symbolic link to a folder and a hidden folder have their own drawings. Any other folder shows the plain folder drawing.

Files get the drawing of their type. A PDF, an archive, a source file or a font has its own drawing, and a broken symbolic link too.

When a drawing is missing, ARGVUS Files uses the icon of the system icon theme. Images show a thumbnail.

## Folder colors

A folder color changes the drawing of the folder only. Other programs do not see it.

### Give one or more folders a color

1. Select the folders. Right-click them, or press `F1` and search for the command. Choose **Color of this folder**.
2. On the color page, the current color is selected. Choose a color, and the folders change at once.

### Give all folders a color

Open the window menu and choose **Color of all folders**, or find it with `F1`. The page is the same. It applies to every folder that has no color of its own.

### The color page

The page offers **Default**, **Theme color** (the accent of your ARGVUS theme), **Blue**, **Cyan**, **Green**, **Yellow**, **Orange**, **Red**, **Pink**, **Purple**, **Brown** and **Gray**. **Default** removes the choice.

Move between the colors with the arrow keys and press `Enter`, or click a color. The page closes when you choose.

The hint of **Color of this folder** reads **Only for the chosen folders. Default follows the color of all folders.** The hint of **Color of all folders** reads **For every folder without its own color. Default gives each kind of folder its color.**

### Which color wins

A folder shows the first of these that is set:

1. Its own color.
2. The color of all folders.
3. Its drawn color.

### What happens to a color

- **Rename or move** in ARGVUS Files: the color goes with the folder and with the folders inside it.
- **Undo** of a rename or a move: the color goes back too.
- **Move to the trash**: the color is kept, and comes back when the folder is restored.
- **Delete permanently**: the color is removed.
- **Copy**: the copy does not get the color.
- **Another program** moves or renames the folder: the color stays with the old path, so the folder shows the color of all folders or its drawn color.

Colors are saved in `$XDG_STATE_HOME/argvus/files/folder-colors.toml` (by default `~/.local/state/argvus/files/folder-colors.toml`). Other open windows show a change when they open again. The file chooser uses the same colors.

## File chooser

Applications open the chooser when they ask for a file through the portal. You do not start it by hand.

- **Open** one or several files or a folder, or **save** one file with a **Name:**, or several files at once.
- The **Show:** list holds the filters, by pattern or by type. The application may add checkboxes and menus under the list.
- **Open as read-only** appears when you open files.
- Saving over a taken name asks **“{name}” already exists. Replace it?** with **Replace** and **Cancel**. Saving several files gives a taken name a number, such as `name (1)`.
- The chooser shows the places of the file manager, except **Trash** and the volumes that are not mounted. It has the same search, views, hidden files, sorting, icons and folder colors.

| Key | Action |
|---|---|
| `Ctrl+Enter` | Choose the selected files |
| `Escape` | Close the question or the path first, then clear the search, then close the chooser |
| `Ctrl+L` | Type a path |
| `Ctrl+F` | Search in the folder |
| `Ctrl+H` | Show or hide hidden files |
| `Ctrl+G` | Switch between list and grid |
| `Ctrl+Shift+N` | New folder |
| `Alt+Up`, `Alt+Left`, `Alt+Right`, `Alt+Home` | Folder above, back, forward, home |
| `Backspace` | Folder above, while the list has the focus |
| `/`, `~` | Type a path, while the list has the focus |
| `F5` | Read the folder again |
| `Down` | Leave the search for the list of files |

### Make the ARGVUS chooser the one applications use

The ARGVUS desktop prefers this chooser, with GTK as the fallback:

```text
org.freedesktop.impl.portal.FileChooser=argvus;gtk
```

To go back to the GTK chooser, create `~/.config/xdg-desktop-portal/hyprland-portals.conf`. It replaces the system file, so it must hold the whole configuration:

```ini
[preferred]
default=hyprland;gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

Then run `systemctl --user restart xdg-desktop-portal`.

## Default file manager

1. Open **Control Center**, then **Default Apps**.
2. Choose the **File Manager** category.
3. Select **ARGVUS Files**.

The category lists **superfile** first. ARGVUS Files does not register `org.freedesktop.FileManager1`, so applications cannot ask it to show a file. Use `argvus-files --select FILE` for that.

## Command line

```bash
argvus-files [PATH]...
argvus-files --select FILE
argvus-files --split DIR1 DIR2
argvus-files --completions zsh
```

| Option | Action |
|---|---|
| `PATH` | A folder, a file or an address such as `trash:///` or `sftp://host/`. Each opens in a tab |
| `-s`, `--select` | Opens the folder of each path with the file chosen |
| `--split` | Opens the first two folders side by side |
| `--completions SHELL` | Prints the completion script of a shell |
| `-h`, `--help` | Shows the help |
| `-V`, `--version` | Shows the version |

With no path, the home folder opens, or, when **Reopen the last tabs** is on, the folders of the last window that still exist. A path that is not an existing file opens as a folder.

The chooser program accepts `-h` and `-V` only: `/usr/lib/xdg-desktop-portal-argvus --help`.

## Keyboard shortcuts

The first key of each row is the one the menus show. Keys that act on files do nothing while a text field has the keyboard.

### Open and view

| Key | Action |
|---|---|
| `Enter` | Open the selected items |
| `Ctrl+Enter` | Open in a new tab |
| `Shift+Enter` | Open in a new window |
| `Ctrl+O` | Open with |
| `Space` | Preview |
| `Alt+Enter` | Properties |
| `F4` | Open a terminal here |
| `F1`, `Ctrl+Shift+P` | Commands and shortcuts |
| `Ctrl+H` | Hidden files |
| `Ctrl+G` | List or grid |
| `Ctrl+Plus`, `Ctrl+=`, `Ctrl+KP_Add` | Larger |
| `Ctrl+Minus`, `Ctrl+KP_Subtract` | Smaller |
| `Ctrl+0`, `Ctrl+KP_0` | Normal size |
| `F9` | Side list |
| `F5`, `Ctrl+R` | Refresh |

### Move around

| Key | Action |
|---|---|
| `Alt+Left`, `Alt+Right` | Back, forward |
| `Alt+Up` | Folder above |
| `Alt+Home` | Home folder |
| `Ctrl+L` | Write the path |
| `Ctrl+F` | Search in the folder |
| `Ctrl+Shift+F` | Search in the subfolders |
| `Backspace` | Folder above, while the list has the focus |
| `/`, `~` | Start a path, while the list has the focus |

### Tabs, windows and panes

| Key | Action |
|---|---|
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close the tab |
| `Ctrl+Shift+T` | Reopen the closed tab |
| `Ctrl+Tab`, `Ctrl+Page_Down` | Next tab |
| `Ctrl+Shift+Tab`, `Ctrl+Page_Up` | Previous tab |
| `Ctrl+N` | New window |
| `F3` | Two panes |
| `F6` | Other pane |
| `Shift+F5` | Copy to the other pane |
| `Shift+F6` | Move to the other pane |
| `Ctrl+Q` | Close the window |

### Create and change files

| Key | Action |
|---|---|
| `Ctrl+Shift+N` | New folder |
| `Ctrl+Alt+N` | New file |
| `F2` | Rename |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V` | Cut, copy, paste |
| `Ctrl+Shift+V` | Paste as a link |
| `Ctrl+Shift+D` | Duplicate |
| `Ctrl+Shift+C` | Copy the path |
| `Ctrl+D` | Add to or remove from favorites |
| `Delete`, `KP_Delete` | Move to the trash |
| `Shift+Delete`, `Shift+KP_Delete` | Delete permanently |
| `Ctrl+Alt+C` | Compress |
| `Ctrl+Alt+E` | Extract here |
| `Ctrl+Z` | Undo |
| `Ctrl+Shift+Z`, `Ctrl+Y` | Redo |
| `Ctrl+A`, `Ctrl+Shift+A`, `Ctrl+I` | Select all, clear the selection, invert the selection |
| `Menu`, `Shift+F10` | Context menu |

`Escape` leaves the thing that is open, in this order: a question, a page, the path or the search, the message, and then the selection. It never closes the window.

## Where data is saved

```text
$XDG_STATE_HOME/argvus/files/manager.toml        (default: ~/.local/state/argvus/files/manager.toml)
$XDG_STATE_HOME/argvus/files/chooser.toml        (default: ~/.local/state/argvus/files/chooser.toml)
$XDG_STATE_HOME/argvus/files/folder-colors.toml  (default: ~/.local/state/argvus/files/folder-colors.toml)
$XDG_CONFIG_HOME/gtk-3.0/bookmarks               (default: ~/.config/gtk-3.0/bookmarks)
```

- `manager.toml` keeps the view, hidden files, folders first, zoom, side list, sort, the folders of the last tabs and **Reopen the last tabs**.
- `chooser.toml` keeps the chooser view, hidden files, sort and last folder.
- `folder-colors.toml` keeps the folder colors.
- `gtk-3.0/bookmarks` keeps the favorites.

The window size is not saved, because the compositor decides it.

## Dependencies

Required: `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` and `xdg-desktop-portal`.

Optional: `argvus` (the ARGVUS theme and language, and `argvus files`) and `gvfs` (the trash, the devices and the network places).

## Limits

- The undo history has 100 steps and is kept only while the window is open.
- A search shows at most 5000 files. A text preview shows the first 128 KiB.
- A permanent delete cannot be undone.
- Applications that do not use the portal keep their own file dialog.

## Troubleshooting

- **The trash, the devices or the network places are missing**: install `gvfs`. Without it the trash shows **The trash cannot be read**, and these places show **The files of this place are not available without the GVfs folder**.
- **Moving to the trash shows "This place has no trash. Nothing was deleted."**: install `gvfs`.
- **Open a terminal here shows "No terminal could be opened"**: none of the terminals in the list is installed. Install one, such as `kitty` or `foot`.
- **Open shows "No application opens: {name}"**: no application is set for this type of file. Use **Open with**.
- **A folder shows "The folder of this file does not exist"**: the file was moved or deleted.
- **A change shows "You cannot write here" or "The disk is read-only"**: check the permissions of the folder, or the disk.
- **An application shows its own dialog**: it does not use the portal, so it does not use the ARGVUS chooser. Check that `xdg-desktop-portal` runs.
- **GTK opens instead of the ARGVUS chooser**: check `~/.config/xdg-desktop-portal/hyprland-portals.conf`. When it exists it replaces the system setting.
- **A folder lost its color after another program moved it**: the color stays with the old path. Choose the color again.
