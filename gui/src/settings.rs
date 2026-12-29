//! Ajustes de la interfaz. Se guardan en el mismo `reinschrift.ini` que usa el motor:
//! las claves propias de la GUI llevan el prefijo `Gui.` y se conservan en `Config::extra`.

use std::path::Path;

use reinschrift::config::Config;

use crate::i18n::Lang;
use crate::paths;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePref {
    Dark,
    Light,
    System,
    /// Tema "Compacto": paleta y medidas de la interfaz compacta.
    Compact,
    /// Tema "KupferUI": carbón satinado y cobre.
    Kupfer,
    /// Tema "Cosmos": nebulosa índigo con acentos dorado estelar y cian.
    Nebula,
    /// Tema "Cyberpunk Neón".
    Neon,
    /// Tema "Forja Volcánica".
    Forge,
    /// Tema "Quantum Matrix Esmeralda".
    Matrix,
    /// Tema "Obsidiana Imperial y Oro".
    Imperial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndAction {
    Keep,
    RemoveIfOk,
    Remove,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub cfg: Config,
    /// `None` = automático.
    pub lang_pref: Option<Lang>,
    pub theme: ThemePref,
    /// Usar la barra de título del sistema en vez de la propia del diseño.
    pub native_frame: bool,
    pub keep_in_tray: bool,
    pub max_parallel: usize,
    pub end_action: EndAction,
    /// Interceptar las copias del Explorador (la extensión de shell lo consulta).
    pub intercept: bool,
    /// Panel para enviar archivos a móviles (MTP).
    pub phone: bool,
    /// Widget flotante con el progreso.
    pub widget: bool,
    /// Vista: 0 clásica, 1 compacta, 2 cuadrícula Multi-USB.
    pub variant: u8,
    /// Guardar las copias sin terminar en Documentos\REVISAR PENDIENTES.
    pub save_pending: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            cfg: Config::default(),
            lang_pref: None,
            theme: ThemePref::Compact,
            native_frame: false,
            keep_in_tray: true,
            max_parallel: 1,
            end_action: EndAction::RemoveIfOk,
            intercept: false,
            phone: false,
            widget: false,
            variant: 0,
            save_pending: false,
        }
    }
}

fn flag(cfg: &Config, key: &str, def: bool) -> bool {
    match cfg.extra.get(key).map(|s| s.trim().to_ascii_lowercase()) {
        Some(v) if v == "1" || v == "true" => true,
        Some(v) if v == "0" || v == "false" => false,
        _ => def,
    }
}

impl Settings {
    pub fn from_config(cfg: Config) -> Settings {
        let d = Settings::default();
        let lang_pref = cfg
            .extra
            .get("Gui.Language")
            .and_then(|s| Lang::from_code(s));
        let theme = match cfg.extra.get("Gui.Theme").map(String::as_str) {
            Some("light") => ThemePref::Light,
            Some("system") => ThemePref::System,
            Some("compact") => ThemePref::Compact,
            Some("dark") => ThemePref::Dark,
            Some("kupfer") => ThemePref::Kupfer,
            Some("cosmos") => ThemePref::Nebula,
            Some("neon") => ThemePref::Neon,
            Some("forge") => ThemePref::Forge,
            Some("matrix") => ThemePref::Matrix,
            Some("imperial") => ThemePref::Imperial,
            _ => d.theme,
        };
        let end_action = match cfg.extra.get("Gui.EndAction").map(String::as_str) {
            Some("keep") => EndAction::Keep,
            Some("remove") => EndAction::Remove,
            Some("remove-ok") => EndAction::RemoveIfOk,
            _ => d.end_action,
        };
        let max_parallel = cfg
            .extra
            .get("Gui.MaxParallel")
            .and_then(|s| s.parse::<usize>().ok())
            .map(|n| n.clamp(1, 100))
            .unwrap_or(d.max_parallel);
        Settings {
            keep_in_tray: flag(&cfg, "Gui.KeepInTray", d.keep_in_tray),
            intercept: flag(&cfg, "Gui.Intercept", d.intercept),
            phone: flag(&cfg, "Gui.Phone", d.phone),
            widget: flag(&cfg, "Gui.Widget", d.widget),
            variant: if flag(&cfg, "Gui.ViewCompact", false) {
                1
            } else if flag(&cfg, "Gui.ViewGrid", false) {
                2
            } else {
                0
            },
            save_pending: flag(&cfg, "Gui.SavePending", d.save_pending),
            lang_pref,
            theme,
            native_frame: flag(&cfg, "Gui.NativeFrame", d.native_frame),
            max_parallel,
            end_action,
            cfg,
        }
    }

