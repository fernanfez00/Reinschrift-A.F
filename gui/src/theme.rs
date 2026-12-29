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
    #[allow(dead_code)]
    toast: [Color32; 3],
    backdrop: Backdrop,
    tints: [Color32; 3],
    tint_a: [u8; 3],
    tones: [Color32; 3],
    /// Colores del título, del subtítulo de estado y del total copiado.
    title: Color32,
    sub: Color32,
    big: Color32,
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
            bg: col_a(0x0b, 0x0f, 0x1f, 110),
            card: col_a(0x14, 0x1a, 0x36, 170),
            elevated: col_a(0x1c, 0x23, 0x45, 225),
            drawer: col_a(0x08, 0x0b, 0x19, 140),
            footer: col_a(0x06, 0x08, 0x11, 170),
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
            tint_a: [60, 30, 34],
            tones: [GOLD, CYAN, col(0xdd, 0xe3, 0xff)],
            title: col(0xf4, 0xf5, 0xff),
            sub: col(0xb4, 0xba, 0xd8),
            big: col(0xf4, 0xf5, 0xff),
        },
        // Cyberpunk Neón: rejilla oscura, rosa y cian eléctricos
        2 => Skin {
            base: col(0x07, 0x0a, 0x16),
            bg: col_a(0x0a, 0x0e, 0x20, 95),
            card: col_a(0x0e, 0x14, 0x2c, 165),
            elevated: col_a(0x18, 0x20, 0x42, 225),
            drawer: col_a(0x07, 0x0a, 0x18, 130),
            footer: col_a(0x06, 0x08, 0x12, 160),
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
            tint_a: [52, 60, 24],
            tones: [
                col(0xff, 0x3d, 0x7f),
                col(0x38, 0xe8, 0xff),
                col(0xdd, 0xe3, 0xff),
            ],
            title: col(0xf4, 0xf8, 0xff),
            sub: col(0xb6, 0xc2, 0xe6),
            big: col(0x38, 0xe8, 0xff),
        },
        // Forja Volcánica: roca oscura y metal al rojo vivo
        3 => Skin {
            base: col(0x12, 0x0f, 0x0d),
            bg: col_a(0x18, 0x14, 0x12, 120),
            card: col_a(0x26, 0x20, 0x1e, 200),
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
            tint_a: [24, 70, 34],
            tones: [
                col(0xff, 0x8a, 0x3d),
                col(0xfd, 0xd1, 0x6a),
                col(0xef, 0x44, 0x2c),
            ],
            title: col(0xf1, 0xd2, 0xb4),
            sub: col(0xf0, 0x9a, 0x4c),
            big: col(0xff, 0xf1, 0xe0),
        },
        // Quantum Matrix Esmeralda: verde profundo con pistas de circuito
        4 => Skin {
            base: col(0x04, 0x10, 0x0c),
            bg: col_a(0x08, 0x18, 0x14, 100),
            card: col_a(0x0c, 0x22, 0x1c, 165),
            elevated: col_a(0x12, 0x30, 0x28, 225),
            drawer: col_a(0x06, 0x12, 0x0f, 135),
            footer: col_a(0x05, 0x0e, 0x0c, 165),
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
            tint_a: [34, 42, 40],
            tones: [
                col(0x4a, 0xde, 0x80),
                col(0x34, 0xd3, 0x99),
                col(0xb7, 0xf7, 0xd0),
            ],
            title: col(0xe6, 0xf7, 0xef),
            sub: col(0xa4, 0xc4, 0xb6),
            big: col(0xf0, 0xfb, 0xf5),
        },
        // Obsidiana Imperial y Oro: grafito negro con filetes dorados
        _ => Skin {
            base: col(0x0c, 0x0c, 0x0f),
            bg: col_a(0x10, 0x10, 0x14, 115),
            card: col_a(0x18, 0x18, 0x1e, 185),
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
            tint_a: [22, 22, 18],
            tones: [
                col(0xf5, 0xc8, 0x6a),
                col(0xe6, 0xbe, 0x6a),
                col(0xf2, 0xea, 0xd9),
            ],
            title: col(0xe9, 0xd5, 0xa8),
            sub: col(0xd4, 0xa6, 0x47),
            big: col(0xe6, 0xbe, 0x6a),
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

const K_NEON: u8 = 2;
const K_FORGE: u8 = 3;
const K_MATRIX: u8 = 4;
const K_IMPERIAL: u8 = 5;

fn kind() -> u8 {
    SKIN.load(Ordering::Relaxed)
}

pub fn title_color(default: Color32) -> Color32 {
    skin().map_or(default, |s| s.title)
}

pub fn sub_color(default: Color32) -> Color32 {
    skin().map_or(default, |s| s.sub)
}

pub fn big_color(default: Color32) -> Color32 {
    skin().map_or(default, |s| s.big)
}

/// Color principal de los botones rellenos del tema.
pub fn btn_main() -> Color32 {
    skin().map_or(accent(), |s| s.btn[1])
}

/// Texto sobre un botón relleno con degradado.
pub fn btn_text() -> Color32 {
    if kind() == K_NEON {
        Color32::WHITE
    } else {
        on_accent()
    }
}

/// Color de los iconos de la barra lateral de la cola (None: sin caja, como en Cosmos).
pub fn tool_tint() -> Option<Color32> {
    match kind() {
        K_NEON => skin().map(|s| s.tones[1]),
        K_FORGE | K_MATRIX | K_IMPERIAL => skin().map(|s| s.accent),
        _ => None,
    }
}

/// Icono de las cajas de ruta: en Neón, cian para el origen y rosa para el destino.
pub fn pill_icon(default: Color32, dst: bool) -> Color32 {
    match (kind(), skin()) {
        (K_NEON, Some(s)) => s.tones[if dst { 0 } else { 1 }],
        (K_FORGE | K_IMPERIAL, Some(s)) => s.accent,
        _ => default,
    }
}

/// Botones de la fila de controles con contorno luminoso (Neón) en vez de relleno.
pub fn outline_buttons() -> bool {
    kind() == K_NEON
}

/// Fila de la cola en curso: color de fondo y si lleva una franja a la izquierda.
pub fn row_highlight() -> Option<(Color32, bool)> {
    let k = skin()?;
    match kind() {
        K_FORGE => Some((with_alpha(k.accent, 44), true)),
        K_IMPERIAL => Some((with_alpha(k.accent, 34), false)),
        K_NEON => Some((with_alpha(k.tones[1], 20), false)),
        _ => None,
    }
}

/// Brillo suave arriba y sombra abajo, para botones rellenos.
pub fn gloss(p: &Painter, rect: Rect, radius: u8) {
    if !skin_active() || kind() == K_NEON {
        return;
    }
    let half = rect.height() * 0.5;
    let top = Rect::from_min_size(rect.min, egui::vec2(rect.width(), half));
    let bot = Rect::from_min_max(Pos2::new(rect.min.x, rect.min.y + half), rect.max);
    p.rect_filled(
        top,
        egui::CornerRadius {
            nw: radius,
            ne: radius,
            sw: 0,
            se: 0,
        },
        col_a(255, 255, 255, 34),
    );
    p.rect_filled(
        bot,
        egui::CornerRadius {
            nw: 0,
            ne: 0,
            sw: radius,
            se: radius,
        },
        col_a(0, 0, 0, 40),
    );
}

#[derive(Clone, Copy)]
pub enum Deco {
    Card,
    PillSrc,
    PillDst,
    Button(Color32),
    Small(Color32),
}

fn neon_outline(p: &Painter, rect: Rect, radius: u8, c: Color32) {
    for (w, a) in [(6.0, 10u8), (3.5, 24), (2.0, 60)] {
        p.rect_stroke(
            rect,
            radius,
            Stroke::new(w, with_alpha(c, a)),
            egui::StrokeKind::Inside,
        );
    }
    p.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, with_alpha(c, 215)),
        egui::StrokeKind::Inside,
    );
}

