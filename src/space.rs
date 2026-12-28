//! Comprobación rápida de espacio para lo que se acaba de añadir a la cola.
//!
//! Recorre los orígenes con varios hilos y se detiene **en cuanto** se sabe que no caben, sin
//! esperar a tener la lista completa. Es solo un aviso temprano: la cola la sigue gestionando
//! [`crate::copier::Copier`].

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;

use crate::copier::is_protected_root_dir;
use crate::fsops;

const THREADS: usize = 8;

/// `(origen, destino que tendrá, ¿ya existe algo ahí?)`
type Entry = (PathBuf, PathBuf, bool);

struct Walk {
    /// Carpetas por recorrer y número de hilos recorriendo una.
    state: Mutex<(Vec<Entry>, usize)>,
    cv: Condvar,
    need: AtomicI64,
    stop: AtomicBool,
    limit: i64,
}

impl Walk {
    fn add(&self, len: u64, (_, dest, overwrites): &Entry) {
        // lo que se va a sobrescribir ya tiene su sitio
        let old = if *overwrites {
            fs::metadata(dest).map_or(0, |m| m.len())
        } else {
            0
        };
        let n = len.saturating_sub(old).min(i64::MAX as u64) as i64;
        let before = self.need.fetch_add(n, Ordering::Relaxed);
        if before.saturating_add(n) > self.limit {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    fn scan(&self, (src, dest, overwrites): Entry) {
        let Ok(rd) = fs::read_dir(&src) else { return };
        for e in rd.filter_map(Result::ok) {
            if self.stop.load(Ordering::Relaxed) {
                return;
            }
            if is_protected_root_dir(&src, &e.file_name().to_string_lossy()) {
                continue;
            }
            let Ok(ft) = e.file_type() else { continue };
            let child = dest.join(e.file_name());
            if ft.is_dir() {
                let over = overwrites && child.is_dir();
                self.state
                    .lock()
                    .unwrap_or_else(|x| x.into_inner())
                    .0
                    .push((e.path(), child, over));
                self.cv.notify_one();
            } else if !(ft.is_symlink() && e.path().is_dir()) {
                // en Windows el tamaño viene con el listado: no cuesta otra consulta
                if let Ok(m) = e.metadata() {
                    self.add(m.len(), &(e.path(), child, overwrites));
                }
            }
        }
    }

    fn work(&self) {
        let mut g = self.state.lock().unwrap_or_else(|x| x.into_inner());
        loop {
            if self.stop.load(Ordering::Relaxed) {
                break;
            }
            if let Some(dir) = g.0.pop() {
                g.1 += 1;
                drop(g);
                self.scan(dir);
                g = self.state.lock().unwrap_or_else(|x| x.into_inner());
                g.1 -= 1;
                self.cv.notify_all();
            } else if g.1 == 0 {
                break;
            } else {
                g = self.cv.wait(g).unwrap_or_else(|x| x.into_inner());
            }
        }
        drop(g);
        self.cv.notify_all();
    }
}

/// Bytes que ocuparán las tandas `(orígenes, carpeta de destino)`. Si superan `limit` deja de
/// contar y devuelve lo sumado hasta ese momento (mayor que `limit`).
pub fn bytes_needed(batches: &[(Vec<PathBuf>, PathBuf)], limit: i64) -> i64 {
    let walk = Walk {
        state: Mutex::new((Vec::new(), 0)),
        cv: Condvar::new(),
        need: AtomicI64::new(0),
        stop: AtomicBool::new(false),
        limit,
    };
    for (sources, dest) in batches {
        for src in sources {
            let Ok(m) = fs::metadata(src) else { continue };
            // sobre sí mismo se renombra: no sobrescribe nada
            let to = dest.join(src.file_name().unwrap_or_default());
            let over = to != *src && to.exists();
            let entry = (src.clone(), to, over);
            if m.is_dir() {
                walk.state
                    .lock()
                    .unwrap_or_else(|x| x.into_inner())
                    .0
                    .push(entry);
            } else {
                walk.add(m.len(), &entry);
            }
        }
    }
    let pending = !walk
        .state
        .lock()
        .unwrap_or_else(|x| x.into_inner())
        .0
        .is_empty();
    // con archivos sueltos no hace falta arrancar hilos
    if pending {
        thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(|| walk.work());
            }
        });
    }
    walk.need.load(Ordering::Relaxed)
}

/// Bytes que faltan en la unidad de destino, o `None` si cabe (o no se puede consultar).
/// `pending`: lo que la copia en marcha aún tiene que escribir en esa unidad.
pub fn shortage(batches: &[(Vec<PathBuf>, PathBuf)], pending: i64) -> Option<i64> {
    let (free, _) = fsops::disk_free_space(&batches.first()?.1)?;
    let room = free.saturating_sub(pending);
    let need = bytes_needed(batches, room.max(0));
    (need > 0 && need > room).then(|| need.saturating_sub(room))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_trees_discounts_overwrites_and_stops_early() {
        let d = std::env::temp_dir().join(format!("reinschrift_space_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("src/a/b")).unwrap();
        fs::create_dir_all(d.join("dst/src/a")).unwrap();
        fs::write(d.join("src/a/x"), [0u8; 100]).unwrap();
        fs::write(d.join("src/a/b/y"), [0u8; 50]).unwrap();
        fs::write(d.join("src/z"), [0u8; 10]).unwrap();
        let batch = [(vec![d.join("src")], d.join("dst"))];
        assert_eq!(bytes_needed(&batch, i64::MAX), 160);
        fs::write(d.join("dst/src/a/x"), [0u8; 100]).unwrap();
        assert_eq!(bytes_needed(&batch, i64::MAX), 60);
        assert!(bytes_needed(&batch, 5) > 5);
        assert_eq!(shortage(&batch, 0), None);
        assert!(shortage(&batch, i64::MAX / 2).is_some());
        let _ = fs::remove_dir_all(d);
    }
}
