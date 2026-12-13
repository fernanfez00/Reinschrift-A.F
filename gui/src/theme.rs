//! Aspecto visual: paleta, estilos y el icono de la aplicación.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Stroke, TextStyle, Theme};

use crate::settings::ThemePref;

pub const ACCENT: Color32 = Color32::from_rgb(240, 110, 64);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(214, 86, 42);
pub const YELLOW: Color32 = Color32::from_rgb(0xea, 0xb3, 0x46);
pub const RED_BTN: Color32 = Color32::from_rgb(0xd3, 0x43, 0x3b);
pub const OK: Color32 = Color32::from_rgb(34, 197, 94);
pub const WARN: Color32 = Color32::from_rgb(245, 158, 11);
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);

/// Acento del tema "Compacto" (`#eb6b3b`).
const COMPACT_ACCENT: Color32 = Color32::from_rgb(235, 107, 59);

// Tema "KupferUI": carbón satinado y cobre, con un toque cian.
const COPPER_200: Color32 = Color32::from_rgb(0xf4, 0xd8, 0xc4);
const COPPER_300: Color32 = Color32::from_rgb(0xe8, 0xbc, 0x9f);
const COPPER_400: Color32 = Color32::from_rgb(0xd9, 0x9b, 0x74);
const COPPER_500: Color32 = Color32::from_rgb(0xc5, 0x7f, 0x54);
const COPPER_600: Color32 = Color32::from_rgb(0xa4, 0x62, 0x3b);
const CYAN: Color32 = Color32::from_rgb(0x38, 0xbd, 0xf8);
const INK: Color32 = Color32::from_rgb(0x12, 0x14, 0x17);

// Tema "Cosmos": nebulosa índigo de medianoche con dorado estelar y cian nebular.
const GOLD: Color32 = Color32::from_rgb(0xf5, 0xc2, 0x6b);
const GOLD_LIGHT: Color32 = Color32::from_rgb(0xff, 0xe2, 0xa6);
const GOLD_DEEP: Color32 = Color32::from_rgb(0xc9, 0x93, 0x3c);
const CORAL: Color32 = Color32::from_rgb(0xee, 0x5d, 0x5b);
const VIOLET: Color32 = Color32::from_rgb(0x7c, 0x6c, 0xff);

/// `true` mientras el tema "KupferUI" está activo (usa las medidas del compacto).
static KUPFER: AtomicBool = AtomicBool::new(false);

/// Tema "de piel" activo: 0 = ninguno, 1 = Cosmos, 2 = Neón, 3 = Forja, 4 = Matrix, 5 = Imperial.
/// Todos usan las medidas del compacto y la ventana de ≈580 px.
static SKIN: AtomicU8 = AtomicU8::new(0);

pub fn skin_active() -> bool {
    SKIN.load(Ordering::Relaxed) != 0
}

/// `true` si la preferencia elegida es uno de los temas con piel.
pub fn pref_is_skin(pref: ThemePref) -> bool {
    skin_id(pref) != 0
}

