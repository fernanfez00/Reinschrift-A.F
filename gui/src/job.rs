//! Trabajos de copia: cada uno corre en su propio hilo con el motor `reinschrift`
//! y comparte su estado con la interfaz mediante `Arc<Shared>`.

use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use reinschrift::common::*;
use reinschrift::config::Config;
use reinschrift::copier::*;
use reinschrift::fsops;
use reinschrift::lists::{BaseItem, BaseList};
use reinschrift::usb::UsbMode;

use crate::pending;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Queued,
    Listing,
    Copying,
    Finished,
    Cancelled,
}

#[derive(Clone, Debug)]
pub struct JobSpec {
    pub sources: Vec<PathBuf>,
    pub dest: PathBuf,
    pub is_move: bool,
    /// Lista de copia `.scl` a cargar en lugar de `sources`.
    pub list_file: Option<PathBuf>,
}

impl JobSpec {
    pub fn title(&self) -> String {
        let first = self
            .sources
            .first()
            .or(self.list_file.as_ref())
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if self.sources.len() > 1 {
            format!("{} (+{})", first, self.sources.len() - 1)
        } else {
            first
        }
    }
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    /// Tiempo transcurrido desde el inicio, `mm:ss`.
    pub at: String,
    pub action: String,
    pub target: PathBuf,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum Prompt {
    Collision(CollisionInfo),
    Error(CopyErrorInfo),
    DiskSpace(Vec<DiskSpaceWarningVolume>),
}

#[derive(Clone, Debug)]
pub enum Answer {
    Collision {
        action: CollisionAction,
        new_name: Option<String>,
        all: bool,
    },
    Error {
        action: CopyErrorAction,
        all: bool,
    },
    DiskSpace(bool),
}

/// Políticas que se aplican sin preguntar (se pueden cambiar mientras se copia).
#[derive(Clone, Copy, Debug)]
pub struct Policies {
    /// `None` = preguntar.
    pub collision: CollisionAction,
    /// `None` = preguntar.
    pub error: CopyErrorAction,
}

/// Aviso del resultado de guardar/cargar una lista.
#[derive(Clone, Debug)]
pub struct ListNotice {
    pub saved: bool,
    pub path: PathBuf,
    pub error: Option<String>,
}

/// Órdenes pendientes para el hilo de copia. Al terminar se *cierra*: a partir de ahí ya no
/// acepta nada y quien quiera añadir archivos debe crear una copia nueva.
#[derive(Default)]
pub struct CmdQueue {
    pub items: Vec<QueueCmd>,
    pub closed: bool,
}

/// Estado visible para la interfaz.
#[derive(Debug)]
pub struct Inner {
    pub phase: Phase,
    pub listing_dir: String,
    pub current_src: PathBuf,
    pub current_dest: PathBuf,
    pub file_size: i64,
    pub file_done: i64,
    /// El fichero en curso ya tiene su sitio reservado en el destino.
    pub file_reserved: bool,
    pub total_size: i64,
    /// Copiado + omitido (reanudado) hasta ahora.
    pub total_done: i64,
    pub files_done: u32,
    pub files_total: u32,
    /// Velocidad media suavizada (bytes/s).
    pub speed: f64,
    pub started: Option<Instant>,
    pub finished: Option<Instant>,
    pub log: Vec<LogEntry>,
    /// Entradas heredadas de tandas anteriores de esta misma copia (no cuentan como errores nuevos).
    pub log_base: usize,
    pub prompt: Option<Prompt>,
    pub answer: Option<Answer>,
    pub pending: Vec<PendingItem>,
    pub summary: Option<RunSummary>,
    /// Muestras de velocidad (bytes/s) cada ~500 ms, para la gráfica.
    pub speed_hist: VecDeque<f32>,
    pub peak_speed: f64,
    pub notices: Vec<ListNotice>,
    /// Nombre de la unidad de destino («YUNI 2 (G:)»).
    pub dest_label: String,
}

pub struct Shared {
    pub cancel: Arc<AtomicBool>,
    pub pause: Arc<AtomicBool>,
    pub throttle_on: AtomicBool,
    pub throttle_kb: AtomicI64,
    pub skip: AtomicBool,
    /// Quitar esta copia de la lista al terminar sin errores.
    pub auto_close: AtomicBool,
    pub cmds: Mutex<CmdQueue>,
    pub policies: Mutex<Policies>,
    pub inner: Mutex<Inner>,
    pub cv: Condvar,
}

impl Shared {
    fn new(cfg: &Config) -> Shared {
        let (throttle_on, throttle_kb) = (cfg.throttle_enabled, cfg.throttle_speed_limit as i64);
        Shared {
            skip: AtomicBool::new(false),
            auto_close: AtomicBool::new(false),
            cmds: Mutex::new(CmdQueue::default()),
            policies: Mutex::new(Policies {
                collision: cfg.collision_action,
                error: cfg.copy_error_action,
            }),
            cancel: Arc::new(AtomicBool::new(false)),
            pause: Arc::new(AtomicBool::new(false)),
            throttle_on: AtomicBool::new(throttle_on),
            throttle_kb: AtomicI64::new(throttle_kb.max(1)),
            inner: Mutex::new(Inner {
                phase: Phase::Queued,
                listing_dir: String::new(),
                current_src: PathBuf::new(),
                current_dest: PathBuf::new(),
                file_size: 0,
                file_done: 0,
                file_reserved: false,
                total_size: 0,
                total_done: 0,
                files_done: 0,
                files_total: 0,
                speed: 0.0,
                started: None,
                finished: None,
                log: Vec::new(),
                log_base: 0,
                prompt: None,
                answer: None,
                pending: Vec::new(),
                summary: None,
                speed_hist: VecDeque::new(),
                peak_speed: 0.0,
                dest_label: String::new(),
                notices: Vec::new(),
            }),
            cv: Condvar::new(),
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        // un pánico en otro hilo no debe tumbar la interfaz
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// La interfaz responde a la pregunta pendiente.
    pub fn answer(&self, a: Answer) {
        let mut g = self.lock();
        g.answer = Some(a);
        drop(g);
        self.cv.notify_all();
    }

    /// Encola una orden de edición de la cola (la aplica el hilo de copia).
    pub fn send(&self, cmd: QueueCmd) {
        let _ = self.try_send(cmd);
    }

    /// Como `send`, pero devuelve `false` si la copia ya terminó y no puede aceptar más.
    pub fn try_send(&self, cmd: QueueCmd) -> bool {
        let mut g = self.cmds.lock().unwrap_or_else(|e| e.into_inner());
        if g.closed {
            return false;
        }
        g.items.push(cmd);
        true
    }

    pub fn policies(&self) -> Policies {
        *self.policies.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_policies(&self, f: impl FnOnce(&mut Policies)) {
        f(&mut self.policies.lock().unwrap_or_else(|e| e.into_inner()));
    }

    pub fn request_cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.pause.store(false, Ordering::Relaxed);
        self.cv.notify_all();
    }
}

pub struct Job {
    pub id: u64,
    pub spec: JobSpec,
    pub shared: Arc<Shared>,
    pub started: bool,
}

pub type Repaint = Arc<dyn Fn() + Send + Sync>;

fn mmss(d: Duration) -> String {
    let s = d.as_secs();
    format!("{:02}:{:02}", s / 60, s % 60)
}

/// Eventos del motor hacia la interfaz.
struct GuiEvents {
    shared: Arc<Shared>,
    repaint: Repaint,
    last_sample: Instant,
    last_t: Instant,
    last_bytes: i64,
    last_ui: Instant,
    /// Lista de pendientes que se va guardando mientras se copia.
    autosave: Option<PathBuf>,
    last_save: Instant,
}

impl GuiEvents {
    fn log(&self, action: &str, target: &Path, text: &str) {
        let mut g = self.shared.lock();
        let at = g
            .started
            .map(|t| mmss(t.elapsed()))
            .unwrap_or_else(|| "00:00".into());
        g.log.push(LogEntry {
            at,
            action: action.to_string(),
            target: target.to_path_buf(),
            text: text.to_string(),
        });
        drop(g);
        (self.repaint)();
    }

    /// Publica una pregunta y espera la respuesta de la UI (o la cancelación).
    fn ask(&self, p: Prompt) -> Option<Answer> {
        let mut g = self.shared.lock();
        g.prompt = Some(p);
        g.answer = None;
        (self.repaint)();
        loop {
            if let Some(a) = g.answer.take() {
                g.prompt = None;
                return Some(a);
            }
            if self.shared.cancel.load(Ordering::Relaxed) {
                g.prompt = None;
                return None;
            }
            g = self
                .shared
                .cv
                .wait_timeout(g, Duration::from_millis(100))
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }
}

impl CopyEvents for GuiEvents {
    fn on_file_collision(&mut self, info: &CollisionInfo) -> CollisionDecision {
        let preset = self.shared.policies().collision;
        if preset != CollisionAction::None {
            return CollisionDecision::new(preset);
        }
        match self.ask(Prompt::Collision(info.clone())) {
            Some(Answer::Collision {
                action,
                new_name,
                all,
            }) => {
                // "aplicar a todos": se recuerda, salvo un nombre escrito a mano (solo vale para este)
                if all && new_name.is_none() {
                    self.shared.set_policies(|p| p.collision = action);
                }
                CollisionDecision { action, new_name }
            }
            _ => CollisionDecision::new(CollisionAction::Cancel),
        }
    }

    fn on_disk_space_warning(&mut self, volumes: &[DiskSpaceWarningVolume]) -> bool {
        let forced = matches!(
            self.ask(Prompt::DiskSpace(volumes.to_vec())),
            Some(Answer::DiskSpace(true))
        );
        // tras la pausa del aviso la velocidad medida no es representativa
        self.last_t = Instant::now();
        forced
    }

    fn on_copy_error(&mut self, info: &CopyErrorInfo) -> CopyErrorAction {
        self.log("copy", &info.src, &info.text);
        let preset = self.shared.policies().error;
        if preset != CopyErrorAction::None {
            return preset;
        }
        match self.ask(Prompt::Error(info.clone())) {
            Some(Answer::Error { action, all }) => {
                if all {
                    self.shared.set_policies(|p| p.error = action);
                }
                action
            }
            _ => CopyErrorAction::Cancel,
        }
    }

    fn on_generic_error(&mut self, action: &str, target: &Path, error: &str) {
        self.log(action, target, error);
    }

    fn on_recurse_progress(&mut self, dir: &Path) -> bool {
        if self.last_ui.elapsed() > Duration::from_millis(80) {
            self.last_ui = Instant::now();
            self.shared.lock().listing_dir = dir.to_string_lossy().into_owned();
            (self.repaint)();
        }
        !self.shared.cancel.load(Ordering::Relaxed)
    }

    fn throttle(&mut self) -> Option<(bool, i64)> {
        Some((
            self.shared.throttle_on.load(Ordering::Relaxed),
            self.shared.throttle_kb.load(Ordering::Relaxed),
        ))
    }

    fn wants_pending(&self) -> bool {
        true
    }

    fn on_pending(&mut self, items: &[PendingItem]) {
        self.shared.lock().pending = items.to_vec();
        (self.repaint)();
    }

    fn take_commands(&mut self) -> Vec<QueueCmd> {
        let mut g = self.shared.cmds.lock().unwrap_or_else(|e| e.into_inner());
        let mut cmds = std::mem::take(&mut g.items);
        // guardado periódico: sobrevive a un apagón o a que se saque la memoria
        if let Some(p) = &self.autosave {
            if self.last_save.elapsed() >= Duration::from_secs(10) {
                self.last_save = Instant::now();
                cmds.push(QueueCmd::Save(p.with_extension("tmp")));
            }
        }
        cmds
    }

    fn skip_current(&mut self) -> bool {
        self.shared.skip.swap(false, Ordering::Relaxed)
    }

    fn on_list_io(&mut self, saved: bool, path: &Path, error: Option<String>) {
        // el guardado automático es silencioso
        if let Some(p) = &self.autosave {
            if saved && path == p.with_extension("tmp") {
                if error.is_none() {
                    let _ = std::fs::rename(path, p);
                }
                return;
            }
        }
        self.shared.lock().notices.push(ListNotice {
            saved,
            path: path.to_path_buf(),
            error,
        });
        (self.repaint)();
    }

    fn on_file_start(&mut self, src: &Path, dest: &Path, size: i64, _index: u32, total: u32) {
        let mut g = self.shared.lock();
        g.current_src = src.to_path_buf();
        g.current_dest = dest.to_path_buf();
        g.file_size = size;
        g.file_done = 0;
        g.files_total = total;
        drop(g);
        (self.repaint)();
    }

    fn on_copy_progress(&mut self, p: &Progress<'_>) -> bool {
        // velocidad: media móvil exponencial sobre intervalos de >= 250 ms
        let dt = self.last_t.elapsed();
        if dt >= Duration::from_millis(250) {
            let delta = (p.total_copied - self.last_bytes).max(0) as f64;
            if dt < Duration::from_secs(2) {
                let inst = delta / dt.as_secs_f64();
                let mut g = self.shared.lock();
                g.speed = if g.speed <= 0.0 {
                    inst
                } else {
                    g.speed * 0.7 + inst * 0.3
                };
            }
            // tras una pausa larga el intervalo no es representativo: solo se reinicia
            self.last_t = Instant::now();
            self.last_bytes = p.total_copied;
        }
        if self.last_sample.elapsed() >= Duration::from_millis(500) {
            self.last_sample = Instant::now();
            let mut g = self.shared.lock();
            let sp = g.speed;
            g.speed_hist.push_back(sp as f32);
            while g.speed_hist.len() > 240 {
                g.speed_hist.pop_front();
            }
            if sp > g.peak_speed {
                g.peak_speed = sp;
            }
        }
        if self.last_ui.elapsed() >= Duration::from_millis(50) {
            self.last_ui = Instant::now();
            let mut g = self.shared.lock();
            g.file_done = p.file_copied + p.file_skipped;
            g.file_size = p.file_size;
            g.file_reserved = p.file_reserved;
            g.total_size = p.total_size;
            g.total_done = p.total_copied + p.total_skipped;
            g.files_done = p.files_done;
            g.files_total = p.files_total;
            drop(g);
            (self.repaint)();
        }
        true
    }
}

/// Parámetros de arranque de un trabajo.
#[derive(Clone)]
pub struct WorkerCfg {
    pub cfg: Config,
    pub actions: ActionNames,
    pub repaint: Repaint,
    /// Carpeta donde guardar las copias sin terminar (`None`: desactivado).
    pub pending_dir: Option<PathBuf>,
}

/// Etiqueta de unidad sin tocar el disco (hasta que el hilo de trabajo obtiene la real).
pub fn fallback_drive_label(dest: &Path) -> String {
    use std::path::Component;
    match dest.components().next() {
        Some(Component::Prefix(p)) => p.as_os_str().to_string_lossy().into_owned(),
        _ => dest.to_string_lossy().into_owned(),
    }
}

pub fn new_job(id: u64, spec: JobSpec, cfg: &Config) -> Job {
    let shared = Arc::new(Shared::new(cfg));
    shared.lock().dest_label = fallback_drive_label(&spec.dest);
    Job {
        id,
        spec,
        shared,
        started: false,
    }
}

/// ¿Dos carpetas de destino son la misma? (sin distinguir mayúsculas ni `\`/`/` finales en Windows)
pub fn same_dest(a: &Path, b: &Path) -> bool {
    fn norm(p: &Path) -> String {
        let s = p.to_string_lossy();
        let s = s.trim_end_matches(['\\', '/']);
        if cfg!(windows) {
            s.replace('/', "\\").to_lowercase()
        } else {
            s.to_string()
        }
    }
    norm(a) == norm(b)
}

/// ¿Las dos carpetas están en la misma unidad?
pub fn same_volume(a: &Path, b: &Path) -> bool {
    let va = fsops::volume_name(a);
    let vb = fsops::volume_name(b);
    same_dest(Path::new(&va), Path::new(&vb))
}

/// Lo que hay que medir para saber si una tanda nueva cabe.
pub struct SpaceRequest {
    /// `(orígenes, carpeta de destino)` aún sin contar por la copia.
    pub batches: Vec<(Vec<PathBuf>, PathBuf)>,
    /// Bytes que la copia en marcha todavía tiene que escribir en esa unidad.
    pub pending: i64,
}

/// Resultado de pedir una copia nueva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Added {
    /// Se creó una copia nueva.
    New(u64),
    /// Los archivos se añadieron a la cola de una copia ya existente hacia la misma unidad.
    Merged(u64),
    /// Una copia ya terminada hacia la misma unidad se reanudó con los archivos nuevos.
    Reused(u64),
}

/// Lanza el hilo de trabajo.
pub fn start(job: &mut Job, w: WorkerCfg) {
    job.started = true;
    let shared = job.shared.clone();
    let spec = job.spec.clone();
    let _ = thread::Builder::new()
        .name(format!("sc-job-{}", job.id))
        .spawn(move || run_job(shared, spec, w));
}

fn finish(shared: &Shared, phase: Phase, summary: Option<RunSummary>) {
    let mut g = shared.lock();
    g.phase = phase;
    g.finished = Some(Instant::now());
    g.summary = summary;
    g.prompt = None;
    g.pending.clear();
    g.speed = 0.0;
}

fn run_job(shared: Arc<Shared>, spec: JobSpec, w: WorkerCfg) {
    {
        let mut g = shared.lock();
        g.phase = Phase::Listing;
        g.started = Some(Instant::now());
    }
    (w.repaint)();

    // nombre de la unidad de destino; puede tardar (USB, red), por eso se hace aquí y no en la interfaz
    if spec.list_file.is_none() {
        let label = reinschrift::fsops::drive_display_name(&spec.dest);
        shared.lock().dest_label = label;
        (w.repaint)();
    }

    let events = GuiEvents {
        shared: shared.clone(),
        repaint: w.repaint.clone(),
        last_sample: Instant::now(),
        last_t: Instant::now(),
        last_bytes: 0,
        last_ui: Instant::now() - Duration::from_secs(1),
        autosave: None,
        last_save: Instant::now() - Duration::from_secs(60),
    };
    let mut copier = Copier::new(events);
    w.cfg.apply_to(&mut copier, spec.is_move);
    copier.action_names = w.actions.clone();
    if w.cfg.bad_disk_log {
        copier.skip_log = Some(crate::paths::skipped_log_file());
    }
    copier.space_check_interval = Some(Duration::from_secs(10));
    copier.set_handles(shared.cancel.clone(), shared.pause.clone());

    // --- preparar la lista
    let ok = if let Some(list) = &spec.list_file {
        match File::open(list).and_then(|f| copier.load_from_stream(&mut BufReader::new(f))) {
            Ok(()) => true,
            Err(e) => {
                copier.events.log("list", list, &e.to_string());
                false
            }
        }
    } else {
        let mut base = BaseList::new();
        for s in &spec.sources {
            if s.exists() {
                base.push(BaseItem::from_path(s));
            } else {
                copier.events.log("list", s, "no existe / does not exist");
            }
        }
        copier.add_base_list(base, &spec.dest)
    };

    if !ok || shared.cancel.load(Ordering::Relaxed) {
        finish(&shared, Phase::Cancelled, None);
        (w.repaint)();
        return;
    }

    // una lista recargada desde «pendientes» reutiliza su propio fichero
    let autosave = w
        .pending_dir
        .as_ref()
        .and_then(|dir| match &spec.list_file {
            Some(l) => l.starts_with(dir).then(|| l.clone()),
            None => {
                std::fs::create_dir_all(dir).ok()?;
                let label = shared.lock().dest_label.clone();
                Some(pending::new_path(dir, &label, &spec.dest))
            }
        });
    if let Some(p) = &autosave {
        save_pending(&copier, p, &spec);
        copier.events.autosave = Some(p.clone());
        copier.events.last_save = Instant::now();
    }

    if !copier.verify_free_space() {
        finish(&shared, Phase::Cancelled, None);
        (w.repaint)();
        return;
    }

    {
        let mut g = shared.lock();
        g.total_size = copier.file_list.total_size;
        g.files_total = copier.file_list.total_count;
        g.phase = Phase::Copying;
        g.listing_dir.clear();
    }
    (w.repaint)();

    let mut summary = copier.run();
    // Archivos añadidos mientras terminaba la copia (mismo destino): se atienden antes de cerrar la cola.
    loop {
        let cmds = {
            let mut g = shared.cmds.lock().unwrap_or_else(|e| e.into_inner());
            if g.items.is_empty() || summary.cancelled {
                g.closed = true;
                break;
            }
            std::mem::take(&mut g.items)
        };
        for c in cmds {
            copier.apply(c, false);
        }
        if copier.file_list.is_empty() {
            continue;
        }
        summary = copier.run();
    }
    if let Some(p) = &autosave {
        let errors: Vec<String> = {
            let g = shared.lock();
            g.log[g.log_base..]
                .iter()
                .map(|e| format!("ERROR {}: {}", e.target.display(), e.text))
                .collect()
        };
        if summary.cancelled {
            save_pending(&copier, p, &spec);
        } else if errors.is_empty() {
            pending::remove(p);
        } else {
            // los que fallaron ya salieron de la cola: queda la lista inicial y el detalle
            pending::write_text(p, &spec, &errors);
        }
    }
    {
        let mut g = shared.lock();
        g.total_done = g.total_size;
        g.file_done = g.file_size;
        g.files_done = summary.copied_count;
    }
    let phase = if summary.cancelled {
        Phase::Cancelled
    } else {
        Phase::Finished
    };
    finish(&shared, phase, Some(summary));
    (w.repaint)();
}

/// Guarda lo que queda por copiar (`.scl`) y su versión legible.
fn save_pending(copier: &Copier<GuiEvents>, path: &Path, spec: &JobSpec) {
    let mut data = Vec::new();
    if copier.save_to_stream(&mut data).is_err() {
        return;
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, data).is_ok() {
        let _ = std::fs::rename(tmp, path);
    }
    let lines: Vec<String> = copier
        .pending_items(usize::MAX)
        .iter()
        .map(|f| format!("{} -> {}", f.src.display(), f.dest.display()))
        .collect();
    pending::write_text(path, spec, &lines);
}

impl Inner {
    pub fn fraction(&self) -> f32 {
        if self.total_size > 0 {
            (self.total_done as f64 / self.total_size as f64).clamp(0.0, 1.0) as f32
        } else if self.files_total > 0 {
            (self.files_done as f32 / self.files_total as f32).clamp(0.0, 1.0)
        } else if matches!(self.phase, Phase::Finished) {
            1.0
        } else {
            0.0
        }
    }

    /// Tiempo restante estimado.
    pub fn eta(&self) -> Option<Duration> {
        if self.speed < 1.0 || self.phase != Phase::Copying {
            return None;
        }
        let remaining = (self.total_size - self.total_done).max(0) as f64;
        Some(Duration::from_secs_f64(remaining / self.speed))
    }

    pub fn elapsed(&self) -> Duration {
        match (self.started, self.finished) {
            (Some(s), Some(f)) => f.duration_since(s),
            (Some(s), None) => s.elapsed(),
            _ => Duration::ZERO,
        }
    }

    pub fn has_errors(&self) -> bool {
        self.log.len() > self.log_base
    }
}

/// `1:05:09` / `05:09`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn format_duration(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

/// Gestor de trabajos: cola y lanzamiento según el máximo de copias simultáneas.
#[derive(Default)]
pub struct JobManager {
    pub jobs: Vec<Job>,
    next_id: u64,
    /// Volúmenes ya consultados para saber si son USB (se vacía al quedar la cola sin esperas).
    usb_cache: HashMap<String, bool>,
    /// Volumen de cada destino: consultarlo puede tardar en un disco externo dormido y `pump`
    /// se llama desde el hilo de la interfaz.
    volume_cache: HashMap<PathBuf, String>,
}

impl JobManager {
    pub fn add(&mut self, spec: JobSpec, cfg: &Config) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.jobs.push(new_job(id, spec, cfg));
        id
    }

    /// Qué comprobar antes de añadir `spec`. Hay que llamarlo **antes** de `add_or_merge`.
    pub fn space_request(&self, spec: &JobSpec) -> SpaceRequest {
        let mut batches = Vec::new();
        let mut pending = 0;
        let active = self.jobs.iter().find(|j| {
            j.spec.list_file.is_none() && !is_done(j) && same_volume(&j.spec.dest, &spec.dest)
        });
        if let Some(j) = active {
            let g = j.shared.lock();
            if matches!(g.phase, Phase::Queued | Phase::Listing) {
                // todavía no ha contado nada: se mide todo junto
                batches.push((j.spec.sources.clone(), j.spec.dest.clone()));
                let cmds = j.shared.cmds.lock().unwrap_or_else(|e| e.into_inner());
                for c in &cmds.items {
                    if let QueueCmd::AddWithMode { sources, dest, .. } = c {
                        batches.push((sources.clone(), dest.clone()));
                    }
                }
            } else {
                let reserved = if g.file_reserved {
                    (g.file_size - g.file_done).max(0)
                } else {
                    0
                };
                pending = (g.total_size - g.total_done - reserved).max(0);
            }
        }
        batches.push((spec.sources.clone(), spec.dest.clone()));
        SpaceRequest { batches, pending }
    }

    /// Si en la lista ya hay una copia hacia la **misma unidad**, los archivos nuevos van a su
    /// cola en vez de abrir otra pestaña, aunque vengan de otra unidad o vayan a otra carpeta.
    /// Si esa copia ya terminó (o se canceló), se reanuda con los archivos nuevos.
    /// Cada tanda conserva su carpeta de destino y su modo (copiar o mover).
    pub fn add_or_merge(&mut self, spec: JobSpec, cfg: &Config) -> Added {
        if spec.list_file.is_some() {
            return Added::New(self.add(spec, cfg));
        }
        let matches = |j: &Job| j.spec.list_file.is_none() && same_volume(&j.spec.dest, &spec.dest);
        let active = self.jobs.iter().position(|j| matches(j) && !is_done(j));
        if let Some(i) = active {
            let j = &mut self.jobs[i];
            let same_job_settings =
                j.spec.is_move == spec.is_move && same_dest(&j.spec.dest, &spec.dest);
            if !j.started && same_job_settings {
                for s in &spec.sources {
                    if !j.spec.sources.contains(s) {
                        j.spec.sources.push(s.clone());
                    }
                }
                return Added::Merged(j.id);
            }
            let cmd = QueueCmd::AddWithMode {
                sources: spec.sources.clone(),
                dest: spec.dest.clone(),
                mode: cfg.list_mode(spec.is_move),
            };
            if j.shared.try_send(cmd) {
                return Added::Merged(j.id);
            }
            // la cola se acaba de cerrar: se reutiliza la misma entrada
            return Added::Reused(self.reuse(i, spec, cfg));
        }
        match self.jobs.iter().rposition(matches) {
            Some(i) => Added::Reused(self.reuse(i, spec, cfg)),
            None => Added::New(self.add(spec, cfg)),
        }
    }

    /// Sustituye una copia terminada por una tanda nueva en el mismo sitio de la lista.
    /// Conserva el registro, el límite de velocidad y «cerrar al terminar»; las respuestas
    /// «a todos» (sobrescribir, omitir…) no se heredan.
    fn reuse(&mut self, index: usize, spec: JobSpec, cfg: &Config) -> u64 {
        let old = &self.jobs[index];
        let id = old.id;
        let job = new_job(id, spec, cfg);
        let (log, label) = {
            let g = old.shared.lock();
            (g.log.clone(), g.dest_label.clone())
        };
        {
            let mut g = job.shared.lock();
            g.log_base = log.len();
            g.log = log;
            g.dest_label = label;
        }
        let (from, to) = (&old.shared, &job.shared);
        for (a, b) in [
            (&from.throttle_on, &to.throttle_on),
            (&from.auto_close, &to.auto_close),
        ] {
            b.store(a.load(Ordering::Relaxed), Ordering::Relaxed);
        }
        to.throttle_kb
            .store(from.throttle_kb.load(Ordering::Relaxed), Ordering::Relaxed);
        self.jobs[index] = job;
        id
    }

    pub fn running(&self) -> usize {
        self.jobs
            .iter()
            .filter(|j| j.started && !is_done(j))
            .count()
    }

    pub fn queued(&self) -> usize {
        self.jobs.iter().filter(|j| !j.started).count()
    }

    /// Arranca trabajos en cola mientras haya hueco.
    ///
    /// Con las optimizaciones USB activas y "una sola copia por unidad USB" marcada, un trabajo
    /// espera si ya hay otro copiando hacia la misma unidad USB: varias escrituras a la vez en
    /// una memoria flash se estorban y bajan la velocidad total. Los trabajos hacia otras
    /// unidades no se ven afectados.
    pub fn pump(&mut self, max_parallel: usize, w: &WorkerCfg) {
        let max_parallel = if w.cfg.skip_bad_files && w.cfg.bad_disk_single_job {
            1
        } else {
            max_parallel.max(1)
        };
        let mut free = max_parallel.saturating_sub(self.running());
        if !self.jobs.iter().any(|j| !j.started) {
            self.usb_cache.clear();
            self.volume_cache.clear();
            return;
        }
        let serialize = w.cfg.usb_single_job && w.cfg.usb_mode != UsbMode::Off;
        let mut busy: Vec<String> = Vec::new();
        if serialize && free > 0 {
            let running: Vec<PathBuf> = self
                .jobs
                .iter()
                .filter(|j| j.started && !is_done(j))
                .map(|j| j.spec.dest.clone())
                .collect();
            for d in running {
                if let Some(v) = self.usb_volume(&d, w.cfg.usb_mode) {
                    busy.push(v);
                }
            }
        }
        for i in 0..self.jobs.len() {
            if self.jobs[i].started {
                continue;
            }
            if free == 0 {
                break;
            }
            if serialize {
                let dest = self.jobs[i].spec.dest.clone();
                if let Some(v) = self.usb_volume(&dest, w.cfg.usb_mode) {
                    if busy.contains(&v) {
                        continue; // otra copia ya escribe en esta unidad USB
                    }
                    busy.push(v);
                }
            }
            start(&mut self.jobs[i], w.clone());
            free -= 1;
        }
    }

    /// Volumen de `dest` si las optimizaciones USB se le aplican (siempre, o solo si es una
    /// unidad USB en modo automático). Los trabajos sin destino fijo no cuentan.
    fn usb_volume(&mut self, dest: &Path, mode: UsbMode) -> Option<String> {
        if dest.as_os_str().is_empty() || mode == UsbMode::Off {
            return None;
        }
        let vol = self
            .volume_cache
            .entry(dest.to_path_buf())
            .or_insert_with(|| fsops::volume_name(dest))
            .clone();
        let usb = mode == UsbMode::Always
            || *self
                .usb_cache
                .entry(vol.clone())
                .or_insert_with(|| fsops::is_usb_volume(dest));
        usb.then_some(vol)
    }

    /// Cancela un trabajo; si aún no había empezado, lo marca como cancelado.
    pub fn cancel(&mut self, id: u64) {
        if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
            if !j.started {
                j.started = true;
                finish(&j.shared, Phase::Cancelled, None);
            } else {
                j.shared.request_cancel();
            }
        }
    }

