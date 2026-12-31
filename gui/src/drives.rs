//! Espacio y tipo de las unidades de destino para las tarjetas Multi-USB. Se consultan en un hilo
//! aparte porque una unidad lenta puede tardar en responder.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reinschrift::fsops;

#[derive(Clone, Copy)]
pub struct DriveInfo {
    pub free: i64,
    pub total: i64,
    pub usb: bool,
}

/// Unidad USB conectada: raíz, nombre y espacio.
pub type Unit = (PathBuf, String, DriveInfo);

#[derive(Default)]
pub struct Drives {
    units: Arc<Mutex<Vec<Unit>>>,
    cache: Arc<Mutex<HashMap<PathBuf, DriveInfo>>>,
    busy: Arc<AtomicBool>,
    last: Option<Instant>,
}

impl Drives {
    pub fn get(&self, dest: &PathBuf) -> Option<DriveInfo> {
        let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        cache.get(dest).copied()
    }

    /// Memorias y discos USB conectados, tengan o no una copia.
    pub fn units(&self) -> Vec<Unit> {
        let units = self.units.lock().unwrap_or_else(|e| e.into_inner());
        units.clone()
    }

    /// Vuelve a consultar `dests` cada dos segundos, sin solapar consultas.
    pub fn refresh(&mut self, dests: Vec<PathBuf>) {
        let recent = self
            .last
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2));
        if recent || self.busy.swap(true, Ordering::Relaxed) {
            return;
        }
        self.last = Some(Instant::now());
        let (cache, busy) = (self.cache.clone(), self.busy.clone());
        let units = self.units.clone();
        std::thread::spawn(move || {
            for dest in dests {
                // la carpeta puede no existir todavía: se pregunta por la que la contiene
                let space = dest.ancestors().find_map(fsops::disk_free_space);
                if let Some((free, total)) = space {
                    let usb = fsops::is_usb_volume(&dest);
                    let info = DriveInfo { free, total, usb };
                    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
                    cache.insert(dest, info);
                }
            }
            let found: Vec<Unit> = ('D'..='Z')
                .filter_map(|letter| usb_unit(PathBuf::from(format!("{letter}:\\"))))
                .collect();
            *units.lock().unwrap_or_else(|e| e.into_inner()) = found;
            busy.store(false, Ordering::Relaxed);
        });
    }
}

fn usb_unit(root: PathBuf) -> Option<Unit> {
    if !fsops::is_usb_volume(&root) {
        return None;
    }
    let (free, total) = fsops::disk_free_space(&root)?;
    let name = fsops::drive_display_name(&root);
    let info = DriveInfo {
        free,
        total,
        usb: true,
    };
    Some((root, name, info))
}
