//! Búfer inteligente en RAM: cuánto puede adelantarse el lector al escritor según la memoria libre.
//!
//! El copiador ya lee en un hilo y escribe en otro. Con esta opción la cola entre los dos crece
//! hasta donde permita la RAM, así los parones del origen o del destino no frenan al otro lado.

use std::sync::atomic::{AtomicUsize, Ordering};

const MIB: usize = 1024 * 1024;
/// Máximo que suman todas las copias a la vez (menos en 32 bits, por el espacio de direcciones).
const MAX_TOTAL: usize = if cfg!(target_pointer_width = "32") {
    128 * MIB
} else {
    256 * MIB
};
/// Lo que se usa si no se puede saber cuánta memoria hay libre.
const UNKNOWN_TOTAL: usize = 64 * MIB;

/// Memoria ya apartada por las copias en curso.
static IN_USE: AtomicUsize = AtomicUsize::new(0);

/// Bloques apartados para un fichero; se devuelven al soltarlo.
pub struct Reservation {
    blocks: usize,
    bytes: usize,
}

impl Reservation {
    pub fn blocks(&self) -> usize {
        self.blocks
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        IN_USE.fetch_sub(self.bytes, Ordering::Relaxed);
    }
}

/// Aparta búfer para un fichero de `len` bytes copiado en bloques de `block`. `None` si no
/// compensa o no queda memoria: se copia entonces como siempre.
pub fn reserve(len: u64, block: usize) -> Option<Reservation> {
    let total = total_for(available());
    let used = IN_USE
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
            Some(used + plan(total, used, len, block) * block)
        })
        .ok()?;
    let blocks = plan(total, used, len, block);
    (blocks > 0).then(|| Reservation {
        blocks,
        bytes: blocks * block,
    })
}

/// Memoria apartada ahora mismo por todas las copias, en bytes.
pub fn reserved_bytes() -> usize {
    IN_USE.load(Ordering::Relaxed)
}

/// RAM física del equipo: `(libre, total)` en bytes.
#[cfg(windows)]
pub fn system_memory() -> Option<(u64, u64)> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    // SAFETY: estructura local, a cero y con su tamaño indicado.
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        (GlobalMemoryStatusEx(&mut m) != 0).then_some((m.ullAvailPhys, m.ullTotalPhys))
    }
}

/// RAM física del equipo: `(libre, total)` en bytes.
#[cfg(not(windows))]
pub fn system_memory() -> Option<(u64, u64)> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let field = |name: &str| -> Option<u64> {
        let line = info.lines().find(|l| l.starts_with(name))?;
        let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
        Some(kib * 1024)
    };
    Some((field("MemAvailable:")?, field("MemTotal:")?))
}

/// Un cuarto de la memoria libre, con tope.
fn total_for(free: Option<u64>) -> usize {
    match free {
        Some(free) => (free / 4).min(MAX_TOTAL as u64) as usize,
        None => UNKNOWN_TOTAL,
    }
}

/// Cuántos bloques tocan: lo que queda libre, sin pasar del tamaño del fichero.
fn plan(total: usize, used: usize, len: u64, block: usize) -> usize {
    if block == 0 || len <= block as u64 {
        return 0;
    }
    let fits = total.saturating_sub(used) / block;
    let needed = len.div_ceil(block as u64);
    let blocks = needed.min(fits as u64) as usize;
    if blocks < 2 {
        0
    } else {
        blocks
    }
}

#[cfg(windows)]
fn available() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    // SAFETY: estructura local, a cero y con su tamaño indicado.
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        (GlobalMemoryStatusEx(&mut m) != 0).then(|| m.ullAvailPhys.min(m.ullAvailVirtual))
    }
}

#[cfg(not(windows))]
fn available() -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = info.lines().find(|l| l.starts_with("MemAvailable:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_follows_free_memory_and_file_size() {
        assert_eq!(total_for(Some(400 * MIB as u64)), 100 * MIB);
        assert_eq!(total_for(Some(u64::MAX)), MAX_TOTAL);
        assert_eq!(total_for(None), UNKNOWN_TOTAL);
        let block = 4 * MIB;
        assert_eq!(plan(100 * MIB, 0, 1 << 30, block), 25);
        assert_eq!(plan(100 * MIB, 0, 10 * MIB as u64, block), 3);
        assert_eq!(plan(100 * MIB, 96 * MIB, 1 << 30, block), 0);
        assert_eq!(plan(100 * MIB, 0, block as u64, block), 0);
    }
}