fn bevel(p: &Painter, rect: Rect, r: f32, strength: f32) {
    let hi = col_a(255, 255, 255, (34.0 * strength) as u8);
    let lo = col_a(0, 0, 0, (130.0 * strength) as u8);
    let (a, b) = (rect.min, rect.max);
    p.line_segment(
        [Pos2::new(a.x + r, a.y + 1.0), Pos2::new(b.x - r, a.y + 1.0)],
        Stroke::new(1.0, hi),
    );
    p.line_segment(
        [Pos2::new(a.x + 1.0, a.y + r), Pos2::new(a.x + 1.0, b.y - r)],
        Stroke::new(1.0, with_alpha(hi, hi.a() / 2)),
    );
    p.line_segment(
        [Pos2::new(a.x + r, b.y - 1.0), Pos2::new(b.x - r, b.y - 1.0)],
        Stroke::new(1.0, lo),
    );
    p.line_segment(
        [Pos2::new(b.x - 1.0, a.y + r), Pos2::new(b.x - 1.0, b.y - r)],
        Stroke::new(1.0, with_alpha(lo, lo.a() / 2)),
    );
}

/// Acabado propio de cada tema sobre una caja ya pintada (contorno, bisel, filete…).
pub fn decorate(p: &Painter, rect: Rect, radius: u8, d: Deco) {
    if matches!(d, Deco::Card) {
        glass(p, rect, radius);
    }
    let Some(k) = skin() else {
        return;
    };
    let r = radius as f32;
    match kind() {
        K_NEON => {
            let c = match d {
                Deco::Card | Deco::PillSrc => k.tones[1],
                Deco::PillDst => k.tones[0],
                Deco::Button(c) | Deco::Small(c) => c,
            };
            neon_outline(p, rect, radius, c);
            if matches!(d, Deco::Card) {
                // esquinas «recortadas»: cian y rosa alternados
                let l = 13.0;
                let (a, b) = (
                    rect.min + egui::vec2(1.5, 1.5),
                    rect.max - egui::vec2(1.5, 1.5),
                );
                let cy = Stroke::new(2.0, k.tones[1]);
                let pk = Stroke::new(2.0, k.tones[0]);
                p.line_segment([a, Pos2::new(a.x + l, a.y)], cy);
                p.line_segment([a, Pos2::new(a.x, a.y + l)], cy);
                p.line_segment([Pos2::new(b.x, a.y), Pos2::new(b.x - l, a.y)], pk);
                p.line_segment([Pos2::new(b.x, a.y), Pos2::new(b.x, a.y + l)], pk);
                p.line_segment([Pos2::new(a.x, b.y), Pos2::new(a.x + l, b.y)], pk);
                p.line_segment([Pos2::new(a.x, b.y), Pos2::new(a.x, b.y - l)], pk);
                p.line_segment([b, Pos2::new(b.x - l, b.y)], cy);
                p.line_segment([b, Pos2::new(b.x, b.y - l)], cy);
            }
        }
        K_FORGE => {
            bevel(p, rect, r, if matches!(d, Deco::Card) { 1.0 } else { 0.8 });
            if matches!(d, Deco::Card) {
                // veta incandescente en el borde inferior
                p.line_segment(
                    [
                        Pos2::new(rect.min.x + 24.0, rect.max.y - 1.5),
                        Pos2::new(rect.max.x - 24.0, rect.max.y - 1.5),
                    ],
                    Stroke::new(1.0, with_alpha(k.accent, 70)),
                );
            }
        }
        K_IMPERIAL => {
            let a = match d {
                Deco::Card => 150,
                Deco::PillSrc | Deco::PillDst => 115,
                Deco::Button(_) => 125,
                Deco::Small(_) => 95,
            };
            p.rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, with_alpha(k.accent, a)),
                egui::StrokeKind::Inside,
            );
            if matches!(d, Deco::Card) {
                p.rect_stroke(
                    rect.shrink(3.0),
                    radius.saturating_sub(2),
                    Stroke::new(1.0, with_alpha(k.accent, 34)),
                    egui::StrokeKind::Inside,
                );
            }
        }
        K_MATRIX => {
            let c = match d {
                Deco::Button(c) | Deco::Small(c) => c,
                _ => k.accent,
            };
            p.rect_stroke(
                rect,
                radius,
                Stroke::new(3.0, with_alpha(c, 14)),
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                rect,
                radius,
                Stroke::new(
                    1.0,
                    with_alpha(c, if matches!(d, Deco::Card) { 90 } else { 70 }),
                ),
                egui::StrokeKind::Inside,
            );
        }
        _ => {
            // Cosmos: reflejo fino arriba
            p.line_segment(
                [
                    Pos2::new(rect.min.x + r, rect.min.y + 1.0),
                    Pos2::new(rect.max.x - r, rect.min.y + 1.0),
                ],
                Stroke::new(1.0, col_a(255, 255, 255, 16)),
            );
        }
    }
}

