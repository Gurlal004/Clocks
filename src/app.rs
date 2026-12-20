use crate::clock_widget::{draw_clock_card, ClockAction};
use crate::state::{AppState, ClockEntry};
use crate::timezones::search_timezones;
use chrono::Utc;
use egui::{
    Color32, RichText, Rounding, ScrollArea, Vec2, ViewportBuilder, ViewportCommand, ViewportId,
    WindowLevel,
};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub struct ClocksApp {
    pub state: AppState,
    pub search_query: String,
    pub show_search: bool,
    pub focus_search: bool,
    pub show_settings: bool,
    pub is_visible: Arc<AtomicBool>,
    pub should_quit: Arc<AtomicBool>,
    last_visible: bool,
    last_always_on_top: bool,
    initialized_root: bool,
    initialized_vps: HashSet<ViewportId>,
    pos_dirty: bool,
}

impl ClocksApp {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        is_visible: Arc<AtomicBool>,
        should_quit: Arc<AtomicBool>,
    ) -> Self {
        let state = AppState::load();
        let always_on_top = state.always_on_top;
        Self {
            state,
            search_query: String::new(),
            show_search: false,
            focus_search: false,
            show_settings: false,
            is_visible,
            should_quit,
            last_visible: true,
            last_always_on_top: always_on_top,
            initialized_root: false,
            initialized_vps: HashSet::new(),
            pos_dirty: false,
        }
    }

    fn window_level(&self) -> WindowLevel {
        if self.state.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }
    }
}

