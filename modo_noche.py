#!/usr/bin/env python3

import json
import os
import random
import subprocess
import sys
from datetime import datetime
from pathlib import Path

from PyQt5.QtCore import QTimer, Qt
from PyQt5.QtWidgets import (
    QApplication,
    QDialog,
    QDialogButtonBox,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QSystemTrayIcon,
    QVBoxLayout,
    QWidget,
    QMenu,
    QAction,
)

CONFIG_DIR = Path.home() / ".config" / "modo_noche"
CONFIG_FILE = CONFIG_DIR / "config.json"
WALLPAPERS_DAY = Path.home() / ".local/share/wallpapers/Claro"
WALLPAPERS_NIGHT = Path.home() / ".local/share/wallpapers/Oscuro"
MODE_FILE = Path(__file__).parent / "modo_actual"

DAY_THEME = "Claro"
NIGHT_THEME = "Oscuro"


class Config:
    def __init__(self):
        self.day_time = "09:00"
        self.night_time = "18:00"
        self.auto_switch = True
        self.load()

    def load(self):
        if CONFIG_FILE.exists():
            try:
                data = json.loads(CONFIG_FILE.read_text())
                self.day_time = data.get("day_time", self.day_time)
                self.night_time = data.get("night_time", self.night_time)
                self.auto_switch = data.get("auto_switch", self.auto_switch)
            except (json.JSONDecodeError, KeyError):
                pass

    def save(self):
        CONFIG_DIR.mkdir(parents=True, exist_ok=True)
        CONFIG_FILE.write_text(
            json.dumps(
                {
                    "day_time": self.day_time,
                    "night_time": self.night_time,
                    "auto_switch": self.auto_switch,
                },
                indent=2,
            )
        )

    def get_day_hour_minute(self):
        return self._parse_time(self.day_time)

    def get_night_hour_minute(self):
        return self._parse_time(self.night_time)

    @staticmethod
    def _parse_time(time_str):
        try:
            parts = time_str.split(":")
            return int(parts[0]), int(parts[1])
        except (ValueError, IndexError):
            return 9, 0


class ThemeManager:
    def __init__(self, config):
        self.config = config
        self.is_night_mode = self._read_mode()
        self._current_period = None
        self.on_theme_change = None

    def _read_mode(self):
        if MODE_FILE.exists():
            return MODE_FILE.read_text().strip() == "true"
        return False

    def _write_mode(self, is_night):
        MODE_FILE.write_text("true" if is_night else "false")

    def _get_current_period(self):
        now = datetime.now()
        day_h, day_m = self.config.get_day_hour_minute()
        night_h, night_m = self.config.get_night_hour_minute()
        day_minutes = day_h * 60 + day_m
        night_minutes = night_h * 60 + night_m
        current_minutes = now.hour * 60 + now.minute
        if day_minutes < night_minutes:
            return "day" if day_minutes <= current_minutes < night_minutes else "night"
        return (
            "night"
            if current_minutes >= night_minutes or current_minutes < day_minutes
            else "day"
        )

    def apply_theme(self, night_mode):
        theme = NIGHT_THEME if night_mode else DAY_THEME
        wallpaper_dir = WALLPAPERS_NIGHT if night_mode else WALLPAPERS_DAY
        subprocess.run(["lookandfeeltool", "-a", theme], check=False)
        wallpaper = self._get_random_wallpaper(wallpaper_dir)
        if wallpaper:
            subprocess.run(["plasma-apply-wallpaperimage", wallpaper], check=False)
        self.is_night_mode = night_mode
        self._write_mode(night_mode)
        if self.on_theme_change:
            self.on_theme_change(night_mode)

    def _get_random_wallpaper(self, directory):
        if not directory.exists():
            return None
        png_files = list(directory.glob("*.png")) + list(directory.glob("*.jpg"))
        if not png_files:
            return None
        return str(random.choice(png_files))

    def switch_to_day(self):
        if self.is_night_mode:
            self.apply_theme(False)

    def switch_to_night(self):
        if not self.is_night_mode:
            self.apply_theme(True)

    def toggle(self):
        self.apply_theme(not self.is_night_mode)

    def sync_with_time(self):
        if not self.config.auto_switch:
            return
        new_period = self._get_current_period()
        if new_period != self._current_period:
            self._current_period = new_period
            should_be_night = new_period == "night"
            self.apply_theme(should_be_night)


