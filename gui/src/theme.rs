//! Aspecto visual: paleta, estilos y el icono de la aplicación.

use std::sync::atomic::{AtomicBool, Ordering};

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
const COSMOS_INK: Color32 = Color32::from_rgb(0x0b, 0x0f, 0x1f);
const COSMOS_BASE: Color32 = Color32::from_rgb(0x06, 0x08, 0x11);
const CORAL: Color32 = Color32::from_rgb(0xee, 0x5d, 0x5b);
const VIOLET: Color32 = Color32::from_rgb(0x7c, 0x6c, 0xff);

/// `true` mientras el tema "KupferUI" está activo (usa las medidas del compacto).
static KUPFER: AtomicBool = AtomicBool::new(false);

/// `true` mientras el tema "Cosmos" está activo (también usa las medidas del compacto).
static NEBULA: AtomicBool = AtomicBool::new(false);

pub fn nebula_active() -> bool {
    NEBULA.load(Ordering::Relaxed)
}

/// Ancho de la ventana: Cosmos sigue la proporción de TeraCopy/SuperCopier (≈580 px).
pub fn win_w() -> f32 {
    if nebula_active() {
        580.0
    } else {
        480.0
    }
}

/// Alto del contenido de las pestañas del cajón (Cosmos: ventana expandida de ≈580×490).
pub fn drawer_h() -> f32 {
    if nebula_active() {
        165.0
    } else {
        214.0
    }
}

/// Margen exterior del contenido y de la tarjeta (Cosmos es más apretado para el modo compacto).
pub fn pad() -> i8 {
    if nebula_active() {
        7
    } else {
        10
    }
}

/// Separación vertical entre bloques.
pub fn gap() -> f32 {
    if nebula_active() {
        6.0
    } else {
        8.0
    }
}

/// Ajusta el alto de la ventana de Cosmos a los rangos de diseño:
/// compacto (detalles ocultos) 265–290 px; expandido (cola visible) 470–510 px.
pub fn clamp_height(h: f32) -> f32 {
    if !nebula_active() {
        h
    } else if h >= 400.0 {
        h.clamp(470.0, 510.0)
    } else {
        h.clamp(265.0, 290.0)
    }
}

/// Botones rellenos con degradado (cobre en KupferUI, dorado en Cosmos).
pub fn gradient_active() -> bool {
    kupfer_active() || nebula_active()
}

/// Tarjetas de esquinas más redondeadas.
pub fn round_cards() -> bool {
    kupfer_active() || nebula_active()
}

/// Ámbar de «Pausar» y de los estados en pausa.
pub fn amber() -> Color32 {
    if nebula_active() {
        GOLD
    } else {
        YELLOW
    }
}

/// Rojo del botón «Cancelar».
pub fn coral_btn() -> Color32 {
    if nebula_active() {
        CORAL
    } else {
        RED_BTN
    }
}

/// Subrayado de la pestaña activa.
pub fn tab_underline() -> Color32 {
    if nebula_active() {
        CYAN
    } else {
        accent()
    }
}

/// Color sólido del fondo de la ventana en Cosmos.
pub fn backdrop_base() -> Color32 {
    COSMOS_BASE
}

pub fn kupfer_active() -> bool {
    KUPFER.load(Ordering::Relaxed)
}

/// Color de acento del tema activo.
pub fn accent() -> Color32 {
    if nebula_active() {
        GOLD
    } else if kupfer_active() {
        COPPER_400
    } else {
        ACCENT
    }
}

/// Color del texto sobre un botón relleno con el acento.
pub fn on_accent() -> Color32 {
    if nebula_active() {
        COSMOS_INK
    } else if kupfer_active() {
        INK
    } else {
        Color32::WHITE
    }
}

/// Borde de la ventana sin marco del sistema.
pub fn window_border(default: Color32) -> Color32 {
    if nebula_active() {
        Color32::from_rgba_unmultiplied(0x9a, 0x8c, 0xff, 78)
    } else if kupfer_active() {
        Color32::from_rgba_unmultiplied(0xd9, 0x9b, 0x74, 80)
    } else {
        default
    }
}

