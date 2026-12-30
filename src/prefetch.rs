//! Archivos pequeños por tandas: un hilo carga en RAM los siguientes de la cola mientras el
//! copiador escribe los anteriores, sin crear un hilo lector por cada uno.

use std::collections::VecDeque;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, SystemTime};

use crate::fsops;
use crate::ram::Reservation;
use crate::usb::Block;

/// Tamaño máximo de una tanda.
pub(crate) const BATCH_BYTES: usize = 16 * 1024 * 1024;
/// Ficheros máximos de una tanda.
pub(crate) const BATCH_FILES: usize = 256;
/// Pasos de 100 ms que se espera a un fichero antes de leerlo por la vía normal.
const WAIT_STEPS: u32 = 20;

/// Un fichero ya cargado: su fecha de modificación y su contenido.
pub(crate) type Loaded = (Option<SystemTime>, Block);

/// Una tanda en curso.
pub(crate) struct Prefetch {
    rx: Receiver<Option<Loaded>>,
    /// Lo que falta por recoger, en el orden en que se lee.
    pending: VecDeque<PathBuf>,
    /// Memoria apartada mientras dure la tanda.
    _reserved: Option<Reservation>,
}

impl Prefetch {
    /// Empieza a leer `files` (ruta y tamaño esperado) en segundo plano.
    pub(crate) fn start(files: Vec<(PathBuf, usize)>, reserved: Option<Reservation>) -> Prefetch {
        let pending = files.iter().map(|(path, _)| path.clone()).collect();
        let (tx, rx) = channel();
        thread::spawn(move || {
            for (path, size) in files {
                // si falla, la vía normal lo reintenta e informa del error
                if tx.send(load(&path, size).ok()).is_err() {
                    break; // la tanda se descartó
                }
            }
        });
        Prefetch {
            rx,
            pending,
            _reserved: reserved,
        }
    }

    pub(crate) fn contains(&self, path: &Path) -> bool {
        self.pending.iter().any(|p| p == path)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// Recoge `path`, descartando los anteriores (omitidos en la cola). `None`: hay que leerlo
    /// por la vía normal.
    pub(crate) fn take(&mut self, path: &Path, cancel: &AtomicBool) -> Option<Loaded> {
        while let Some(next) = self.pending.pop_front() {
            let loaded = self.receive(cancel)?;
            if next == path {
                return loaded;
            }
        }
        None
    }

    /// El siguiente de la tanda. `None` (se abandona la tanda) si tarda demasiado o se cancela.
    fn receive(&mut self, cancel: &AtomicBool) -> Option<Option<Loaded>> {
        for _ in 0..WAIT_STEPS {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            match self.rx.recv_timeout(Duration::from_millis(100)) {
                Ok(loaded) => return Some(loaded),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        self.pending.clear();
        None
    }
}

fn load(path: &Path, size: usize) -> io::Result<Loaded> {
    let mut file = fsops::open_source(path, true)?;
    let meta = file.metadata()?;
    if meta.len() != size as u64 {
        return Err(io::Error::other("el fichero cambió de tamaño"));
    }
    let mut block = Block::new(size);
    file.read_exact(&mut block.spare_mut()[..size])?;
    block.set_len(size);
    Ok((meta.modified().ok(), block))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_gives_files_in_order_and_allows_skips() {
        let dir = std::env::temp_dir().join(format!("reinschrift_prefetch_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let files: Vec<(PathBuf, usize)> = ["a", "bb", "ccc"]
            .iter()
            .map(|name| {
                let path = dir.join(name);
                std::fs::write(&path, name).unwrap();
                (path, name.len())
            })
            .collect();
        let cancel = AtomicBool::new(false);
        let mut batch = Prefetch::start(files.clone(), None);
        let (_, first) = batch.take(&files[0].0, &cancel).unwrap();
        assert_eq!(&first[..], b"a");
        let (_, third) = batch.take(&files[2].0, &cancel).unwrap();
        assert_eq!(&third[..], b"ccc");
        assert!(batch.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
