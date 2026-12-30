//! Motor de copia.
//!
//! Diseño:
//!
//! * Los eventos (`OnFileCollision`, `OnCopyError`...) son un `trait`
//!   ([`CopyEvents`]).
//! * Los ficheros y directorios se enlazan por índices en listas
//!   (ver [`crate::lists`]).
//! * Un hilo lector y el hilo
//!   escritor se comunican por un canal acotado a [`MAX_WAITING_IO`] bloques,
//!   lo que da el mismo efecto (lectura y escritura solapadas) de forma portable
//!   y segura.

use std::collections::{HashMap, VecDeque};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use crate::common::*;
use crate::fsops;
use crate::lists::*;
use crate::prefetch::{Loaded, Prefetch, BATCH_BYTES, BATCH_FILES};
use crate::ram;
use crate::usb::{
    block_size_for, round_up, Block, UsbMode, DEFAULT_BLOCK_KB, DEFAULT_QUEUE_DEPTH, IO_ALIGN,
};

/// Nombres de las acciones que se muestran en el registro de errores
/// (registro de errores).
#[derive(Clone, Debug)]
pub struct ActionNames {
    pub rename: String,
    pub delete: String,
    pub list: String,
    pub copy: String,
    pub update_time: String,
    pub update_attributes: String,
    pub update_security: String,
}

impl Default for ActionNames {
    fn default() -> Self {
        ActionNames {
            rename: "Renaming".into(),
            delete: "Deleting".into(),
            list: "Listing".into(),
            copy: "Copying".into(),
            update_time: "Updating time".into(),
            update_attributes: "Updating attributes".into(),
            update_security: "Updating security".into(),
        }
    }
}

/// Datos de una colisión de nombres.
#[derive(Clone, Debug)]
pub struct CollisionInfo {
    pub src: PathBuf,
    pub dest: PathBuf,
    pub src_size: i64,
    pub dest_size: i64,
    pub src_age: Option<i64>,
    pub dest_age: Option<i64>,
}

/// Decisión ante una colisión. `new_name` solo se usa con `RenameNew`/`RenameOld`;
/// si es `None` se calcula con el patrón de renombrado configurado.
#[derive(Clone, Debug)]
pub struct CollisionDecision {
    pub action: CollisionAction,
    pub new_name: Option<String>,
}

impl CollisionDecision {
    pub fn new(action: CollisionAction) -> Self {
        CollisionDecision {
            action,
            new_name: None,
        }
    }
}

/// Datos de un error de copia.
#[derive(Clone, Debug)]
pub struct CopyErrorInfo {
    pub src: PathBuf,
    pub dest: PathBuf,
    pub text: String,
    pub try_count: i32,
}

/// Estado de avance, entregado tras cada bloque escrito.
#[derive(Clone, Debug)]
pub struct Progress<'a> {
    pub src: &'a Path,
    pub dest: &'a Path,
    pub file_size: i64,
    /// Bytes copiados del fichero actual en esta pasada.
    pub file_copied: i64,
    /// Bytes del fichero actual que se saltaron (reanudación).
    pub file_skipped: i64,
    /// El destino ya tiene reservado el tamaño completo del fichero.
    pub file_reserved: bool,
    pub total_copied: i64,
    pub total_skipped: i64,
    pub total_size: i64,
    pub files_done: u32,
    pub files_total: u32,
}

/// Elemento pendiente tal como se muestra en una lista de copia.
#[derive(Clone, Debug)]
pub struct PendingItem {
    pub id: u64,
    pub src: PathBuf,
    pub dest: PathBuf,
    pub size: i64,
    pub held: bool,
}

/// Hacia dónde mover elementos de la cola.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveTo {
    Up,
    Down,
    Top,
    Bottom,
}

/// Cómo se trata una tanda añadida a la cola: copiar o mover, y qué metadatos se conservan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListMode {
    pub is_move: bool,
    pub copy_attributes: bool,
    pub copy_security: bool,
}

/// Órdenes para editar la cola mientras se copia.
#[derive(Clone, Debug)]
pub enum QueueCmd {
    Remove(Vec<u64>),
    Move {
        ids: Vec<u64>,
        to: MoveTo,
    },
    /// Poner en pausa (o reanudar) elementos concretos.
    Hold {
        ids: Vec<u64>,
        hold: bool,
    },
    /// Añadir ficheros/carpetas a la copia en curso.
    Add {
        sources: Vec<PathBuf>,
        dest: PathBuf,
    },
    /// Como `Add`, pero la tanda tiene su propio modo (copiar o mover).
    AddWithMode {
        sources: Vec<PathBuf>,
        dest: PathBuf,
        mode: ListMode,
    },
    /// Guardar la lista pendiente en un fichero `.scl`.
    Save(PathBuf),
    /// Añadir el contenido de un fichero `.scl`.
    Load(PathBuf),
    /// Reordenar los pendientes.
    Sort(SortOrder),
}

/// Orden de copia de los ficheros pendientes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SortOrder {
    /// El orden en que se añadieron.
    #[default]
    Original,
    SmallestFirst,
    LargestFirst,
}

/// Por debajo de este tamaño un fichero se copia «en corto»: un solo bloque, sin hilo lector,
/// sin E/S directa y sin reservar espacio antes.
const SMALL_FILE: i64 = 1024 * 1024;
/// Ficheros pequeños que se acumulan antes de vaciar la caché de la memoria USB.
const FLUSH_BATCH: usize = 64;
/// A partir de este tamaño un fichero se copia en bloques grandes y sin caché de escritura:
/// la velocidad es constante, sin los parones de cuando el sistema vacía la caché de golpe.
const LARGE_FILE: u64 = 32 * 1024 * 1024;
const LARGE_BLOCK: usize = 4 * 1024 * 1024;
const LARGE_QUEUE_DEPTH: usize = 8;

/// Tiempo de espera por defecto de una lectura en el modo «disco con problemas».
pub const DEFAULT_READ_TIMEOUT_SECS: u32 = 20;
/// Lecturas atascadas seguidas tras las que se pone la copia en pausa: el disco ya no responde.
const MAX_STALLS: u32 = 5;

/// Lo que el hilo lector envía al escritor.
enum ReadMsg {
    /// Origen abierto; lleva su fecha de modificación.
    Opened(Option<SystemTime>),
    Data(Block),
    Failed(io::Error),
}

/// Orden de empezar a leer.
struct ReadPlan {
    offset: u64,
    len: u64,
    chunk: usize,
    align: bool,
}

/// Resultado de esperar al hilo lector.
enum Wait {
    Got(ReadMsg),
    /// Cancelado o saltado por el usuario.
    Abort,
    TimedOut,
    Closed,
}

/// Hilo lector. No se une con `scope`: si una lectura se queda colgada en un sector dañado,
/// el copiador lo abandona y sigue con el siguiente fichero.
fn read_source(
    src: &Path,
    tx: &SyncSender<ReadMsg>,
    plan_rx: &Receiver<ReadPlan>,
    free_rx: &Receiver<Block>,
    max_blocks: usize,
) -> io::Result<()> {
    // siempre con lectura anticipada: el disco lento puede ser el origen (externo -> PC)
    let mut sfile = fsops::open_source(src, true)?;
    let modified = sfile.metadata()?.modified().ok();
    if tx.send(ReadMsg::Opened(modified)).is_err() {
        return Ok(());
    }
    let Ok(plan) = plan_rx.recv() else {
        return Ok(());
    };
    if plan.offset > 0 {
        sfile.seek(SeekFrom::Start(plan.offset))?;
    }
    let mut left = plan.len;
    let mut made = 0usize;
    while left > 0 {
        let n = (plan.chunk as u64).min(left) as usize;
        let full = (plan.chunk as u64).min(plan.len) as usize;
        let cap = if plan.align { round_up(full) } else { full };
        let mut blk = match free_rx.try_recv() {
            Ok(b) => b,
            Err(_) if made < max_blocks => {
                made += 1;
                Block::new(cap)
            }
            Err(_) => match free_rx.recv() {
                Ok(b) => b,
                Err(_) => break, // el escritor terminó
            },
        };
        let k = read_full(&mut sfile, &mut blk.spare_mut()[..n])?;
        if k == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "el fichero origen es más corto de lo esperado",
            ));
        }
        blk.set_len(k);
        left -= k as u64;
        if tx.send(ReadMsg::Data(blk)).is_err() {
            break; // el escritor terminó (cancelado, saltado o error)
        }
    }
    Ok(())
}

/// Pide al sistema que aborte la lectura bloqueada de `h` (el controlador puede ignorarlo).
#[cfg(windows)]
fn cancel_blocked_io(h: &JoinHandle<()>) {
    use std::os::windows::io::AsRawHandle;
    // SAFETY: el descriptor del hilo es válido mientras exista el `JoinHandle`.
    unsafe {
        windows_sys::Win32::System::IO::CancelSynchronousIo(h.as_raw_handle() as _);
    }
}

#[cfg(not(windows))]
fn cancel_blocked_io(_h: &JoinHandle<()>) {}

