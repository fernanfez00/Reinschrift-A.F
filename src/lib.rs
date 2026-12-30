//! Reinschrift A.F.: motor de copia.
//!
//! * [`common`]: tipos, escala de velocidad, formato de tamaños, renombrado por patrón.
//! * [`lists`]: listas base/directorios/ficheros y formato de lista de copia `.scl`.
//! * [`fsops`]: operaciones de sistema de ficheros (con parte específica de Windows).
//! * [`copier`]: motor de copia con reanudación, colisiones, errores y límite de velocidad.
//! * [`config`]: configuración (fichero INI).
//! * [`ram`]: búfer inteligente en RAM entre el lector y el escritor.
//! * [`usb`]: optimizaciones para copiar hacia memorias USB (bloques alineados, modos).

pub mod common;
pub mod config;
pub mod copier;
pub mod fsops;
pub mod lists;
mod prefetch;
pub mod ram;
pub mod space;
pub mod usb;

pub use common::{CollisionAction, CopyAction, CopyErrorAction, SizeUnit};
pub use copier::{Copier, CopyEvents};
