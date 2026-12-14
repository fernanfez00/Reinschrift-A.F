//! Envío a móviles (MTP) con cola propia.
//!
//! Sin enganches: la carpeta del teléfono se elige con el diálogo de Windows, los archivos se
//! sueltan sobre Reinschrift y se copian con el motor de Windows (`IFileOperation`).
//! La cola se guarda en disco. Si el móvil se desconecta, espera; el elemento que se cortó se
//! vuelve a copiar entero.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use eframe::egui;

#[derive(Default)]
struct State {
    /// Nombre interno (para Windows) y nombre visible de la carpeta del móvil.
    dest: String,
    dest_name: String,
    queue: VecDeque<PathBuf>,
    paused: bool,
    waiting: bool,
}

impl State {
    fn save(&self, file: &Path) {
        let mut text = format!("{}\n{}\n", self.dest, self.dest_name);
        for item in &self.queue {
            text.push_str(&item.to_string_lossy());
            text.push('\n');
        }
        let _ = std::fs::write(file, text);
    }

    fn load(file: &Path) -> State {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let mut lines = text.lines();
        State {
            dest: lines.next().unwrap_or_default().to_string(),
            dest_name: lines.next().unwrap_or_default().to_string(),
            queue: lines.filter(|l| !l.is_empty()).map(PathBuf::from).collect(),
            paused: false,
            waiting: false,
        }
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

fn queue_file() -> PathBuf {
    crate::paths::data_dir().join("mtp-cola.txt")
}

#[derive(Default)]
pub struct Panel {
    /// `true` mientras el panel está desplegado: lo que se suelte va al móvil.
    pub open: bool,
    state: Option<Arc<Mutex<State>>>,
}

impl Panel {
    fn state(&mut self) -> Arc<Mutex<State>> {
        let state = self.state.get_or_insert_with(|| {
            let state = Arc::new(Mutex::new(State::load(&queue_file())));
            let shared = state.clone();
            std::thread::spawn(move || worker(&shared));
            state
        });
        state.clone()
    }

    /// Añade archivos o carpetas a la cola del móvil.
    pub fn add(&mut self, items: Vec<PathBuf>) {
        let state = self.state();
        let mut s = lock(&state);
        s.queue.extend(items);
        s.save(&queue_file());
    }

    pub fn show(&mut self, ctx: &egui::Context, spanish: bool) {
        let t = |es: &'static str, en: &'static str| if spanish { es } else { en };
        let state = self.state();
        let mut pick = false;
        let window = egui::Window::new(t("Móvil (MTP)", "Phone (MTP)"))
            .default_width(280.0)
            .resizable(false);
        let shown = window.show(ctx, |ui| {
            let mut s = lock(&state);
            let before = (s.queue.len(), s.paused);
            if s.dest.is_empty() {
                ui.label(t("Elige la carpeta del móvil.", "Choose the phone folder."));
            } else {
                ui.strong(s.dest_name.as_str());
                ui.label(t("Suelta aquí los archivos.", "Drop files here."));
            }
            pick = ui.button(t("Elegir carpeta…", "Choose folder…")).clicked();
            ui.separator();
            if s.waiting {
                ui.label(t("Esperando al móvil…", "Waiting for the phone…"));
            } else if s.paused {
                ui.label(t("En pausa.", "Paused."));
            }
            egui::ScrollArea::vertical()
                .max_height(120.0)
                .show(ui, |ui| {
                    for item in &s.queue {
                        let name = item.file_name().unwrap_or_default();
                        ui.label(name.to_string_lossy().into_owned());
                    }
                });
            ui.horizontal(|ui| {
                let label = if s.paused {
                    t("Reanudar", "Resume")
                } else {
                    t("Pausar", "Pause")
                };
                if ui.button(label).clicked() {
                    s.paused = !s.paused;
                }
                if ui.button(t("Vaciar cola", "Clear queue")).clicked() {
                    s.queue.clear();
                }
            });
            if before != (s.queue.len(), s.paused) {
                s.save(&queue_file());
            }
        });
        self.open = shown.is_some_and(|r| r.inner.is_some());
        if pick {
            let shared = state.clone();
            std::thread::spawn(move || {
                if let Some((dest, name)) = sys::pick_folder() {
                    let mut s = lock(&shared);
                    s.dest = dest;
                    s.dest_name = name;
                    s.save(&queue_file());
                }
            });
        }
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

/// Copia los elementos de la cola de uno en uno.
fn worker(state: &Mutex<State>) {
    sys::init_thread();
    loop {
        let job = {
            let s = lock(state);
            match s.queue.front() {
                Some(item) if !s.paused && !s.dest.is_empty() => {
                    Some((item.clone(), s.dest.clone()))
                }
                _ => None,
            }
        };
        let Some((item, dest)) = job else {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        if !sys::available(&dest) {
            lock(state).waiting = true;
            std::thread::sleep(Duration::from_secs(3));
            continue;
        }
        lock(state).waiting = false;
        let copied = sys::copy(&item, &dest);
        let phone_present = copied || sys::available(&dest);
        let mut s = lock(state);
        if copied {
            // la cola pudo vaciarse mientras se copiaba
            if s.queue.front() == Some(&item) {
                s.queue.pop_front();
                s.save(&queue_file());
            }
        } else if phone_present {
            // error o cancelación con el móvil conectado: no insistir solo
            s.paused = true;
        }
    }
}

#[cfg(not(windows))]
mod sys {
    use std::path::Path;

    pub fn init_thread() {}
    pub fn pick_folder() -> Option<(String, String)> {
        None
    }
    pub fn available(_dest: &str) -> bool {
        false
    }
    pub fn copy(_item: &Path, _dest: &str) -> bool {
        false
    }
}

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::{null, null_mut};

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);

    const CLSID_FILE_OPERATION: Guid = Guid(
        0x3ad0_5575,
        0x8857,
        0x4850,
        [0x92, 0x77, 0x11, 0xb8, 0x5b, 0xdb, 0x8e, 0x09],
    );
    const IID_FILE_OPERATION: Guid = Guid(
        0x947a_ab5f,
        0x0a5c,
        0x4c13,
        [0xb4, 0xd6, 0x4b, 0xf7, 0x83, 0x6f, 0xc9, 0xf8],
    );
    const CLSID_OPEN_DIALOG: Guid = Guid(
        0xdc1c_5a9c,
        0xe88a,
        0x4dde,
        [0xa5, 0xa1, 0x60, 0xf8, 0x2a, 0x20, 0xae, 0xf7],
    );
    const IID_OPEN_DIALOG: Guid = Guid(
        0xd57c_7288,
        0xd4ad,
        0x4768,
        [0xbe, 0x02, 0x9d, 0x96, 0x95, 0x32, 0xd9, 0x60],
    );
    const IID_SHELL_ITEM: Guid = Guid(
        0x4382_6d1e,
        0xe718,
        0x42ee,
        [0xbc, 0x55, 0xa1, 0xe2, 0x61, 0xc3, 0x7b, 0xfe],
    );

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *const c_void, model: u32) -> i32;
        fn CoCreateInstance(
            clsid: *const Guid,
            outer: *mut c_void,
            context: u32,
            iid: *const Guid,
            object: *mut *mut c_void,
        ) -> i32;
        fn CoTaskMemFree(memory: *mut c_void);
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHCreateItemFromParsingName(
            path: *const u16,
            context: *mut c_void,
            iid: *const Guid,
            item: *mut *mut c_void,
        ) -> i32;
    }

    /// Puntero COM que se libera solo.
    struct Com(*mut c_void);

    impl Com {
        /// Función número `index` de la tabla virtual, con la firma `F`.
        unsafe fn method<F: Copy>(&self, index: usize) -> F {
            let table = *(self.0 as *const *const usize);
            std::mem::transmute_copy::<usize, F>(&*table.add(index))
        }
    }

    impl Drop for Com {
        fn drop(&mut self) {
            type Release = unsafe extern "system" fn(*mut c_void) -> u32;
            unsafe {
                let release: Release = self.method(2);
                release(self.0);
            }
        }
    }

    pub fn init_thread() {
        // COINIT_APARTMENTTHREADED
        unsafe { CoInitializeEx(null(), 2) };
    }

    fn create(clsid: &Guid, iid: &Guid) -> Option<Com> {
        let mut object = null_mut();
        let hr = unsafe { CoCreateInstance(clsid, null_mut(), 23, iid, &mut object) };
        (hr >= 0 && !object.is_null()).then(|| Com(object))
    }

    fn item(path: &[u16]) -> Option<Com> {
        let mut object = null_mut();
        let iid = &IID_SHELL_ITEM;
        let hr =
            unsafe { SHCreateItemFromParsingName(path.as_ptr(), null_mut(), iid, &mut object) };
        (hr >= 0 && !object.is_null()).then(|| Com(object))
    }

    /// `IShellItem::GetDisplayName`.
    fn name(item: &Com, kind: u32) -> Option<String> {
        type GetName = unsafe extern "system" fn(*mut c_void, i32, *mut *mut u16) -> i32;
        unsafe {
            let get: GetName = item.method(5);
            let mut text = null_mut();
            if get(item.0, kind as i32, &mut text) < 0 || text.is_null() {
                return None;
            }
            let mut len = 0;
            while *text.add(len) != 0 {
                len += 1;
            }
            let out = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
            CoTaskMemFree(text.cast());
            Some(out)
        }
    }

    /// Diálogo de Windows para elegir carpeta (admite las del móvil).
    pub fn pick_folder() -> Option<(String, String)> {
        type Show = unsafe extern "system" fn(*mut c_void, isize) -> i32;
        type SetOptions = unsafe extern "system" fn(*mut c_void, u32) -> i32;
        type GetResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        init_thread();
        let dialog = create(&CLSID_OPEN_DIALOG, &IID_OPEN_DIALOG)?;
        let folder = unsafe {
            let set_options: SetOptions = dialog.method(9);
            // FOS_PICKFOLDERS
            set_options(dialog.0, 0x20);
            let show: Show = dialog.method(3);
            if show(dialog.0, 0) < 0 {
                return None;
            }
            let get_result: GetResult = dialog.method(20);
            let mut object = null_mut();
            if get_result(dialog.0, &mut object) < 0 || object.is_null() {
                return None;
            }
            Com(object)
        };
        // SIGDN_DESKTOPABSOLUTEPARSING y SIGDN_NORMALDISPLAY
        let path = name(&folder, 0x8002_8000)?;
        let shown = name(&folder, 0)?;
        Some((path, shown))
    }

    fn wide(text: &std::ffi::OsStr) -> Vec<u16> {
        text.encode_wide().chain(Some(0)).collect()
    }

    pub fn available(dest: &str) -> bool {
        item(&wide(dest.as_ref())).is_some()
    }

    /// Copia un archivo o carpeta. `true` solo si terminó sin errores ni cancelación.
    pub fn copy(source: &Path, dest: &str) -> bool {
        type SetFlags = unsafe extern "system" fn(*mut c_void, u32) -> i32;
        type CopyItem = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *const u16,
            *mut c_void,
        ) -> i32;
        type Perform = unsafe extern "system" fn(*mut c_void) -> i32;
        type Aborted = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
        let Some(operation) = create(&CLSID_FILE_OPERATION, &IID_FILE_OPERATION) else {
            return false;
        };
        let source = item(&wide(source.as_os_str()));
        let folder = item(&wide(dest.as_ref()));
        let (Some(source), Some(folder)) = (source, folder) else {
            return false;
        };
        unsafe {
            // sin preguntas ni ventanas de error; la ventana de progreso de Windows sí se ve
            let set_flags: SetFlags = operation.method(5);
            set_flags(operation.0, 0x10 | 0x200 | 0x400);
            let copy_item: CopyItem = operation.method(16);
            if copy_item(operation.0, source.0, folder.0, null(), null_mut()) < 0 {
                return false;
            }
            let perform: Perform = operation.method(21);
            if perform(operation.0) < 0 {
                return false;
            }
            let aborted: Aborted = operation.method(22);
            let mut was_aborted = 0;
            aborted(operation.0, &mut was_aborted) >= 0 && was_aborted == 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_survives_a_restart() {
        let file = std::env::temp_dir().join(format!("rs-mtp-{}.txt", std::process::id()));
        let mut state = State {
            dest: "::{phone}".into(),
            dest_name: "Music".into(),
            ..State::default()
        };
        state.queue.push_back(PathBuf::from("a b.mp3"));
        state.save(&file);
        let back = State::load(&file);
        assert_eq!((back.dest.as_str(), back.dest_name.as_str()), ("::{phone}", "Music"));
        assert_eq!(back.queue, state.queue);
        let _ = std::fs::remove_file(file);
    }
}