/// Raíz de la unidad de `p` si ya no está accesible (disco desconectado).
fn missing_root(p: &Path) -> Option<PathBuf> {
    let root: PathBuf = p
        .components()
        .take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
        .collect();
    (!root.as_os_str().is_empty() && !root.exists()).then_some(root)
}

/// Eventos del copiador. Todos tienen una implementación por defecto
/// "razonable y no interactiva".
pub trait CopyEvents {
    /// Colisión de nombres. Por defecto: omitir el fichero.
    fn on_file_collision(&mut self, _info: &CollisionInfo) -> CollisionDecision {
        CollisionDecision::new(CollisionAction::Skip)
    }
    /// Poco espacio en disco. Devuelve `true` para forzar la copia; con `false` se quitan de la
    /// cola solo los ficheros que no caben y el resto se copia.
    fn on_disk_space_warning(&mut self, _volumes: &[DiskSpaceWarningVolume]) -> bool {
        true
    }
    /// Error al copiar un fichero. Por defecto: omitirlo.
    fn on_copy_error(&mut self, _info: &CopyErrorInfo) -> CopyErrorAction {
        CopyErrorAction::Skip
    }
    /// Error no fatal (fecha, atributos, seguridad, borrado, listado...).
    fn on_generic_error(&mut self, _action: &str, _target: &Path, _error: &str) {}
    /// Avance. Devolver `false` cancela la copia.
    fn on_copy_progress(&mut self, _p: &Progress<'_>) -> bool {
        true
    }
    /// Avance al listar directorios. Devolver `false` cancela el listado.
    fn on_recurse_progress(&mut self, _dir: &Path) -> bool {
        true
    }
    /// Límite de velocidad "en vivo": `Some((activo, KB/s))` sustituye al configurado
    /// en el copiador. Se consulta tras cada bloque, así la UI puede cambiarlo mientras se copia.
    fn throttle(&mut self) -> Option<(bool, i64)> {
        None
    }
    /// Si devuelve `true`, antes de cada fichero se llama a [`CopyEvents::on_pending`].
    fn wants_pending(&self) -> bool {
        false
    }
    /// Primeros ficheros pendientes (el primero es el que se va a copiar).
    fn on_pending(&mut self, _items: &[PendingItem]) {}
    /// Órdenes de edición de la cola pendientes de aplicar (se consulta tras cada bloque).
    fn take_commands(&mut self) -> Vec<QueueCmd> {
        Vec::new()
    }
    /// ¿Se pidió saltar el fichero actual? (se consulta tras cada bloque; debe "consumir" la petición)
    fn skip_current(&mut self) -> bool {
        false
    }
    /// Resultado de una orden `Save`/`Load` (`None` = correcto).
    fn on_list_io(&mut self, _saved: bool, _path: &Path, _error: Option<String>) {}
    /// Se va a empezar a copiar un fichero.
    fn on_file_start(&mut self, _src: &Path, _dest: &Path, _size: i64, _index: u32, _total: u32) {}
}

/// Resumen de una ejecución de [`Copier::run`].
#[derive(Clone, Debug, Default)]
pub struct RunSummary {
    pub copied_count: u32,
    pub copied_size: i64,
    pub skipped_size: i64,
    pub cancelled: bool,
}

/// Estado de la copia en curso (`CurrentCopy`).
#[derive(Clone, Debug)]
pub struct CurrentCopy {
    pub copied_size: i64,
    pub skipped_size: i64,
    pub next_action: CopyAction,
}

/// Copiador de ficheros (`TCopier`).
pub struct Copier<E: CopyEvents> {
    pub dir_list: DirList,
    pub file_list: FileList,
    pub events: E,

    pub copied_count: u32,
    pub copied_size: i64,
    pub skipped_size: i64,
    pub current: CurrentCopy,

    // ---- opciones
    pub buffer_size: usize,
    pub copy_attributes: bool,
    pub copy_security: bool,
    pub is_move: bool,
    pub delete_unfinished_copies: bool,
    pub dont_delete_on_copy_error: bool,
    pub resume_no_age_verification: bool,
    pub fast_free_space_check: bool,
    /// Cada cuánto se vuelve a mirar el espacio libre mientras se copia (`None`: nunca).
    pub space_check_interval: Option<Duration>,
    /// Se añadieron ficheros a la cola y aún no se ha comprobado si caben.
    space_dirty: bool,
    /// El fichero en curso ya tiene reservado su tamaño en el destino.
    front_reserved: bool,
    /// Tamaño total con el que el usuario ya eligió forzar (`-1`: ninguno).
    space_forced: i64,
    last_space_check: Instant,
    pub rename_new_pattern: String,
    pub rename_old_pattern: String,
    pub error_retry_interval_ms: u64,
    pub throttle_enabled: bool,
    /// Límite de velocidad en KB/s.
    pub throttle_speed_limit_kb: i64,
    pub throttle_interval_ms: u64,
    pub action_names: ActionNames,

    // ---- disco con problemas
    /// Saltar sin preguntar el fichero que falle o deje de responder.
    pub skip_bad_files: bool,
    /// Tiempo máximo sin recibir datos antes de saltar el fichero (solo con `skip_bad_files`).
    pub read_timeout: Duration,
    /// Reintentos antes de saltar (continúan donde se quedaron).
    pub bad_retries: u32,
    /// Bloque máximo de lectura con `skip_bad_files` (bytes; 0: sin límite).
    pub bad_block_size: usize,
    /// Ficheros atascados seguidos tras los que se pausa (0: nunca).
    pub max_stalls: u32,
    /// CSV donde se anota cada fichero saltado.
    pub skip_log: Option<PathBuf>,
    /// El reintento debe empezar de cero: lo que hay en el destino no lo escribimos nosotros.
    restart_retry: bool,
    /// El intento en curso está reanudando un destino.
    resuming: bool,
    /// Lectores colgados que se abandonaron y aún no han terminado.
    stuck: Vec<JoinHandle<()>>,
    /// Ficheros atascados seguidos.
    stalls: u32,
    /// El destino del fichero en curso ya se abrió (solo entonces se puede borrar).
    dest_opened: bool,

    // ---- optimizaciones para memorias USB (véase [`crate::usb`])
    /// Cuándo se aplican.
    pub usb_mode: UsbMode,
    /// Tamaño de bloque (bytes) cuando se aplican.
    pub usb_block_size: usize,
    /// Bloques en vuelo entre lector y escritor cuando se aplican.
    pub usb_queue_depth: usize,
    /// Escritura sin caché y directa al medio (bloques alineados).
    pub usb_unbuffered: bool,
    /// Vaciar la caché al terminar cada fichero (si la escritura no es directa).
    pub usb_flush: bool,
    /// Alargar la cola entre lector y escritor según la RAM libre (véase [`crate::ram`]).
    pub ram_boost: bool,
    /// Tanda de ficheros pequeños que se está cargando en RAM.
    prefetch: Option<Prefetch>,
    /// Resultado de la detección de USB por volumen (modo automático).
    usb_cache: HashMap<String, bool>,
    sort_order: SortOrder,
    /// Ficheros pequeños escritos en USB cuya caché falta por vaciar (se hace por tandas).
    unflushed: Vec<(PathBuf, File)>,
    /// El fichero en curso puede esperar a la tanda (al mover no: el origen se borra ya).
    defer_flush: bool,
    last_publish: Instant,

    last_base_list_id: i32,
    /// Modo de las tandas añadidas con `AddWithMode`; el resto usa las opciones generales.
    list_modes: HashMap<i32, ListMode>,
    throttle_last_time: Instant,
    throttle_last_size: i64,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
}

/// Carpetas que Windows crea en la raíz de cada unidad y a las que no se puede entrar.
const PROTECTED_ROOT_DIRS: [&str; 2] = ["$RECYCLE.BIN", "System Volume Information"];

/// `true` si `name` es una de esas carpetas del sistema dentro de la raíz de una unidad
/// (`parent` es `F:\` o `F:\.`). Al copiar una unidad entera se saltan sin dar error.
pub(crate) fn is_protected_root_dir(parent: &Path, name: &str) -> bool {
    let mut parts = parent.components();
    if parts.any(|c| matches!(c, Component::Normal(_))) {
        return false;
    }
    for dir in PROTECTED_ROOT_DIRS {
        if name.eq_ignore_ascii_case(dir) {
            return true;
        }
    }
    false
}