fn skin_id(pref: ThemePref) -> u8 {
    match pref {
        ThemePref::Nebula => 1,
        ThemePref::Neon => 2,
        ThemePref::Forge => 3,
        ThemePref::Matrix => 4,
        ThemePref::Imperial => 5,
        _ => 0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backdrop {
    /// Estrellas y nebulosa.
    Stars,
    /// Rejilla de neón.
    Grid,
    /// Brasas.
    Embers,
    /// Pistas de circuito.
    Circuit,
    /// Polvo dorado.
    Dust,
}

/// Todo lo que cambia de un tema con piel a otro.
#[derive(Clone, Copy)]
struct Skin {
    base: Color32,
    bg: Color32,
    card: Color32,
    elevated: Color32,
    drawer: Color32,
    footer: Color32,
    stroke: Color32,
    text: Color32,
    weak: Color32,
    track: Color32,
    window_fill: Color32,
    extreme: Color32,
    inactive: Color32,
    hovered: Color32,
    accent: Color32,
    ink: Color32,
    pause: Color32,
    cancel: Color32,
    underline: Color32,
    border: Color32,
    /// Botones rellenos: claro, medio, oscuro.
    btn: [Color32; 3],
    /// Barra del archivo en curso (de izquierda a derecha).
    bar: [Color32; 3],
    /// Barra del progreso total.
    total: [Color32; 3],
    /// Extremos de la curva de velocidad.
    spark: [Color32; 2],
    /// Halo, núcleo y estela del nodo cometa.
    glow: Color32,
    core: Color32,
    tail: Color32,
    /// Aviso flotante: fondo, borde y texto.
    toast: [Color32; 3],
    backdrop: Backdrop,
    tints: [Color32; 3],
    tint_a: [u8; 3],
    tones: [Color32; 3],
}

fn col(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn col_a(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn skin_data(id: u8) -> Skin {
    let white = |a: u8| col_a(255, 255, 255, a);
    match id {
        // Cosmos: índigo de medianoche, dorado estelar y cian nebular
        1 => Skin {
            base: col(0x06, 0x08, 0x11),
            bg: col_a(0x0b, 0x0f, 0x1f, 150),
            card: col_a(0x14, 0x1a, 0x36, 205),
            elevated: col_a(0x1c, 0x23, 0x45, 225),
            drawer: col_a(0x08, 0x0b, 0x19, 175),
            footer: col_a(0x06, 0x08, 0x11, 205),
            stroke: col_a(0x9a, 0xa4, 0xff, 52),
            text: col(0xee, 0xf0, 0xfb),
            weak: col(0x8e, 0x95, 0xb8),
            track: white(24),
            window_fill: col(0x10, 0x15, 0x2e),
            extreme: col(0x08, 0x0b, 0x18),
            inactive: col(0x1c, 0x22, 0x44),
            hovered: col(0x28, 0x30, 0x5c),
            accent: GOLD,
            ink: col(0x0b, 0x0f, 0x1f),
            pause: GOLD,
            cancel: CORAL,
            underline: CYAN,
            border: col_a(0x9a, 0x8c, 0xff, 78),
            btn: [GOLD_LIGHT, GOLD, GOLD_DEEP],
            bar: [GOLD_DEEP, GOLD, GOLD_LIGHT],
            total: [GOLD_DEEP, GOLD, CYAN],
            spark: [GOLD, CYAN],
            glow: CYAN,
            core: col(0xe6, 0xfa, 0xff),
            tail: col(0xc8, 0xf1, 0xff),
            toast: [
                col(0x11, 0x5e, 0x45),
                col(0x34, 0xd3, 0x99),
                col(0xe8, 0xff, 0xf4),
            ],
            backdrop: Backdrop::Stars,
            tints: [VIOLET, CYAN, col(0x4f, 0x46, 0xe5)],
            tint_a: [46, 22, 26],
            tones: [GOLD, CYAN, col(0xdd, 0xe3, 0xff)],
        },
        // Cyberpunk Neón: rejilla oscura, rosa y cian eléctricos
        2 => Skin {
            base: col(0x07, 0x0a, 0x16),
            bg: col_a(0x0a, 0x0e, 0x20, 150),
            card: col_a(0x0e, 0x14, 0x2c, 205),
            elevated: col_a(0x18, 0x20, 0x42, 225),
            drawer: col_a(0x07, 0x0a, 0x18, 175),
            footer: col_a(0x06, 0x08, 0x12, 205),
            stroke: col_a(0x38, 0xe8, 0xff, 62),
            text: col(0xee, 0xf4, 0xff),
            weak: col(0x8a, 0x96, 0xc0),
            track: white(24),
            window_fill: col(0x0e, 0x14, 0x2c),
            extreme: col(0x08, 0x0b, 0x18),
            inactive: col(0x18, 0x20, 0x42),
            hovered: col(0x24, 0x30, 0x60),
            accent: col(0x38, 0xe8, 0xff),
            ink: col(0x06, 0x0a, 0x18),
            pause: col(0xff, 0xb0, 0x20),
            cancel: col(0xff, 0x3b, 0x5c),
            underline: col(0x38, 0xe8, 0xff),
            border: col_a(0x38, 0xe8, 0xff, 120),
            btn: [
                col(0xff, 0x6a, 0x9e),
                col(0xff, 0x3d, 0x7f),
                col(0xc4, 0x1d, 0x5c),
            ],
            bar: [
                col(0xff, 0x3d, 0x7f),
                col(0xa8, 0x6b, 0xff),
                col(0x38, 0xe8, 0xff),
            ],
            total: [
                col(0xff, 0x3d, 0x7f),
                col(0xa8, 0x6b, 0xff),
                col(0x38, 0xe8, 0xff),
            ],
            spark: [col(0xff, 0x4d, 0xa6), col(0x8b, 0x7b, 0xff)],
            glow: col(0xd9, 0x4a, 0xff),
            core: col(0xff, 0xe6, 0xf8),
            tail: col(0xff, 0xb0, 0xf0),
            toast: [
                col(0x0f, 0x5c, 0x44),
                col(0x34, 0xd3, 0x99),
                col(0xe8, 0xff, 0xf4),
            ],
            backdrop: Backdrop::Grid,
            tints: [
                col(0xa8, 0x3c, 0xff),
                col(0x6d, 0x28, 0xd9),
                col(0x38, 0xe8, 0xff),
            ],
            tint_a: [38, 44, 16],
            tones: [
                col(0xff, 0x3d, 0x7f),
                col(0x38, 0xe8, 0xff),
                col(0xdd, 0xe3, 0xff),
            ],
        },
        // Forja Volcánica: roca oscura y metal al rojo vivo
        3 => Skin {
            base: col(0x12, 0x0f, 0x0d),
            bg: col_a(0x18, 0x14, 0x12, 160),
            card: col_a(0x26, 0x20, 0x1e, 215),
            elevated: col_a(0x34, 0x2c, 0x28, 230),
            drawer: col_a(0x12, 0x0e, 0x0c, 180),
            footer: col_a(0x0e, 0x0b, 0x09, 210),
            stroke: col_a(0xff, 0x96, 0x50, 55),
            text: col(0xf3, 0xec, 0xe6),
            weak: col(0xa3, 0x93, 0x85),
            track: white(22),
            window_fill: col(0x26, 0x20, 0x1d),
            extreme: col(0x14, 0x10, 0x0e),
            inactive: col(0x3a, 0x31, 0x2d),
            hovered: col(0x4c, 0x40, 0x3a),
            accent: col(0xff, 0x8a, 0x3d),
            ink: col(0x1c, 0x12, 0x0a),
            pause: col(0xf9, 0x73, 0x16),
            cancel: col(0xc2, 0x2b, 0x1f),
            underline: col(0xff, 0x8a, 0x3d),
            border: col_a(0x9a, 0x62, 0x3c, 150),
            btn: [
                col(0xff, 0xa6, 0x5a),
                col(0xf9, 0x73, 0x16),
                col(0xc2, 0x41, 0x0c),
            ],
            bar: [
                col(0xb4, 0x3c, 0x0c),
                col(0xf9, 0x73, 0x16),
                col(0xfd, 0xd1, 0x6a),
            ],
            total: [
                col(0xc2, 0x41, 0x0c),
                col(0xf9, 0x73, 0x16),
                col(0xfd, 0xb4, 0x4a),
            ],
            spark: [col(0xf9, 0x73, 0x16), col(0xfd, 0xb4, 0x4a)],
            glow: col(0xff, 0x9a, 0x3c),
            core: col(0xff, 0xf1, 0xc9),
            tail: col(0xff, 0xb8, 0x6b),
            toast: [
                col(0x3a, 0x22, 0x14),
                col(0xf9, 0x73, 0x16),
                col(0xff, 0xe8, 0xd6),
            ],
            backdrop: Backdrop::Embers,
            tints: [
                col(0xf9, 0x73, 0x16),
                col(0xea, 0x58, 0x0c),
                col(0x7c, 0x2d, 0x12),
            ],
            tint_a: [14, 40, 20],
            tones: [
                col(0xff, 0x8a, 0x3d),
                col(0xfd, 0xd1, 0x6a),
                col(0xef, 0x44, 0x2c),
            ],
        },
        // Quantum Matrix Esmeralda: verde profundo con pistas de circuito
        4 => Skin {
            base: col(0x04, 0x10, 0x0c),
            bg: col_a(0x08, 0x18, 0x14, 150),
            card: col_a(0x0c, 0x22, 0x1c, 205),
            elevated: col_a(0x12, 0x30, 0x28, 225),
            drawer: col_a(0x06, 0x12, 0x0f, 175),
            footer: col_a(0x05, 0x0e, 0x0c, 205),
            stroke: col_a(0x34, 0xd3, 0x99, 55),
            text: col(0xe6, 0xf7, 0xef),
            weak: col(0x7f, 0xa4, 0x96),
            track: white(22),
            window_fill: col(0x0c, 0x22, 0x1c),
            extreme: col(0x06, 0x10, 0x0d),
            inactive: col(0x14, 0x32, 0x2a),
            hovered: col(0x1c, 0x44, 0x3a),
            accent: col(0x4a, 0xde, 0x80),
            ink: col(0x04, 0x14, 0x0c),
            pause: col(0xfa, 0xcc, 0x15),
            cancel: col(0xef, 0x44, 0x44),
            underline: col(0x4a, 0xde, 0x80),
            border: col_a(0x34, 0xd3, 0x99, 90),
            btn: [
                col(0x86, 0xef, 0xac),
                col(0x34, 0xd3, 0x6e),
                col(0x15, 0x80, 0x3d),
            ],
            bar: [
                col(0x15, 0x80, 0x3d),
                col(0x34, 0xd3, 0x6e),
                col(0xb7, 0xf7, 0xd0),
            ],
            total: [
                col(0x15, 0x80, 0x3d),
                col(0x4a, 0xde, 0x80),
                col(0xb7, 0xf7, 0xd0),
            ],
            spark: [col(0x34, 0xd3, 0x6e), col(0x86, 0xef, 0xac)],
            glow: col(0x4a, 0xde, 0x80),
            core: col(0xe8, 0xff, 0xf0),
            tail: col(0x86, 0xef, 0xac),
            toast: [
                col(0x0f, 0x4d, 0x37),
                col(0x34, 0xd3, 0x99),
                col(0xe8, 0xff, 0xf4),
            ],
            backdrop: Backdrop::Circuit,
            tints: [
                col(0x34, 0xd3, 0x6e),
                col(0x10, 0xb9, 0x81),
                col(0x06, 0x4e, 0x3b),
            ],
            tint_a: [24, 30, 30],
            tones: [
                col(0x4a, 0xde, 0x80),
                col(0x34, 0xd3, 0x99),
                col(0xb7, 0xf7, 0xd0),
            ],
        },
        // Obsidiana Imperial y Oro: grafito negro con filetes dorados
        _ => Skin {
            base: col(0x0c, 0x0c, 0x0f),
            bg: col_a(0x10, 0x10, 0x14, 150),
            card: col_a(0x18, 0x18, 0x1e, 210),
            elevated: col_a(0x24, 0x22, 0x28, 228),
            drawer: col_a(0x0c, 0x0c, 0x10, 180),
            footer: col_a(0x0a, 0x0a, 0x0d, 205),
            stroke: col_a(0xd4, 0xa6, 0x47, 70),
            text: col(0xf2, 0xea, 0xd9),
            weak: col(0x9a, 0x92, 0x7f),
            track: white(22),
            window_fill: col(0x1c, 0x1c, 0x22),
            extreme: col(0x0c, 0x0c, 0x10),
            inactive: col(0x2e, 0x2b, 0x2a),
            hovered: col(0x42, 0x3c, 0x36),
            accent: col(0xe6, 0xbe, 0x6a),
            ink: col(0x1a, 0x13, 0x06),
            pause: col(0xd4, 0xa6, 0x47),
            cancel: col(0x8b, 0x22, 0x22),
            underline: col(0xe6, 0xbe, 0x6a),
            border: col_a(0xd4, 0xa6, 0x47, 140),
            btn: [
                col(0xf3, 0xd5, 0x8f),
                col(0xd4, 0xa6, 0x47),
                col(0x9a, 0x74, 0x24),
            ],
            bar: [
                col(0xa1, 0x7a, 0x2e),
                col(0xe6, 0xbe, 0x6a),
                col(0xff, 0xe9, 0xb0),
            ],
            total: [
                col(0xa1, 0x7a, 0x2e),
                col(0xe6, 0xbe, 0x6a),
                col(0xff, 0xe9, 0xb0),
            ],
            spark: [col(0xd4, 0xa6, 0x47), col(0xff, 0xe9, 0xb0)],
            glow: col(0xf5, 0xc8, 0x6a),
            core: col(0xff, 0xf4, 0xd6),
            tail: col(0xf3, 0xd5, 0x8f),
            toast: [
                col(0x1c, 0x2a, 0x22),
                col(0xd4, 0xa6, 0x47),
                col(0xf2, 0xea, 0xd9),
            ],
            backdrop: Backdrop::Dust,
            tints: [
                col(0xd4, 0xa6, 0x47),
                col(0x8a, 0x6a, 0x2a),
                col(0xd4, 0xa6, 0x47),
            ],
            tint_a: [14, 14, 12],
            tones: [
                col(0xf5, 0xc8, 0x6a),
                col(0xe6, 0xbe, 0x6a),
                col(0xf2, 0xea, 0xd9),
            ],
        },
    }
}

/// Piel del tema activo (si hay una).
fn skin() -> Option<Skin> {
    match SKIN.load(Ordering::Relaxed) {
        0 => None,
        id => Some(skin_data(id)),
    }
}

/// Colores del aviso flotante (fondo, borde, texto) del tema activo.
pub fn toast_style() -> Option<[Color32; 3]> {
    skin().map(|s| s.toast)
}

/// Ancho de la ventana: Cosmos sigue la proporción de TeraCopy/SuperCopier (≈580 px).
pub fn win_w() -> f32 {
    if skin_active() {
        580.0
    } else {
        480.0
    }
}

/// Alto del contenido de las pestañas del cajón (Cosmos: ventana expandida de ≈580×490).
pub fn drawer_h() -> f32 {
    if skin_active() {
        165.0
    } else {
        214.0
    }
}

/// Margen exterior del contenido y de la tarjeta (Cosmos es más apretado para el modo compacto).
pub fn pad() -> i8 {
    if skin_active() {
        7
    } else {
        10
    }
}

/// Separación vertical entre bloques.
pub fn gap() -> f32 {
    if skin_active() {
        6.0
    } else {
        8.0
    }
}

/// Ajusta el alto de la ventana de Cosmos a los rangos de diseño:
/// compacto (detalles ocultos) 265–290 px; expandido (cola visible) 470–510 px.
pub fn clamp_height(h: f32) -> f32 {
    if !skin_active() {
        h
    } else if h >= 400.0 {
        h.clamp(470.0, 510.0)
    } else {
        h.clamp(265.0, 290.0)
    }
}

/// Botones rellenos con degradado (cobre en KupferUI, dorado en Cosmos).
pub fn gradient_active() -> bool {
    kupfer_active() || skin_active()
}

/// Tarjetas de esquinas más redondeadas.
pub fn round_cards() -> bool {
    kupfer_active() || skin_active()
}

/// Ámbar de «Pausar» y de los estados en pausa.
pub fn amber() -> Color32 {
    skin().map_or(YELLOW, |s| s.pause)
}

/// Rojo del botón «Cancelar».
pub fn coral_btn() -> Color32 {
    skin().map_or(RED_BTN, |s| s.cancel)
}

/// Subrayado de la pestaña activa.
pub fn tab_underline() -> Color32 {
    skin().map_or_else(accent, |s| s.underline)
}

/// Color sólido del fondo de la ventana de los temas con piel.
pub fn backdrop_base() -> Color32 {
    skin().map_or(Color32::BLACK, |s| s.base)
}

pub fn kupfer_active() -> bool {
    KUPFER.load(Ordering::Relaxed)
}

/// Color de acento del tema activo.
pub fn accent() -> Color32 {
    if let Some(s) = skin() {
        s.accent
    } else if kupfer_active() {
        COPPER_400
    } else {
        ACCENT
    }
}

/// Color del texto sobre un botón relleno con el acento.
pub fn on_accent() -> Color32 {
    if let Some(s) = skin() {
        s.ink
    } else if kupfer_active() {
        INK
    } else {
        Color32::WHITE
    }
}

/// Borde de la ventana sin marco del sistema.
pub fn window_border(default: Color32) -> Color32 {
    if let Some(s) = skin() {
        s.border
    } else if kupfer_active() {
        Color32::from_rgba_unmultiplied(0xd9, 0x9b, 0x74, 80)
    } else {
        default
    }
}

/// Botón principal con degradado: cobre en KupferUI, y el color del tema en los temas con piel.
pub fn copper_button(p: &Painter, rect: Rect, hovered: bool) {
    let light = |c: Color32| if hovered { c.gamma_multiply(1.08) } else { c };
    let stops = if let Some(s) = skin() {
        [
            (0.0, light(s.btn[0])),
            (0.55, light(s.btn[1])),
            (1.0, light(s.btn[2])),
        ]
    } else {
        [
            (0.0, light(COPPER_300)),
            (0.55, light(COPPER_500)),
            (1.0, light(COPPER_600)),
        ]
    };
    gradient_bar(p, rect, 7.0, stops);
}

/// Rectángulo de extremos redondeados con un degradado horizontal de tres paradas.
fn gradient_bar(p: &Painter, rect: Rect, radius: f32, stops: [(f32, Color32); 3]) {
    let r = radius.min(rect.width() / 2.0);
    let corner = r.round() as u8;
    let left = CornerRadius {
        nw: corner,
        sw: corner,
        ne: 0,
        se: 0,
    };
    let right = CornerRadius {
        nw: 0,
        sw: 0,
        ne: corner,
        se: corner,
    };
    let cap = egui::vec2(r, rect.height());
    p.rect_filled(Rect::from_min_size(rect.min, cap), left, stops[0].1);
    let end = Pos2::new(rect.max.x - r, rect.min.y);
    p.rect_filled(Rect::from_min_size(end, cap), right, stops[2].1);
    let x0 = rect.min.x + r;
    let w = (rect.width() - 2.0 * r).max(0.0);
    let mut mesh = egui::Mesh::default();
    for (at, color) in stops {
        mesh.colored_vertex(Pos2::new(x0 + w * at, rect.min.y), color);
        mesh.colored_vertex(Pos2::new(x0 + w * at, rect.max.y), color);
    }
    for k in 0..2u32 {
        let b = k * 2;
        mesh.add_triangle(b, b + 1, b + 2);
        mesh.add_triangle(b + 1, b + 3, b + 2);
    }
    p.add(Shape::mesh(mesh));
}

/// `true` mientras el tema "Compacto" está activo. Usa la variante oscura de egui, pero con la
/// paleta y las medidas de la interfaz compacta.
static COMPACT: AtomicBool = AtomicBool::new(false);

fn compact_active() -> bool {
    COMPACT.load(Ordering::Relaxed)
}

pub struct Palette {
    pub bg: Color32,
    pub card: Color32,
    /// Botones y píldoras secundarias.
    pub elevated: Color32,
    /// Fondo del cajón de detalles.
    pub drawer: Color32,
    /// Fondo de la barra de estado.
    pub footer: Color32,
    pub card_stroke: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub track: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if let (true, Some(k)) = (dark, skin()) {
        // paleta del tema con piel: cristal translúcido (el fondo lo pinta `paint_backdrop`)
        Palette {
            bg: k.bg,
            card: k.card,
            elevated: k.elevated,
            drawer: k.drawer,
            footer: k.footer,
            card_stroke: k.stroke,
            text: k.text,
            weak: k.weak,
            track: k.track,
        }
    } else if dark && kupfer_active() {
        // paleta de KupferUI: superficies obsidiana y bordes de cobre tenue
        Palette {
            bg: Color32::from_rgb(0x17, 0x1a, 0x20),
            card: Color32::from_rgb(0x13, 0x16, 0x1b),
            elevated: Color32::from_rgb(0x21, 0x26, 0x2d),
            drawer: Color32::from_rgb(0x14, 0x17, 0x1c),
            footer: Color32::from_rgb(0x16, 0x19, 0x1e),
            card_stroke: Color32::from_rgb(0x37, 0x2f, 0x2d),
            text: Color32::from_rgb(0xe5, 0xe7, 0xeb),
            weak: Color32::from_rgb(0x94, 0xa3, 0xb8),
            track: Color32::from_rgb(0x21, 0x26, 0x2d),
        }
    } else if dark && compact_active() {
        // paleta del diseño HTML: --bg-window, --bg-card, --bg-elevated, --border-subtle...
        Palette {
            bg: Color32::from_rgb(0x18, 0x1a, 0x1f),
            card: Color32::from_rgb(0x1f, 0x22, 0x28),
            elevated: Color32::from_rgb(0x25, 0x28, 0x30),
            drawer: Color32::from_rgb(0x16, 0x18, 0x1d),
            footer: Color32::from_rgb(0x15, 0x17, 0x1b),
            card_stroke: Color32::from_rgb(0x2b, 0x2f, 0x38),
            text: Color32::from_rgb(0xf3, 0xf4, 0xf6),
            weak: Color32::from_rgb(0x8b, 0x92, 0x9e),
            track: Color32::from_rgb(0x2b, 0x2f, 0x38),
        }
    } else if dark {
        Palette {
            elevated: Color32::from_rgb(40, 44, 52),
            drawer: Color32::from_rgb(19, 21, 25),
            footer: Color32::from_rgb(18, 20, 24),
            bg: Color32::from_rgb(22, 24, 28),
            card: Color32::from_rgb(32, 35, 41),
            card_stroke: Color32::from_rgb(52, 56, 66),
            text: Color32::from_rgb(232, 234, 238),
            weak: Color32::from_rgb(150, 155, 166),
            track: Color32::from_rgb(52, 55, 63),
        }
    } else {
        Palette {
            elevated: Color32::from_rgb(238, 235, 232),
            drawer: Color32::from_rgb(236, 233, 230),
            footer: Color32::from_rgb(236, 233, 230),
            bg: Color32::from_rgb(243, 241, 239),
            card: Color32::from_rgb(255, 255, 255),
            card_stroke: Color32::from_rgb(228, 224, 220),
            text: Color32::from_rgb(34, 33, 36),
            weak: Color32::from_rgb(112, 108, 108),
            track: Color32::from_rgb(232, 228, 224),
        }
    }
}

fn visuals(dark: bool) -> egui::Visuals {
    let p = palette(dark);
    let compact = dark && compact_active();
    let accent = if compact && !kupfer_active() && !skin_active() {
        COMPACT_ACCENT
    } else {
        accent()
    };
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.bg;
    v.window_fill = match skin() {
        // los diálogos y menús no deben ser translúcidos
        Some(k) if dark => k.window_fill,
        _ => p.card,
    };
    v.extreme_bg_color = if compact {
        Color32::from_rgb(15, 17, 21)
    } else if dark {
        Color32::from_rgb(12, 14, 20)
    } else {
        Color32::WHITE
    };
    v.faint_bg_color = p.card;
    v.window_stroke = Stroke::new(1.0, p.card_stroke);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(8);
    v.hyperlink_color = accent;
    v.selection.bg_fill = accent.linear_multiply(if dark { 0.45 } else { 0.35 });
    v.selection.stroke = Stroke::new(1.0, accent);
    v.override_text_color = Some(p.text);

    let r = CornerRadius::same(if compact { 7 } else { 8 });
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.card_stroke);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.weak.linear_multiply(0.55));
    v.widgets.inactive.bg_fill = if compact {
        Color32::from_rgb(38, 42, 50)
    } else if dark {
        Color32::from_rgb(40, 46, 60)
    } else {
        Color32::from_rgb(232, 236, 244)
    };
    v.widgets.inactive.weak_bg_fill = v.widgets.inactive.bg_fill;
    v.widgets.hovered.bg_fill = if compact {
        Color32::from_rgb(49, 54, 64)
    } else if dark {
        Color32::from_rgb(52, 60, 78)
    } else {
        Color32::from_rgb(220, 227, 240)
    };
    v.widgets.hovered.weak_bg_fill = v.widgets.hovered.bg_fill;
    if dark && kupfer_active() {
        v.extreme_bg_color = Color32::from_rgb(0x10, 0x12, 0x15);
        v.widgets.inactive.bg_fill = p.elevated;
        v.widgets.inactive.weak_bg_fill = p.elevated;
        v.widgets.hovered.bg_fill = Color32::from_rgb(0x2c, 0x32, 0x3b);
        v.widgets.hovered.weak_bg_fill = v.widgets.hovered.bg_fill;
    }
    if let (true, Some(k)) = (dark, skin()) {
        v.extreme_bg_color = k.extreme;
        v.widgets.inactive.bg_fill = k.inactive;
        v.widgets.inactive.weak_bg_fill = k.inactive;
        v.widgets.hovered.bg_fill = k.hovered;
        v.widgets.hovered.weak_bg_fill = k.hovered;
    }
    let active = if let Some(k) = skin() {
        k.btn[2]
    } else if kupfer_active() {
        COPPER_600
    } else if compact {
        accent
    } else {
        ACCENT_DARK
    };
    v.widgets.active.bg_fill = active;
    v.widgets.active.weak_bg_fill = active;
    v
}

/// Aplica el tema elegido y el estilo general.
pub fn apply(ctx: &egui::Context, pref: ThemePref) {
    let compact = !matches!(pref, ThemePref::Dark | ThemePref::Light | ThemePref::System);
    COMPACT.store(compact, Ordering::Relaxed);
    SKIN.store(skin_id(pref), Ordering::Relaxed);
    KUPFER.store(pref == ThemePref::Kupfer, Ordering::Relaxed);
    ctx.set_visuals_of(Theme::Dark, visuals(true));
    ctx.set_visuals_of(Theme::Light, visuals(false));
    ctx.set_theme(match pref {
        ThemePref::Light => egui::ThemePreference::Light,
        ThemePref::System => egui::ThemePreference::System,
        _ => egui::ThemePreference::Dark,
    });
    ctx.all_styles_mut(|s| {
        // Medidas: la variante compacta reduce márgenes, relleno y tamaños de letra.
        let (gap, pad, margin, height, heading, body, small) = if compact {
            (6.0, egui::vec2(10.0, 4.0), 10, 26.0, 19.0, 13.0, 11.0)
        } else {
            (8.0, egui::vec2(12.0, 6.0), 14, 28.0, 22.0, 14.5, 12.0)
        };
        s.spacing.item_spacing = egui::vec2(gap, gap);
        s.spacing.button_padding = pad;
        s.spacing.window_margin = Margin::same(margin);
        s.spacing.interact_size.y = height;
        s.text_styles
            .insert(TextStyle::Heading, FontId::proportional(heading));
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(body));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(body));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(small));
    });
}

