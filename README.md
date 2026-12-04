# modo_noche

Cambia entre un aspecto de día y otro de noche en KDE Plasma. La versión Rust
reside en la bandeja, permite cambiar de modo manualmente y puede hacerlo
automáticamente según la hora local.

También se conserva `modo_noche.py`, la versión anterior con interfaz PyQt5.
Ambas versiones comparten la configuración de horarios, pero guardan el estado
actual en ubicaciones diferentes. Conviene ejecutar solo una a la vez.

## Requisitos de la versión Rust

- Linux con KDE Plasma, D-Bus de sesión y bandeja StatusNotifierItem.
- Rust y Cargo actuales; compilación comprobada con Rust 1.100.
- Un compilador C, `pkg-config` y las cabeceras de D-Bus (`dbus` en Arch Linux
  o `libdbus-1-dev` en Debian/Ubuntu).
- `lookandfeeltool` y `plasma-apply-wallpaperimage`, disponibles en `PATH`.
- `kdialog`, opcional, para cambiar los horarios desde el menú.

## Preparar temas y fondos

El código utiliza los identificadores de tema global `Claro` y `Oscuro`.
Comprueba los identificadores instalados con:

```sh
lookandfeeltool --list
```

Los temas deben existir con esos identificadores. Si tus temas tienen otros,
adapta las constantes `DAY_THEME` y `NIGHT_THEME` en `src/main.rs` antes de
compilar. No se incluyen paquetes de temas ni fondos de pantalla.

Los fondos son opcionales. Se elige un archivo PNG o JPG al azar de:

```text
~/.local/share/wallpapers/Claro/
~/.local/share/wallpapers/Oscuro/
```

## Compilar e instalar

```sh
cargo build --release --locked
install -d "$HOME/.local/bin"
install -m 755 target/release/modo_noche "$HOME/.local/bin/modo_noche"
```

Añade `~/.local/bin` a `PATH` si es necesario y ejecuta `modo_noche` dentro de
la sesión Plasma. Para arrancarlo con la sesión, añade el ejecutable a la
configuración de autoarranque.

## Uso y configuración

- Clic izquierdo: alternar entre día y noche.
- Menú contextual: cambiar de modo, activar el cambio automático, ajustar los
  horarios con `kdialog` o salir.
- Por defecto, el día comienza a las 09:00 y la noche a las 18:00; el modo
  automático está activado y comprueba la hora una vez por minuto.

La versión Rust guarda la configuración en
`~/.config/modo_noche/config.json` y el estado en
`~/.config/modo_noche/modo_actual`. Este ejemplo contiene los valores por defecto:

```json
{
  "day_time": "09:00",
  "night_time": "18:00",
  "auto_switch": true
}
```

Los horarios usan `HH:MM`. Para editar el archivo manualmente, cierra primero
el programa y vuelve a abrirlo después. Al arrancar con el modo automático
activo, se aplica inmediatamente el tema correspondiente a la hora.

## Versión Python

Necesita Python 3, PyQt5 y las mismas herramientas de Plasma. Se ejecuta con
`python3 modo_noche.py`. Usa un diálogo Qt para los ajustes y guarda
`modo_actual` junto al script, por lo que ese directorio debe ser escribible.

PyQt se ofrece bajo GPLv3 o licencia comercial de Riverbank. Antes de distribuir
esta variante hay que resolver la licencia del código y cumplir las condiciones
aplicables; véase [la información oficial de PyQt](https://www.riverbankcomputing.com/software/pyqt/).

## Límites

Los comandos de Plasma se ejecutan sin comprobar su resultado: si un tema no
existe o falla una herramienta, el estado guardado puede no coincidir con el
aspecto real. No se trata de un filtro de temperatura de color ni de brillo.
El programa no implementa telemetría ni conexiones a Internet; accede a los
archivos locales indicados y a las herramientas del escritorio.

## Licencia

La licencia del código propio está pendiente de elección. El proyecto todavía
no concede una licencia de código abierto. El inventario de dependencias Rust
y las notas sobre PyQt y bibliotecas del sistema se encuentran en
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