impl<E: CopyEvents> Copier<E> {
    pub fn new(events: E) -> Self {
        Copier {
            dir_list: DirList::new(),
            file_list: FileList::new(),
            events,
            copied_count: 0,
            copied_size: 0,
            skipped_size: 0,
            current: CurrentCopy {
                copied_size: 0,
                skipped_size: 0,
                next_action: CopyAction::NextFile,
            },
            buffer_size: 64 * 1024,
            copy_attributes: false,
            copy_security: false,
            is_move: false,
            delete_unfinished_copies: true,
            dont_delete_on_copy_error: true,
            resume_no_age_verification: false,
            fast_free_space_check: true,
            space_check_interval: None,
            space_dirty: false,
            front_reserved: false,
            space_forced: -1,
            last_space_check: Instant::now(),
            rename_new_pattern: "<name>_New<#>.<ext>".into(),
            rename_old_pattern: "<name>_Old<#>.<ext>".into(),
            error_retry_interval_ms: 2000,
            throttle_enabled: false,
            throttle_speed_limit_kb: 1024,
            throttle_interval_ms: 1000,
            action_names: ActionNames::default(),
            skip_bad_files: false,
            read_timeout: Duration::from_secs(DEFAULT_READ_TIMEOUT_SECS as u64),
            bad_retries: 0,
            bad_block_size: 0,
            max_stalls: MAX_STALLS,
            skip_log: None,
            restart_retry: false,
            resuming: false,
            stuck: Vec::new(),
            stalls: 0,
            dest_opened: false,
            usb_mode: UsbMode::Off,
            usb_block_size: DEFAULT_BLOCK_KB as usize * 1024,
            usb_queue_depth: DEFAULT_QUEUE_DEPTH as usize,
            usb_unbuffered: true,
            usb_flush: true,
            ram_boost: false,
            prefetch: None,
            usb_cache: HashMap::new(),
            sort_order: SortOrder::Original,
            unflushed: Vec::new(),
            defer_flush: false,
            last_publish: Instant::now(),
            last_base_list_id: 0,
            list_modes: HashMap::new(),
            throttle_last_time: Instant::now(),
            throttle_last_size: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            pause: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Sustituye los indicadores de cancelación y pausa por otros compartidos
    /// (la UI los crea antes de que exista el copiador).
    pub fn set_handles(&mut self, cancel: Arc<AtomicBool>, pause: Arc<AtomicBool>) {
        self.cancel = cancel;
        self.pause = pause;
    }

    /// Indicador de cancelación compartible con otros hilos (UI, Ctrl+C...).
    pub fn cancel_handle(&self) -> Arc<AtomicBool> {
        self.cancel.clone()
    }

    /// Indicador de pausa compartible con otros hilos.
    pub fn pause_handle(&self) -> Arc<AtomicBool> {
        self.pause.clone()
    }

    // ------------------------------------------------------------ rutas

    fn src_full(&self, f: &FileItem) -> PathBuf {
        self.dir_list.items[f.directory].src_path.join(&f.src_name)
    }

    fn dest_full(&self, f: &FileItem) -> PathBuf {
        self.dir_list.items[f.directory]
            .dest_path
            .join(&f.dest_name)
    }

    fn generic_error(&mut self, action: &str, target: &Path, err: &str) {
        self.events.on_generic_error(action, target, err);
    }

    // ------------------------------------------------- guardar / cargar

    /// Guarda la lista de copia (formato `.scl`).
    pub fn save_to_stream<W: Write>(&self, w: &mut W) -> io::Result<()> {
        save_copy_list(w, &self.dir_list, &self.file_list)
    }

    /// Carga una lista de copia, añadiéndola a la actual.
    pub fn load_from_stream<R: Read>(&mut self, r: &mut R) -> io::Result<()> {
        load_copy_list(r, &mut self.dir_list, &mut self.file_list)?;
        // los elementos cargados no deben confundirse con la próxima BaseList
        self.last_base_list_id += 1;
        Ok(())
    }

    // ------------------------------------------------------ BaseList

    fn find_or_create_parent(&mut self, src_path: &Path, dest_dir: &Path) -> usize {
        let src_parent = fsops::parent_dir(src_path);
        if let Some(i) = self.dir_list.find_dir_item(&src_parent, dest_dir) {
            return i;
        }
        let created = dest_dir.is_dir();
        self.dir_list.add(DirItem {
            base_list_id: 0,
            src_path: src_parent,
            dest_path: dest_dir.to_path_buf(),
            parent_dir: None,
            created,
        })
    }

    fn find_new_name(old_name: &str, dir: &Path) -> String {
        let mut inc = 1;
        loop {
            let candidate = if inc > 1 {
                format!("Copy ({}) of {}", inc, old_name)
            } else {
                format!("Copy of {}", old_name)
            };
            if !dir.join(&candidate).exists() {
                return candidate;
            }
            inc += 1;
        }
    }

    /// Añade una lista de elementos para copiar en `dest_dir` (`AddBaseList`).
    /// Devuelve `false` si el listado recursivo fue cancelado (en ese caso lo
    /// añadido por esta llamada se retira).
    pub fn add_base_list(&mut self, mut base: BaseList, dest_dir: &Path) -> bool {
        self.last_base_list_id += 1;
        base.sort_by_file_name();
        let dest_dir = dest_dir.to_path_buf();
        let mut ok = true;

        for item in base.items {
            let short_src = fsops::file_name_string(&item.src_name);
            let mut short_dest = short_src.clone();

            // copia de un elemento sobre sí mismo = renombrado automático
            if fsops::parent_dir(&item.src_name) == dest_dir {
                short_dest = Self::find_new_name(&short_dest, &dest_dir);
            }

            if item.is_directory {
                let parent = self.find_or_create_parent(&item.src_name, &dest_dir);
                let idx = self.dir_list.add(DirItem {
                    base_list_id: self.last_base_list_id,
                    src_path: item.src_name.clone(),
                    dest_path: dest_dir.join(&short_dest),
                    parent_dir: Some(parent),
                    created: false,
                });
                if !self.recurse_subs(idx) {
                    self.remove_last_base_list();
                    ok = false;
                    break;
                }
            } else {
                let size = item.file_size();
                let directory = self.find_or_create_parent(&item.src_name, &dest_dir);
                self.file_list.add(FileItem {
                    id: 0,
                    held: false,
                    base_list_id: self.last_base_list_id,
                    copy_try_count: 0,
                    src_name: short_src,
                    dest_name: short_dest,
                    src_size: size,
                    directory,
                });
            }
        }
        ok
    }

    /// Quita de la lista lo último añadido (`RemoveLastBaseList`).
    pub fn remove_last_base_list(&mut self) {
        while let Some(d) = self.dir_list.items.last() {
            if d.base_list_id == self.last_base_list_id {
                self.dir_list.items.pop();
            } else {
                break;
            }
        }
        while let Some(f) = self.file_list.items.back() {
            if f.base_list_id == self.last_base_list_id {
                self.file_list.pop_back(true);
            } else {
                break;
            }
        }
    }

    /// Listado recursivo de un directorio (`RecurseSubs`). `false` = cancelado.
    fn recurse_subs(&mut self, dir_idx: usize) -> bool {
        let src_path = self.dir_list.items[dir_idx].src_path.clone();
        let dest_path = self.dir_list.items[dir_idx].dest_path.clone();
        let mut result = self.events.on_recurse_progress(&src_path);

        let rd = match fs::read_dir(&src_path) {
            Ok(rd) => rd,
            Err(e) => {
                let name = self.action_names.list.clone();
                self.generic_error(&name, &src_path, &e.to_string());
                return result;
            }
        };

        // orden alfabético, como devolvía NTFS a FindFirstFile
        let mut entries: Vec<fs::DirEntry> = rd.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name().to_string_lossy().to_lowercase());

        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_protected_root_dir(&src_path, &name) {
                continue;
            }
            let ft = match entry.file_type() {
                Ok(t) => t,
                Err(e) => {
                    let a = self.action_names.list.clone();
                    self.generic_error(&a, &entry.path(), &e.to_string());
                    continue;
                }
            };

            if ft.is_dir() {
                let idx = self.dir_list.add(DirItem {
                    base_list_id: self.last_base_list_id,
                    src_path: src_path.join(&name),
                    dest_path: dest_path.join(&name),
                    parent_dir: Some(dir_idx),
                    created: false,
                });
                // `&&` hace cortocircuito
                result = result && self.recurse_subs(idx);
            } else if ft.is_symlink() && entry.path().is_dir() {
                // Enlaces/uniones a directorios: no se siguen (evita bucles infinitos)
                let a = self.action_names.list.clone();
                self.generic_error(&a, &entry.path(), "directory link skipped");
            } else {
                let size = entry.metadata().map(|m| m.len() as i64).unwrap_or(0);
                self.file_list.add(FileItem {
                    id: 0,
                    held: false,
                    base_list_id: self.last_base_list_id,
                    copy_try_count: 0,
                    src_name: name.clone(),
                    dest_name: name,
                    src_size: size,
                    directory: dir_idx,
                });
            }
            if !result {
                break;
            }
        }
        result
    }

    // ---------------------------------------------------- espacio libre

    /// Comprueba el espacio libre. Si no cabe todo y no se fuerza, quita de la cola solo los
    /// ficheros que no caben. Devuelve `false` únicamente si se canceló la copia entera.
    pub fn verify_free_space(&mut self) -> bool {
        self.check_free_space(false);
        !self.cancel.load(Ordering::Relaxed)
    }

