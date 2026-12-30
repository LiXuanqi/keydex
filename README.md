# Keydex

Keydex compiles keyboard shortcuts from handwritten TOML and AeroSpace into a portable JSON catalog. The compiler runs locally and reads configuration files as data. It never executes the commands it finds.

## Try it

From the repository root with a current Rust toolchain, run the example build.

```sh
cargo run --locked -- build \
  --manual examples/personal.toml \
  --aerospace examples/aerospace.toml \
  --output target/catalog.json
```

The example produces four rows and one intentional warning. Two inputs describe the same fullscreen shortcut, so Keydex combines their sources. A demo app also uses that global chord for search. Both actions stay in the catalog.

Use either input option alone or repeat it to combine files. To compile your installed AeroSpace settings, run the following command.

```sh
cargo run --locked -- build \
  --aerospace ~/.config/aerospace/aerospace.toml \
  --output target/aerospace.json
```

The output directory must exist. Keydex replaces the destination only after writing the full catalog successfully. Malformed inputs fail the build. Warnings go to stderr.

## Add shortcuts by hand

Add one table per shortcut to a TOML file.

```toml
[[bindings]]
app = "chrome"
keys = "Cmd+Shift+T"
description = "Reopen closed tab"
```

Each entry needs an app ID, a single chord and a description. Set `scope = "global"` for system-wide shortcuts. Use named keys like `plus`, `minus` and `space`. Keydex normalizes modifier aliases and ordering, so `Option+Ctrl+F` and `Ctrl+Alt+F` both become `ctrl+alt+f`.

## What the compiler covers

- The AeroSpace reader supports common focus, movement, resize, layout and workspace commands in `mode.main.binding`, plus simple macOS app launchers. It skips unsupported commands and additional modes with a warning.
- Rows merge when app, scope, normalized chord and trimmed description match. Different descriptions on one chord trigger a warning within the same app or when either binding is global.
- Source labels use manual file names without extensions and `aerospace` for a single AeroSpace input. Multiple AeroSpace inputs use their file names without extensions. Choose distinct names to distinguish sources. Review labels and descriptions before publishing a catalog.

[JSON Schema](docs/catalog.schema.json) · [Example catalog](docs/catalog.example.json)

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Floating palette on macOS

Open a catalog or a handwritten TOML file directly.

```sh
cargo run --locked -- show target/catalog.json
cargo run --locked -- show examples/personal.toml
```

Search for an app, action, group, or shortcut. For example, type `flscrn` to find **Toggle fullscreen**. Keydex matches letters in order for terms of three or more characters. A query with `+` uses literal matching. Type `Caps+F` or `Super+F` to find `Ctrl+Alt+F`.

Keydex groups AeroSpace shortcuts by action and other shortcuts by app. It ranks groups by their best match. The footer shows the selected shortcut's app, scope, and sources. The palette never runs a shortcut.

| Key | Action |
| --- | --- |
| Up or Down | Select the previous or next result |
| Tab or Shift+Tab | Jump to the next or previous group. Wrap at either end. |
| Page Up or Page Down | Move one page |
| Command+Up or Command+Down | Jump to the first or last result |
| Home or End | Jump to the first or last result |
| Escape | Close the palette |

To launch from AeroSpace, install with `cargo install --locked --path . --root ~/.local` and place your compiled catalog at `~/.config/keydex/catalog.json`. Add this entry under `[mode.main.binding]` in AeroSpace.

```toml
ctrl-alt-k = 'exec-and-forget test -x "$HOME/.local/bin/keydex" && "$HOME/.local/bin/keydex" show "$HOME/.config/keydex/catalog.json"'
```

AeroSpace handles the shortcut. Keydex uses a native AppKit panel without a terminal, global key listener or persistent service. The compiler remains available on other platforms.

## Code layout

- `src/providers/` reads manual TOML and AeroSpace bindings.
- `src/catalog.rs` normalizes chords, merges duplicates, and finds conflicts.
- `src/ui/` loads catalogs, formats keycaps, ranks matches, and tracks selection. Its tests run without a window.
- `src/ui/macos/` owns AppKit event handling, the panel, and the visual theme. The renderer reuses visible rows as you navigate.
