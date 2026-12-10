# windscribe-activator-linux

A small Rust CLI that brings [WindscribeActivator](https://github.com/Alvandcode/WindscribeActivator) to Linux.

The original tool is a Windows Forms app that deletes two Windows Registry keys (`HKCU\Software\Microsoft\Windows\CurrentVersion\NetControlPort` and `HKCU\Software\Windscribe\Windscribe2`). Linux has no Windows Registry and does not need a GUI window just to delete two config entries, so this port runs in the terminal with zero runtime dependencies.

## What it removes

On Linux, Windscribe keeps its state under XDG directories instead of the registry:

- `NetControlPort`: `~/.config/Windscribe/NetControlPort` and `~/.config/Windscribe/NetControlPort.conf`
- `Windscribe2`: `~/.config/Windscribe/Windscribe2.conf`, `~/.config/Windscribe/Windscribe2`, and `~/.local/share/Windscribe/Windscribe2`

If one of those paths is a symlink, the tool unlinks the symlink itself rather than walking into whatever it points to. All other files inside `~/.config/Windscribe` stay untouched.

## Install

Run the installer script to pick the right package for your distro (`.pkg.tar.zst` on Arch-based systems, `.deb` on Debian or Ubuntu, `.tar.zst` anywhere else) and verify its SHA-256 checksum:

```sh
curl -fsSL https://raw.githubusercontent.com/AhooraZen/windscribe-activator-linux/main/install.sh | bash
```

To install a specific release or local package file instead:

```sh
./install.sh --version v1.0.0
./install.sh --from dist/windscribe-activator_1.0.0_amd64.deb
./install.sh --prefix ~/.local
```

To remove it again (add `--purge` to delete saved language settings too):

```sh
./uninstall.sh
./uninstall.sh --purge
```

Packages for `.deb`, `.pkg.tar.zst`, and `.tar.zst` are also attached to each GitHub release.

## Usage

Check what exists on disk right now:

```sh
windscribe-activator
windscribe-activator status
```

Remove entries:

```sh
windscribe-activator clean net-control-port
windscribe-activator clean windscribe2
windscribe-activator clean all
```

Switch or override language (`en` or `fa`, saved in `~/.config/WindscribeActivator/lang.cfg`):

```sh
windscribe-activator lang fa
windscribe-activator --lang en status
```

Other subcommands:

```sh
windscribe-activator info
windscribe-activator about
windscribe-activator contact
windscribe-activator contact --open
```

Directory overrides exist for testing or custom setups: `WINDSCRIBE_CONFIG_DIR`, `WINDSCRIBE_DATA_DIR`, and `WINDSCRIBE_ACTIVATOR_CONFIG_DIR`.

## Build from source

You need Rust 1.85 or newer (`edition = "2024"`).

```sh
cargo test
cargo build --release
```

To build `.deb`, `.tar.zst`, and `.pkg.tar.zst` packages locally into `dist/`:

```sh
./scripts/package.sh
```

## License

MIT. Ported from the original C# Windows application by [Alvandcode](https://github.com/Alvandcode/WindscribeActivator); see [LICENSE](LICENSE).
