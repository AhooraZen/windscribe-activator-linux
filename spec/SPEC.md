# windscribe-activator

Linux pure-Rust CLI port of `WindscribeActivator`, providing 1:1 bilingual (`en` / `fa`) management and reset of Windscribe activation config/state entries.

## Inputs

- Arguments:
  - `--lang <en|fa>` (or `--lang=<en|fa>`): per-run language override
  - `status` (default when no command given)
  - `clean <net-control-port|windscribe2|all>` (aliases: `delete`, `netcontrolport`, `ncp`, `ws2`)
  - `lang [en|fa]`: print or persist language in `lang.cfg`
  - `info`, `about`, `contact [--open]`, `help` (`-h`, `--help`), `-V`/`--version`
- Environment variables:
  - `WINDSCRIBE_ACTIVATOR_CONFIG_DIR` (defaults to `$XDG_CONFIG_HOME/WindscribeActivator` or `~/.config/WindscribeActivator`)
  - `WINDSCRIBE_CONFIG_DIR` (defaults to `$XDG_CONFIG_HOME/Windscribe` or `~/.config/Windscribe`)
  - `WINDSCRIBE_DATA_DIR` (defaults to `$XDG_DATA_HOME/Windscribe` or `~/.local/share/Windscribe`)

## Outputs

- Stdout:
  - Localized status, cleanup outcomes (`Checking...`, `Entry ... does not exist.`, `... deleted successfully!`), info, about (`Alvandcode`), contact (`https://github.com/Alvandcode`), help, and version (`Windscribe Activator  •  v1.0`).
- Files written:
  - `<app_config_dir>/lang.cfg` containing `"en"` or `"fa"` on `lang <en|fa>`.
- Files removed:
  - `<windscribe_config_dir>/NetControlPort` and `NetControlPort.conf` on `clean net-control-port`.
  - `<windscribe_config_dir>/Windscribe2.conf`, `<windscribe_config_dir>/Windscribe2`, and `<windscribe_data_dir>/Windscribe2` on `clean windscribe2`.
- Exit codes:
  - `0` on success.
  - `1` on runtime I/O or `xdg-open` failure.
  - `2` on invalid CLI arguments.

## Errors

- Invalid flags, unknown subcommands, invalid targets, or invalid language codes print `error: ...` and `run with --help for usage` to stderr and exit with code `2`.
- Filesystem deletion errors print `❌ Error running <target>: <err>` (or Persian equivalent) to stderr and exit with code `1`.

## Out of scope

- Windows GUI (`WinForms`), `WindowChrome`, `Assets` background rendering, and Windows Registry (`HKCU`) calls.

## Open questions