/// Icono de la aplicación (RGBA, `size`×`size`), generado a partir de `assets/`.
/// Hay dos tamaños: 32 (bandeja) y 64 (ventana y cabecera); cualquier otro `size` devuelve el de 64.
pub fn app_icon_rgba(size: u32) -> Vec<u8> {
    if size == 32 {
        include_bytes!("../assets/icon_32.rgba").to_vec()
    } else {
        include_bytes!("../assets/icon_64.rgba").to_vec()
    }
}

// ------------------------------------------------------------------ dibujo

use eframe::egui::{Painter, Pos2, Rect, Sense, Shape, Ui};

pub fn sparkline(painter: &Painter, rect: Rect, samples: &[f32], color: Color32) {
    if samples.len() < 2 || rect.width() < 4.0 {
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, color.gamma_multiply(0.35)),
        );
        return;
    }
    let max = samples.iter().cloned().fold(1.0_f32, f32::max) * 1.25;
    let n = samples.len();
    let pts: Vec<Pos2> = samples
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = rect.min.x + rect.width() * i as f32 / (n - 1) as f32;
            let y = rect.max.y - rect.height() * (v / max).clamp(0.0, 1.0);
            Pos2::new(x, y)
        })
        .collect();
    // temas con piel: la curva pasa de un color a otro (p. ej. dorado → cian en Cosmos)
    let skin = skin();
    let nebula = skin.is_some();
    let tint = |i: usize| match skin {
        Some(k) => lerp_color(k.spark[0], k.spark[1], i as f32 / (n - 1) as f32),
        None => color,
    };
    // relleno degradado: opaco arriba (34 %) y casi transparente abajo (2 %), como el SVG del diseño
    let mut mesh = egui::Mesh::default();
    for (i, w) in pts.windows(2).enumerate() {
        let base = mesh.vertices.len() as u32;
        let (a, b) = (w[0], w[1]);
        let (ca, cb) = (tint(i), tint(i + 1));
        mesh.colored_vertex(a, with_alpha(ca, 87));
        mesh.colored_vertex(b, with_alpha(cb, 87));
        mesh.colored_vertex(Pos2::new(b.x, rect.max.y), with_alpha(cb, 5));
        mesh.colored_vertex(Pos2::new(a.x, rect.max.y), with_alpha(ca, 5));
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(Shape::mesh(mesh));
    if nebula {
        for (i, w) in pts.windows(2).enumerate() {
            let mid = lerp_color(tint(i), tint(i + 1), 0.5);
            painter.line_segment([w[0], w[1]], Stroke::new(1.6, mid));
        }
    } else {
        painter.add(Shape::line(pts, Stroke::new(1.4, color)));
    }
}

fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Resplandor radial: opaco en el centro (`alpha`) y transparente en el borde.
fn glow(painter: &Painter, center: Pos2, radius: f32, color: Color32, alpha: u8) {
    const SEG: u32 = 32;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, with_alpha(color, alpha));
    for k in 0..SEG {
        let ang = std::f32::consts::TAU * k as f32 / SEG as f32;
        mesh.colored_vertex(
            center + egui::vec2(ang.cos(), ang.sin()) * radius,
            with_alpha(color, 0),
        );
    }
    for k in 0..SEG {
        mesh.add_triangle(0, 1 + k, 1 + (k + 1) % SEG);
    }
    painter.add(Shape::mesh(mesh));
}

/// Fondo de los temas con piel: espacio profundo con resplandores y un motivo propio de cada tema.
pub fn paint_backdrop(painter: &Painter, rect: Rect, radius: u8) {
    let Some(k) = skin() else {
        return;
    };
    painter.rect_filled(rect, radius, k.base);
    let p = painter.with_clip_rect(rect);
    let (w, h) = (rect.width(), rect.height());
    let m = w.min(h * 1.2);
    glow(
        &p,
        rect.min + egui::vec2(w * 0.28, h * 0.22),
        m * 0.62,
        k.tints[0],
        k.tint_a[0],
    );
    glow(
        &p,
        rect.min + egui::vec2(w * 0.80, h * 0.78),
        m * 0.50,
        k.tints[1],
        k.tint_a[1],
    );
    glow(
        &p,
        rect.min + egui::vec2(w * 0.60, h * 0.05),
        w.min(h) * 0.35,
        k.tints[2],
        k.tint_a[2],
    );
    // posiciones pseudoaleatorias fijas (relativas al tamaño de la ventana)
    let mut seed: u32 = 0x9e37_79b9;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    match k.backdrop {
        Backdrop::Stars | Backdrop::Dust => {
            let (count, scale) = if k.backdrop == Backdrop::Stars {
                (84u32, 1.0_f32)
            } else {
                (34, 0.7)
            };
            for i in 0..count {
                let (u, v, size, lum) = (next(), next(), next(), next());
                let pos = rect.min + egui::vec2(u * w, v * h);
                let tone = match i % 11 {
                    0 | 5 => k.tones[0],
                    3 | 8 => k.tones[1],
                    _ => k.tones[2],
                };
                let alpha = ((50.0 + 150.0 * lum) * scale) as u8;
                let r = 0.45 + size * 0.75;
                p.circle_filled(pos, r, with_alpha(tone, alpha));
                if size > 0.93 {
                    // las más brillantes llevan un pequeño halo
                    p.circle_filled(pos, r * 3.2, with_alpha(tone, 16));
                }
            }
        }
        Backdrop::Grid => {
            let step = 26.0;
            let mut x = rect.min.x + step * 0.5;
            while x < rect.max.x {
                p.line_segment(
                    [Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
                    Stroke::new(1.0, with_alpha(k.tones[1], 13)),
                );
                x += step;
            }
            let mut y = rect.min.y + step * 0.5;
            while y < rect.max.y {
                p.line_segment(
                    [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
                    Stroke::new(1.0, with_alpha(k.tones[0], 11)),
                );
                y += step;
            }
            // algunos cruces encendidos
            for i in 0..9u32 {
                let gx = (next() * (w / step)).floor() * step + step * 0.5;
                let gy = (next() * (h / step)).floor() * step + step * 0.5;
                let tone = if i % 2 == 0 { k.tones[1] } else { k.tones[0] };
                let c = rect.min + egui::vec2(gx, gy);
                p.circle_filled(c, 1.6, with_alpha(tone, 120));
                p.circle_filled(c, 5.0, with_alpha(tone, 18));
            }
        }
        Backdrop::Embers => {
            for _ in 0..72u32 {
                let (u, v, size, lum) = (next(), next(), next(), next());
                // más brasas hacia abajo
                let pos = rect.min + egui::vec2(u * w, (1.0 - v * v) * h);
                let tone = if lum > 0.8 {
                    k.tones[1]
                } else if lum < 0.15 {
                    k.tones[2]
                } else {
                    k.tones[0]
                };
                let r = 0.5 + size * 1.1;
                p.circle_filled(pos, r, with_alpha(tone, (70.0 + 170.0 * lum) as u8));
                if size > 0.8 {
                    p.circle_filled(pos, r * 4.0, with_alpha(tone, 18));
                }
            }
        }
        Backdrop::Circuit => {
            let step = 24.0;
            for _ in 0..14u32 {
                let sx = (next() * (w / step)).floor() * step;
                let sy = (next() * (h / step)).floor() * step;
                let run_x =
                    ((3.0 + next() * 6.0).floor()) * step * if next() < 0.5 { -1.0 } else { 1.0 };
                let run_y =
                    ((2.0 + next() * 3.0).floor()) * step * if next() < 0.5 { -1.0 } else { 1.0 };
                let a = rect.min + egui::vec2(sx, sy);
                let b = a + egui::vec2(run_x, 0.0);
                let c = b + egui::vec2(0.0, run_y);
                let stroke = Stroke::new(1.0, with_alpha(k.tones[1], 28));
                p.line_segment([a, b], stroke);
                p.line_segment([b, c], stroke);
                p.circle_filled(a, 2.0, with_alpha(k.tones[0], 80));
                p.circle_stroke(c, 3.0, Stroke::new(1.0, with_alpha(k.tones[0], 80)));
            }
        }
    }
}
/// Barra del archivo en curso: 6 px, coral, con el tirador circular luminoso del diseño.
/// `pulse` anima suavemente el brillo (transferencia activa).
pub fn knob_bar(ui: &mut Ui, frac: f32, color: Color32, track: Color32, pulse: bool) {
    let h = 6.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 14.0), Sense::hover());
    let bar = Rect::from_center_size(rect.center(), egui::vec2(rect.width() - 10.0, h));
    let p = ui.painter();
    p.rect_filled(bar, 3, track);
    let frac = frac.clamp(0.0, 1.0);
    let w = bar.width() * frac;
    let fill = Rect::from_min_size(bar.min, egui::vec2(w.max(h), h));
    // en KupferUI la barra activa lleva degradado de cobre
    let copper = gradient_active() && color == accent();
    if copper {
        let stops = if let Some(k) = skin() {
            [(0.0, k.bar[0]), (0.55, k.bar[1]), (1.0, k.bar[2])]
        } else {
            [(0.0, COPPER_600), (0.5, COPPER_400), (1.0, COPPER_200)]
        };
        gradient_bar(p, fill, 3.0, stops);
    } else {
        p.rect_filled(fill, 3, color);
    }
    let t = ui.input(|i| i.time) as f32;
    let a = if pulse {
        0.9 + 0.1 * (t * std::f32::consts::TAU / 1.8).sin()
    } else {
        0.7
    };
    let c = Pos2::new(bar.min.x + w.max(h * 0.5), bar.center().y);
    if let (Some(k), true) = (skin(), color == accent()) {
        // nodo cometa: núcleo blanco-cian con halo cian y una estela que se desvanece
        let tail = (c.x - bar.min.x).min(34.0);
        if tail > 4.0 {
            let hh = 2.2;
            let mut mesh = egui::Mesh::default();
            let clear = with_alpha(k.tail, 0);
            let hot = with_alpha(k.tail, (170.0 * a) as u8);
            mesh.colored_vertex(Pos2::new(c.x - tail, c.y - hh), clear);
            mesh.colored_vertex(Pos2::new(c.x - tail, c.y + hh), clear);
            mesh.colored_vertex(Pos2::new(c.x, c.y - hh), hot);
            mesh.colored_vertex(Pos2::new(c.x, c.y + hh), hot);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(1, 3, 2);
            p.add(Shape::mesh(mesh));
        }
        p.circle_filled(c, 12.0, k.glow.gamma_multiply(0.07 * a));
        p.circle_filled(c, 8.5, k.glow.gamma_multiply(0.20 * a));
        p.circle_filled(c, 5.0, k.core);
        p.circle_stroke(c, 5.0, Stroke::new(1.0, Color32::from_white_alpha(220)));
        return;
    }
    // brillo exterior (box-shadow del CSS: 0 0 10px coral y anillo de 2.5 px)
    p.circle_filled(c, 9.0, color.gamma_multiply(0.10 * a));
    p.circle_filled(c, 7.0, color.gamma_multiply(0.22 * a));
    let inner = Color32::from_rgb(
        color.r().saturating_add(20),
        color.g().saturating_add(32),
        color.b().saturating_add(32),
    );
    let inner = if copper { COPPER_300 } else { inner };
    p.circle_filled(c, 5.0, inner);
    p.circle_stroke(c, 5.0, Stroke::new(1.0, Color32::from_white_alpha(205)));
}