    /// `(volumen, bytes que ocupará)` de cada pendiente. Con `credit` se descuenta lo que ya
    /// ocupa el fichero de destino. `protect_front`: hay un fichero en curso, del que solo falta
    /// por escribir lo que no esté ya reservado.
    fn space_needs(&self, protect_front: bool, credit: bool) -> Vec<(usize, String, i64)> {
        let mut volumes: Vec<String> = Vec::new();
        let mut needs = Vec::new();
        for (i, f) in self.file_list.items.iter().enumerate() {
            let dir = &self.dir_list.items[f.directory].dest_path;
            let ps = dir.to_string_lossy();
            let known = if self.fast_free_space_check {
                volumes.iter().find(|v| ps.starts_with(v.as_str())).cloned()
            } else {
                None
            };
            let name = known.unwrap_or_else(|| fsops::volume_name(dir));
            if !volumes.contains(&name) {
                volumes.push(name.clone());
            }
            let existing = if protect_front && i == 0 {
                if self.front_reserved {
                    f.src_size
                } else {
                    self.current.copied_size + self.current.skipped_size
                }
            } else if credit {
                fs::metadata(self.dest_full(f)).map_or(0, |m| m.len() as i64)
            } else {
                0
            };
            needs.push((i, name, (f.src_size - existing).max(0)));
        }
        needs
    }

    /// Volúmenes en los que lo pendiente no cabe (`lack_size` = lo que falta).
    fn space_shortage(needs: &[(usize, String, i64)]) -> Vec<DiskSpaceWarningVolume> {
        let mut volumes: Vec<DiskSpaceWarningVolume> = Vec::new();
        for (_, name, size) in needs {
            match volumes.iter_mut().find(|v| &v.volume == name) {
                Some(v) => v.lack_size = v.lack_size.saturating_add(*size),
                None => volumes.push(DiskSpaceWarningVolume {
                    volume: name.clone(),
                    lack_size: *size,
                    ..Default::default()
                }),
            }
        }
        // se descartan los que tienen sitio (o no se pueden consultar)
        volumes.retain_mut(|v| match fsops::disk_free_space(Path::new(&v.volume)) {
            Some((free, total)) => {
                v.free_size = free;
                v.volume_size = total;
                v.lack_size -= free;
                v.lack_size > 0
            }
            None => false,
        });
        volumes
    }

    fn check_free_space(&mut self, protect_front: bool) {
        self.space_dirty = false;
        self.last_space_check = Instant::now();
        if self.file_list.total_size <= self.space_forced {
            return;
        }
        // primero sin consultar los destinos; solo si no parece caber se miran uno a uno
        if Self::space_shortage(&self.space_needs(protect_front, false)).is_empty() {
            return;
        }
        let needs = self.space_needs(protect_front, true);
        let volumes = Self::space_shortage(&needs);
        if volumes.is_empty() {
            // cabe porque se va a sobrescribir: mirar destino por destino cada 2 s frena los
            // discos externos, así que el repaso periódico se espacia
            self.last_space_check = Instant::now() + Duration::from_secs(60);
            return;
        }
        let force = self.events.on_disk_space_warning(&volumes);
        // si mientras se preguntaba se canceló todo, la cola se deja como está
        if self.cancel.load(Ordering::Relaxed) {
            return;
        }
        if force {
            self.space_forced = self.file_list.total_size;
            return;
        }
        // en el orden de la cola, cada fichero se queda si aún cabe
        let mut room: HashMap<&str, i64> = volumes
            .iter()
            .map(|v| (v.volume.as_str(), v.free_size))
            .collect();
        let mut drop_list = Vec::new();
        for (i, name, size) in &needs {
            // el fichero en curso no se quita: su resto se descuenta del sitio libre
            if protect_front && *i == 0 {
                if let Some(free) = room.get_mut(name.as_str()) {
                    *free -= *size;
                }
                continue;
            }
            if let Some(free) = room.get_mut(name.as_str()) {
                if *size <= *free {
                    *free -= *size;
                } else {
                    drop_list.push(*i);
                }
            }
        }
        let action = self.action_names.copy.clone();
        for &i in &drop_list {
            let src = self.src_full(&self.file_list.items[i]);
            self.generic_error(
                &action,
                &src,
                "no cabe en el destino, no se copia / does not fit, not copied",
            );
        }
        for &i in drop_list.iter().rev() {
            self.file_list.remove_at(i, true);
        }
        self.publish_pending();
    }

    // ------------------------------------------------ primera/siguiente

    /// Prepara la primera copia. `false` si no hay nada que copiar.
    pub fn first_copy(&mut self) -> bool {
        if self.file_list.is_empty() {
            return false;
        }
        self.current = CurrentCopy {
            copied_size: 0,
            skipped_size: 0,
            next_action: CopyAction::NextFile,
        };
        true
    }

    /// Prepara la siguiente copia. `false` si ya no queda nada.
    pub fn next_copy(&mut self) -> bool {
        if self.current.next_action != CopyAction::Retry {
            self.copied_count += 1;
            // lo que no se copió cuenta como omitido
            if let Some(f) = self.file_list.items.front() {
                let non_copied =
                    f.src_size - (self.current.copied_size + self.current.skipped_size);
                self.current.skipped_size += non_copied;
                self.skipped_size += non_copied;
            }
        }

        match self.current.next_action {
            CopyAction::NextFile => {
                self.file_list.pop_front();
                if self.file_list.is_empty() {
                    false
                } else {
                    self.current.copied_size = 0;
                    self.current.skipped_size = 0;
                    true
                }
            }
            CopyAction::Cancel => false,
            CopyAction::Retry => {
                // se repite la misma copia: como si no se hubiera copiado nada
                self.skipped_size -= self.current.skipped_size;
                self.copied_size -= self.current.copied_size;
                true
            }
        }
    }

    // ----------------------------------------------------- colisiones

    fn resolve_new_name(
        &self,
        action: CollisionAction,
        decision: &CollisionDecision,
        f: &FileItem,
    ) -> String {
        if let Some(n) = &decision.new_name {
            return n.clone();
        }
        let dir = &self.dir_list.items[f.directory].dest_path;
        let pattern = if action == CollisionAction::RenameNew {
            &self.rename_new_pattern
        } else {
            &self.rename_old_pattern
        };
        pattern_rename(&f.dest_name, dir, pattern)
    }

    /// Gestiona las colisiones y devuelve `false` si el fichero en curso no
    /// debe copiarse (omitido o cancelado) (`ManageFileAction`).
    pub fn manage_file_action(&mut self, resume_no_age_verification: bool) -> bool {
        if self.current.next_action == CopyAction::Cancel {
            return false;
        }

        let mut redo_count = 0;
        loop {
            let f = match self.file_list.items.front() {
                Some(f) => f.clone(),
                None => return false,
            };
            let dest = self.dest_full(&f);
            let src = self.src_full(&f);

            // nada que hacer sin colisión o con el fichero ya tratado
            if !fsops::exists(&dest) || self.current.next_action != CopyAction::NextFile {
                return true;
            }

            let src_age = fsops::file_age(&src);
            let dest_age = fsops::file_age(&dest);
            let dest_size = fsops::file_size_by_name(&dest);
            let info = CollisionInfo {
                src: src.clone(),
                dest: dest.clone(),
                src_size: f.src_size,
                dest_size,
                src_age,
                dest_age,
            };
            let decision = self.events.on_file_collision(&info);

            let mut must_redo = false;
            let result;
            match decision.action {
                // `None` se trata como cancelar: no hay nadie a quien preguntar
                CollisionAction::None | CollisionAction::Cancel => {
                    result = false;
                    self.current.next_action = CopyAction::Cancel;
                }
                CollisionAction::Skip => {
                    result = false;
                    self.current.next_action = CopyAction::NextFile;
                }
                CollisionAction::Resume => {
                    if (resume_no_age_verification || src_age == dest_age) && f.src_size > dest_size
                    {
                        self.current.next_action = CopyAction::Retry;
                    } else {
                        // no se puede reanudar -> sobrescribir
                        self.current.next_action = CopyAction::NextFile;
                    }
                    result = true;
                }
                CollisionAction::Overwrite => {
                    result = true;
                    self.current.next_action = CopyAction::NextFile;
                }
                CollisionAction::OverwriteIfDifferent => {
                    let same = f.src_size == dest_size && src_age == dest_age;
                    result = !same;
                    self.current.next_action = CopyAction::NextFile;
                }
                CollisionAction::RenameNew => {
                    result = true;
                    self.current.next_action = CopyAction::NextFile;
                    let new_name = self.resolve_new_name(decision.action, &decision, &f);
                    if let Some(front) = self.file_list.items.front_mut() {
                        front.dest_name = new_name;
                    }
                    must_redo = true; // el nuevo nombre también podría existir
                }
                CollisionAction::RenameOld => {
                    result = true;
                    self.current.next_action = CopyAction::NextFile;
                    let new_name = self.resolve_new_name(decision.action, &decision, &f);
                    let full_new = self.dir_list.items[f.directory].dest_path.join(&new_name);
                    if let Err(e) = fs::rename(&dest, &full_new) {
                        let a = self.action_names.rename.clone();
                        self.generic_error(&a, &dest, &e.to_string());
                        must_redo = true; // el renombrado falló: la colisión sigue
                    }
                }
            }

            if !must_redo {
                return result;
            }
            redo_count += 1;
            if redo_count > 1000 {
                // salvaguarda contra patrones de renombrado que no cambian el nombre
                let a = self.action_names.rename.clone();
                self.generic_error(&a, &dest, "too many rename attempts");
                self.current.next_action = CopyAction::NextFile;
                return false;
            }
        }
    }

