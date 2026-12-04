# Dependencias y licencias de terceros

Inventario revisado el 4 de diciembre de 2026 a partir de `Cargo.lock` y de
`cargo metadata --locked`. Incluye dependencias transitivas y de otras
plataformas; no todas se compilan en Linux. Los paquetes se obtienen de crates.io
y no se incluyen como código fuente ni como binarios en este repositorio.

## Código propio

El proyecto no tiene una licencia elegida para su código propio. Este inventario
no concede derechos sobre ese código ni cambia las licencias de terceros.

## Dependencias Rust

Se reproduce la declaración de licencia de cada versión publicada. `OR` indica
alternativas; las barras `/` son la notación antigua para alternativas usada por
algunos paquetes. `AND` exige cumplir ambas licencias indicadas.

| Paquete | Versión | Licencia declarada |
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

## Bibliotecas y recursos del sistema

`libdbus-sys` enlaza con la biblioteca D-Bus del sistema. La instalación
inspeccionada declara AFL-2.1 o GPL-2.0-or-later. Las herramientas de Plasma,
`kdialog` y el icono Breeze `ime-halfwidth` se utilizan desde la instalación
del usuario; no se redistribuyen aquí. Tampoco se incluyen temas ni fondos.

## Variante Python y PyQt5

`modo_noche.py` importa PyQt5; no está incluido en el inventario de Cargo.
Según [Riverbank](https://www.riverbankcomputing.com/software/pyqt/), PyQt se
ofrece bajo GPLv3 o licencia comercial y no bajo LGPL. Qt tiene sus propias
condiciones. La licencia de la variante Python debe resolverse antes de su
distribución; no consta una licencia comercial en este proyecto.

## Redistribución

No se han detectado dependencias Rust sin declaración de licencia. Este
inventario es una revisión de las declaraciones de los paquetes, no una
certificación de autoría. Antes de publicar binarios o incorporar fuentes de
terceros, deben reunirse los textos, atribuciones y avisos aplicables a la
configuración distribuida, incluidas las condiciones adicionales de Unicode.
Mantener el repositorio privado no sustituye al cumplimiento de esas licencias.
