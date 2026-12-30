//! Carpetas de datos de la aplicación.

use std::path::PathBuf;

/// Carpeta de datos por usuario (`%APPDATA%\Reinschrift` en Windows).
pub fn data_dir() -> PathBuf {
    let dir = reinschrift_ipc::data_dir_path();
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn config_file() -> PathBuf {
    data_dir().join("reinschrift.ini")
}

/// Lista de ficheros saltados en modo «disco con problemas».
pub fn skipped_log_file() -> PathBuf {
    data_dir().join("archivos-saltados.csv")
}

pub fn token_file() -> PathBuf {
    reinschrift_ipc::token_path()
}

pub fn staged_file() -> PathBuf {
    data_dir().join("staged.txt")
}