    // ---------------------------------------------- operaciones sueltas

    /// Crea los directorios vacíos de la lista (`CreateEmptyDirs`).
    pub fn create_empty_dirs(&mut self) {
        for i in 0..self.dir_list.len() {
            self.verify_or_create_dir(Some(i));
        }
    }

    /// Borra los directorios origen tras un "mover" (`DeleteSrcDirs`).
    pub fn delete_src_dirs(&mut self) {
        for i in (0..self.dir_list.len()).rev() {
            // solo el directorio base de lo movido no tiene padre
            let id = self.dir_list.items[i].base_list_id;
            if self.dir_list.items[i].parent_dir.is_some() && self.mode_of(id).is_move {
                let p = self.dir_list.items[i].src_path.clone();
                if !p.exists() {
                    continue;
                }
                if let Err(e) = fsops::remove_dir(&p) {
                    let a = self.action_names.delete.clone();
                    self.generic_error(&a, &p, &e.to_string());
                }
            }
        }
    }

    /// Modo de la tanda `base_list_id`.
    fn mode_of(&self, base_list_id: i32) -> ListMode {
        self.list_modes
            .get(&base_list_id)
            .copied()
            .unwrap_or(ListMode {
                is_move: self.is_move,
                copy_attributes: self.copy_attributes,
                copy_security: self.copy_security,
            })
    }

    fn cur_file(&self) -> Option<FileItem> {
        self.file_list.items.front().cloned()
    }

    /// Borra el fichero origen en curso (para "mover").
    pub fn delete_src_file(&mut self) {
        if let Some(f) = self.cur_file() {
            let p = self.src_full(&f);
            if let Err(e) = fsops::delete_file(&p) {
                let a = self.action_names.delete.clone();
                self.generic_error(&a, &p, &e.to_string());
            }
        }
    }

    /// Borra el destino en curso (copia incompleta).
    pub fn delete_dest_file(&mut self) {
        if let Some(f) = self.cur_file() {
            let p = self.dest_full(&f);
            if let Err(e) = fsops::delete_file(&p) {
                let a = self.action_names.delete.clone();
                self.generic_error(&a, &p, &e.to_string());
            }
        }
    }

    /// Copia atributos y seguridad del fichero en curso.
    pub fn copy_attributes_and_security(&mut self) {
        let f = match self.cur_file() {
            Some(f) => f,
            None => return,
        };
        let (src, dest) = (self.src_full(&f), self.dest_full(&f));
        let mode = self.mode_of(f.base_list_id);
        if mode.copy_attributes {
            if let Err(e) = fsops::copy_attributes(&src, &dest) {
                let a = self.action_names.update_attributes.clone();
                self.generic_error(&a, &dest, &e.to_string());
            }
        }
        if mode.copy_security {
            if let Err(e) = fsops::copy_security(&src, &dest) {
                let a = self.action_names.update_security.clone();
                self.generic_error(&a, &dest, &e.to_string());
            }
        }
    }

    /// Crea el directorio del fichero en curso (o `dir`) y copia sus atributos.
    pub fn verify_or_create_dir(&mut self, dir: Option<usize>) {
        let idx = match dir {
            Some(i) => i,
            None => match self.file_list.items.front() {
                Some(f) => f.directory,
                None => return,
            },
        };
        if self.dir_list.items[idx].created {
            return;
        }
        let dest = self.dir_list.items[idx].dest_path.clone();
        let src = self.dir_list.items[idx].src_path.clone();
        if let Err(e) = self.dir_list.verify_or_create(idx) {
            // sin directorio la copia fallará más tarde con su propio error
            let a = self.action_names.copy.clone();
            self.generic_error(&a, &dest, &e.to_string());
            return;
        }
        let mode = self.mode_of(self.dir_list.items[idx].base_list_id);
        if mode.copy_attributes {
            if let Err(e) = fsops::copy_attributes(&src, &dest) {
                let a = self.action_names.update_attributes.clone();
                self.generic_error(&a, &dest, &e.to_string());
            }
        }
        if mode.copy_security {
            if let Err(e) = fsops::copy_security(&src, &dest) {
                let a = self.action_names.update_security.clone();
                self.generic_error(&a, &dest, &e.to_string());
            }
        }
    }

    // ------------------------------------------------- error de copia

    fn copy_error(&mut self, err: &io::Error) {
        let f = match self.cur_file() {
            Some(f) => f,
            None => return,
        };
        let info = CopyErrorInfo {
            src: self.src_full(&f),
            dest: self.dest_full(&f),
            text: err.to_string(),
            try_count: f.copy_try_count,
        };
        if self.skip_bad_files {
            self.skip_bad_file(&info, err.kind());
            return;
        }
        let action = self.events.on_copy_error(&info);
        match action {
            // `None` se trata como omitir para no quedar en un bucle
            CopyErrorAction::None | CopyErrorAction::Skip => {
                self.current.next_action = CopyAction::NextFile
            }
            CopyErrorAction::Cancel => self.current.next_action = CopyAction::Cancel,
            CopyErrorAction::Retry => {
                self.current.next_action = CopyAction::Retry;
                // esperar entre dos errores seguidos en el mismo fichero
                if f.copy_try_count > 1 {
                    self.sleep_interruptible(Duration::from_millis(self.error_retry_interval_ms));
                }
            }
            CopyErrorAction::EndOfList => {
                self.current.next_action = CopyAction::NextFile;
                // se añade al final un duplicado del elemento en curso
                let mut again = f.clone();
                again.copy_try_count = f.copy_try_count;
                self.file_list.add(again);
            }
        }
    }

    /// Modo «disco con problemas»: anota el error y sigue. Si lo que falta es la unidad
    /// entera, espera a que vuelva y repite el fichero en vez de saltarse toda la lista.
    fn skip_bad_file(&mut self, info: &CopyErrorInfo, kind: io::ErrorKind) {
        let a = self.action_names.copy.clone();
        if let Some(root) = missing_root(&info.src).or_else(|| missing_root(&info.dest)) {
            self.generic_error(
                &a,
                &root,
                "unidad desconectada: esperando a que vuelva / drive lost: waiting for it",
            );
            while !root.exists() && !self.cancel.load(Ordering::Relaxed) {
                self.poll_commands(true);
                if self.events.skip_current() {
                    self.current.next_action = CopyAction::NextFile;
                    return;
                }
                thread::sleep(Duration::from_millis(250));
            }
            self.current.next_action = if self.cancel.load(Ordering::Relaxed) {
                CopyAction::Cancel
            } else {
                CopyAction::Retry
            };
            return;
        }
        if info.try_count >= 0 && (info.try_count as u32) <= self.bad_retries {
            let msg = format!("{} (reintentando / retrying)", info.text);
            self.generic_error(&a, &info.src, &msg);
            self.sleep_interruptible(Duration::from_millis(self.error_retry_interval_ms));
            self.current.next_action = CopyAction::Retry;
            return;
        }
        self.generic_error(&a, &info.src, &info.text);
        if let Err(e) = self.append_skip_log(info) {
            if let Some(path) = self.skip_log.take() {
                self.generic_error(&a, &path, &e.to_string());
            }
        }
        self.current.next_action = CopyAction::NextFile;
        if kind != io::ErrorKind::TimedOut {
            self.stalls = 0;
            return;
        }
        self.stalls += 1;
        if self.max_stalls > 0 && self.stalls >= self.max_stalls {
            // seguir solo serviría para saltarse todo lo demás y forzar un disco que se muere
            self.stalls = 0;
            self.pause.store(true, Ordering::Relaxed);
            self.generic_error(
                &a,
                &info.src,
                "el disco no responde: copia en pausa / drive not responding: copy paused",
            );
        }
    }

    /// Añade el fichero saltado al CSV (con BOM para que Excel respete los acentos).
    fn append_skip_log(&self, info: &CopyErrorInfo) -> io::Result<()> {
        let Some(path) = &self.skip_log else {
            return Ok(());
        };
        let mut f = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        if f.metadata()?.len() == 0 {
            f.write_all("\u{feff}origen,destino,motivo,intentos\r\n".as_bytes())?;
        }
        let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let line = format!(
            "{},{},{},{}\r\n",
            q(&info.src.to_string_lossy()),
            q(&info.dest.to_string_lossy()),
            q(&info.text),
            info.try_count
        );
        f.write_all(line.as_bytes())
    }

