# Third-party dependencies and licenses

Inventory reviewed on 4 December 2026 using `Cargo.lock` and
`cargo metadata --locked`. This includes transitive dependencies and packages
for other platforms; not all are built on Linux. Packages are obtained from
crates.io. Their source and binaries are not bundled in this repository.

## Project code

The project's own code is licensed under the [MIT License](LICENSE). This does
not change the licenses of dependencies, desktop tools, or other third-party code.

## Rust dependencies

The table reproduces the license declaration of each published version.
`OR` indicates alternatives; `/` is the older notation used by some packages
for alternative licenses. `AND` requires compliance with both listed licenses.

| Package | Version | Declared license |
| --- | --- | --- |
| [ansi_term](https://crates.io/crates/ansi_term/0.12.1) | 0.12.1 | MIT |
| [atty](https://crates.io/crates/atty/0.2.14) | 0.2.14 | MIT |
| [bitflags](https://crates.io/crates/bitflags/1.3.2) | 1.3.2 | MIT/Apache-2.0 |
| [clap](https://crates.io/crates/clap/2.34.0) | 2.34.0 | MIT |
| [dbus](https://crates.io/crates/dbus/0.9.12) | 0.9.12 | Apache-2.0/MIT |
| [dbus-codegen](https://crates.io/crates/dbus-codegen/0.9.1) | 0.9.1 | Apache-2.0/MIT |
| [dbus-tree](https://crates.io/crates/dbus-tree/0.9.2) | 0.9.2 | Apache-2.0/MIT |
| [hermit-abi](https://crates.io/crates/hermit-abi/0.1.19) | 0.1.19 | MIT/Apache-2.0 |
| [itoa](https://crates.io/crates/itoa/1.0.18) | 1.0.18 | MIT OR Apache-2.0 |
| [ksni](https://crates.io/crates/ksni/0.2.2) | 0.2.2 | Unlicense |
| [libc](https://crates.io/crates/libc/0.2.191) | 0.2.191 | MIT OR Apache-2.0 |
| [libdbus-sys](https://crates.io/crates/libdbus-sys/0.2.7) | 0.2.7 | Apache-2.0/MIT |
| [memchr](https://crates.io/crates/memchr/2.8.3) | 2.8.3 | Unlicense OR MIT |
| [pkg-config](https://crates.io/crates/pkg-config/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json/1.0.154) | 1.0.154 | MIT OR Apache-2.0 |
| [strsim](https://crates.io/crates/strsim/0.8.0) | 0.8.0 | MIT |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/3.0.9) | 3.0.9 | MIT OR Apache-2.0 |
| [textwrap](https://crates.io/crates/textwrap/0.11.0) | 0.11.0 | MIT |
| [thiserror](https://crates.io/crates/thiserror/1.0.69) | 1.0.69 | MIT OR Apache-2.0 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/1.0.69) | 1.0.69 | MIT OR Apache-2.0 |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [unicode-width](https://crates.io/crates/unicode-width/0.1.14) | 0.1.14 | MIT OR Apache-2.0 |
| [vec_map](https://crates.io/crates/vec_map/0.8.2) | 0.8.2 | MIT/Apache-2.0 |
| [winapi](https://crates.io/crates/winapi/0.3.9) | 0.3.9 | MIT/Apache-2.0 |
| [winapi-i686-pc-windows-gnu](https://crates.io/crates/winapi-i686-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 |
| [winapi-x86_64-pc-windows-gnu](https://crates.io/crates/winapi-x86_64-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 |
| [xml-rs](https://crates.io/crates/xml-rs/0.8.29) | 0.8.29 | MIT |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | MIT |

## System libraries and resources

`libdbus-sys` links to the system D-Bus library. The inspected installation
declares AFL-2.1 or GPL-2.0-or-later. Plasma tools, `kdialog`, and the Breeze
`ime-halfwidth` icon are used from the user's installation; they are not
redistributed here. Theme packages and wallpapers are not bundled either.

## Historical Python prototype

Earlier Git revisions contain a Python prototype importing PyQt5. It is not
included in the current source tree or Rust build, and the current application
does not depend on Python or PyQt. No PyQt or Qt source or binaries are bundled
in those historical revisions.

If you use or distribute the historical variant, PyQt has its own licensing
conditions: [Riverbank](https://www.riverbankcomputing.com/software/pyqt/)
offers it under GPLv3 or a commercial license, not LGPL. Qt has separate
conditions. The MIT license for the project's own code does not relicense PyQt.

## Redistribution

No Rust dependencies without a license declaration were found. This inventory
reviews package declarations; it is not an authorship certification. Before
publishing binaries or bundling third-party sources, collect the applicable
license texts, copyright notices, and attributions for the actual distribution,
including the additional Unicode notices.
