# modo_noche

English | [Español](README.es.md)

Switch between daytime and nighttime appearances in KDE Plasma. This Rust
application lives in the system tray and supports both manual switching and
automatic switching based on local time.

The application is implemented entirely in Rust and does not depend on Python
or PyQt. The old Python implementation is retained only in Git history. The
current implementation already covers its tray controls, schedules, themes,
wallpapers, and settings.

## Requirements

- Linux with KDE Plasma, a session D-Bus, and a StatusNotifierItem-compatible tray.
- A current Rust toolchain and Cargo; builds have been checked with Rust 1.100.
- A C compiler, `pkg-config`, and D-Bus development headers (`dbus` on Arch Linux
  or `libdbus-1-dev` on Debian/Ubuntu).
- `lookandfeeltool` and `plasma-apply-wallpaperimage`, available on `PATH`.
- Optionally, `kdialog` to edit the schedule from the tray menu.

## Set up themes and wallpapers

The code uses the global theme identifiers `Claro` and `Oscuro`. List installed
theme identifiers with:

```sh
lookandfeeltool --list
```

Install themes with these identifiers, or change the `DAY_THEME` and
`NIGHT_THEME` constants in `src/main.rs` before building. Theme packages and
wallpapers are not included.

Wallpapers are optional. A PNG or JPG file is randomly selected from:

```text
~/.local/share/wallpapers/Claro/
~/.local/share/wallpapers/Oscuro/
```

## Build and install

```sh
cargo build --release --locked
install -d "$HOME/.local/bin"
install -m 755 target/release/modo_noche "$HOME/.local/bin/modo_noche"
```

Add `~/.local/bin` to `PATH` if necessary, then run `modo_noche` inside your
Plasma session. To start it with the session, add the installed executable to
your autostart settings.

## Usage and configuration

- Left-click to toggle between day and night.
- Open the context menu to select a mode, enable automatic switching, edit the
  schedule with `kdialog`, or quit.
- By default, day starts at 09:00 and night starts at 18:00. Automatic switching
  is enabled and checks local time once a minute.
- Tray labels and settings dialogs are currently in Spanish.

Configuration is stored in `~/.config/modo_noche/config.json`; the current mode
is stored in `~/.config/modo_noche/modo_actual`. Default configuration:

```json
{
  "day_time": "09:00",
  "night_time": "18:00",
  "auto_switch": true
}
```

Use `HH:MM` for times. To edit the file manually, quit the application first
and restart it afterwards. When automatic switching is enabled at startup,
the appropriate theme is applied immediately.

## Migrating from the Python version

The schedule and automatic-switching preference use the same
`~/.config/modo_noche/config.json` file, so no conversion is needed. The current
mode is now stored in `~/.config/modo_noche/modo_actual`; the old version stored
it next to the script. To preserve this state while automatic switching is
disabled, copy the old `modo_actual` file to the new location before starting.
With automatic switching enabled, the schedule is applied at startup.

The settings dialog uses `kdialog` and does not need PyQt. Stop any old instance
before starting the Rust application, and update autostart to point to the
installed executable rather than the old script.

## Limitations

Plasma commands currently run without checking their exit status. If a theme
does not exist or a tool fails, the saved state may differ from the actual
desktop appearance. This is not a color-temperature or brightness filter.

The application does not implement telemetry or Internet connections. It
accesses the local files and desktop tools described above.

## License

The project's own code is licensed under the [MIT License](LICENSE).
Dependencies and system tools retain their own licenses. See
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for the dependency inventory and
notes on the historical Python version.