    /// Espera el siguiente mensaje del lector sin bloquearse: se puede saltar, cancelar o
    /// pausar aunque el disco esté colgado.
    fn wait_read(&mut self, rx: &Receiver<ReadMsg>) -> Wait {
        let mut since = Instant::now();
        loop {
            match rx.recv_timeout(Duration::from_millis(50)) {
                Ok(m) => return Wait::Got(m),
                Err(RecvTimeoutError::Disconnected) => return Wait::Closed,
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.poll_commands(true);
            if self.cancel.load(Ordering::Relaxed) || self.events.skip_current() {
                return Wait::Abort;
            }
            if self.pause.load(Ordering::Relaxed) {
                since = Instant::now();
            } else if self.skip_bad_files && since.elapsed() >= self.read_timeout {
                return Wait::TimedOut;
            }
        }
    }

    /// Da tiempo a que un lector colgado suelte el disco: si no, el siguiente fichero
    /// también agotaría su plazo esperando detrás.
    fn wait_stuck_readers(&mut self) {
        let start = Instant::now();
        loop {
            self.stuck.retain(|h| !h.is_finished());
            if self.stuck.is_empty()
                || start.elapsed() >= self.read_timeout * 3
                || self.cancel.load(Ordering::Relaxed)
            {
                return;
            }
            self.poll_commands(true);
            if self.events.skip_current() {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn sleep_interruptible(&self, total: Duration) {
        let end = Instant::now() + total;
        while Instant::now() < end && !self.cancel.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(DEFAULT_WAIT_MS).min(end - Instant::now()));
        }
    }

    // --------------------------------------------------------- copia

    /// Avance tras un bloque escrito: eventos, pausa, límite de velocidad y
    /// cancelación. `false` = abortar el fichero.
    fn progress_tick(&mut self, src: &Path, dest: &Path, file_size: i64) -> bool {
        let keep = {
            let p = Progress {
                src,
                dest,
                file_size,
                file_copied: self.current.copied_size,
                file_skipped: self.current.skipped_size,
                file_reserved: self.front_reserved,
                total_copied: self.copied_size,
                total_skipped: self.skipped_size,
                total_size: self.file_list.total_size,
                files_done: self.copied_count,
                files_total: self.file_list.total_count,
            };
            self.events.on_copy_progress(&p)
        };
        if !keep {
            self.cancel.store(true, Ordering::Relaxed);
        }
        // órdenes de la UI sobre la cola (el fichero en curso queda protegido) y "saltar"
        self.poll_commands(true);
        if self.events.skip_current() {
            return false;
        }

        // pausa
        while self.pause.load(Ordering::Relaxed) && !self.cancel.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(DEFAULT_WAIT_MS));
            self.throttle_last_time = Instant::now();
            self.throttle_last_size = self.copied_size;
            self.poll_commands(true);
            if self.events.skip_current() {
                return false;
            }
        }

        if let Some((enabled, kb)) = self.events.throttle() {
            self.throttle_enabled = enabled;
            self.throttle_speed_limit_kb = kb.max(1);
        }

        // límite de velocidad (misma lógica que CopierCopyProgress)
        if !self.throttle_enabled {
            self.throttle_last_time = Instant::now();
            self.throttle_last_size = self.copied_size;
        } else {
            let data_for_interval =
                self.throttle_speed_limit_kb.max(1) * 1024 * self.throttle_interval_ms as i64
                    / 1000;
            if self.copied_size >= self.throttle_last_size + data_for_interval {
                let elapsed = self.throttle_last_time.elapsed();
                let interval = Duration::from_millis(self.throttle_interval_ms);
                if elapsed < interval {
                    self.sleep_interruptible(interval - elapsed);
                }
                self.throttle_last_time = Instant::now();
                self.throttle_last_size = self.copied_size;
            }
        }

        !self.cancel.load(Ordering::Relaxed)
    }

    /// Copia el fichero en curso. `false` si falló (el error ya se notificó).
    pub fn do_copy(&mut self) -> bool {
        let f = match self.file_list.items.front_mut() {
            Some(f) => {
                f.copy_try_count += 1;
                f.clone()
            }
            None => return true,
        };
        let src = self.src_full(&f);
        let dest = self.dest_full(&f);
        let restart = std::mem::take(&mut self.restart_retry);
        let resume = self.current.next_action == CopyAction::Retry && !restart;
        self.resuming = resume;
        self.current.copied_size = 0;
        self.current.skipped_size = 0;

        self.defer_flush = !self.mode_of(f.base_list_id).is_move;
        let res = self.copy_file_inner(&src, &dest, f.src_size, resume);
        self.current.next_action = CopyAction::NextFile;
        match res {
            Ok(()) => true,
            Err(e) => {
                // si no se llegó a abrir el destino, un reintento no puede «reanudar» lo que
                // hubiera allí de antes: mezclaría dos ficheros distintos
                let restart = !self.dest_opened && !self.resuming;
                self.copy_error(&e);
                self.restart_retry = restart && self.current.next_action == CopyAction::Retry;
                false
            }
        }
    }

    /// ¿Se aplican las optimizaciones USB al copiar hacia `dest`? En modo automático el
    /// resultado de la detección se recuerda por volumen.
    fn usb_active_for(&mut self, dest: &Path) -> bool {
        match self.usb_mode {
            UsbMode::Off => false,
            UsbMode::Always => true,
            UsbMode::Auto => {
                let vol = fsops::volume_name(dest);
                if let Some(&v) = self.usb_cache.get(&vol) {
                    return v;
                }
                let v = fsops::is_usb_volume(dest);
                self.usb_cache.insert(vol, v);
                v
            }
        }
    }

    /// Escribe un bloque en el destino y avanza el progreso. Con E/S alineada (`align`) la
    /// longitud se redondea hacia arriba a [`IO_ALIGN`] rellenando con ceros; quien llama debe
    /// recortar el fichero a su tamaño real al terminar (`padded` avisa de que hubo relleno).
    /// `Ok(false)` = abortar el fichero (cancelado o saltado).
    #[allow(clippy::too_many_arguments)]
    fn write_block(
        &mut self,
        dfile: &mut File,
        blk: &mut Block,
        align: bool,
        src: &Path,
        dest: &Path,
        src_size: i64,
        padded: &mut bool,
    ) -> io::Result<bool> {
        let n = blk.len();
        let wlen = if align { round_up(n) } else { n };
        if wlen > n {
            blk.zero_tail(wlen);
            *padded = true;
        }
        dfile.write_all(blk.head(wlen))?;
        self.current.copied_size += n as i64;
        self.copied_size += n as i64;
        Ok(self.progress_tick(src, dest, src_size))
    }

    fn copy_file_inner(
        &mut self,
        src: &Path,
        dest: &Path,
        src_size: i64,
        resume: bool,
    ) -> io::Result<()> {
        let usb = self.usb_active_for(dest);
        self.dest_opened = false;
        self.wait_stuck_readers();

        // pequeños por tandas: si ya está en RAM, solo queda escribirlo
        let batched = self.ram_boost && !self.skip_bad_files && !resume;
        if batched && src_size > 0 && src_size <= SMALL_FILE {
            if let Some(loaded) = self.take_prefetched(src, src_size) {
                return self.write_prefetched(src, dest, src_size, loaded, usb);
            }
        }

        let depth = if usb {
            self.usb_queue_depth.max(1)
        } else if self.buffer_size >= 64 * 1024 && src_size as u64 >= LARGE_FILE {
            LARGE_QUEUE_DEPTH
        } else {
            MAX_WAITING_IO
        };
        // búfer inteligente: más bloques en vuelo si sobra memoria (no con un disco dañado)
        let reserved = if self.ram_boost && !self.skip_bad_files {
            let block = if usb {
                self.usb_block_size
            } else if self.buffer_size >= 64 * 1024 && src_size as u64 >= LARGE_FILE {
                self.buffer_size.max(LARGE_BLOCK)
            } else {
                self.buffer_size.max(4096)
            };
            ram::reserve(src_size.max(0) as u64, round_up(block))
        } else {
            None
        };
        let depth = reserved.as_ref().map_or(depth, |r| r.blocks().max(depth));
        // Todo acceso al origen va en otro hilo: así una lectura colgada no detiene al copiador.
        let (tx, rx) = sync_channel::<ReadMsg>(depth);
        let (plan_tx, plan_rx) = sync_channel::<ReadPlan>(1);
        // los bloques ya usados vuelven al lector por aquí y se reutilizan
        let (free_tx, free_rx) = channel::<Block>();
        let path = src.to_path_buf();
        let reader = thread::spawn(move || {
            if let Err(e) = read_source(&path, &tx, &plan_rx, &free_rx, depth + 2) {
                let _ = tx.send(ReadMsg::Failed(e));
            }
        });
        let timed_out = || {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "el disco dejó de responder: fichero saltado / drive stopped responding",
            )
        };
        let src_modified = match self.wait_read(&rx) {
            Wait::Got(ReadMsg::Opened(t)) => t,
            Wait::Got(ReadMsg::Failed(e)) => return Err(e),
            other => {
                cancel_blocked_io(&reader);
                self.stuck.push(reader);
                return match other {
                    Wait::Abort => Ok(()),
                    _ => Err(timed_out()),
                };
            }
        };

        // quitar atributos del destino (p. ej. solo lectura) para poder escribirlo
        let _ = fsops::clear_attributes(dest);