/// Botón principal de KupferUI: cobre satinado en degradado.
pub fn copper_button(p: &Painter, rect: Rect, hovered: bool) {
    let light = |c: Color32| if hovered { c.gamma_multiply(1.08) } else { c };
    let stops = if nebula_active() {
        [
            (0.0, light(GOLD_LIGHT)),
            (0.55, light(GOLD)),
            (1.0, light(GOLD_DEEP)),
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
    if dark && nebula_active() {
        // paleta de Cosmos: cristal translúcido sobre la nebulosa (el fondo lo pinta `paint_backdrop`)
        Palette {
            bg: Color32::from_rgba_unmultiplied(0x0b, 0x0f, 0x1f, 150),
            card: Color32::from_rgba_unmultiplied(0x14, 0x1a, 0x36, 205),
            elevated: Color32::from_rgba_unmultiplied(0x1c, 0x23, 0x45, 225),
            drawer: Color32::from_rgba_unmultiplied(0x08, 0x0b, 0x19, 175),
            footer: Color32::from_rgba_unmultiplied(0x06, 0x08, 0x11, 205),
            card_stroke: Color32::from_rgba_unmultiplied(0x9a, 0xa4, 0xff, 52),
            text: Color32::from_rgb(0xee, 0xf0, 0xfb),
            weak: Color32::from_rgb(0x8e, 0x95, 0xb8),
            track: Color32::from_rgba_unmultiplied(0xff, 0xff, 0xff, 24),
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
    let accent = if compact && !kupfer_active() && !nebula_active() {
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
    v.window_fill = if dark && nebula_active() {
        Color32::from_rgb(0x10, 0x15, 0x2e) // los diálogos y menús no deben ser translúcidos
    } else {
        p.card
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
    if dark && nebula_active() {
        v.extreme_bg_color = Color32::from_rgb(0x08, 0x0b, 0x18);
        v.widgets.inactive.bg_fill = Color32::from_rgb(0x1c, 0x22, 0x44);
        v.widgets.inactive.weak_bg_fill = v.widgets.inactive.bg_fill;
        v.widgets.hovered.bg_fill = Color32::from_rgb(0x28, 0x30, 0x5c);
        v.widgets.hovered.weak_bg_fill = v.widgets.hovered.bg_fill;
    }
    let active = if nebula_active() {
        GOLD_DEEP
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
    let compact = matches!(
        pref,
        ThemePref::Compact | ThemePref::Kupfer | ThemePref::Nebula
    );
    COMPACT.store(compact, Ordering::Relaxed);
    NEBULA.store(pref == ThemePref::Nebula, Ordering::Relaxed);
    KUPFER.store(pref == ThemePref::Kupfer, Ordering::Relaxed);
    ctx.set_visuals_of(Theme::Dark, visuals(true));
    ctx.set_visuals_of(Theme::Light, visuals(false));
    ctx.set_theme(match pref {
        ThemePref::Dark | ThemePref::Compact | ThemePref::Kupfer | ThemePref::Nebula => {
            egui::ThemePreference::Dark
        }
        ThemePref::Light => egui::ThemePreference::Light,
        ThemePref::System => egui::ThemePreference::System,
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
    // Cosmos: la curva pasa de dorado (izquierda) a cian (derecha)
    let nebula = nebula_active();
    let tint = |i: usize| {
        if nebula {
            lerp_color(GOLD, CYAN, i as f32 / (n - 1) as f32)
        } else {
            color
        }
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

/// Fondo de Cosmos: espacio profundo, resplandor índigo-violeta y un campo de estrellas fijo.
pub fn paint_backdrop(painter: &Painter, rect: Rect, radius: u8) {
    painter.rect_filled(rect, radius, COSMOS_BASE);
    let p = painter.with_clip_rect(rect);
    let (w, h) = (rect.width(), rect.height());
    // velo de nebulosa: pizarra #0b0f1f hacia abajo, resplandor violeta arriba y cian tenue abajo
    glow(
        &p,
        rect.min + egui::vec2(w * 0.28, h * 0.22),
        w.min(h * 1.2) * 0.62,
        VIOLET,
        46,
    );
    glow(
        &p,
        rect.min + egui::vec2(w * 0.80, h * 0.78),
        w.min(h * 1.2) * 0.50,
        CYAN,
        22,
    );
    glow(
        &p,
        rect.min + egui::vec2(w * 0.60, h * 0.05),
        w.min(h) * 0.35,
        Color32::from_rgb(0x4f, 0x46, 0xe5),
        26,
    );
    // estrellas: posiciones pseudoaleatorias fijas (relativas al tamaño de la ventana)
    let mut seed: u32 = 0x9e37_79b9;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    for i in 0..84u32 {
        let (u, v, size, lum) = (next(), next(), next(), next());
        let pos = rect.min + egui::vec2(u * w, v * h);
        let tone = match i % 11 {
            0 | 5 => GOLD,
            3 | 8 => CYAN,
            _ => Color32::from_rgb(0xdd, 0xe3, 0xff),
        };
        let alpha = (50.0 + 150.0 * lum) as u8;
        let r = 0.45 + size * 0.75;
        p.circle_filled(pos, r, with_alpha(tone, alpha));
        if size > 0.93 {
            // las más brillantes llevan un pequeño halo
            p.circle_filled(pos, r * 3.2, with_alpha(tone, 16));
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
        let stops = if nebula_active() {
            [(0.0, GOLD_DEEP), (0.55, GOLD), (1.0, GOLD_LIGHT)]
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
    if nebula_active() && color == accent() {
        // nodo cometa: núcleo blanco-cian con halo cian y una estela que se desvanece
        let tail = (c.x - bar.min.x).min(34.0);
        if tail > 4.0 {
            let hh = 2.2;
            let mut mesh = egui::Mesh::default();
            let clear = with_alpha(GOLD_LIGHT, 0);
            let hot = with_alpha(Color32::from_rgb(0xc8, 0xf1, 0xff), (170.0 * a) as u8);
            mesh.colored_vertex(Pos2::new(c.x - tail, c.y - hh), clear);
            mesh.colored_vertex(Pos2::new(c.x - tail, c.y + hh), clear);
            mesh.colored_vertex(Pos2::new(c.x, c.y - hh), hot);
            mesh.colored_vertex(Pos2::new(c.x, c.y + hh), hot);
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(1, 3, 2);
            p.add(Shape::mesh(mesh));
        }
        p.circle_filled(c, 12.0, CYAN.gamma_multiply(0.07 * a));
        p.circle_filled(c, 8.5, CYAN.gamma_multiply(0.20 * a));
        p.circle_filled(c, 5.0, Color32::from_rgb(0xe6, 0xfa, 0xff));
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
    let (c0, c1, c2) = if nebula_active() {
        (GOLD_DEEP, GOLD, CYAN)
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
    fn icon_has_expected_size_and_transparent_corners() {
        let px = app_icon_rgba(64);
        assert_eq!(px.len(), 64 * 64 * 4);
        assert_eq!(px[3], 0, "la esquina es transparente");
        let mid = ((32 * 64 + 32) * 4 + 3) as usize;
        assert_eq!(px[mid], 255, "el centro es opaco");
    }
}
