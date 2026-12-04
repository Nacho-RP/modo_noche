use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;
use std::{env, fs};

use ksni::menu::{CheckmarkItem, MenuItem, StandardItem};
use ksni::{Handle, Tray, TrayService};
use serde_json::{json, Value};

const DAY_THEME: &str = "Claro";
const NIGHT_THEME: &str = "Oscuro";
const TICK: Duration = Duration::from_secs(60);

// ───────────────────────── Rutas ─────────────────────────

fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

fn config_dir() -> PathBuf {
    home().join(".config/modo_noche")
}

fn config_file() -> PathBuf {
    config_dir().join("config.json")
}

/// Antes vivía junto al script; ahora junto a la configuración.
fn mode_file() -> PathBuf {
    config_dir().join("modo_actual")
}

fn wallpapers_dir(night: bool) -> PathBuf {
    home().join(".local/share/wallpapers").join(if night { "Oscuro" } else { "Claro" })
}

// ───────────────────────── Configuración ─────────────────────────

struct Config {
    day_time: String,
    night_time: String,
    auto_switch: bool,
}

impl Config {
    fn load() -> Self {
        let mut c = Config {
            day_time: "09:00".into(),
            night_time: "18:00".into(),
            auto_switch: true,
        };
        if let Ok(text) = fs::read_to_string(config_file()) {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                if let Some(s) = v.get("day_time").and_then(Value::as_str) {
                    c.day_time = s.into();
                }
                if let Some(s) = v.get("night_time").and_then(Value::as_str) {
                    c.night_time = s.into();
                }
                if let Some(b) = v.get("auto_switch").and_then(Value::as_bool) {
                    c.auto_switch = b;
                }
            }
        }
        c
    }

    fn save(&self) {
        let _ = fs::create_dir_all(config_dir());
        let v = json!({
            "day_time": self.day_time,
            "night_time": self.night_time,
            "auto_switch": self.auto_switch,
        });
        if let Ok(text) = serde_json::to_string_pretty(&v) {
            let _ = fs::write(config_file(), text);
        }
    }
}

/// "HH:MM" -> minutos desde medianoche.
fn parse_time(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    (h < 24 && m < 60).then_some(h * 60 + m)
}

fn now_minutes() -> u32 {
    unsafe {
        // localtime_r relee la zona horaria en cada llamada,
        // por si cambia con el programa abierto.
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        (tm.tm_hour * 60 + tm.tm_min) as u32
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Period {
    Day,
    Night,
}

fn current_period(cfg: &Config) -> Period {
    // Si la hora guardada no es válida se usa 09:00, igual que el script original.
    let day = parse_time(&cfg.day_time).unwrap_or(9 * 60);
    let night = parse_time(&cfg.night_time).unwrap_or(9 * 60);
    let now = now_minutes();
    let is_day = if day < night {
        day <= now && now < night
    } else if day > night {
        // El día cruza la medianoche (p. ej. día 22:00, noche 06:00)
        now >= day || now < night
    } else {
        false
    };
    if is_day {
        Period::Day
    } else {
        Period::Night
    }
}

// ───────────────────────── Tema ─────────────────────────

fn read_mode() -> bool {
    fs::read_to_string(mode_file()).map(|s| s.trim() == "true").unwrap_or(false)
}

fn write_mode(night: bool) {
    let _ = fs::create_dir_all(config_dir());
    let _ = fs::write(mode_file(), if night { "true" } else { "false" });
}

fn random_wallpaper(dir: &Path) -> Option<PathBuf> {
    let files: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("jpg"))
        })
        .collect();
    if files.is_empty() {
        return None;
    }
    // RandomState se siembra desde el SO: aleatoriedad sin depender de `rand`.
    let r = RandomState::new().build_hasher().finish() as usize;
    let idx = r % files.len().max(1);
    files.into_iter().nth(idx)
}

// ───────────────────────── Diálogo de ajustes (kdialog) ─────────────────────────

/// ¿Hay un binario `kdialog` accesible en el PATH?
fn kdialog_on_path() -> bool {
    env::var("PATH")
        .map(|paths| {
            paths
                .split(':')
                .map(|dir| Path::new(dir).join("kdialog"))
                .any(|p| p.is_file())
        })
        .unwrap_or(false)
}

fn kdialog_error(msg: &str) {
    let _ = Command::new("kdialog").args(["--title", "Ajustes", "--error", msg]).status();
}

/// Devuelve None si el usuario cancela. Repite la pregunta si el formato no es válido.
fn ask_time(label: &str, initial: &str) -> Option<String> {
    let mut initial = initial.to_string();
    loop {
        let out = match Command::new("kdialog")
            .args(["--title", "Ajustes", "--inputbox", label, &initial])
            .output()
        {
            Ok(o) => o,
            Err(e) => {
                eprintln!("modo_noche: no se pudo ejecutar kdialog: {e}");
                return None;
            }
        };
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        match parse_time(&text) {
            Some(m) => return Some(format!("{:02}:{:02}", m / 60, m % 60)),
            None => {
                kdialog_error("Formato no válido. Usa HH:MM (por ejemplo 18:30).");
                initial = text;
            }
        }
    }
}

