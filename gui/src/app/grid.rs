//! Vista Multi-USB: una tarjeta por unidad de destino, con sus barras, velocidad y controles, y
//! debajo los controles de todas y el uso de la RAM.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Color32, Layout, Margin, RichText, Sense, Stroke, Ui};

use super::detail::{elide, hms_or_dash, pair_str, title_button};
use super::*;
use crate::drives::DriveInfo;
use crate::theme::{accent, paint_icon, sparkline, Icon};

/// Alto máximo de la lista antes de desplazarse.
const LIST_H: f32 = 420.0;

/// Botón de solo icono dentro de una tarjeta.
fn small_button(ui: &mut Ui, icon: Icon, color: Color32, hint: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 18.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 4, color.gamma_multiply(0.18));
    }
    paint_icon(ui.painter(), rect.center(), icon, color);
    resp.on_hover_text(hint).clicked()
}

/// Barra con un texto encima.
fn labeled_bar(ui: &mut Ui, width: f32, frac: f32, text: &str, track: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 15.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4, track);
    let mut done = rect;
    done.set_width(rect.width() * frac.clamp(0.0, 1.0));
    painter.rect_filled(done, 4, accent().gamma_multiply(0.45));
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(11.0),
        ui.visuals().text_color(),
    );
}

impl App {
    pub(super) fn grid_view(&mut self, ui: &mut Ui, views: &[View], actions: &mut Vec<Action>) {
        self.drives
            .refresh(views.iter().map(|v| v.dest.clone()).collect());
        let mut open = None;
        // las unidades se consultan en otro hilo: repintar para ver las recién conectadas
        ui.ctx().request_repaint_after(Duration::from_secs(2));
        egui::ScrollArea::vertical()
            .max_height(LIST_H)
            .min_scrolled_height(LIST_H)
            .show(ui, |ui| {
                for v in views {
                    if self.drive_card(ui, v, actions) {
                        open = Some(v.id);
                    }
                }
                // memorias conectadas sin copia: a la vista, en espera
                for (root, name, d) in self.drives.units() {
                    if !views.iter().any(|v| v.dest.starts_with(&root)) {
                        self.idle_card(ui, &name, d);
                    }
                }
            });
        self.grid_toolbar(ui, views, actions);
        if let Some(id) = open {
            self.selected = Some(id);
            self.settings.variant = 0;
            let _ = self.settings.save();
        }
    }

