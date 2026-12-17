//! «REVISAR PENDIENTES»: listas de las copias sin terminar, en Documentos.
//! Nombre: «USB - fecha - letra» (`.scl` para volver a cargarla y `.txt` para leerla).

use std::fs;
use std::path::{Path, PathBuf};

use crate::job::JobSpec;

pub fn folder() -> PathBuf {
    documents().join("REVISAR PENDIENTES")
}

#[cfg(windows)]
fn documents() -> PathBuf {
    use winreg::enums::HKEY_CURRENT_USER;
    let key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders";
    winreg::RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(key)
        .and_then(|k| k.get_value::<String, _>("Personal"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Documents")
        })
}

#[cfg(not(windows))]
fn documents() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Documents")
}

#[cfg(windows)]
fn today() -> String {
    // SAFETY: `GetLocalTime` solo rellena la estructura que se le pasa.
    let t = unsafe {
        let mut t = std::mem::zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
        t
    };
    format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)
}

#[cfg(not(windows))]
fn today() -> String {
    crate::app::fmt_datetime_utc(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64),
    )
    .chars()
    .take(10)
    .collect()
}

/// Letra de unidad de una ruta («G»), si la tiene.
pub fn drive_letter(dest: &Path) -> Option<char> {
    let s = dest.to_string_lossy();
    let mut c = s.chars();
    let letter = c.next()?;
    (c.next() == Some(':')).then(|| letter.to_ascii_uppercase())
}

/// Ruta `.scl` para una copia; no pisa la de otra copia anterior.
pub fn new_path(dir: &Path, drive_label: &str, dest: &Path) -> PathBuf {
    let name = drive_label.split(" (").next().unwrap_or_default();
    let name: String = name
        .chars()
        .filter(|c| !r#"\/:*?"<>|"#.contains(*c))
        .collect();
    let name = if name.len() < 2 { "USB" } else { name.trim() };
    let letter = drive_letter(dest).map_or_else(|| "red".to_string(), String::from);
    let base = format!("{name} - {} - {letter}", today());
    let mut path = dir.join(format!("{base}.scl"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{base} ({n}).scl"));
        n += 1;
    }
    path
}

/// Versión legible que acompaña a la `.scl`.
pub fn write_text(scl: &Path, spec: &JobSpec, lines: &[String]) {
    let mut out = format!("Destino: {}\r\n", spec.dest.display());
    for s in &spec.sources {
        out.push_str(&format!("Origen: {}\r\n", s.display()));
    }
    out.push_str("\r\n");
    for l in lines {
        out.push_str(l);
        out.push_str("\r\n");
    }
    let _ = fs::write(scl.with_extension("txt"), out);
}

pub fn remove(scl: &Path) {
    for ext in ["scl", "tmp", "txt"] {
        let _ = fs::remove_file(scl.with_extension(ext));
    }
}