        // E/S directa (sin caché del sistema y con escritura al medio): solo con las
        // optimizaciones USB. Si el destino no la admite, se abre de forma normal.
        // «pequeño» llega hasta 1 MiB, salvo que se hayan pedido bloques de menos de 64 KiB
        let block = if usb {
            self.usb_block_size
        } else {
            self.buffer_size.max(4096)
        };
        let small_limit = if block >= 64 * 1024 {
            SMALL_FILE as u64
        } else {
            block as u64
        };
        let small = src_size as u64 <= small_limit;
        // quien pide bloques de menos de 64 KiB los conserva
        let large = !usb && self.buffer_size >= 64 * 1024 && src_size as u64 >= LARGE_FILE;
        let direct = large || (usb && self.usb_unbuffered && !small);
        let (mut dfile, align) = if direct {
            match fsops::open_dest(dest, resume, true) {
                Ok(f) => (f, true),
                Err(_) => (fsops::open_or_replace_dest(dest, resume)?, false),
            }
        } else {
            (fsops::open_or_replace_dest(dest, resume)?, false)
        };

        self.dest_opened = true;
        let mut skipped = 0i64;
        if resume {
            skipped = (dfile.metadata()?.len() as i64).min(src_size);
            if align && skipped < src_size {
                // la E/S directa solo escribe en posiciones alineadas: se repite el trozo
                // que quedó a medias
                skipped -= skipped % IO_ALIGN as i64;
            }
            self.current.skipped_size = skipped;
            self.skipped_size += skipped;
        }

        // reservar el tamaño final (menos fragmentación)
        // (en los pequeños no compensa: es una operación más por fichero)
        // En FAT/FAT32 reservar escribe antes todo el fichero con ceros: parece colgado
        if resume || (!small && !fsops::zero_fills_on_extend(dest)) {
            dfile.set_len(src_size as u64)?;
            self.front_reserved = true;
        }
        dfile.seek(SeekFrom::Start(skipped as u64))?;

        let mut result: io::Result<()> = Ok(());
        let mut padded = false;

        let mut abandoned = false;
        if src_size > 0 && skipped < src_size {
            let remaining = (src_size - skipped) as u64;
            let bufsize = if usb {
                block_size_for(self.usb_block_size, align)
            } else if large {
                block_size_for(self.buffer_size.max(LARGE_BLOCK), align)
            } else {
                self.buffer_size.max(4096)
            };
            // en un disco inestable, bloques más pequeños: avanza más fino y fuerza menos
            let bufsize = if self.skip_bad_files && self.bad_block_size > 0 {
                bufsize.min(block_size_for(self.bad_block_size, align))
            } else {
                bufsize
            };
            // un fichero pequeño se lee de una vez
            let chunk = if remaining <= (bufsize as u64).max(small_limit) {
                remaining as usize
            } else {
                bufsize
            };
            let _ = plan_tx.send(ReadPlan {
                offset: skipped as u64,
                len: remaining,
                chunk,
                align,
            });
            let mut left = remaining;
            while left > 0 {
                match self.wait_read(&rx) {
                    Wait::Got(ReadMsg::Data(mut blk)) => {
                        left = left.saturating_sub(blk.len() as u64);
                        let r = self.write_block(
                            &mut dfile,
                            &mut blk,
                            align,
                            src,
                            dest,
                            src_size,
                            &mut padded,
                        );
                        let _ = free_tx.send(blk);
                        match r {
                            Ok(true) => {}
                            Ok(false) => break,
                            Err(e) => {
                                result = Err(e);
                                break;
                            }
                        }
                    }
                    Wait::Got(ReadMsg::Failed(e)) => {
                        result = Err(e);
                        break;
                    }
                    Wait::Got(ReadMsg::Opened(_)) => {}
                    Wait::Abort => {
                        abandoned = true;
                        break;
                    }
                    Wait::TimedOut => {
                        abandoned = true;
                        result = Err(timed_out());
                        break;
                    }
                    Wait::Closed => {
                        result = Err(io::Error::other("la lectura se interrumpió"));
                        break;
                    }
                }
            }
        }
        // desbloquea al lector si seguía esperando (orden, bloque o hueco en el canal)
        drop(plan_tx);
        drop(rx);
        drop(free_tx);
        if abandoned {
            cancel_blocked_io(&reader);
            self.stuck.push(reader);
        } else {
            let _ = reader.join();
        }

        // Si quedó incompleta, el fichero termina donde se dejó de escribir
        // (así se puede reanudar después). Con E/S alineada, además, hay que quitar el
        // relleno de la última escritura.
        let done = self.current.copied_size + self.current.skipped_size;
        if done < src_size || padded {
            let r = dfile.set_len(done as u64);
            if padded && result.is_ok() {
                if let Err(e) = r {
                    result = Err(e);
                }
            }
        }

