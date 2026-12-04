# modo_noche

[English](README.md) | Español

Cambia entre un aspecto de día y otro de noche en KDE Plasma. La versión Rust
reside en la bandeja, permite cambiar de modo manualmente y puede hacerlo
automáticamente según la hora local.

La aplicación está escrita íntegramente en Rust y no depende de Python ni
PyQt. La antigua implementación Python se conserva únicamente en el historial
Git; la implementación actual ya cubre sus funciones de bandeja, horarios,
temas, fondos y ajustes.

## Requisitos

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

## Migración desde la versión Python

Los horarios y el ajuste de modo automático se leen del mismo archivo
`~/.config/modo_noche/config.json`, así que no requieren conversión. El estado
actual se guarda ahora en `~/.config/modo_noche/modo_actual`; la versión antigua
lo guardaba junto al script. Para conservar ese estado con el modo automático
desactivado, copia el antiguo archivo `modo_actual` a la nueva ubicación antes
de arrancar. Con el modo automático activo, se aplica el horario al inicio.

El diálogo de ajustes usa `kdialog`; no necesita PyQt. Detén cualquier instancia
antigua antes de arrancar la versión Rust y configura el autoarranque para
apuntar al ejecutable instalado, no al antiguo script.

## Límites

Los comandos de Plasma se ejecutan sin comprobar su resultado: si un tema no
existe o falla una herramienta, el estado guardado puede no coincidir con el
aspecto real. No se trata de un filtro de temperatura de color ni de brillo.
El programa no implementa telemetría ni conexiones a Internet; accede a los
archivos locales indicados y a las herramientas del escritorio.

## Licencia

El código propio se distribuye bajo la [licencia MIT](LICENSE). Las dependencias
y las herramientas del sistema conservan sus licencias. El inventario y las
notas sobre la antigua variante Python se encuentran en
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
