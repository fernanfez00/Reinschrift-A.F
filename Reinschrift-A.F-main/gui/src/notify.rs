//! Notificaciones flotantes de Windows (se ven aunque la ventana esté oculta o minimizada).

#[derive(Clone, Copy)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Level {
    Info,
    Warning,
    Error,
}

#[cfg(not(windows))]
#[derive(Default)]
pub struct Notifier;

#[cfg(not(windows))]
impl Notifier {
    pub fn show(&mut self, _title: &str, _text: &str, _level: Level) {}
    pub fn tick(&mut self) {}
}

#[cfg(windows)]
pub use win::Notifier;

#[cfg(windows)]
mod win {
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_TIP, NIIF_ERROR, NIIF_INFO, NIIF_WARNING,
        NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, LoadIconW, HWND_MESSAGE, IDI_APPLICATION,
    };

    use super::Level;

    const ICON_ID: u32 = 0x5243;

    /// El globo necesita un icono de bandeja propio: se añade al avisar y se quita después.
    #[derive(Default)]
    pub struct Notifier {
        window: Option<HWND>,
        shown: Option<Instant>,
    }

    /// Copia `text` en un campo UTF-16 de tamaño fijo, siempre terminado en cero.
    fn put(dst: &mut [u16], text: &str) {
        let max = dst.len() - 1;
        for (d, c) in dst.iter_mut().take(max).zip(text.encode_utf16()) {
            *d = c;
        }
    }

    impl Notifier {
        fn data(&self, window: HWND) -> NOTIFYICONDATAW {
            // SAFETY: estructura de C sin invariantes; todo a cero es un valor válido.
            let mut d: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
            d.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            d.hWnd = window;
            d.uID = ICON_ID;
            d
        }

        pub fn show(&mut self, title: &str, text: &str, level: Level) {
            let window = *self.window.get_or_insert_with(|| {
                let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
                // SAFETY: ventana solo de mensajes con la clase del sistema; punteros válidos o nulos.
                unsafe {
                    CreateWindowExW(
                        0,
                        class.as_ptr(),
                        std::ptr::null(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        HWND_MESSAGE,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null(),
                    )
                }
            });
            if window.is_null() {
                return;
            }
            let mut d = self.data(window);
            d.uFlags = NIF_ICON | NIF_TIP | NIF_INFO;
            // SAFETY: icono estándar del sistema.
            d.hIcon = unsafe { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION) };
            put(&mut d.szTip, "Reinschrift A.F.");
            put(&mut d.szInfoTitle, title);
            put(&mut d.szInfo, text);
            d.dwInfoFlags = match level {
                Level::Info => NIIF_INFO,
                Level::Warning => NIIF_WARNING,
                Level::Error => NIIF_ERROR,
            };
            let op = if self.shown.is_some() {
                NIM_MODIFY
            } else {
                NIM_ADD
            };
            // SAFETY: `d` está inicializada y la ventana vive lo que dura el proceso.
            unsafe { Shell_NotifyIconW(op, &d) };
            self.shown = Some(Instant::now());
        }

        /// Retira el icono temporal pasado un rato.
        pub fn tick(&mut self) {
            if self
                .shown
                .is_some_and(|t| t.elapsed() > Duration::from_secs(12))
            {
                self.remove();
            }
        }

        fn remove(&mut self) {
            if let (Some(window), Some(_)) = (self.window, self.shown.take()) {
                let d = self.data(window);
                // SAFETY: mismo identificador con el que se añadió.
                unsafe { Shell_NotifyIconW(NIM_DELETE, &d) };
            }
        }
    }

    impl Drop for Notifier {
        fn drop(&mut self) {
            self.remove();
        }
    }
}
