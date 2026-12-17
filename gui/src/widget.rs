//! Widget flotante siempre visible (estilo OSD de RivaTuner): una fila por copia con
//! unidad, porcentaje, velocidad, tiempo restante y barra. Es una ventana Win32 propia,
//! así que sigue en pantalla con la ventana principal oculta o minimizada.

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub drive: String,
    pub percent: u32,
    pub speed: String,
    pub eta: String,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Event {
    TogglePause,
    Close,
    Open,
}

#[cfg(not(windows))]
#[derive(Default)]
pub struct Widget;

#[cfg(not(windows))]
impl Widget {
    pub fn update(&mut self, _on: bool, _rows: Vec<Row>, _paused: bool) {}
    pub fn events(&mut self) -> Vec<Event> {
        Vec::new()
    }
}

#[cfg(windows)]
pub use win::Widget;

#[cfg(windows)]
mod win {
    use std::cell::RefCell;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use super::{Event, Row};

    const W: i32 = 300;
    const HEAD: i32 = 40;
    const ROW: i32 = 36;

    #[derive(Default)]
    struct State {
        rows: Vec<Row>,
        paused: bool,
        scale: f32,
        events: Vec<Event>,
    }

    thread_local!(static STATE: RefCell<State> = RefCell::new(State::default()));

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    const fn rgb(r: u8, g: u8, b: u8) -> u32 {
        r as u32 | (g as u32) << 8 | (b as u32) << 16
    }

    #[derive(Default)]
    pub struct Widget {
        window: Option<HWND>,
        last: Option<(Vec<Row>, bool)>,
    }

