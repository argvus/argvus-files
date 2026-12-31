# Development

Guide for developers who build, test and package ARGVUS Files (part of the [ARGVUS](https://github.com/argvus) organization). ARGVUS Files has two parts: the file manager `argvus-files` and the file chooser `xdg-desktop-portal-argvus`.

## Layout

```text
crates/
  app/      argvus-files (binary argvus-files): the file manager window
            main.rs (command line, start of each window), actions.rs (every
            command, its keys and its name: the source of truth for the keys),
            menus.rs (menus built from that table), window.rs (window, tabs,
            panes, the keys of the list in `press`), pane.rs (one folder on
            screen), commands.rs (what each command does), jobs.rs (queue of
            operations), clipboard.rs (formats of the clipboard), pages/ (the
            command list, preview, properties, batch rename, open with, folder
            color and failures)
  core/     argvus-files-core: no GTK. entry.rs (what a folder holds, order),
            filter.rs, name.rs (new names, typed paths), request.rs (what an
            application asks the chooser), settings.rs (chooser state),
            preferences.rs (manager state), folder_colors.rs (folder colors
            and their palettes), state_file.rs (TOML files),
            operation.rs (copy, move, link, delete), history.rs (places
            visited), batch_rename.rs, search.rs, texts.rs (translations)
  platform/ argvus-files-platform: no GTK, uses GIO. item.rs (a file with its
            media type), icon.rs (names of the drawings), job.rs (Task and
            its thread), archive.rs (bsdtar),
            trash.rs, bookmarks.rs (gtk-3.0/bookmarks), launch.rs (other
            applications and terminals)
  widgets/  argvus-files-widgets: GTK 4 parts that show folders. folder_view.rs
            (list and grid), icons.rs (drawings and folder colors), item.rs,
            places.rs, path_bar.rs, thumbnails.rs,
            prompt.rs, controls.rs, style.rs, watch.rs, recent.rs
  portal/   argvus-files-portal (binary xdg-desktop-portal-argvus): the D-Bus
            service and the chooser
            main.rs (entry point and options), service.rs (D-Bus object,
            requests and idle exit), wire.rs (translation of portal messages
            to requests and answers), chooser.rs (the window and its keys),
            extras.rs (filter, read-only option and application choices),
            prompt.rs (replace confirmation and new-folder name), inspect.rs
            (what is at a path, free names, new folders)
packaging/
  archlinux/
    pkgbuilds/
      local/   PKGBUILD for local builds (from the working tree)
      remote/  PKGBUILD for release builds (from a version tag)
    src/       package-owned files: desktop entry, AppStream data, icons,
               the portal description, the D-Bus and systemd units and the
               i18n catalogs (usr/share/argvus/i18n/<locale>/files.json)
tools/sh/     source archive and makepkg driver (pkgbuild_local.sh) and the
              skeleton sync check (sync-skeleton.sh)
hooks/        optional git hooks (see hooks/README.md)
```

The core crates are split on purpose. A text interface would use `core` and `platform`, read folders with `item`, start work with `job::start`, and answer its events. Every rule about files is already behind those calls.

## Process model

### File manager

- `main.rs` parses the command line with clap. `--completions` prints a completion script and exits before GTK starts.
- Each argument becomes a `Start`: a folder, a file (its folder opens with the file chosen; `--select` forces this), or an address with `://` that is not a path of this computer.
- The `gtk::Application` uses the id `org.argvus.Files` with the `NON_UNIQUE` flag. Each command line opens its own window.
- `Window::open` builds the window. It starts with the given places, or with the saved tabs (when `reopens_tabs` is set), or with the home folder.
- Operations run on a thread (`job::start`). Events (progress, conflicts, the end) reach the GTK thread through a channel. The window answers a conflict through the sender it gets with the event.
- The window quits when it closes. If work runs, a question asks first, and the work is cancelled when the user accepts.

### File chooser

- `main.rs` initializes GTK and runs the service. It does not use a `GtkApplication`, so the process has no application identity of its own. Its program name is `org.argvus.FileChooser`, which is the window class that window rules can match.
- GTK's own use of the portals is disabled (`gtk::disable_portals()`) before GTK starts. Otherwise the process would wait for `xdg-desktop-portal`, which waits for this process.
- `service.rs` owns the bus name `org.freedesktop.impl.portal.desktop.argvus` and exports `org.freedesktop.impl.portal.FileChooser` (`OpenFile`, `SaveFile`, `SaveFiles`) and `org.freedesktop.impl.portal.Request` (`Close`) on `/org/freedesktop/portal/desktop`.
- Each call opens one chooser window. The D-Bus answer is sent when that window ends, by choice or by cancel. `Request.Close` closes the window from the application side.
- With no window open for 60 seconds, the service gives the bus name back first, so the next call starts a new process. A call that is already on its way is still answered before the process exits.
- The window asks for a fixed size for 200 ms after it maps, so tiling compositors float it, and then releases the size.
- Disk work runs in `gio::spawn_blocking` (`inspect.rs`, `item.rs`, `thumbnails.rs`), so the window does not wait for the disk.
- The folder is watched with `gio::FileMonitor` (`WATCH_MOVES`). Changes are read once after 400 ms.
- The chooser never writes the file the application saves. It creates a folder only when the user asks for one, and it writes its own state file.

## How a command runs

The path of a key press or a menu item is the same for every command:

1. **Input.** `Window::press` (`window.rs`) gets the key first. It skips menus, handles Escape, sends keys to an open page or question, and then asks `Action::of_key` (`actions.rs`) for the action. Keys of the list that are not commands (Backspace, `/`, `~`, the menu key) are handled after that. A menu item or a row of the command list carries the action number (`Action::number`). `connect_actions` (`window.rs`) turns it back into an `Action`.
2. **Run.** `Window::run` (`commands.rs`) returns early when `can_run` says the command makes no sense now, or when a question is open and the command would ask another one. Then a `match` calls the method of the command.
3. **Job.** A command that changes files calls `begin(title, Task)`. `Jobs::add` (`jobs.rs`) puts the task in the queue. The queue runs one task at a time. `job::start` (`platform/src/job.rs`) runs `Task::run` on a thread, which calls the core operation (`argvus_files_core::operation`) or the platform function.
4. **End.** When the task ends, `finish` (`commands.rs`) builds the undo step with `Task::inverse` and pushes it on the undo stack. A new operation clears the redo stack. Then it refreshes the folders and shows the failures.
5. **Undo and redo.** `step_back` pops a step and runs it through `start_from` with `taken_back`. The inverse of that run goes to the other stack.

## Operations and undo

### Rules in the core operations

The rules are in the module comment of `crates/core/src/operation.rs`:

- A file is never replaced without `Answer::Replace`.
- A copy is written under a temporary name and appears only when it is complete.
- A move to another disk removes a file only after its copy was stored.
- Links are copied, moved and deleted as links, never followed.

A conflict is a `Conflict` event. The watcher answers with a `Decision` (`Replace`, `Skip`, `Rename` or `Cancel`) and a flag `for_all`. Folders can be merged (`is_merge`), but a folder never takes the place of a file, or a file that of a folder (`can_replace`).

### Tasks and their undo steps

`Task` (`crates/platform/src/job.rs`) lists the work:

| Task | Undo step |
|---|---|
| `Transfer` with `Move` | Moves the files back (`MoveExactly`), in reverse order |
| `MoveExactly`, `Rename` | Moves the files back (`MoveExactly`) |
| `Trash` | Restores them from the trash (`RestoreLast`) |
| `Transfer` with `Copy` or `Link`, `Restore`, `RestoreLast`, `Compress`, `Extract` | Sends the new files to the trash |
| `Discard`, `Delete` | None: deleted files cannot come back |

A step is left out when a file in it replaced another one (`has_replaced`), because the old file is gone. A step is built only from the files that were done.

### History

The undo and redo stacks are `RefCell<Vec<Task>>` fields of `Window`. Each keeps at most 100 steps (`LARGEST_UNDO`). They are kept in memory only.

### Other core modules

- `batch_rename.rs`: `plan` builds the new names from `Rules` (find, replacement, template with `{name}` and `{n}`). `run` applies them with `publish`, which never replaces a name.
- `search.rs`: looks for names below a folder. It does not follow links to folders, skips folders that cannot be read, and stops at `LARGEST_RESULT` (5000).
- `name.rs`: checks new names, and resolves the paths the user types. A path that starts with `~` is read from the home folder.

## Keys

### File manager

- The table `COMMANDS` in `crates/app/src/actions.rs` is the source of truth. Each row has the action, its i18n label, its scope (`Window` or `Files`) and its keys in GTK accelerator syntax. The first key is shown in the menus and the command list.
- `Scope::Files` commands do not run while a text field has the keyboard (`is_writing`).
- Keys that are not commands are in `Window::press` (`window.rs`), and the README table lists them.
- A test in `actions.rs` checks that one key belongs to one action, and that each row's label and number are consistent.

### File chooser

- The key list is in the README (section Keys of the chooser). Update it with any change to `press`.
- `Chooser::press` (`crates/portal/src/chooser.rs`) is called first by the window's capture-phase key controller. Escape is handled there too: it closes the open prompt, then the path entry, then clears the search, and closes the window last.

## Saved state

Both parts keep their state in `$XDG_STATE_HOME/argvus/files/` (or `$HOME/.local/state/argvus/files/` when `XDG_STATE_HOME` is not an absolute path). `state_file.rs` reads and writes the TOML files:

- A file is written to a `.new` name and renamed over the old one, so a reader never sees half a file.
- A file that does not parse is logged with a warning, and the defaults are used.
- A missing key takes its default (`#[serde(default)]`).

### `manager.toml` (`preferences.rs`)

Keys: `view`, `shows_hidden`, `folders_first`, `zoom`, `shows_places`, `places_width`, `reopens_tabs`, `tabs` (the folders of the open tabs) and `sort`. The window saves it when a preference changes (`preferences_changed`) and when it closes (`keep_window` and `save` in `leave`). A failed save logs "the preferences were not saved".

Favorite folders are not in this file. They go to `gtk-3.0/bookmarks` under the config directory, through `bookmarks.rs`.

### `chooser.toml` (`settings.rs`)

Keys: `view` (`list` or `grid`), `shows_hidden`, `last_folder` and `sort` (a table with `by` and `is_descending`).

### `folder-colors.toml` (`folder_colors.rs`)

Keys: `general` (the color of all folders; missing for Default) and the table `folders`, which maps the path of each folder with its own color to a color name such as `blue`. `FolderColors::change` reads the file again before it writes, because another window may have changed it. `follow` moves the colors with the folders that ARGVUS Files moved, undo included, and `forget` drops the colors of folders deleted for good.

To add a saved setting: add a field with its default to the struct, use it in the window, and document it in the README.

## Drawings

- The drawings are in `packaging/archlinux/src/usr/share/argvus/files/icons/{dark,light,symbolic}`, installed to `/usr/share/argvus/files/icons`. `ARGVUS_FILES_ICONS_DIR` replaces that folder, and `.cargo/config.toml` sets it to this tree for `cargo run` and `cargo test`. The `dark` or `light` set is chosen from the brightness of the theme background.
- The name of a drawing is the media type in lower case, with `-` in place of `/` and `.` (`application/pdf` is `application-pdf.svg`). `crates/platform/src/icon.rs` chooses the names and `crates/widgets/src/icons.rs` draws them. Folders use fixed names: the usual ones (`USUAL_FOLDERS` in `icon.rs`), `folder.svg`, `folder-locked.svg` for a folder that cannot be read, and the others. A name with no drawing goes to the next name, and then to `unknown.svg`. When no drawing exists, the icon of the system theme is used.
- `crates/core/src/folder_colors.rs` has the palettes and `recolor`, which recolors the SVG. Each folder drawing uses the tones of one palette. `recolor` finds that palette from its two middle tones (the third and fourth of the five), so keep the palette's tones in new folder drawings.
- In symbolic drawings, every shape drawn with a line needs `class="transparent-fill foreground-stroke"`. Otherwise GTK fills it.
- `packaging/archlinux/src/usr/share/argvus/files/icons/CREDITS` names the third-party marks and their licenses. Add an entry there for any new third-party drawing.

## Translations

The interface strings are in `packaging/archlinux/src/usr/share/argvus/i18n/<locale>/files.json`, one catalog per locale: `ar`, `bn-BD`, `de-DE`, `en-US`, `es-ES`, `fr-FR`, `hi-IN`, `id-ID`, `it-IT`, `ja-JP`, `ko-KR`, `pt-BR`, `pt-PT`, `ru-RU`, `tr-TR`, `ur-PK`, `vi-VN` and `zh-CN`. The text domain is `files`. Each catalog has the same keys, and `en-US` is the reference.

- The language comes from the ARGVUS language file `$XDG_CONFIG_HOME/locale.conf` when it exists, otherwise from `LC_ALL`, `LC_MESSAGES` or `LANG`. The default is `en_US.UTF-8` (`crates/core/src/texts.rs`).
- Right-to-left layout is used for Arabic and Urdu (`ar`, `ur`), from the catalog metadata or from the language subtag.
- `.cargo/config.toml` sets `ARGVUS_I18N_DIR` to the catalogs of this tree, so `cargo run` and `cargo test` use them before the package is installed. A value already set in the environment wins.
- Add or change a key in every catalog in the same change, with the same key names.

## Adding a command

1. **Action and keys.** In `crates/app/src/actions.rs`, add a variant to `Action` and a row to `COMMANDS` with its label key (`action.<name>`, or another key that already exists), its scope and its keys. The order of the rows is the order of the command list.
2. **Menu.** In `crates/app/src/menus.rs`, add the action to `files_groups` or `window_groups`, when it belongs in a menu. The test `menus_fit_what_is_chosen` checks the menus.
3. **Behavior.** In `crates/app/src/commands.rs`, add an arm to the `match` in `run`. The `match` has no catch-all arm, so the compiler asks for one. Add the action to `can_run` when it can be unavailable. Put the logic in a method of `Window`.
4. **Files.** For a change of files, add a `Task` variant in `crates/platform/src/job.rs`, its arm in `Task::run`, and its arm in `Task::inverse`. The operation itself goes in `crates/core/src/operation.rs` or in the platform module it belongs to.
5. **Translations.** Add every new key to all 18 catalogs under `packaging/archlinux/src/usr/share/argvus/i18n/`, with the same key names.
6. **Documentation.** Update the keys table in README.md, and the CHANGELOG.
7. **Checks.** Run `make check`. It includes the tests of the table and of the menus.

## Dependency strategy

- The shared ARGVUS crates are path dependencies on `../argvus/crates/...`: `argvus-i18n-core` (imported as `argvus-i18n`), `argvus-theme` and `argvus-theme-selector`. A checkout of the `argvus` repository must sit next to this one.
- `Cargo.lock` is committed. Builds and tests use `--locked`.
- Versions of the external crates follow the `argvus` workspace, so the ecosystem builds one copy of each (see the comment in the root `Cargo.toml`).
- The toolchain is pinned in `rust-toolchain.toml`.
- The remote PKGBUILD takes the shared crates from a pinned `argvus` commit (`_argvus_commit`). The local PKGBUILD reads them from the working tree.

## Run from the source tree

```sh
cargo run -p argvus-files -- ~/Documents        # the file manager, with a folder
cargo run -p argvus-files -- --help
```

The file manager needs a graphical session, because GTK opens a display. The chooser has no window to start by hand: `xdg-desktop-portal` starts it through D-Bus. The `.cargo/config.toml` points them at the catalogs of this tree. The ARGVUS theme and language come from the installed `argvus` package when it exists.

## Build and check

```sh
cargo build --workspace --locked   # make rust-build
make check                         # lint-shell, fmt-check, clippy (-D warnings), test
make release                       # check, then the release build
make build                         # the local package in build/dist/
```

Makefile targets:

| Target | Purpose |
|---|---|
| `make rust-build` | Debug build of the workspace |
| `make release` | Runs `make check`, then the release build |
| `make check` | `lint-shell`, `fmt-check`, `clippy` and `test` |
| `make fmt`, `make fmt-check` | Format the code, or check the formatting |
| `make clippy`, `make test` | Clippy with all targets and features, or the workspace tests |
| `make audit`, `make deny`, `make machete` | Security advisories, licenses and sources, unused dependencies |
| `make package` (`make build`) | The local package in `build/dist/`. Checks run first unless nothing changed since the last build |
| `make build FORCE=1` | Runs the checks and builds again |
| `make install` | Installs the local package with `sudo pacman -U` |
| `make validate` | Checks the shared packaging files against their template (`tools/sh/sync-skeleton.sh --check`), shellcheck, `cargo metadata --locked` and `makepkg --printsrcinfo` for both PKGBUILDs |
| `make changelog` | Regenerates `CHANGELOG.md` with git-cliff |
| `make clean` | Removes `build/` and the Cargo outputs |

## Tests

Unit tests live next to the code (`#[cfg(test)]`). Examples:

- `crates/app/src/actions.rs`: one key belongs to one action; the keys of the table find their action when a display exists.
- `crates/app/src/main.rs`: the command line is consistent; arguments are read as paths or addresses.
- `crates/app/src/pages/preview.rs`: text is cut, and binary files are not texts.
- `crates/core/src/operation.rs`: copies keep content, dates and links; conflicts are asked; a cancelled copy leaves nothing half written; a move to another disk removes only what was copied.
- `crates/core/src/preferences.rs`: preferences survive a restart, and a broken file is replaced by the defaults; the zoom stays among its sizes.
- `crates/platform/src/job.rs`: a move can be taken back and done again; what replaced a file is not taken back; deleted files cannot come back.
- `crates/core/src/filter.rs`: the pattern syntax of the filters and the media-type rule.
- `crates/core/src/settings.rs`: the saved state of the chooser, its defaults and a file that does not parse.
- `crates/core/src/entry.rs`: the order of the folder list.
- `crates/portal/src/inspect.rs`: the free names of saved files and the folder checks.
- `crates/portal/src/service.rs`: the D-Bus interfaces that the service offers.

Run them with `make test`, or one crate with `cargo test -p argvus-files-core`.

## Packaging

- Both PKGBUILDs install the binaries with `install -Dm755` and the files with `install -Dm644`, into `$pkgdir` only.
- The installed binaries are `/usr/bin/argvus-files` (the file manager, with bash, zsh and fish completions from `--completions`) and `/usr/lib/xdg-desktop-portal-argvus` (the chooser, started by D-Bus).
- The package `depends` on `gcc-libs`, `gdk-pixbuf2`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme`, `libarchive`, `pango` and `xdg-desktop-portal`. Its `optdepends` are `argvus` (theme, language and the `argvus files` command) and `gvfs` (trash, devices and network places). It does not depend on `argvus`.
- `argvus` depends on this package, and `argvus-portal` depends on it and prefers its chooser.
- The package README is installed under `/usr/share/doc/argvus-files/`, and the license under `/usr/share/licenses/argvus-files/`.
- The CI workflow (`.github/workflows/ci.yml`) runs `make check`, `make validate` and `make package`, lints both PKGBUILDs and the built package with `namcap`, and runs `cspell` with `cspell.json`.
- The release workflow (`.github/workflows/release.yml`) starts on a tag `v*` or by hand with an existing tag. It builds the package, then asks `orbitbits/packaging` to publish it, using the `ORBITBITS_PACKAGING_TOKEN` secret.

## Documentation

The user guide is `docs/<locale>/index.md`, one page for each of the 18 locales (`ar`, `bn-BD`, `de`, `en`, `es`, `fr`, `hi-IN`, `id-ID`, `it`, `ja`, `ko`, `pt-br`, `pt-pt`, `ru`, `tr-TR`, `ur-PK`, `vi-VN`, `zh-cn`), and all of them must describe the same behavior. The short usage is in `README.md`, and the contributor notes are in this file. Update all of them in the same change whenever a key, a setting, a command, a path or a behavior changes.

## Changelog and release

`CHANGELOG.md` is generated from Conventional Commits with git-cliff (`cliff.toml`, `make changelog`). Run it before tagging a release, commit the result, then tag.

The version is `0.1.0` in the workspace `Cargo.toml` and in both PKGBUILDs (`pkgver`). Keep them in step before tagging.

Pushing a tag `v*` is the trigger of the release workflow (`.github/workflows/release.yml`).

## GitLab CI

`.gitlab-ci.yml` includes `ci/gitlab/arch-package.yml` from the GitLab project `orbitbits/packaging` (branch `main`). It sets only the inputs that differ from the defaults, such as `pkgbuild_dir` and `validate_command`.

- Merge request: `validate` runs `validate_command` as an unprivileged user, and `spellcheck` runs cspell on the changed files.
- Push to the default branch: the same two jobs are manual, to save GitLab compute minutes.
- Tag `v*`: `package` runs `make validate`, builds the Arch package, writes `SHA256SUMS` and keeps the artifact for one day. `release` creates the GitLab release. `publish` asks `orbitbits/packaging` to publish the package.

If the PKGBUILD names ARGVUS sources as GitHub archives, `package` creates them from the GitLab clones with `git archive`, so the PKGBUILD does not change. No secret is needed: `publish` uses `CI_JOB_TOKEN`.

GitLab and GitHub are independent. Push a tag to each platform to release there. Each platform builds its own copy, so the files of one version can differ. Configure only one of the two repositories as a package source.

## Troubleshooting

- **The GTK chooser opens instead**: the ARGVUS chooser is not installed, or the portal configuration does not prefer it. See [Activation](README.md#activation).
- **The log says the name is not available on the session bus**: another process owns `org.freedesktop.impl.portal.desktop.argvus`. Stop that process, then start the request again.
- **The trash, the devices or the network places are missing**: install `gvfs`.
- **"No terminal could be opened"**: none of the terminals in `TERMINALS` (`crates/platform/src/launch.rs`) started. Install one of them. The first one that starts is used.
- **"the preferences were not saved"**: the state directory is not writable. The window still works; the view, the sort and the tabs are not kept.
- **A compressed file is not named**: the name must end with one of the formats in `archive::FORMATS` (`zip`, `tar.zst`, `tar.gz`, `tar.xz`, `7z`).
- **Logs**: both programs log warnings by default. Set `RUST_LOG` (for example `RUST_LOG=debug`) to change the level.