/// Barra del progreso total: 4,5 px con degradado coral → ámbar.
pub fn total_bar(ui: &mut Ui, frac: f32, track: Color32) {
    let h = 4.5;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 2, track);
    let frac = frac.clamp(0.0, 1.0);
    let w = (rect.width() * frac).max(if frac > 0.0 { h } else { 0.0 });
    if w <= 0.0 {
        return;
    }
    let (c0, c1, c2) = if let Some(k) = skin() {
        (k.total[0], k.total[1], k.total[2])
    } else if kupfer_active() {
        (COPPER_500, COPPER_300, CYAN)
    } else {
        (
            Color32::from_rgb(0xd9, 0x5b, 0x2b),
            Color32::from_rgb(0xeb, 0x6b, 0x3b),
            Color32::from_rgb(0xea, 0xb3, 0x46),
        )
    };
    let x0 = rect.min.x;
    let (y0, y1) = (rect.min.y, rect.max.y);
    // tres paradas: 0 %, 65 %, 100 % del relleno
    let stops = [(0.0, c0), (0.65, c1), (1.0, c2)];
    let mut mesh = egui::Mesh::default();
    for s in stops {
        let x = x0 + w * s.0;
        mesh.colored_vertex(Pos2::new(x, y0), s.1);
        mesh.colored_vertex(Pos2::new(x, y1), s.1);
    }
    for k in 0..2u32 {
        let b = k * 2;
        mesh.add_triangle(b, b + 1, b + 2);
        mesh.add_triangle(b + 1, b + 3, b + 2);
    }
    p.add(Shape::mesh(mesh));
    // extremos redondeados
    p.circle_filled(Pos2::new(x0 + h * 0.5, rect.center().y), h * 0.5, c0);
    p.circle_filled(Pos2::new(x0 + w - h * 0.5, rect.center().y), h * 0.5, c2);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Up,
    Down,
    Top,
    Bottom,
    Plus,
    Minus,
    Save,
    Load,
    Pause,
    Play,
    Skip,
    Cross,
    Drive,
    Folder,
    Arrow,
    Chevron(bool),
}