    impl Widget {
        pub fn update(&mut self, on: bool, rows: Vec<Row>, paused: bool) {
            if !on {
                if let Some(w) = self.window.take() {
                    // SAFETY: ventana creada por este mismo hilo.
                    unsafe { DestroyWindow(w) };
                    self.last = None;
                }
                return;
            }
            let window = match self.window {
                Some(w) => w,
                None => {
                    let w = create();
                    if w.is_null() {
                        return;
                    }
                    self.window = Some(w);
                    w
                }
            };
            let now = (rows, paused);
            if self.last.as_ref() == Some(&now) {
                return;
            }
            let old_len = self.last.as_ref().map(|l| l.0.len().max(1));
            let len = now.0.len().max(1);
            let scale = STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.rows = now.0.clone();
                s.paused = now.1;
                s.scale
            });
            self.last = Some(now);
            // SAFETY: llamadas de ventana sobre nuestro propio HWND.
            unsafe {
                if old_len != Some(len) {
                    resize(window, len, scale, old_len);
                }
                InvalidateRect(window, null(), 0);
            }
        }

        pub fn events(&mut self) -> Vec<Event> {
            STATE.with(|s| std::mem::take(&mut s.borrow_mut().events))
        }
    }

    /// Cambia el alto manteniendo fija la esquina inferior derecha.
    unsafe fn resize(window: HWND, len: usize, scale: f32, old: Option<usize>) {
        let px = |v: i32| (v as f32 * scale) as i32;
        let (w, h) = (px(W), px(HEAD + ROW * len.min(6) as i32 + 6));
        let mut r: RECT = std::mem::zeroed();
        if old.is_some() {
            GetWindowRect(window, &mut r);
        } else {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0);
            r.right -= px(12);
            r.bottom -= px(12);
        }
        SetWindowPos(
            window,
            HWND_TOPMOST,
            r.right - w,
            r.bottom - h,
            w,
            h,
            SWP_NOACTIVATE,
        );
        SetWindowRgn(
            window,
            CreateRoundRectRgn(0, 0, w + 1, h + 1, px(18), px(18)),
            1,
        );
        ShowWindow(window, SW_SHOWNOACTIVATE);
    }

    fn create() -> HWND {
        let class = wide("ReinschriftWidget");
        // SAFETY: estructura y cadenas válidas durante las llamadas.
        unsafe {
            let dc = GetDC(null_mut());
            let dpi = GetDeviceCaps(dc, LOGPIXELSY as _);
            ReleaseDC(null_mut(), dc);
            STATE.with(|s| s.borrow_mut().scale = dpi.max(96) as f32 / 96.0);
            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(proc);
            wc.hInstance = GetModuleHandleW(null());
            wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            wc.lpszClassName = class.as_ptr();
            RegisterClassW(&wc); // falla sin consecuencias si ya estaba registrada
            let w = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                wc.hInstance,
                null(),
            );
            if !w.is_null() {
                SetLayeredWindowAttributes(w, 0, 238, LWA_ALPHA);
            }
            w
        }
    }

    unsafe extern "system" fn proc(w: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        let scale = STATE.with(|s| s.borrow().scale);
        let px = |v: i32| (v as f32 * scale) as i32;
        let x = (lp & 0xffff) as i16 as i32;
        let y = ((lp >> 16) & 0xffff) as i16 as i32;
        let push = |e: Event| {
            STATE.with(|s| s.borrow_mut().events.push(e));
        };
        match msg {
            WM_NCHITTEST => {
                let mut p = POINT { x, y };
                ScreenToClient(w, &mut p);
                if p.y < px(HEAD) && p.x > px(W - 64) {
                    HTCLIENT as LRESULT
                } else {
                    HTCAPTION as LRESULT // arrastrable
                }
            }
            WM_LBUTTONUP => {
                push(if x > px(W - 34) {
                    Event::Close
                } else {
                    Event::TogglePause
                });
                InvalidateRect(w, null(), 0);
                0
            }
            WM_NCLBUTTONDBLCLK => {
                push(Event::Open);
                0
            }
            WM_PAINT => {
                paint(w, scale);
                0
            }
            _ => DefWindowProcW(w, msg, wp, lp),
        }
    }

    unsafe fn fill(dc: HDC, l: i32, t: i32, r: i32, b: i32, color: u32) {
        let brush = CreateSolidBrush(color);
        let rect = RECT {
            left: l,
            top: t,
            right: r,
            bottom: b,
        };
        FillRect(dc, &rect, brush);
        DeleteObject(brush);
    }

    /// Escribe `s` en `x` y devuelve dónde termina.
    unsafe fn text(dc: HDC, x: i32, y: i32, s: &str, color: u32) -> i32 {
        let u: Vec<u16> = s.encode_utf16().collect();
        SetTextColor(dc, color);
        TextOutW(dc, x, y, u.as_ptr(), u.len() as i32);
        let mut size: SIZE = std::mem::zeroed();
        GetTextExtentPoint32W(dc, u.as_ptr(), u.len() as i32, &mut size);
        x + size.cx
    }

    unsafe fn paint(w: HWND, scale: f32) {
        let px = |v: i32| (v as f32 * scale) as i32;
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let screen = BeginPaint(w, &mut ps);
        let mut area: RECT = std::mem::zeroed();
        GetClientRect(w, &mut area);
        let (width, height) = (area.right, area.bottom);
        // doble búfer para que no parpadee
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, width, height);
        let old_bmp = SelectObject(dc, bmp);
        let mut lf: LOGFONTW = std::mem::zeroed();
        lf.lfHeight = -px(14);
        lf.lfWeight = 600;
        lf.lfQuality = 5; // ClearType
        for (d, c) in lf.lfFaceName.iter_mut().zip("Segoe UI".encode_utf16()) {
            *d = c;
        }
        let font = CreateFontIndirectW(&lf);
        let old_font = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT as _);

        let (white, grey) = (rgb(236, 238, 242), rgb(150, 158, 170));
        let (cyan, amber) = (rgb(90, 205, 220), rgb(226, 180, 100));
        fill(dc, 0, 0, width, height, rgb(18, 23, 34));
        fill(dc, px(14), px(9), px(36), px(31), rgb(58, 45, 40));
        text(dc, px(21), px(11), "R", rgb(232, 150, 90));
        text(dc, px(46), px(11), "Reinschrift A.F", white);
        STATE.with(|s| {
            let s = s.borrow();
            if s.paused {
                text(dc, px(W - 54), px(11), "▶", grey);
            } else {
                fill(dc, px(W - 52), px(13), px(W - 48), px(27), grey);
                fill(dc, px(W - 44), px(13), px(W - 40), px(27), grey);
            }
            text(dc, px(W - 24), px(11), "✕", grey);
            fill(
                dc,
                px(14),
                px(HEAD - 1),
                px(W - 14),
                px(HEAD),
                rgb(52, 60, 74),
            );
            if s.rows.is_empty() {
                text(dc, px(14), px(HEAD + 8), "Sin copias activas", grey);
            }
            for (i, row) in s.rows.iter().take(6).enumerate() {
                let y = px(HEAD + ROW * i as i32 + 6);
                let mut x = text(dc, px(14), y, &row.drive, white) + px(8);
                x = text(dc, x, y, &format!("{}%", row.percent), cyan) + px(8);
                x = text(dc, x, y, "•", grey) + px(8);
                x = text(dc, x, y, &row.speed, amber) + px(8);
                x = text(dc, x, y, "•", grey) + px(8);
                text(dc, x, y, &row.eta, white);
                let (l, r, top) = (px(14), px(W - 14), y + px(23));
                fill(dc, l, top, r, top + px(5), rgb(48, 56, 70));
                // degradado naranja → cian
                let end = l + (r - l) * row.percent.min(100) as i32 / 100;
                for gx in (l..end).step_by(3) {
                    let t = (gx - l) as f32 / (r - l) as f32;
                    let mix = |a: f32, b: f32| (a + (b - a) * t) as u8;
                    let c = rgb(mix(232.0, 80.0), mix(140.0, 220.0), mix(90.0, 235.0));
                    fill(dc, gx, top, (gx + 3).min(end), top + px(5), c);
                }
            }
        });

        BitBlt(screen, 0, 0, width, height, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old_font);
        SelectObject(dc, old_bmp);
        DeleteObject(font);
        DeleteObject(bmp);
        DeleteDC(dc);
        EndPaint(w, &ps);
    }
}