    pub fn cancel_all(&mut self) {
        let ids: Vec<u64> = self
            .jobs
            .iter()
            .filter(|j| !is_done(j))
            .map(|j| j.id)
            .collect();
        for id in ids {
            self.cancel(id);
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.jobs.retain(|j| j.id != id || !is_done(j));
    }
}

pub fn is_done(j: &Job) -> bool {
    matches!(j.shared.lock().phase, Phase::Finished | Phase::Cancelled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "reinschrift_gui_job_{}_{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn wait_done(j: &Job) {
        let t0 = Instant::now();
        while !is_done(j) {
            assert!(
                t0.elapsed() < Duration::from_secs(20),
                "el trabajo no terminó"
            );
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn wcfg(cfg: Config) -> WorkerCfg {
        WorkerCfg {
            cfg,
            actions: ActionNames::default(),
            repaint: Arc::new(|| {}),
            pending_dir: None,
        }
    }

    #[test]
    fn job_copies_and_reports_progress() {
        let d = tmp("copy");
        fs::create_dir_all(d.join("src/sub")).unwrap();
        fs::create_dir_all(d.join("dst")).unwrap();
        fs::write(d.join("src/a.bin"), vec![7u8; 500_000]).unwrap();
        fs::write(d.join("src/sub/b.txt"), b"hi").unwrap();

        let mut m = JobManager::default();
        let cfg = Config::default();
        let spec = JobSpec {
            sources: vec![d.join("src")],
            dest: d.join("dst"),
            is_move: false,
            list_file: None,
        };
        assert_eq!(spec.title(), "src");
        m.add(spec, &cfg);
        m.pump(1, &wcfg(cfg));
        wait_done(&m.jobs[0]);

        let g = m.jobs[0].shared.lock();
        assert_eq!(g.phase, Phase::Finished);
        assert_eq!(g.files_done, 2);
        assert!((g.fraction() - 1.0).abs() < 1e-6);
        assert!(!g.has_errors());
        drop(g);
        assert_eq!(fs::read(d.join("dst/src/a.bin")).unwrap().len(), 500_000);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn collision_prompt_blocks_until_answered() {
        let d = tmp("prompt");
        fs::create_dir_all(d.join("dst")).unwrap();
        fs::write(d.join("f.txt"), b"NEW").unwrap();
        fs::write(d.join("dst/f.txt"), b"OLD").unwrap();

        let mut m = JobManager::default();
        let cfg = Config::default(); // CollisionAction::None = preguntar
        m.add(
            JobSpec {
                sources: vec![d.join("f.txt")],
                dest: d.join("dst"),
                is_move: false,
                list_file: None,
            },
            &cfg,
        );
        m.pump(1, &wcfg(cfg));

        let sh = m.jobs[0].shared.clone();
        let t0 = Instant::now();
        loop {
            if matches!(sh.lock().prompt, Some(Prompt::Collision(_))) {
                break;
            }
            assert!(t0.elapsed() < Duration::from_secs(10));
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            fs::read(d.join("dst/f.txt")).unwrap(),
            b"OLD",
            "no se toca nada hasta responder"
        );
        sh.answer(Answer::Collision {
            action: CollisionAction::Overwrite,
            new_name: None,
            all: false,
        });
        wait_done(&m.jobs[0]);
        assert_eq!(fs::read(d.join("dst/f.txt")).unwrap(), b"NEW");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn cancel_while_prompting_and_queue_limits() {
        let d = tmp("cancel");
        fs::create_dir_all(d.join("dst")).unwrap();
        fs::write(d.join("f.txt"), b"NEW").unwrap();
        fs::write(d.join("dst/f.txt"), b"OLD").unwrap();
        fs::write(d.join("g.txt"), b"G").unwrap();

        let mut m = JobManager::default();
        let cfg = Config::default();
        let a = m.add(
            JobSpec {
                sources: vec![d.join("f.txt")],
                dest: d.join("dst"),
                is_move: false,
                list_file: None,
            },
            &cfg,
        );
        let b = m.add(
            JobSpec {
                sources: vec![d.join("g.txt")],
                dest: d.join("dst"),
                is_move: false,
                list_file: None,
            },
            &cfg,
        );
        m.pump(1, &wcfg(cfg));
        assert_eq!(m.running(), 1);
        assert_eq!(m.queued(), 1, "con máximo 1 la segunda espera");

        let sh = m.jobs[0].shared.clone();
        while sh.lock().prompt.is_none() {
            thread::sleep(Duration::from_millis(10));
        }
        m.cancel(a);
        wait_done(&m.jobs[0]);
        assert_eq!(sh.lock().phase, Phase::Cancelled);
        assert_eq!(fs::read(d.join("dst/f.txt")).unwrap(), b"OLD");

        // ahora sí arranca la segunda
        m.pump(1, &wcfg(Config::default()));
        wait_done(&m.jobs[1]);
        assert_eq!(fs::read(d.join("dst/g.txt")).unwrap(), b"G");
        m.remove(b);
        assert_eq!(m.jobs.len(), 1);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn durations() {
        assert_eq!(format_duration(Duration::from_secs(65)), "01:05");
        assert_eq!(format_duration(Duration::from_secs(3_725)), "1:02:05");
    }

    fn slow_cfg(kb: i32) -> Config {
        Config {
            throttle_enabled: true,
            throttle_speed_limit: kb,
            ..Config::default()
        }
    }

    #[test]
    fn same_destination_merges_into_the_running_copy() {
        let d = tmp("merge_running");
        fs::create_dir_all(d.join("dst")).unwrap();
        fs::write(d.join("a.bin"), vec![1u8; 600_000]).unwrap();
        fs::write(d.join("b.bin"), vec![2u8; 50_000]).unwrap();
        fs::write(d.join("c.bin"), vec![3u8; 50_000]).unwrap();

        let cfg = slow_cfg(300); // ~2 s para a.bin: da tiempo a añadir
        let mut m = JobManager::default();
        let spec = |f: &str| JobSpec {
            sources: vec![d.join(f)],
            dest: d.join("dst"),
            is_move: false,
            list_file: None,
        };
        let first = m.add_or_merge(spec("a.bin"), &cfg);
        assert!(matches!(first, Added::New(_)));
        m.pump(1, &wcfg(cfg.clone()));
        // se espera a que esté copiando
        let t0 = Instant::now();
        while m.jobs[0].shared.lock().phase != Phase::Copying {
            assert!(t0.elapsed() < Duration::from_secs(10));
            thread::sleep(Duration::from_millis(10));
        }
        // mismo destino (con y sin barra final): se suman a la cola de la misma copia
        let second = m.add_or_merge(spec("b.bin"), &cfg);
        let mut sp = spec("c.bin");
        sp.dest = PathBuf::from(format!("{}/", d.join("dst").display()));
        let third = m.add_or_merge(sp, &cfg);
        let id = m.jobs[0].id;
        assert_eq!(second, Added::Merged(id));
        assert_eq!(third, Added::Merged(id));
        assert_eq!(m.jobs.len(), 1, "no se abren copias nuevas");

        m.jobs[0].shared.throttle_on.store(false, Ordering::Relaxed); // acabar rápido
        wait_done(&m.jobs[0]);
        for f in ["a.bin", "b.bin", "c.bin"] {
            assert!(d.join("dst").join(f).exists(), "falta {f}");
        }
        assert_eq!(m.jobs[0].shared.lock().files_done, 3);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn same_volume_merges_even_when_moving_or_finished() {
        let d = tmp("merge_not");
        fs::create_dir_all(d.join("dst1")).unwrap();
        fs::create_dir_all(d.join("dst2")).unwrap();
        fs::write(d.join("a.bin"), vec![1u8; 400_000]).unwrap();
        fs::write(d.join("b.bin"), b"b").unwrap();

        let cfg = slow_cfg(200);
        let mut m = JobManager::default();
        let mk = |dst: &str, mv: bool| JobSpec {
            sources: vec![d.join("b.bin")],
            dest: d.join(dst),
            is_move: mv,
            list_file: None,
        };
        let a = m.add_or_merge(
            JobSpec {
                sources: vec![d.join("a.bin")],
                dest: d.join("dst1"),
                is_move: false,
                list_file: None,
            },
            &cfg,
        );
        assert!(matches!(a, Added::New(_)));
        assert!(
            matches!(m.add_or_merge(mk("dst2", false), &cfg), Added::Merged(_)),
            "otra carpeta de la misma unidad"
        );
        assert!(
            matches!(m.add_or_merge(mk("dst1", true), &cfg), Added::Merged(_)),
            "mover entra en la misma cola"
        );
        assert_eq!(m.jobs.len(), 1);

        // una copia terminada se reutiliza: no se abre otra pestaña
        for j in &m.jobs {
            j.shared.request_cancel();
        }
        m.pump(3, &wcfg(cfg.clone()));
        for j in &m.jobs {
            wait_done(j);
        }
        assert!(matches!(
            m.add_or_merge(mk("dst1", false), &cfg),
            Added::Reused(_)
        ));
        assert_eq!(m.jobs.len(), 1, "reutilizar no abre otra entrada");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn space_request_includes_what_the_queued_job_has_not_counted() {
        let cfg = Config::default();
        let mut m = JobManager::default();
        let d = tmp("space_request");
        let mk = |f: &str| JobSpec {
            sources: vec![d.join(f)],
            dest: d.clone(),
            is_move: false,
            list_file: None,
        };
        assert_eq!(m.space_request(&mk("a")).batches.len(), 1);
        m.add_or_merge(mk("a"), &cfg);
        let r = m.space_request(&mk("b"));
        assert_eq!((r.batches.len(), r.pending), (2, 0));
        {
            let mut g = m.jobs[0].shared.lock();
            g.phase = Phase::Copying;
            g.total_size = 1000;
            g.total_done = 300;
            g.file_size = 500;
            g.file_done = 100;
            g.file_reserved = true;
        }
        let r = m.space_request(&mk("b"));
        assert_eq!((r.batches.len(), r.pending), (1, 300));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn queued_job_absorbs_sources_before_starting() {
        let d = tmp("merge_queued");
        fs::create_dir_all(d.join("dst")).unwrap();
        fs::write(d.join("a.bin"), b"a").unwrap();
        fs::write(d.join("b.bin"), b"b").unwrap();
        let cfg = Config::default();
        let mut m = JobManager::default();
        let mk = |f: &str| JobSpec {
            sources: vec![d.join(f)],
            dest: d.join("dst"),
            is_move: false,
            list_file: None,
        };
        m.add_or_merge(mk("a.bin"), &cfg);
        let r = m.add_or_merge(mk("b.bin"), &cfg);
        assert!(matches!(r, Added::Merged(_)));
        assert_eq!(m.jobs.len(), 1);
        assert_eq!(m.jobs[0].spec.sources.len(), 2);
        // otra carpeta de la misma unidad: misma copia, sin mezclar las carpetas
        fs::create_dir_all(d.join("otra")).unwrap();
        let mut sp = mk("b.bin");
        sp.dest = d.join("otra");
        assert!(matches!(m.add_or_merge(sp, &cfg), Added::Merged(_)));
        assert_eq!(m.jobs.len(), 1);
        m.pump(1, &wcfg(cfg));
        wait_done(&m.jobs[0]);
        assert!(d.join("dst/a.bin").exists() && d.join("dst/b.bin").exists());
        assert!(d.join("otra/b.bin").exists());
        assert!(!d.join("otra/a.bin").exists());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn mixed_queue_only_deletes_what_was_moved() {
        let d = tmp("merge_mixed");
        for dir in ["dst", "copiar", "mover/sub"] {
            fs::create_dir_all(d.join(dir)).unwrap();
        }
        fs::write(d.join("copiar/a.bin"), b"a").unwrap();
        fs::write(d.join("mover/sub/b.bin"), b"b").unwrap();
        let cfg = Config::default();
        let spec = |f: &str, is_move: bool| JobSpec {
            sources: vec![d.join(f)],
            dest: d.join("dst"),
            is_move,
            list_file: None,
        };
        // en los dos órdenes: la copia nunca pierde su origen
        for move_first in [false, true] {
            fs::create_dir_all(d.join("mover/sub")).unwrap();
            fs::write(d.join("mover/sub/b.bin"), b"b").unwrap();
            let _ = fs::remove_dir_all(d.join("dst"));
            fs::create_dir_all(d.join("dst")).unwrap();
            let mut m = JobManager::default();
            let mut specs = [spec("copiar", false), spec("mover/sub", true)];
            if move_first {
                specs.reverse();
            }
            for s in specs {
                m.add_or_merge(s, &cfg);
            }
            assert_eq!(m.jobs.len(), 1);
            m.pump(1, &wcfg(cfg.clone()));
            wait_done(&m.jobs[0]);
            assert!(d.join("dst/copiar/a.bin").exists());
            assert!(d.join("dst/sub/b.bin").exists());
            assert!(d.join("copiar/a.bin").exists(), "lo copiado no se borra");
            assert!(!d.join("mover/sub").exists(), "lo movido sí");
        }
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn drive_label_is_known_while_copying() {
        let d = tmp("label");
        fs::create_dir_all(d.join("dst")).unwrap();
        fs::write(d.join("a.bin"), b"a").unwrap();
        let cfg = Config::default();
        let mut m = JobManager::default();
        m.add(
            JobSpec {
                sources: vec![d.join("a.bin")],
                dest: d.join("dst"),
                is_move: false,
                list_file: None,
            },
            &cfg,
        );
        assert!(
            !m.jobs[0].shared.lock().dest_label.is_empty(),
            "etiqueta provisional desde el principio"
        );
        m.pump(1, &wcfg(cfg));
        wait_done(&m.jobs[0]);
        assert!(!m.jobs[0].shared.lock().dest_label.is_empty());
        let _ = fs::remove_dir_all(d);
    }
}