impl eframe::App for ClocksApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let visible = self.is_visible.load(Ordering::SeqCst);
        let vis_changed = visible != self.last_visible;
        self.last_visible = visible;

        let level = self.window_level();
        let level_changed = self.state.always_on_top != self.last_always_on_top;
        self.last_always_on_top = self.state.always_on_top;

        if visible {
            ctx.request_repaint_after(Duration::from_secs(5));
        }

        let now_utc = Utc::now();
        let mut remove_idx: Option<usize> = None;

        // Render Clock #0 in the root viewport so winit's event loop stays active for hover & drag!
        if !self.state.active_clocks.is_empty() {
            let clock = self.state.active_clocks[0].clone();
            if !self.initialized_root {
                self.initialized_root = true;
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(164.0, 108.0)));
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
            }
            if vis_changed {
                ctx.send_viewport_cmd(ViewportCommand::Visible(visible));
            }
            if level_changed {
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
            }

            if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                let new_pos = [outer.min.x, outer.min.y];
                if self.state.active_clocks[0].pos != Some(new_pos) {
                    self.state.active_clocks[0].pos = Some(new_pos);
                    self.pos_dirty = true;
                }
            }

            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
                .show(ctx, |ui| {
                    let (_rect, action) = draw_clock_card(
                        ui,
                        &clock,
                        now_utc,
                        self.state.day_color,
                        self.state.night_color,
                        self.state.use_24h,
                        false,
                    );
                    match action {
                        ClockAction::DragStarted => {
                            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                        }
                        ClockAction::Remove => {
                            remove_idx = Some(0);
                        }
                        ClockAction::OpenSearch => {
                            self.show_search = !self.show_search;
                            if self.show_search {
                                self.show_settings = false;
                                self.focus_search = true;
                            }
                        }
                        ClockAction::OpenSettings => {
                            self.show_settings = !self.show_settings;
                            if self.show_settings {
                                self.show_search = false;
                            }
                        }
                        ClockAction::None => {}
                    }
                });
        }

        // Render Clocks #1..N as independent floating viewports
        let count = self.state.active_clocks.len();
        for idx in 1..count {
            let clock = self.state.active_clocks[idx].clone();
            let vp_id = ViewportId::from_hash_of(("clock_tile", &clock.city, &clock.tz_name));
            let default_pos = clock
                .pos
                .unwrap_or_else(|| [120.0 + (idx as f32) * 184.0, 120.0]);

            let mut builder = ViewportBuilder::default()
                .with_title(&clock.city)
                .with_decorations(false)
                .with_transparent(true)
                .with_taskbar(false)
                .with_inner_size([164.0, 108.0])
                .with_window_level(level)
                .with_visible(visible);

            if self.initialized_vps.insert(vp_id) {
                builder = builder.with_position(default_pos);
            }

            ctx.show_viewport_immediate(vp_id, builder, |vp_ctx, _class| {
                if vis_changed {
                    vp_ctx.send_viewport_cmd(ViewportCommand::Visible(visible));
                }
                if level_changed {
                    vp_ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
                }

                // Save updated screen position when dragged
                if let Some(outer) = vp_ctx.input(|i| i.viewport().outer_rect) {
                    let new_pos = [outer.min.x, outer.min.y];
                    if self.state.active_clocks[idx].pos != Some(new_pos) {
                        self.state.active_clocks[idx].pos = Some(new_pos);
                        self.pos_dirty = true;
                    }
                }

                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
                    .show(vp_ctx, |ui| {
                        let (_rect, action) = draw_clock_card(
                            ui,
                            &clock,
                            now_utc,
                            self.state.day_color,
                            self.state.night_color,
                            self.state.use_24h,
                            false,
                        );

                        match action {
                            ClockAction::DragStarted => {
                                vp_ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                            }
                            ClockAction::Remove => {
                                remove_idx = Some(idx);
                            }
                            ClockAction::OpenSearch => {
                                self.show_search = !self.show_search;
                                if self.show_search {
                                    self.show_settings = false;
                                    self.focus_search = true;
                                }
                            }
                            ClockAction::OpenSettings => {
                                self.show_settings = !self.show_settings;
                                if self.show_settings {
                                    self.show_search = false;
                                }
                            }
                            ClockAction::None => {}
                        }
                    });
            });
        }

        if let Some(idx) = remove_idx {
            self.state.remove_clock(idx);
        }

        // Persist updated clock positions once dragging finishes
        if self.pos_dirty && !ctx.input(|i| i.pointer.any_down()) {
            self.state.save();
            self.pos_dirty = false;
        }

        // Floating '+' Search & Recents window
        if self.show_search && visible {
            let search_vp = ViewportId::from_hash_of("clocks_search_popup");
            let builder = ViewportBuilder::default()
                .with_title("Add Clock")
                .with_decorations(false)
                .with_transparent(true)
                .with_taskbar(false)
                .with_inner_size([380.0, 260.0])
                .with_window_level(WindowLevel::AlwaysOnTop);

            ctx.show_viewport_immediate(search_vp, builder, |vp_ctx, _class| {
                if self.focus_search {
                    vp_ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(22, 24, 32, 248))
                            .rounding(Rounding::same(14.0))
                            .inner_margin(egui::Margin::same(12.0)),
                    )
                    .show(vp_ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Add Clock").strong().color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("×").clicked() {
                                    self.show_search = false;
                                }
                            });
                        });
                        ui.add_space(6.0);

                        let search_resp = ui.add_sized(
                            Vec2::new(ui.available_width(), 28.0),
                            egui::TextEdit::singleline(&mut self.search_query)
                                .hint_text("Type city or country (Melbourne, Dubai, New Delhi)..."),
                        );
                        if self.focus_search {
                            search_resp.request_focus();
                            self.focus_search = false;
                        }

                        if search_resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            && !self.search_query.trim().is_empty()
                        {
                            let matches = search_timezones(&self.search_query, 1);
                            if let Some(first) = matches.into_iter().next() {
                                self.state.add_clock(ClockEntry {
                                    city: first.city,
                                    country: first.country,
                                    tz_name: first.tz_name,
                                    pos: None,
                                });
                                self.search_query.clear();
                                self.show_search = false;
                            }
                        }

                        if !self.search_query.trim().is_empty() {
                            ui.add_space(6.0);
                            let results = search_timezones(&self.search_query, 6);
                            ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
                                for item in results {
                                    let preview = item
                                        .parse_tz()
                                        .map(|tz| now_utc.with_timezone(&tz).format("%H:%M").to_string())
                                        .unwrap_or_else(|| "--:--".to_string());
                                    let label = format!("{} ({}) — {}", item.city, item.country, preview);
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(label).color(Color32::WHITE))
                                                .fill(Color32::from_rgb(38, 42, 54))
                                                .min_size(Vec2::new(ui.available_width(), 24.0)),
                                        )
                                        .clicked()
                                    {
                                        self.state.add_clock(ClockEntry {
                                            city: item.city,
                                            country: item.country,
                                            tz_name: item.tz_name,
                                            pos: None,
                                        });
                                        self.search_query.clear();
                                        self.show_search = false;
                                        break;
                                    }
                                }
                            });
                        } else if !self.state.recents.is_empty() {
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new("Recents:")
                                        .size(11.5)
                                        .color(Color32::from_rgb(160, 165, 180)),
                                );
                                let recents = self.state.recents.clone();
                                for entry in recents {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(&entry.city)
                                                    .size(11.5)
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(Color32::from_rgb(42, 46, 58))
                                            .rounding(Rounding::same(10.0)),
                                        )
                                        .clicked()
                                    {
                                        self.state.add_clock(entry);
                                        self.show_search = false;
                                    }
                                }
                            });
                        }
                    });
            });
        }

        // Floating '⚙' Settings window
        if self.show_settings && visible {
            let settings_vp = ViewportId::from_hash_of("clocks_settings_popup");
            let builder = ViewportBuilder::default()
                .with_title("Clocks Settings")
                .with_decorations(false)
                .with_transparent(true)
                .with_taskbar(false)
                .with_inner_size([340.0, 175.0])
                .with_window_level(WindowLevel::AlwaysOnTop);

            ctx.show_viewport_immediate(settings_vp, builder, |vp_ctx, _class| {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(22, 24, 32, 248))
                            .rounding(Rounding::same(14.0))
                            .inner_margin(egui::Margin::same(12.0)),
                    )
                    .show(vp_ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Settings").strong().color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("×").clicked() {
                                    self.show_settings = false;
                                }
                            });
                        });
                        ui.add_space(6.0);

                        ui.horizontal_wrapped(|ui| {
                            let fmt_label = if self.state.use_24h {
                                "Format: 24-Hour"
                            } else {
                                "Format: 12-Hour"
                            };
                            if ui.button(fmt_label).clicked() {
                                self.state.use_24h = !self.state.use_24h;
                                self.state.save();
                            }

                            ui.add_space(8.0);
                            ui.label(RichText::new("Day:").color(Color32::WHITE));
                            if ui.color_edit_button_srgb(&mut self.state.day_color).changed() {
                                self.state.save();
                            }

                            ui.label(RichText::new("Night:").color(Color32::WHITE));
                            if ui.color_edit_button_srgb(&mut self.state.night_color).changed() {
                                self.state.save();
                            }
                        });

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Red / Blue").clicked() {
                                self.state.day_color = [205, 42, 42];
                                self.state.night_color = [24, 58, 138];
                                self.state.save();
                            }
                            if ui.button("White / Dark").clicked() {
                                self.state.day_color = [255, 255, 255];
                                self.state.night_color = [28, 28, 30];
                                self.state.save();
                            }
                            if ui
                                .checkbox(&mut self.state.always_on_top, "Always on top")
                                .changed()
                            {
                                self.state.save();
                            }
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Hide (Ctrl+Shift+Space)").clicked() {
                                self.show_settings = false;
                                self.is_visible.store(false, Ordering::SeqCst);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .button(
                                        RichText::new("Quit")
                                            .color(Color32::from_rgb(255, 110, 110)),
                                    )
                                    .clicked()
                                {
                                    self.state.save();
                                    std::process::exit(0);
                                }
                            });
                        });
                    });
            });
        }
    }
}