/// Dibuja un icono sencillo centrado en `c` (sin depender de glifos de la fuente).
pub fn paint_icon(p: &Painter, c: Pos2, icon: Icon, col: Color32) {
    let s = 5.5_f32;
    let st = Stroke::new(1.6, col);
    let tri =
        |a: Pos2, b: Pos2, d: Pos2| p.add(Shape::convex_polygon(vec![a, b, d], col, Stroke::NONE));
    let v = egui::vec2;
    match icon {
        Icon::Up => {
            tri(c + v(0.0, -s), c + v(s, s * 0.7), c + v(-s, s * 0.7));
        }
        Icon::Down => {
            tri(c + v(0.0, s), c + v(s, -s * 0.7), c + v(-s, -s * 0.7));
        }
        Icon::Top => {
            p.line_segment([c + v(-s, -s), c + v(s, -s)], st);
            tri(c + v(0.0, -s * 0.5), c + v(s, s), c + v(-s, s));
        }
        Icon::Bottom => {
            p.line_segment([c + v(-s, s), c + v(s, s)], st);
            tri(c + v(0.0, s * 0.5), c + v(s, -s), c + v(-s, -s));
        }
        Icon::Plus => {
            p.line_segment([c + v(-s, 0.0), c + v(s, 0.0)], st);
            p.line_segment([c + v(0.0, -s), c + v(0.0, s)], st);
        }
        Icon::Minus => {
            p.line_segment([c + v(-s, 0.0), c + v(s, 0.0)], st);
        }
        Icon::Save => {
            p.rect_stroke(
                Rect::from_center_size(c, v(s * 2.0, s * 2.0)),
                2,
                st,
                egui::StrokeKind::Middle,
            );
            p.rect_filled(
                Rect::from_center_size(c + v(0.0, s * 0.55), v(s * 1.1, s * 0.9)),
                1,
                col,
            );
        }
        Icon::Load => {
            p.rect_stroke(
                Rect::from_center_size(c + v(0.0, 1.0), v(s * 2.2, s * 1.6)),
                2,
                st,
                egui::StrokeKind::Middle,
            );
            p.line_segment([c + v(-s, -s * 0.8), c + v(-s * 0.2, -s * 0.8)], st);
        }
        Icon::Pause => {
            p.rect_filled(
                Rect::from_center_size(c + v(-s * 0.55, 0.0), v(s * 0.7, s * 2.0)),
                1,
                col,
            );
            p.rect_filled(
                Rect::from_center_size(c + v(s * 0.55, 0.0), v(s * 0.7, s * 2.0)),
                1,
                col,
            );
        }
        Icon::Play => {
            tri(c + v(-s * 0.7, -s), c + v(-s * 0.7, s), c + v(s, 0.0));
        }
        Icon::Skip => {
            tri(c + v(-s * 0.9, -s), c + v(-s * 0.9, s), c + v(s * 0.5, 0.0));
            p.line_segment([c + v(s * 0.9, -s), c + v(s * 0.9, s)], st);
        }
        Icon::Cross => {
            p.line_segment([c + v(-s * 0.8, -s * 0.8), c + v(s * 0.8, s * 0.8)], st);
            p.line_segment([c + v(-s * 0.8, s * 0.8), c + v(s * 0.8, -s * 0.8)], st);
        }
        Icon::Arrow => {
            p.line_segment([c + v(-s, 0.0), c + v(s, 0.0)], st);
            p.line_segment([c + v(s * 0.3, -s * 0.7), c + v(s, 0.0)], st);
            p.line_segment([c + v(s * 0.3, s * 0.7), c + v(s, 0.0)], st);
        }
        Icon::Drive => {
            p.rect_filled(Rect::from_center_size(c, v(s * 2.6, s * 1.5)), 3, col);
            p.circle_filled(c + v(s * 0.8, 0.0), 1.4, Color32::from_black_alpha(160));
        }
        Icon::Folder => {
            p.rect_filled(
                Rect::from_center_size(c + v(0.0, 1.5), v(s * 2.6, s * 1.7)),
                2,
                col,
            );
            p.rect_filled(
                Rect::from_min_size(c + v(-s * 1.3, -s * 1.1), v(s * 1.2, s * 0.9)),
                1,
                col,
            );
        }
        Icon::Chevron(open) => {
            let d = if open { -1.0 } else { 1.0 };
            p.line_segment(
                [c + v(-s * 0.8, -s * 0.35 * d), c + v(0.0, s * 0.35 * d)],
                st,
            );
            p.line_segment(
                [c + v(0.0, s * 0.35 * d), c + v(s * 0.8, -s * 0.35 * d)],
                st,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skin_is_complete_and_mapped() {
        use std::collections::HashSet;
        let prefs = [
            ThemePref::Nebula,
            ThemePref::Neon,
            ThemePref::Forge,
            ThemePref::Matrix,
            ThemePref::Imperial,
        ];
        let mut ids = HashSet::new();
        for pref in prefs {
            assert!(pref_is_skin(pref));
            let id = skin_id(pref);
            assert!(ids.insert(id), "cada tema tiene su propio id");
            let k = skin_data(id);
            assert_eq!(k.base.a(), 255, "el fondo base es opaco");
            assert_eq!(k.window_fill.a(), 255, "los diálogos son opacos");
            assert_ne!(k.text, k.card, "el texto se distingue de las tarjetas");
        }
        for pref in [
            ThemePref::Dark,
            ThemePref::Light,
            ThemePref::System,
            ThemePref::Compact,
            ThemePref::Kupfer,
        ] {
            assert!(!pref_is_skin(pref));
        }
    }

    #[test]
    fn icon_has_expected_size_and_transparent_corners() {
        let px = app_icon_rgba(64);
        assert_eq!(px.len(), 64 * 64 * 4);
        assert_eq!(px[3], 0, "la esquina es transparente");
        let mid = ((32 * 64 + 32) * 4 + 3) as usize;
        assert_eq!(px[mid], 255, "el centro es opaco");
    }
}