    /// Tarjeta de una memoria sin copia.
    fn idle_card(&self, ui: &mut Ui, name: &str, d: DriveInfo) {
        let p = palette(ui.visuals().dark_mode);
        egui::Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.card_stroke))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(9, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (icon, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
                    paint_icon(ui.painter(), icon.center(), Icon::Drive, p.weak);
                    ui.label(RichText::new(format!("{name} • USB")).size(12.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let used = pair_str(d.total - d.free, d.total);
                        ui.label(RichText::new(used).size(10.5).color(p.weak));
                    });
                });
                let used = (d.total - d.free) as f32 / d.total.max(1) as f32;
                let width = ui.available_width();
                labeled_bar(ui, width, used, self.t(K::StatusWaiting), p.track);
            });
    }

    /// Tarjeta de una copia. `true` si se pulsó su nombre (abrir en la vista clásica).
    fn drive_card(&mut self, ui: &mut Ui, v: &View, actions: &mut Vec<Action>) -> bool {
        let p = palette(ui.visuals().dark_mode);
        let done = matches!(v.phase, Phase::Finished | Phase::Cancelled);
        let info = self.drives.get(&v.dest);
        let mut open = false;
        let stroke = if v.phase == Phase::Copying {
            accent()
        } else {
            p.card_stroke
        };
        egui::Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, stroke))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(9, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 3.0);

                // cabecera: unidad, tipo y espacio
                ui.horizontal(|ui| {
                    let (icon, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
                    paint_icon(ui.painter(), icon.center(), Icon::Drive, accent());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(d) = info {
                            let used = pair_str(d.total - d.free, d.total);
                            ui.label(RichText::new(used).size(10.5).color(p.weak));
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let name = if v.dest_label.is_empty() {
                                &v.title
                            } else {
                                &v.dest_label
                            };
                            let mut head = name.clone();
                            if let Some(d) = info {
                                let kind = if d.usb { "USB" } else { self.t(K::LocalDisk) };
                                head = format!("{head} • {kind}");
                            }
                            if self.settings.cfg.ram_boost {
                                head = format!("{head} • RAM");
                            }
                            let label = egui::Label::new(RichText::new(head).size(12.0).strong())
                                .truncate()
                                .sense(Sense::click());
                            open = ui.add(label).clicked();
                        });
                    });
                });

                // barras a la izquierda, velocidad a la derecha
                ui.horizontal(|ui| {
                    let graph_w = 104.0;
                    let bars_w = (ui.available_width() - graph_w - 6.0).max(120.0);
                    ui.vertical(|ui| {
                        ui.set_width(bars_w);
                        let file_frac = if v.file_size > 0 {
                            v.file_done as f32 / v.file_size as f32
                        } else {
                            0.0
                        };
                        let file = v
                            .cur_src
                            .file_name()
                            .map_or_else(|| "—".into(), |n| n.to_string_lossy().into_owned());
                        let file = elide(&file, 40);
                        labeled_bar(ui, bars_w, file_frac, &file, p.track);
                        let total = format!("{}  {:.0} %", self.t(K::Total), v.frac * 100.0);
                        labeled_bar(ui, bars_w, v.frac, &total, p.track);
                    });
                    let (graph, _) =
                        ui.allocate_exact_size(egui::vec2(graph_w, 38.0), Sense::hover());
                    ui.painter().rect_filled(graph, 4, p.track);
                    sparkline(ui.painter(), graph.shrink(2.0), &v.speed_hist, accent());
                    ui.painter().text(
                        graph.right_bottom() - egui::vec2(4.0, 2.0),
                        egui::Align2::RIGHT_BOTTOM,
                        speed_str(v.speed),
                        egui::FontId::proportional(10.5),
                        p.text,
                    );
                });

                // pie: cola, tiempo restante y controles
                ui.horizontal(|ui| {
                    let status = if v.prompt.is_some() {
                        RichText::new(self.t(K::NeedsAnswer)).color(WARN)
                    } else if v.phase == Phase::Queued {
                        RichText::new(self.t(K::StatusWaiting)).color(p.weak)
                    } else {
                        let left = v.files_total.saturating_sub(v.files_done);
                        let text = format!(
                            "{}: {left}/{}   ETA {}",
                            self.t(K::FilesQueued),
                            v.files_total,
                            hms_or_dash(v.eta)
                        );
                        RichText::new(text).color(p.weak)
                    };
                    ui.label(status.size(10.5));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if done {
                            if small_button(ui, Icon::Cross, p.weak, self.t(K::Remove)) {
                                actions.push(Action::Remove(v.id));
                            }
                            return;
                        }
                        if small_button(ui, Icon::Cross, DANGER, self.t(K::Cancel)) {
                            actions.push(Action::Cancel(v.id));
                        }
                        let (icon, hint) = if v.paused {
                            (Icon::Play, self.t(K::Resume))
                        } else {
                            (Icon::Pause, self.t(K::Pause))
                        };
                        if small_button(ui, icon, WARN, hint) {
                            v.shared.pause.store(!v.paused, Ordering::Relaxed);
                        }
                    });
                });
            });
        open
    }

    /// Controles de todas las copias y uso de la RAM.
    fn grid_toolbar(&mut self, ui: &mut Ui, views: &[View], actions: &mut Vec<Action>) {
        let p = palette(ui.visuals().dark_mode);
        let active: Vec<&View> = views
            .iter()
            .filter(|v| !matches!(v.phase, Phase::Finished | Phase::Cancelled))
            .collect();
        ui.horizontal(|ui| {
            let all_paused = !active.is_empty() && active.iter().all(|v| v.paused);
            let label = if all_paused {
                self.t(K::ResumeAll)
            } else {
                self.t(K::PauseAll)
            };
            if title_button(ui, label, None).clicked() {
                for v in &active {
                    v.shared.pause.store(!all_paused, Ordering::Relaxed);
                }
            }
            // cancelar todo pide una segunda pulsación
            let armed = self
                .cancel_armed
                .is_some_and(|t| t.elapsed() < Duration::from_secs(3));
            let label = if armed {
                self.t(K::ConfirmCancel)
            } else {
                self.t(K::CancelAll)
            };
            if title_button(ui, label, armed.then_some(DANGER)).clicked() {
                if armed {
                    actions.extend(active.iter().map(|v| Action::Cancel(v.id)));
                    self.cancel_armed = None;
                } else {
                    self.cancel_armed = Some(Instant::now());
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let Some((free, total)) = reinschrift::ram::system_memory() else {
                    return;
                };
                let used = total.saturating_sub(free);
                let gb = |b: u64| b as f64 / f64::from(1u32 << 30);
                let mut text = format!(
                    "RAM {:.1} / {:.1} GB ({:.0} %)",
                    gb(used),
                    gb(total),
                    used as f64 * 100.0 / total.max(1) as f64
                );
                if self.settings.cfg.ram_boost {
                    let mb = reinschrift::ram::reserved_bytes() / (1024 * 1024);
                    text = format!("{text} • Buf {mb} MB");
                }
                let color = if self.settings.cfg.ram_boost {
                    accent()
                } else {
                    p.weak
                };
                let label = egui::Label::new(RichText::new(text).size(10.5).color(color))
                    .sense(Sense::click());
                // pulsar el indicador activa o desactiva el búfer
                if ui.add(label).on_hover_text(self.t(K::SmartRam)).clicked() {
                    self.set_ram_boost(!self.settings.cfg.ram_boost);
                }
            });
        });
    }
}
