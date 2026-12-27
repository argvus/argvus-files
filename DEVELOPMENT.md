# Development

Guide for developers who build, test and package ARGVUS Files (part of the [ARGVUS](https://github.com/argvus) organization).

## Layout

```text
crates/
  core/     argvus-files-core: what a folder holds and its order (entry.rs),
            the filters (filter.rs), names of new files and typed paths
            (name.rs), what an application asks for (request.rs), the saved
            state (settings.rs) and translated texts (texts.rs). No GTK
  widgets/  argvus-files-widgets: GTK 4 parts that show folders
            folder_view.rs (list and grid), item.rs (one file, its icon),
            places.rs (side list), path_bar.rs (folders above), thumbnails.rs,
            controls.rs (small shared widgets), style.rs (frame and colors)
  portal/   xdg-desktop-portal-argvus: the D-Bus service and the chooser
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
    src/       package-owned files: the portal binary's D-Bus service file,
               the portal description, the systemd user unit and the i18n
               catalogs (usr/share/argvus/i18n/<locale>/files.json)
tools/sh/     source archive and makepkg driver (pkgbuild_local.sh) and the
              skeleton sync check (sync-skeleton.sh)
hooks/        optional git hooks (see hooks/README.md)
```

The only binary is `/usr/lib/xdg-desktop-portal-argvus`, started by D-Bus. There is no command to run by hand.

## Process model

- `main.rs` initializes GTK and runs the service. It does not use a `GtkApplication`, so the process has no application identity of its own. Its program name is `org.argvus.FileChooser`, which is the window class that window rules can match.
- GTK's own use of the portals is disabled (`gtk::disable_portals()`) before GTK starts. Otherwise the process would wait for `xdg-desktop-portal`, which waits for this process.
- `service.rs` owns the bus name `org.freedesktop.impl.portal.desktop.argvus` and exports `org.freedesktop.impl.portal.FileChooser` (`OpenFile`, `SaveFile`, `SaveFiles`) and `org.freedesktop.impl.portal.Request` (`Close`) on `/org/freedesktop/portal/desktop`.
- Each call opens one chooser window. The D-Bus answer is sent when that window ends, by choice or by cancel. `Request.Close` closes the window from the application side.
- With no window open for 60 seconds, the service gives the bus name back first, so the next call starts a new process. A call that is already on its way is still answered before the process exits.
- The window asks for a fixed size for 200 ms after it maps, so tiling compositors float it, and then releases the size.
- Disk work runs in `gio::spawn_blocking` (`inspect.rs`, `item.rs`, `thumbnails.rs`), so the window does not wait for the disk.
- The folder is watched with `gio::FileMonitor` (`WATCH_MOVES`). Changes are read once after 400 ms.
- The chooser never writes the file the application saves. It creates a folder only when the user asks for one, and it writes its own state file.

## Keys

The keys are handled in `Chooser::press` (`crates/portal/src/chooser.rs`), which the window's capture-phase key controller calls first. Escape is handled there too: it closes the open prompt, then the path entry, then clears the search, and closes the window last.

- The key list is in the README (section Keys). Update it with any change to `press`.
- A key that the window shows as text takes an i18n key from `files.json` in every catalog.

## Saved state

`crates/core/src/settings.rs` owns the model, the file and the defaults.

- File: `$XDG_STATE_HOME/argvus/files/chooser.toml`, or `$HOME/.local/state` when `XDG_STATE_HOME` is not an absolute path.
- Keys: `view` (`list` or `grid`), `shows_hidden`, `last_folder` and `sort` (a table with `by` and `is_descending`). A missing key takes its default (`#[serde(default)]`).
- A file that does not parse is logged with a warning and the defaults are used.
- The file is written to `chooser.toml.new` and renamed over `chooser.toml`, so a reader never sees half a file.
- The chooser saves the state when the user changes the view, the hidden files or the sort, and when a file is chosen (then it keeps the last folder).

To add a saved setting: add a field with its default to `Settings`, use it in the window, and document it in the README.

## Translations

The interface strings are in `packaging/archlinux/src/usr/share/argvus/i18n/<locale>/files.json`, one catalog per locale: `ar`, `bn-BD`, `de-DE`, `en-US`, `es-ES`, `fr-FR`, `hi-IN`, `id-ID`, `it-IT`, `ja-JP`, `ko-KR`, `pt-BR`, `pt-PT`, `ru-RU`, `tr-TR`, `ur-PK`, `vi-VN` and `zh-CN`. The text domain is `files`.

- The language comes from the ARGVUS language file `$XDG_CONFIG_HOME/locale.conf` when it exists, otherwise from `LC_ALL`, `LC_MESSAGES` or `LANG`. The default is `en_US.UTF-8` (`crates/core/src/texts.rs`).
- Right-to-left layout is used for Arabic and Urdu (`ar`, `ur`), from the catalog metadata or from the language subtag.
- `.cargo/config.toml` sets `ARGVUS_I18N_DIR` to the catalogs of this tree, so `cargo run` and `cargo test` use them before the package is installed. A value already set in the environment wins.
- Add or change a key in every catalog in the same change, with the same key names. `en-US` is the reference.

## Dependency strategy

- The shared ARGVUS crates are path dependencies on `../argvus/crates/...`: `argvus-i18n-core` (imported as `argvus-i18n`), `argvus-theme` and `argvus-theme-selector`. A checkout of the `argvus` repository must sit next to this one.
- `Cargo.lock` is committed. Builds and tests use `--locked`.
- Versions of the external crates follow the `argvus` workspace, so the ecosystem builds one copy of each (see the comment in the root `Cargo.toml`).
- The toolchain is pinned in `rust-toolchain.toml`.
- The remote PKGBUILD takes the shared crates from a pinned `argvus` commit (`_argvus_commit`). The local PKGBUILD reads them from the working tree.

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

- `crates/core/src/filter.rs`: the pattern syntax of the filters and the media-type rule.
- `crates/core/src/settings.rs`: the saved state, its defaults and a file that does not parse.
- `crates/core/src/entry.rs`: the order of the folder list.
- `crates/portal/src/inspect.rs`: the free names of saved files and the folder checks.
- `crates/portal/src/service.rs`: the D-Bus interfaces that the service offers.

Run them with `make test`, or one crate with `cargo test -p argvus-files-core`.

## Packaging

- Both PKGBUILDs install the binary with `install -Dm755` and the files with `install -Dm644`, into `$pkgdir` only.
- The package has `depends` on `gtk4`, `pango` and `xdg-desktop-portal`, and `optdepends` on `argvus` (theme and language) and `gvfs` (devices). It does not depend on `argvus`.
- `argvus-portal` depends on this package and prefers it for the file chooser.
- The package README is installed under `/usr/share/doc/argvus-files/`, and the license under `/usr/share/licenses/argvus-files/`.
- The CI workflow (`.github/workflows/ci.yml`) runs `make check`, `make validate` and `make package`, lints both PKGBUILDs and the built package with `namcap`, and runs `cspell` with `cspell.json`.
- The release workflow (`.github/workflows/release.yml`) starts on a tag `v*` or by hand with an existing tag. It builds the package, then asks `orbitbits/packaging` to publish it, using the `ORBITBITS_PACKAGING_TOKEN` secret.

## Documentation

This repository has no `docs/` folder. The user-facing description and the usage are in `README.md`, and the contributor notes are in this file. Update both in the same change whenever a key, a setting, a command, a path or a behavior changes.

## Changelog and release

`CHANGELOG.md` is generated from Conventional Commits with git-cliff (`cliff.toml`, `make changelog`). Run it before tagging a release, commit the result, then tag.

The version is `0.1.0` in the workspace `Cargo.toml` and in both PKGBUILDs (`pkgver`). Keep them in step before tagging.

Pushing a tag `v*` is the trigger of the release workflow (`.github/workflows/release.yml`).

## Troubleshooting

- **The GTK chooser opens instead**: the ARGVUS chooser is not installed, or the portal configuration does not prefer it. See [Activation](README.md#activation).
- **The log says the name is not available on the session bus**: another process owns `org.freedesktop.impl.portal.desktop.argvus`. Stop that process, then start the request again.
- **The places list shows no devices**: install `gvfs`.
- **"the preferences were not saved"**: the state directory is not writable. The chooser still works; the view, the sort and the last folder are not kept.
- **Logs**: the process logs warnings by default. Set `RUST_LOG` (for example `RUST_LOG=debug`) to change the level.