        if result.is_ok() {
            result = self.finish_file(dest, dfile, src_modified, usb, small);
        }
        if result.is_ok() && done >= src_size {
            self.stalls = 0;
        }
        result
    }

    /// El contenido de `src` desde la tanda en curso, o empezando una nueva en él.
    fn take_prefetched(&mut self, src: &Path, src_size: i64) -> Option<Loaded> {
        if !self.prefetch.as_ref().is_some_and(|p| p.contains(src)) {
            self.prefetch = None;
            self.prefetch = self.start_batch(src);
        }
        let batch = self.prefetch.as_mut()?;
        let loaded = batch.take(src, &self.cancel);
        if batch.is_empty() {
            self.prefetch = None;
        }
        loaded.filter(|(_, data)| data.len() as i64 == src_size)
    }

    /// Carga los pequeños seguidos de la cola, empezando por `first`.
    fn start_batch(&self, first: &Path) -> Option<Prefetch> {
        let reserved = ram::reserve(BATCH_BYTES as u64, 1024 * 1024)?;
        let budget = reserved.blocks() * 1024 * 1024;
        let mut bytes = 0usize;
        let files: Vec<(PathBuf, usize)> = self
            .file_list
            .items
            .iter()
            .filter(|f| !f.held)
            .take_while(|f| f.src_size <= SMALL_FILE)
            .filter(|f| f.src_size > 0)
            .take(BATCH_FILES)
            .take_while(|f| {
                bytes += f.src_size as usize;
                bytes <= budget
            })
            .map(|f| (self.src_full(f), f.src_size as usize))
            .collect();
        // con uno solo no se gana nada
        if files.len() < 2 || files[0].0 != first {
            return None;
        }
        Some(Prefetch::start(files, Some(reserved)))
    }

    /// Escribe un fichero pequeño que ya está en RAM.
    fn write_prefetched(
        &mut self,
        src: &Path,
        dest: &Path,
        src_size: i64,
        (modified, mut data): Loaded,
        usb: bool,
    ) -> io::Result<()> {
        let _ = fsops::clear_attributes(dest);
        let mut dfile = fsops::open_or_replace_dest(dest, false)?;
        self.dest_opened = true;
        let mut padded = false;
        if let Err(e) = self.write_block(
            &mut dfile,
            &mut data,
            false,
            src,
            dest,
            src_size,
            &mut padded,
        ) {
            let _ = dfile.set_len(self.current.copied_size as u64);
            return Err(e);
        }
        self.finish_file(dest, dfile, modified, usb, true)?;
        self.stalls = 0;
        Ok(())
    }

    /// Fecha y vaciado de caché de un fichero recién copiado.
    fn finish_file(
        &mut self,
        dest: &Path,
        dfile: File,
        modified: Option<SystemTime>,
        usb: bool,
        small: bool,
    ) -> io::Result<()> {
        // copiar la fecha de modificación
        if let Some(t) = modified {
            if let Err(e) = dfile.set_modified(t) {
                let a = self.action_names.update_time.clone();
                self.generic_error(&a, dest, &e.to_string());
            }
        }
        // vaciar cachés para que quitar la memoria después sea seguro
        if usb && self.usb_flush {
            if small && self.defer_flush {
                self.unflushed.push((dest.to_path_buf(), dfile));
                if self.unflushed.len() >= FLUSH_BATCH {
                    self.flush_pending_files();
                }
            } else {
                dfile.sync_all()?;
            }
        }
        Ok(())
    }

    fn flush_pending_files(&mut self) {
        for (path, file) in std::mem::take(&mut self.unflushed) {
            if let Err(e) = file.sync_all() {
                let a = self.action_names.copy.clone();
                self.generic_error(&a, &path, &e.to_string());
            }
        }
    }

    /// Reordena los pendientes a partir de la posición `min` (el fichero en curso no se toca).
    fn sort_queue(&mut self, min: usize) {
        let order = self.sort_order;
        let items = self.file_list.items.make_contiguous();
        if min >= items.len() {
            return;
        }
        let tail = &mut items[min..];
        match order {
            SortOrder::Original => tail.sort_by_key(|f| f.id),
            SortOrder::SmallestFirst => tail.sort_by_key(|f| (f.src_size, f.id)),
            SortOrder::LargestFirst => tail.sort_by_key(|f| (std::cmp::Reverse(f.src_size), f.id)),
        }
    }

    // ------------------------------------------------- edición de la cola

    /// Los primeros `max` elementos pendientes (el primero es el que se copia/copiará).
    pub fn pending_items(&self, max: usize) -> Vec<PendingItem> {
        self.file_list
            .items
            .iter()
            .take(max)
            .map(|f| PendingItem {
                id: f.id,
                src: self.src_full(f),
                dest: self.dest_full(f),
                size: f.src_size,
                held: f.held,
            })
            .collect()
    }

    fn publish_pending(&mut self) {
        if self.events.wants_pending() {
            let items = self.pending_items(500);
            self.events.on_pending(&items);
        }
    }

    /// Aplica una orden de edición. Con `protect_front` el primer elemento (el que se está
    /// copiando) no se toca.
    pub fn apply(&mut self, cmd: QueueCmd, protect_front: bool) {
        let min = usize::from(protect_front);
        match cmd {
            QueueCmd::Remove(ids) => {
                let mut idx: Vec<usize> = self
                    .file_list
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(i, f)| *i >= min && ids.contains(&f.id))
                    .map(|(i, _)| i)
                    .collect();
                idx.sort_unstable_by(|a, b| b.cmp(a));
                for i in idx {
                    self.file_list.remove_at(i, true);
                }
            }
            QueueCmd::Hold { ids, hold } => {
                for f in self
                    .file_list
                    .items
                    .iter_mut()
                    .filter(|f| ids.contains(&f.id))
                {
                    f.held = hold;
                }
            }
            QueueCmd::Move { ids, to } => self.move_items(&ids, to, min),
            QueueCmd::Add { sources, dest } => {
                let mut base = BaseList::new();
                for s in sources {
                    if s.exists() {
                        base.push(BaseItem::from_path(s));
                    }
                }
                self.add_base_list(base, &dest);
                self.space_dirty = true;
                if self.sort_order != SortOrder::Original {
                    self.sort_queue(min);
                }
            }
            QueueCmd::Sort(order) => {
                self.sort_order = order;
                self.sort_queue(min);
            }
            QueueCmd::AddWithMode {
                sources,
                dest,
                mode,
            } => {
                // el modo se registra antes de listar, para la tanda que se va a crear
                self.list_modes.insert(self.last_base_list_id + 1, mode);
                self.apply(QueueCmd::Add { sources, dest }, protect_front);
            }
            QueueCmd::Save(path) => {
                let r = fs::File::create(&path).and_then(|f| {
                    let mut w = io::BufWriter::new(f);
                    self.save_to_stream(&mut w)?;
                    w.flush()
                });
                self.events
                    .on_list_io(true, &path, r.err().map(|e| e.to_string()));
            }
            QueueCmd::Load(path) => {
                let r = fs::File::open(&path)
                    .and_then(|f| self.load_from_stream(&mut io::BufReader::new(f)));
                self.space_dirty = true;
                self.events
                    .on_list_io(false, &path, r.err().map(|e| e.to_string()));
            }
        }
        self.publish_pending();
    }

    fn move_items(&mut self, ids: &[u64], to: MoveTo, min: usize) {
        let items = &mut self.file_list.items;
        let selected = |it: &FileItem| ids.contains(&it.id);
        match to {
            MoveTo::Up => {
                for i in min + 1..items.len() {
                    if selected(&items[i]) && !selected(&items[i - 1]) {
                        items.swap(i, i - 1);
                    }
                }
            }
            MoveTo::Down => {
                for i in (min..items.len().saturating_sub(1)).rev() {
                    if selected(&items[i]) && !selected(&items[i + 1]) {
                        items.swap(i, i + 1);
                    }
                }
            }
            MoveTo::Top | MoveTo::Bottom => {
                let mut moved = Vec::new();
                let mut rest = VecDeque::new();
                for (i, it) in std::mem::take(items).into_iter().enumerate() {
                    if i >= min && selected(&it) {
                        moved.push(it);
                    } else {
                        rest.push_back(it);
                    }
                }
                if to == MoveTo::Top {
                    for (k, it) in moved.into_iter().enumerate() {
                        rest.insert(min + k, it);
                    }
                } else {
                    rest.extend(moved);
                }
                *items = rest;
            }
        }
    }

    /// Consulta y aplica las órdenes de la cola (durante la copia: sin tocar el fichero en curso).
    fn poll_commands(&mut self, protect_front: bool) {
        for c in self.events.take_commands() {
            self.apply(c, protect_front);
        }
        // lo recién añadido se comprueba al momento; además, repaso periódico
        let due = self
            .space_check_interval
            .is_some_and(|t| self.last_space_check.elapsed() >= t);
        if self.space_dirty || due {
            self.check_free_space(protect_front);
        }
    }

    /// Antes de copiar el siguiente fichero: aplica órdenes y salta los elementos en pausa.
    /// Devuelve `false` si se cancela mientras todos los pendientes están en pausa.
    fn prepare_next(&mut self) -> bool {
        loop {
            let retry = self.current.next_action == CopyAction::Retry;
            self.poll_commands(retry);
            if self.cancel.load(Ordering::Relaxed) {
                return false;
            }
            if retry
                || self
                    .file_list
                    .items
                    .front()
                    .map(|f| !f.held)
                    .unwrap_or(true)
            {
                return true;
            }
            // el primero está en pausa: se adelanta el primero que no lo esté
            if let Some(pos) = self.file_list.items.iter().position(|f| !f.held) {
                if let Some(it) = self.file_list.items.remove(pos) {
                    self.file_list.items.push_front(it);
                }
                self.publish_pending();
                return true;
            }
            // todos en pausa: esperar a que alguien los reanude
            self.publish_pending();
            thread::sleep(Duration::from_millis(50));
        }
    }

    // ------------------------------------------------- bucle principal

    fn handle_pause(&self) {
        while self.pause.load(Ordering::Relaxed) && !self.cancel.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(DEFAULT_WAIT_MS));
        }
    }

    /// Ejecuta toda la copia (equivalente a `TCopyThread.Execute`).
    pub fn run(&mut self) -> RunSummary {
        self.throttle_last_time = Instant::now();
        self.throttle_last_size = self.copied_size;

        // altas hechas entre dos pasadas: antes de empezar, por si no cabe ninguna
        if self.space_dirty {
            self.check_free_space(false);
        }

        if self.first_copy() {
            loop {
                self.handle_pause();
                if !self.prepare_next() {
                    self.current.next_action = CopyAction::Cancel;
                    break;
                }
                // ninguno de los pendientes cabía: se termina sin darlo por cancelado
                if self.file_list.is_empty() {
                    self.current.next_action = CopyAction::NextFile;
                    break;
                }

                if self.manage_file_action(self.resume_no_age_verification) {
                    self.verify_or_create_dir(None);

                    // con miles de ficheros, publicar la lista en cada uno frena la copia
                    if self.file_list.items.len() <= 50
                        || self.last_publish.elapsed() >= Duration::from_millis(150)
                    {
                        self.last_publish = Instant::now();
                        self.publish_pending();
                    }

                    if let Some(f) = self.cur_file() {
                        let (s, d) = (self.src_full(&f), self.dest_full(&f));
                        let idx = self.copied_count + 1;
                        let total = self.file_list.total_count;
                        self.events.on_file_start(&s, &d, f.src_size, idx, total);
                    }

                    self.front_reserved = false;
                    let copy_error = !self.do_copy();
                    let src_size = self
                        .file_list
                        .items
                        .front()
                        .map(|f| f.src_size)
                        .unwrap_or(0);
                    let unfinished =
                        (self.current.copied_size + self.current.skipped_size) < src_size;

                    if !copy_error {
                        self.copy_attributes_and_security();
                        // mover y copiado completo -> se puede borrar el origen
                        let id = self.file_list.items.front().map(|f| f.base_list_id);
                        if id.is_some_and(|id| self.mode_of(id).is_move) && !unfinished {
                            self.delete_src_file();
                        }
                    }

                    // gestión de copias no terminadas
                    // En modo «disco con problemas» no se deja a medias un fichero saltado (parecería
                    // copiado), salvo que se vaya a reintentar. Si el destino no llegó a abrirse,
                    // lo que haya allí es de antes y no se toca.
                    let discard_bad = copy_error
                        && self.skip_bad_files
                        && (self.current.next_action != CopyAction::Retry
                            || self.cancel.load(Ordering::Relaxed));
                    let keep_on_error =
                        copy_error && !discard_bad && self.dont_delete_on_copy_error;
                    if unfinished
                        && (self.delete_unfinished_copies || discard_bad)
                        && !keep_on_error
                        && (self.dest_opened || !self.skip_bad_files)
                    {
                        self.delete_dest_file();
                    }
                }

                if self.cancel.load(Ordering::Relaxed) {
                    self.current.next_action = CopyAction::Cancel;
                }
                if !self.next_copy() {
                    break;
                }
            }
        }

        let cancelled =
            self.current.next_action == CopyAction::Cancel || self.cancel.load(Ordering::Relaxed);
        if !cancelled {
            self.create_empty_dirs();
            // solo borra las carpetas de las tandas que se movían
            self.delete_src_dirs();
        }

        self.prefetch = None;
        self.flush_pending_files();

        RunSummary {
            copied_count: self.copied_count,
            copied_size: self.copied_size,
            skipped_size: self.skipped_size,
            cancelled,
        }
    }
}

/// Lee hasta llenar `buf` o llegar al final del fichero.
fn read_full<R: Read>(r: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut total = 0;
    while total < buf.len() {
        match r.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(total)
}