/// Marco de la ventana de cada tema (borde luminoso, doble filete dorado, bisel…).
pub fn paint_frame(painter: &Painter, rect: Rect, radius: u8) {
    let Some(k) = skin() else {
        return;
    };
    let r = rect.shrink(0.5);
    let ins = egui::StrokeKind::Inside;
    match kind() {
        K_NEON => {
            for (w, a) in [(7.0, 10u8), (4.0, 24), (2.2, 70)] {
                painter.rect_stroke(r, radius, Stroke::new(w, with_alpha(k.tones[1], a)), ins);
            }
            painter.rect_stroke(
                r,
                radius,
                Stroke::new(1.2, with_alpha(k.tones[1], 200)),
                ins,
            );
        }
        K_IMPERIAL => {
            painter.rect_stroke(r, radius, Stroke::new(1.6, with_alpha(k.accent, 210)), ins);
            painter.rect_stroke(
                r.shrink(3.5),
                radius.saturating_sub(3),
                Stroke::new(1.0, with_alpha(k.accent, 50)),
                ins,
            );
        }
        K_FORGE => {
            painter.rect_stroke(
                r,
                radius,
                Stroke::new(1.4, col_a(0x9a, 0x62, 0x3c, 210)),
                ins,
            );
            painter.rect_stroke(
                r.shrink(1.6),
                radius.saturating_sub(1),
                Stroke::new(1.0, col_a(255, 190, 120, 26)),
                ins,
            );
        }
        K_MATRIX => {
            painter.rect_stroke(r, radius, Stroke::new(3.0, with_alpha(k.accent, 16)), ins);
            painter.rect_stroke(r, radius, Stroke::new(1.0, with_alpha(k.accent, 120)), ins);
        }
        _ => {
            painter.rect_stroke(r, radius, Stroke::new(1.0, k.border), ins);
            painter.rect_stroke(
                r.shrink(1.5),
                radius.saturating_sub(1),
                Stroke::new(1.0, col_a(255, 255, 255, 10)),
                ins,
            );
        }
    }
}

