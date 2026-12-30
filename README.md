# Keydex

Keydex is a floating shortcut reference for macOS. Search by app, action, or key combination. Add shortcuts by hand or import them from AeroSpace. Keydex displays shortcuts without registering hotkeys or running commands.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/keydex-dark.png">
  <img src="docs/images/keydex-light.png" width="736" alt="Keydex demo with Chrome, Finder, and window focus shortcuts grouped beside their key combinations">
</picture>

## Try the demo

On macOS, install the Xcode Command Line Tools and a current stable [Rust toolchain](https://rustup.rs/). With access to the repository, run these commands.

```sh
git clone https://github.com/LiXuanqi/keydex.git
cd keydex
cargo run --locked -- demo
```

The palette opens with [20 built-in examples](examples/demo.toml). The demo leaves your files alone and works without AeroSpace or Karabiner.

1. Type `chrome` to see browser shortcuts.
2. Clear the search and type `flscrn` to find **Toggle fullscreen**.
3. Press **Esc** to close the palette and return to the terminal.

## Install and add your shortcuts

From the repository root, install Keydex in `~/.local/bin`. The export makes it available in this shell. Add that directory to your shell's `PATH` for future sessions if needed.

```sh
cargo install --locked --path . --root ~/.local
export PATH="$HOME/.local/bin:$PATH"
keydex init
keydex show
```

`keydex init` prints the path to a [starter file](examples/starter.toml) with two shortcuts. It refuses to overwrite an existing file. Close the palette, append this entry to the file, then run `keydex` and search for `bookmark`.

```toml
[[bindings]]
app = "safari"
keys = "Cmd+D"
description = "Add bookmark"
```

Use one table per shortcut. Each entry takes a single key combination. Use names like `plus`, `minus`, and `space` for special keys. Shortcuts apply to their app by default. Add `scope = "global"` for a system-wide shortcut.

### Which file opens?

On macOS, `keydex` and `keydex show` look in `~/.config/keydex/` or `$XDG_CONFIG_HOME/keydex/` if `XDG_CONFIG_HOME` is an absolute path. They open the first file that exists.

1. `shortcuts.toml` for handwritten shortcuts
2. `catalog.json` for a compiled catalog

If neither exists, `keydex` opens the demo and `keydex show` prints setup instructions. If the chosen file is invalid, Keydex reports the error. Run `keydex demo` anytime to see the examples.

Pass a file to bypass discovery. For example, run `keydex show docs/catalog.example.json` from the repository root.

## Navigate the palette

| Keys | Action |
| --- | --- |
| ↑ or ↓ | Select a result |
| Tab or Shift+Tab | Jump between groups |
| Page Up or Page Down | Move one page |
| ⌘↑ or Home | Jump to the first result |
| ⌘↓ or End | Jump to the last result |
| Esc | Close the palette |

Search terms of three or more characters match letters in order. Use `+` for literal key combinations. Keydex displays Control+Option as **Super**. Try `Super+F`, `Caps+F`, or `Ctrl+Alt+F` in the demo. These search aliases leave your keyboard settings unchanged.

## Import AeroSpace shortcuts

Point `--aerospace` at your AeroSpace file. The following example uses the default config directory and opens the resulting catalog explicitly, even if you already ran `keydex init`.

```sh
mkdir -p ~/.config/keydex
keydex build --aerospace ~/.config/aerospace/aerospace.toml \
  --output ~/.config/keydex/catalog.json
keydex show ~/.config/keydex/catalog.json
```

To include your own shortcuts, add `--manual ~/.config/keydex/shortcuts.toml` to the build command. Both input flags can repeat. Rebuild after changing a source file. The destination directory must exist. A successful build replaces the output file.

Keydex reads common focus, movement, resize, layout, workspace, and app launch commands from `mode.main.binding`. It warns about unsupported commands and additional modes.

### Open from the keyboard

To open the compiled catalog with **Control+Option+K**, add this binding under `[mode.main.binding]` in AeroSpace and reload its configuration. Check whether the chord is already in use first.

```toml
ctrl-alt-k = 'exec-and-forget test -x "$HOME/.local/bin/keydex" && "$HOME/.local/bin/keydex" show "$HOME/.config/keydex/catalog.json"'
```

If you already map held Caps Lock to Control+Option, **Caps+K** opens the palette. AeroSpace handles the hotkey. Keydex runs only while the palette is open.

## Build a portable catalog

The compiler also works outside macOS. Try the sample inputs from the repository root.

```sh
cargo run --locked -- build \
  --manual examples/personal.toml \
  --aerospace examples/aerospace.toml \
  --output target/catalog.json
```

Expect four entries and one warning. Keydex merges the two fullscreen entries because their app, scope, normalized keys, and trimmed description match. It keeps both source labels. A different action uses the same global chord, so Keydex flags a possible conflict and keeps both actions.

Keydex also checks for conflicts within each app. Review source labels and descriptions before sharing a catalog. Labels can include input file names.

[JSON schema](docs/catalog.schema.json) · [Example catalog](docs/catalog.example.json)

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

- `src/config.rs` creates the starter file and finds the default input.
- `src/providers/` reads handwritten TOML and AeroSpace bindings.
- `src/catalog.rs` normalizes keys, merges duplicates, and finds conflicts.
- `src/ui/` loads shortcuts, formats keycaps, ranks results, and tracks selection.
- `src/ui/macos/` implements the native AppKit panel.