class SettingsDialog(QDialog):
    def __init__(self, config, parent=None):
        super().__init__(parent)
        self.config = config
        self.setWindowTitle("Ajustes")
        self.setWindowModality(Qt.WindowModal)
        self._setup_ui()

    def _setup_ui(self):
        layout = QVBoxLayout(self)

        day_layout = QHBoxLayout()
        day_layout.addWidget(QLabel("Inicio del día (HH:MM):"))
        self.day_input = QLineEdit(self.config.day_time)
        self.day_input.setMaximumWidth(80)
        day_layout.addWidget(self.day_input)
        layout.addLayout(day_layout)

        night_layout = QHBoxLayout()
        night_layout.addWidget(QLabel("Inicio de la noche (HH:MM):"))
        self.night_input = QLineEdit(self.config.night_time)
        self.night_input.setMaximumWidth(80)
        night_layout.addWidget(self.night_input)
        layout.addLayout(night_layout)

        buttons = QDialogButtonBox(QDialogButtonBox.Ok | QDialogButtonBox.Cancel)
        buttons.accepted.connect(self._accept)
        buttons.rejected.connect(self.reject)
        layout.addWidget(buttons)

    def _accept(self):
        self.config.day_time = self.day_input.text()
        self.config.night_time = self.night_input.text()
        self.config.save()
        self.accept()


class TrayIcon(QSystemTrayIcon):
    def __init__(self, config, theme_manager, parent=None):
        super().__init__(parent)
        self.config = config
        self.theme_manager = theme_manager
        self.theme_manager.on_theme_change = self._on_theme_change

        self._update_icon()
        self.setToolTip("Modo noche")

        self._setup_menu()
        self._setup_timer()
        self._update_menu_state()

        self.theme_manager.sync_with_time()

    def _update_icon(self):
        from PyQt5.QtGui import QIcon

        if self.theme_manager.is_night_mode:
            icon_path = "/usr/share/icons/breeze-dark/status/22/ime-halfwidth.svg"
        else:
            icon_path = "/usr/share/icons/breeze/status/22/ime-halfwidth.svg"

        if os.path.exists(icon_path):
            self.setIcon(QIcon(icon_path))
        else:
            self.setIcon(QIcon.fromTheme("ime-halfwidth"))

    def _on_theme_change(self, is_night):
        self._update_icon()
        self._update_menu_state()

    def _setup_menu(self):
        menu = QMenu()

        self.day_action = QAction("Cambiar a día", self)
        self.day_action.triggered.connect(self.theme_manager.switch_to_day)
        menu.addAction(self.day_action)

        self.night_action = QAction("Cambiar a noche", self)
        self.night_action.triggered.connect(self.theme_manager.switch_to_night)
        menu.addAction(self.night_action)

        menu.addSeparator()

        self.auto_action = QAction("Automático", self, checkable=True)
        self.auto_action.setChecked(self.config.auto_switch)
        self.auto_action.triggered.connect(self._toggle_auto)
        menu.addAction(self.auto_action)

        settings_action = QAction("Ajustes", self)
        settings_action.triggered.connect(self._show_settings)
        menu.addAction(settings_action)

        menu.addSeparator()

        quit_action = QAction("Salir", self)
        quit_action.triggered.connect(self._quit)
        menu.addAction(quit_action)

        self.setContextMenu(menu)
        self.activated.connect(self._on_activated)

    def _setup_timer(self):
        self.timer = QTimer(self)
        self.timer.timeout.connect(self._check_time)
        self.timer.start(60000)

    def _check_time(self):
        self.theme_manager.sync_with_time()

    def _on_activated(self, reason):
        if reason == QSystemTrayIcon.Trigger:
            self.theme_manager.toggle()

    def _toggle_auto(self, checked):
        self.config.auto_switch = checked
        self.config.save()
        if checked:
            self.theme_manager.sync_with_time()

    def _show_settings(self):
        dialog = SettingsDialog(self.config)
        dialog.exec_()
        if self.config.auto_switch:
            self.theme_manager.sync_with_time()

    def _update_menu_state(self):
        self.day_action.setEnabled(self.theme_manager.is_night_mode)
        self.night_action.setEnabled(not self.theme_manager.is_night_mode)

    def _quit(self):
        QApplication.quit()


def main():
    app = QApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    app.setApplicationName("Modo noche")

    if not QSystemTrayIcon.isSystemTrayAvailable():
        sys.exit(1)

    config = Config()
    theme_manager = ThemeManager(config)
    tray = TrayIcon(config, theme_manager)
    tray.show()

    sys.exit(app.exec_())


if __name__ == "__main__":
    main()