/// Colores del aviso flotante (fondo, borde, texto) del tema activo.
#[allow(dead_code)]
pub fn toast_style() -> Option<[Color32; 3]> {
    skin().map(|s| s.toast)
}

/// Ancho de la ventana: Cosmos sigue la proporción de TeraCopy/SuperCopier (≈580 px).
pub fn win_w() -> f32 {
    if skin_active() {
        584.0
    } else {
        480.0
    }
}

/// Alto del contenido de las pestañas del cajón (Cosmos: ventana expandida de ≈580×490).
pub fn drawer_h() -> f32 {
    if skin_active() {
        168.0
    } else {
        216.0
    }
}

/// Margen exterior del contenido y de la tarjeta (Cosmos es más apretado para el modo compacto).
pub fn pad() -> i8 {
    8
}

/// Separación vertical entre las filas de la tarjeta de transferencia.
pub fn card_gap() -> f32 {
    4.0
}

/// Separación vertical entre bloques.
pub fn gap() -> f32 {
    if skin_active() {
        4.0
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
        h.clamp(472.0, 536.0)
    } else {
        h.clamp(264.0, 312.0)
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
            (8.0, egui::vec2(8.0, 4.0), 8, 24.0, 20.0, 14.0, 10.0)
        } else {
            (8.0, egui::vec2(16.0, 8.0), 16, 32.0, 24.0, 14.0, 12.0)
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
    if kind() == K_NEON {
        let mut gx = rect.min.x;
        while gx <= rect.max.x {
            painter.line_segment(
                [Pos2::new(gx, rect.min.y), Pos2::new(gx, rect.max.y)],
                Stroke::new(1.0, col_a(0x38, 0xe8, 0xff, 16)),
            );
            gx += 12.0;
        }
        let mut gy = rect.min.y;
        while gy <= rect.max.y {
            painter.line_segment(
                [Pos2::new(rect.min.x, gy), Pos2::new(rect.max.x, gy)],
                Stroke::new(1.0, col_a(0x38, 0xe8, 0xff, 16)),
            );
            gy += 7.0;
        }
    }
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
            painter.line_segment([w[0], w[1]], Stroke::new(4.5, with_alpha(mid, 34)));
            painter.line_segment([w[0], w[1]], Stroke::new(1.7, mid));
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

/// Fondo a ventana completa con luz ambiental, para los temas sin piel. Es estático: no
/// obliga a repintar.
fn ambient(painter: &Painter, rect: Rect, radius: u8) {
    let dark = painter.ctx().global_style().visuals.dark_mode;
    painter.rect_filled(rect, radius, palette(dark).bg);
    let p = painter.with_clip_rect(rect.shrink(radius as f32 * 0.3));
    let m = rect.width().max(rect.height());
    let alpha = if dark { 34 } else { 24 };
    glow(&p, rect.left_top(), m * 0.7, accent(), alpha);
    glow(&p, rect.right_bottom(), m * 0.6, VIOLET, alpha);
}

/// Vidrio en capas: borde interior tenue y un filo de luz arriba.
fn glass(p: &Painter, rect: Rect, radius: u8) {
    let r = radius as f32;
    p.rect_stroke(
        rect.shrink(1.5),
        radius.saturating_sub(1),
        egui::Stroke::new(1.0, Color32::from_white_alpha(14)),
        egui::StrokeKind::Inside,
    );
    p.hline(
        rect.left() + r..=rect.right() - r,
        rect.top() + 1.0,
        egui::Stroke::new(1.0, Color32::from_white_alpha(48)),
    );
}

/// Fondo de los temas con piel: espacio profundo con resplandores y un motivo animado propio.
pub fn paint_backdrop(painter: &Painter, rect: Rect, radius: u8, time: f64) {
    let Some(k) = skin() else {
        ambient(painter, rect, radius);
        return;
    };
    let t = time as f32;
    painter.rect_filled(rect, radius, k.base);
    let p = painter.with_clip_rect(rect);
    let (w, h) = (rect.width(), rect.height());
    let m = w.min(h * 1.2);
    // los resplandores «respiran» despacio
    let breathe = 1.0 + 0.18 * (t * 0.6).sin();
    let al = |i: usize| (k.tint_a[i] as f32 * breathe).clamp(0.0, 255.0) as u8;
    glow(
        &p,
        rect.min + egui::vec2(w * 0.28, h * 0.22),
        m * 0.62,
        k.tints[0],
        al(0),
    );
    glow(
        &p,
        rect.min + egui::vec2(w * 0.80, h * 0.78),
        m * 0.50,
        k.tints[1],
        al(1),
    );
    glow(
        &p,
        rect.min + egui::vec2(w * 0.60, h * 0.05),
        w.min(h) * 0.35,
        k.tints[2],
        al(2),
    );
    // posiciones pseudoaleatorias fijas (relativas al tamaño de la ventana)
    let mut seed: u32 = 0x9e37_79b9;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    let v2 = egui::vec2;
    match k.backdrop {
        Backdrop::Stars | Backdrop::Dust => {
            let dust = k.backdrop == Backdrop::Dust;
            let count = if dust { 44u32 } else { 90 };
            for i in 0..count {
                let (u, v, size, lum) = (next(), next(), next(), next());
                let tone = match i % 11 {
                    0 | 5 => k.tones[0],
                    3 | 8 => k.tones[1],
                    _ => k.tones[2],
                };
                let (pos, base) = if dust {
                    // polvo dorado que sube muy despacio
                    let y = (v * h - t * (3.0 + size * 6.0)).rem_euclid(h);
                    let x = u * w + (t * 0.4 + lum * 6.0).sin() * 5.0;
                    (rect.min + v2(x, y), 0.75)
                } else {
                    (rect.min + v2(u * w, v * h), 1.0)
                };
                let tw = 0.62 + 0.38 * (t * (0.7 + size * 2.2) + lum * 30.0).sin();
                let alpha = ((50.0 + 150.0 * lum) * base * tw).clamp(0.0, 255.0) as u8;
                let r = 0.45 + size * 0.8;
                p.circle_filled(pos, r, with_alpha(tone, alpha));
                if size > 0.9 {
                    p.circle_filled(pos, r * 3.4, with_alpha(tone, alpha / 9));
                }
            }
            if dust {
                // destello que cruza la ventana cada 9 s
                let ph = (t % 9.0) / 9.0;
                let x = rect.min.x + ph * (w + 160.0) - 80.0;
                let mut mesh = egui::Mesh::default();
                let (y0, y1) = (rect.min.y, rect.max.y);
                let edge = with_alpha(k.tones[2], 0);
                let mid = with_alpha(k.tones[2], 13);
                for (xx, c) in [(x - 55.0, edge), (x, mid), (x + 55.0, edge)] {
                    mesh.colored_vertex(Pos2::new(xx, y0), c);
                    mesh.colored_vertex(Pos2::new(xx, y1), c);
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(1, 3, 2);
                mesh.add_triangle(2, 3, 4);
                mesh.add_triangle(3, 5, 4);
                p.add(Shape::mesh(mesh));
            } else {
                // estrella fugaz cada 11 s
                let ph = (t % 11.0) / 1.1;
                if ph < 1.0 {
                    let head = rect.min + v2(w * (0.95 - ph * 0.55), h * (0.06 + ph * 0.35));
                    for s in 0..9 {
                        let f = s as f32 / 9.0;
                        let a = ((1.0 - f) * (1.0 - ph * 0.6) * 210.0) as u8;
                        p.circle_filled(
                            head + v2(f * 38.0, -f * 22.0),
                            1.4 * (1.0 - f) + 0.3,
                            with_alpha(k.tones[2], a),
                        );
                    }
                }
            }
        }
        Backdrop::Grid => {
            let step = 26.0;
            let mut x = rect.min.x + step * 0.5;
            while x < rect.max.x {
                p.line_segment(
                    [Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
                    Stroke::new(1.0, with_alpha(k.tones[1], 18)),
                );
                x += step;
            }
            let mut y = rect.min.y + step * 0.5;
            while y < rect.max.y {
                p.line_segment(
                    [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
                    Stroke::new(1.0, with_alpha(k.tones[0], 15)),
                );
                y += step;
            }
            // barrido: una franja cian que baja por la rejilla
            let sy = rect.min.y + (t * 38.0) % (h + 90.0) - 45.0;
            let mut mesh = egui::Mesh::default();
            let clear = with_alpha(k.tones[1], 0);
            let hot = with_alpha(k.tones[1], 30);
            mesh.colored_vertex(Pos2::new(rect.min.x, sy - 48.0), clear);
            mesh.colored_vertex(Pos2::new(rect.max.x, sy - 48.0), clear);
            mesh.colored_vertex(Pos2::new(rect.min.x, sy), hot);
            mesh.colored_vertex(Pos2::new(rect.max.x, sy), hot);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(1, 3, 2);
            p.add(Shape::mesh(mesh));
            p.line_segment(
                [Pos2::new(rect.min.x, sy), Pos2::new(rect.max.x, sy)],
                Stroke::new(1.0, with_alpha(k.tones[1], 80)),
            );
            // cruces encendidos que laten
            for i in 0..10u32 {
                let gx = (next() * (w / step)).floor() * step + step * 0.5;
                let gy = (next() * (h / step)).floor() * step + step * 0.5;
                let tone = if i % 2 == 0 { k.tones[1] } else { k.tones[0] };
                let pulse = 0.55 + 0.45 * (t * 1.6 + i as f32 * 1.7).sin();
                let c = rect.min + v2(gx, gy);
                p.circle_filled(c, 1.7, with_alpha(tone, (190.0 * pulse) as u8));
                p.circle_filled(c, 6.0, with_alpha(tone, (34.0 * pulse) as u8));
            }
        }
        Backdrop::Embers => {
            // roca: motas tenues
            for _ in 0..110u32 {
                let (u, v, size, lum) = (next(), next(), next(), next());
                let tone = if lum > 0.5 {
                    col_a(255, 210, 170, 0)
                } else {
                    col_a(0, 0, 0, 0)
                };
                p.circle_filled(
                    rect.min + v2(u * w, v * h),
                    0.5 + size * 1.1,
                    with_alpha(tone, if lum > 0.5 { 9 } else { 40 }),
                );
            }
            // fuego del fondo, que parpadea
            glow(
                &p,
                rect.min + v2(w * 0.5, h * 1.02),
                w * 0.8,
                k.tints[1],
                (44.0 + 16.0 * (t * 1.3).sin()) as u8,
            );
            // brasas que suben
            for _ in 0..70u32 {
                let (u, v, size, lum) = (next(), next(), next(), next());
                let speed = 8.0 + size * 24.0;
                let y = rect.max.y - (v * h + t * speed) % h;
                let x = rect.min.x + u * w + (t * 0.9 + lum * 20.0).sin() * 7.0;
                let up = (rect.max.y - y) / h;
                let flick = 0.65 + 0.35 * (t * (4.0 + size * 6.0) + lum * 50.0).sin();
                let alpha =
                    ((70.0 + 170.0 * lum) * (1.0 - up * 0.75) * flick).clamp(0.0, 255.0) as u8;
                let tone = if lum > 0.8 {
                    k.tones[1]
                } else if lum < 0.15 {
                    k.tones[2]
                } else {
                    k.tones[0]
                };
                let r = 0.5 + size * 1.2;
                p.circle_filled(Pos2::new(x, y), r, with_alpha(tone, alpha));
                if size > 0.75 {
                    p.circle_filled(Pos2::new(x, y), r * 4.0, with_alpha(tone, alpha / 10));
                }
            }
        }
        Backdrop::Circuit => {
            let step = 24.0;
            for i in 0..16u32 {
                let sx = (next() * (w / step)).floor() * step;
                let sy = (next() * (h / step)).floor() * step;
                let sgn = |r: f32| if r < 0.5 { -1.0 } else { 1.0 };
                let run_x = (3.0 + next() * 6.0).floor() * step * sgn(next());
                let run_y = (2.0 + next() * 3.0).floor() * step * sgn(next());
                let a = rect.min + v2(sx, sy);
                let b = a + v2(run_x, 0.0);
                let c = b + v2(0.0, run_y);
                let stroke = Stroke::new(1.0, with_alpha(k.tones[1], 38));
                p.line_segment([a, b], stroke);
                p.line_segment([b, c], stroke);
                p.circle_filled(a, 2.0, with_alpha(k.tones[0], 90));
                p.circle_stroke(c, 3.0, Stroke::new(1.0, with_alpha(k.tones[0], 90)));
                // pulso de datos que recorre la pista
                let (l1, l2) = ((b - a).length(), (c - b).length());
                let d = (t * 0.2 + i as f32 * 0.137).fract() * (l1 + l2);
                for s in 0..5 {
                    let dd = (d - s as f32 * 7.0).max(0.0);
                    let pos = if dd <= l1 {
                        a + (b - a) * (dd / l1.max(1.0))
                    } else {
                        b + (c - b) * (((dd - l1) / l2.max(1.0)).min(1.0))
                    };
                    let alpha = 235 - s * 48;
                    p.circle_filled(
                        pos,
                        2.1 - s as f32 * 0.3,
                        with_alpha(k.tones[2], alpha as u8),
                    );
                    if s == 0 {
                        p.circle_filled(pos, 6.5, with_alpha(k.tones[0], 44));
                    }
                }
            }
        }
    }
}
/// Barra del archivo en curso: 6 px, coral, con el tirador circular luminoso del diseño.
/// `pulse` anima suavemente el brillo (transferencia activa).
pub fn knob_bar(ui: &mut Ui, frac: f32, color: Color32, track: Color32, pulse: bool) {
    let h = if skin_active() { 7.0 } else { 6.0 };
    let lane = if skin_active() { 11.0 } else { 14.0 };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), lane), Sense::hover());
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
        if let Some(k) = skin() {
            // resplandor bajo la barra
            p.rect_filled(fill.expand(3.0), 6, with_alpha(k.bar[1], 26));
            p.rect_filled(fill.expand(1.5), 5, with_alpha(k.bar[1], 44));
        }
        gradient_bar(p, fill, 3.0, stops);
        if skin_active() {
            p.line_segment(
                [
                    fill.left_top() + egui::vec2(3.0, 1.2),
                    fill.right_top() + egui::vec2(-3.0, 1.2),
                ],
                Stroke::new(1.0, col_a(255, 255, 255, 70)),
            );
        }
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
        comet(p, c, &k, t, a, bar.min.x);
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

/// Nodo cometa del extremo de la barra: núcleo, halo, estela y partículas que se desvanecen.
fn comet(p: &Painter, c: Pos2, k: &Skin, t: f32, a: f32, min_x: f32) {
    let forge = kind() == K_FORGE;
    let tail = (c.x - min_x).min(48.0);
    if tail > 4.0 {
        let hh = 2.4;
        let mut mesh = egui::Mesh::default();
        let clear = with_alpha(k.tail, 0);
        let hot = with_alpha(k.tail, (175.0 * a) as u8);
        mesh.colored_vertex(Pos2::new(c.x - tail, c.y - hh), clear);
        mesh.colored_vertex(Pos2::new(c.x - tail, c.y + hh), clear);
        mesh.colored_vertex(Pos2::new(c.x, c.y - hh), hot);
        mesh.colored_vertex(Pos2::new(c.x, c.y + hh), hot);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 3, 2);
        p.add(Shape::mesh(mesh));
    }
    for i in 0..12u32 {
        let ph = (t * 0.9 + i as f32 / 12.0).fract();
        let jitter = (((i * 7919) % 13) as f32 - 6.0) * 0.6;
        let x = c.x - 3.0 - ph * tail.max(20.0);
        if x < min_x {
            continue;
        }
        let y =
            c.y + jitter * ph * if forge { -1.5 } else { 0.9 } - if forge { ph * 6.0 } else { 0.0 };
        let alpha = ((1.0 - ph) * 220.0 * a) as u8;
        let col = if i % 3 == 0 { k.glow } else { k.tail };
        p.circle_filled(
            Pos2::new(x, y),
            0.7 + (1.0 - ph) * 1.0,
            with_alpha(col, alpha),
        );
    }
    let big = if forge { 16.0 } else { 12.5 };
    p.circle_filled(c, big, k.glow.gamma_multiply(0.07 * a));
    p.circle_filled(c, 8.5, k.glow.gamma_multiply(0.22 * a));
    p.circle_filled(c, 5.0, k.core);
    p.circle_stroke(c, 5.0, Stroke::new(1.0, Color32::from_white_alpha(220)));
}

/// Barra del progreso total: 4,5 px con degradado coral → ámbar.
pub fn total_bar(ui: &mut Ui, frac: f32, track: Color32) {
    let h = if skin_active() { 5.5 } else { 4.5 };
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
    if skin_active() {
        // resplandor bajo la barra
        let glow_r = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x0 + w, y1));
        p.rect_filled(glow_r.expand(2.5), 4, with_alpha(c1, 26));
    }
    p.add(Shape::mesh(mesh));
    // extremos redondeados
    p.circle_filled(Pos2::new(x0 + h * 0.5, rect.center().y), h * 0.5, c0);
    p.circle_filled(Pos2::new(x0 + w - h * 0.5, rect.center().y), h * 0.5, c2);
    if let Some(k) = skin() {
        // punta brillante
        let tip = Pos2::new(x0 + w - h * 0.5, rect.center().y);
        p.circle_filled(tip, h * 1.3, with_alpha(k.core, 40));
        p.circle_filled(tip, h * 0.55, with_alpha(k.core, 230));
    }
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