// ───────────────────────── Bandeja ─────────────────────────

enum Msg {
    Toggle,
    Day,
    Night,
    Auto(bool),
    Settings,
}

struct ModoTray {
    night: bool,
    auto: bool,
    tx: Sender<Msg>,
}

impl ModoTray {
    fn item(label: &str, enabled: bool, msg: fn() -> Msg) -> MenuItem<Self> {
        StandardItem {
            label: label.into(),
            enabled,
            activate: Box::new(move |t: &mut Self| {
                let _ = t.tx.send(msg());
            }),
            ..Default::default()
        }
        .into()
    }
}

impl Tray for ModoTray {
    fn id(&self) -> String {
        "modo_noche".into()
    }

    fn title(&self) -> String {
        "Modo noche".into()
    }

    // Plasma resuelve el icono con el tema activo (Breeze claro/oscuro según el modo).
    fn icon_name(&self) -> String {
        "ime-halfwidth".into()
    }

    // Clic izquierdo
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(Msg::Toggle);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        // ksni pide el menú al abrirlo, así la disponibilidad se
        // reevalúa en vivo (p. ej. tras instalar kdialog).
        let kdialog = kdialog_on_path();
        vec![
            Self::item("Cambiar a día", self.night, || Msg::Day),
            Self::item("Cambiar a noche", !self.night, || Msg::Night),
            MenuItem::Separator,
            CheckmarkItem {
                label: "Automático".into(),
                checked: self.auto,
                activate: Box::new(|t: &mut Self| {
                    let _ = t.tx.send(Msg::Auto(!t.auto));
                }),
                ..Default::default()
            }
            .into(),
            Self::item(
                if kdialog { "Ajustes" } else { "Ajustes (falta kdialog)" },
                kdialog,
                || Msg::Settings,
            ),
            MenuItem::Separator,
            StandardItem {
                label: "Salir".into(),
                activate: Box::new(|_| process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

// ───────────────────────── Lógica principal ─────────────────────────

struct App {
    cfg: Config,
    night: bool,
    period: Option<Period>,
    handle: Handle<ModoTray>,
}

impl App {
    fn push_state(&self) {
        let (night, auto) = (self.night, self.cfg.auto_switch);
        self.handle.update(move |t: &mut ModoTray| {
            t.night = night;
            t.auto = auto;
        });
    }

    fn apply_theme(&mut self, night: bool) {
        let theme = if night { NIGHT_THEME } else { DAY_THEME };
        let _ = Command::new("lookandfeeltool").args(["-a", theme]).status();
        if let Some(wp) = random_wallpaper(&wallpapers_dir(night)) {
            let _ = Command::new("plasma-apply-wallpaperimage").arg(wp).status();
        }
        self.night = night;
        write_mode(night);
        self.push_state();
    }

    fn sync_with_time(&mut self) {
        if !self.cfg.auto_switch {
            return;
        }
        let new_period = current_period(&self.cfg);
        if self.period != Some(new_period) {
            self.period = Some(new_period);
            self.apply_theme(new_period == Period::Night);
        }
    }

    fn settings(&mut self) {
        let result = ask_time("Inicio del día (HH:MM):", &self.cfg.day_time).and_then(|d| {
            ask_time("Inicio de la noche (HH:MM):", &self.cfg.night_time).map(|n| (d, n))
        });
        if let Some((d, n)) = result {
            self.cfg.day_time = d;
            self.cfg.night_time = n;
            self.cfg.save();
        }
        self.sync_with_time();
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let cfg = Config::load();
    let night = read_mode();

    let service = TrayService::new(ModoTray { night, auto: cfg.auto_switch, tx });
    let handle = service.handle();
    service.spawn();

    let mut app = App { cfg, night, period: None, handle };
    app.sync_with_time();

    // El hilo principal duerme en recv_timeout: despierta solo con un clic
    // en la bandeja o una vez por minuto para comprobar la hora.
    loop {
        match rx.recv_timeout(TICK) {
            Ok(Msg::Toggle) => app.apply_theme(!app.night),
            Ok(Msg::Day) => {
                if app.night {
                    app.apply_theme(false);
                }
            }
            Ok(Msg::Night) => {
                if !app.night {
                    app.apply_theme(true);
                }
            }
            Ok(Msg::Auto(on)) => {
                app.cfg.auto_switch = on;
                app.cfg.save();
                app.push_state();
                if on {
                    app.sync_with_time();
                }
            }
            Ok(Msg::Settings) => app.settings(),
            Err(RecvTimeoutError::Timeout) => app.sync_with_time(),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}