    pub fn load() -> Settings {
        Self::load_from(&paths::config_file())
    }

    pub fn load_from(path: &Path) -> Settings {
        Settings::from_config(Config::load(path).unwrap_or_default())
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        self.save_to(&paths::config_file())
    }

    pub fn save_to(&mut self, path: &Path) -> std::io::Result<()> {
        let x = &mut self.cfg.extra;
        match self.lang_pref {
            Some(l) => x.insert("Gui.Language".into(), l.code().into()),
            None => x.remove("Gui.Language"),
        };
        x.insert(
            "Gui.NativeFrame".into(),
            (self.native_frame as u8).to_string(),
        );
        x.insert(
            "Gui.Theme".into(),
            match self.theme {
                ThemePref::Dark => "dark",
                ThemePref::Light => "light",
                ThemePref::System => "system",
                ThemePref::Compact => "compact",
                ThemePref::Kupfer => "kupfer",
                ThemePref::Nebula => "cosmos",
                ThemePref::Neon => "neon",
                ThemePref::Forge => "forge",
                ThemePref::Matrix => "matrix",
                ThemePref::Imperial => "imperial",
            }
            .into(),
        );
        x.insert(
            "Gui.KeepInTray".into(),
            (self.keep_in_tray as u8).to_string(),
        );
        x.insert("Gui.MaxParallel".into(), self.max_parallel.to_string());
        x.insert("Gui.Intercept".into(), (self.intercept as u8).to_string());
        x.insert("Gui.Phone".into(), (self.phone as u8).to_string());
        x.insert("Gui.Widget".into(), (self.widget as u8).to_string());
        for (key, id) in [("Gui.ViewCompact", 1), ("Gui.ViewGrid", 2)] {
            x.insert(key.into(), ((self.variant == id) as u8).to_string());
        }
        x.insert(
            "Gui.SavePending".into(),
            (self.save_pending as u8).to_string(),
        );
        x.insert(
            "Gui.EndAction".into(),
            match self.end_action {
                EndAction::Keep => "keep",
                EndAction::RemoveIfOk => "remove-ok",
                EndAction::Remove => "remove",
            }
            .into(),
        );
        self.cfg.save(path)
    }

    pub fn lang(&self) -> Lang {
        self.lang_pref.unwrap_or_else(Lang::detect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_keeps_core_and_gui_keys() {
        let dir =
            std::env::temp_dir().join(format!("reinschrift_gui_settings_{}", std::process::id()));
        let path = dir.join("a.ini");
        let mut s = Settings::default();
        s.cfg.copy_buffer_size = 262_144;
        s.lang_pref = Some(Lang::En);
        s.theme = ThemePref::Light;
        s.max_parallel = 3;
        s.end_action = EndAction::Keep;
        s.keep_in_tray = false;
        s.intercept = true;
        s.save_to(&path).unwrap();

        let back = Settings::load_from(&path);
        assert_eq!(back.cfg.copy_buffer_size, 262_144);
        assert_eq!(back.lang_pref, Some(Lang::En));
        assert_eq!(back.theme, ThemePref::Light);
        s.theme = ThemePref::Compact;
        s.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path).theme, ThemePref::Compact);
        s.theme = ThemePref::Kupfer;
        s.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path).theme, ThemePref::Kupfer);
        s.theme = ThemePref::Nebula;
        s.save_to(&path).unwrap();
        assert_eq!(Settings::load_from(&path).theme, ThemePref::Nebula);
        for pref in [
            ThemePref::Neon,
            ThemePref::Forge,
            ThemePref::Matrix,
            ThemePref::Imperial,
        ] {
            s.theme = pref;
            s.save_to(&path).unwrap();
            assert_eq!(Settings::load_from(&path).theme, pref);
        }
        assert_eq!(back.max_parallel, 3);
        assert_eq!(back.end_action, EndAction::Keep);
        assert!(!back.keep_in_tray);
        assert!(back.intercept);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_file_gives_defaults() {
        let s = Settings::load_from(Path::new("/definitely/not/here.ini"));
        assert_eq!(s.max_parallel, 1);
        assert!(s.keep_in_tray);
    }
}
