use eframe::egui::{self, Color32, ComboBox, FontFamily, Id, RichText, TextBuffer};

use crate::{
    components::custom_button, libs::Pool, model::{LyricType, Song}, windows::{BLACK, WHITE},
};

pub struct SongWindow {
    title: String,
    input: String,
    current_type: LyricType,
    song: Song,
    pool: Pool,
    new: bool,
    error: Option<String>
}

impl SongWindow {
    pub fn new(pool: Pool) -> Self {
        Self {
            pool,
            input: String::new(),
            current_type: LyricType::default(),
            song: Song::default(),
            title: String::new(),
            new: true,
            error: None,
        }
    }

    pub fn from_song(pool: Pool, song: Song) -> Self {
        Self {
            title: song.title().to_owned(),
            input: String::new(),
            current_type: LyricType::default(),
            song,
            pool,
            new: false,
            error: None,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let rect = ui.available_rect_before_wrap();
        let third_width = rect.width() / 3.0;
        let footer_height = 50.0;
        let half_height = (rect.height() / 2.0) - footer_height;
        let top_left = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, rect.min.y + footer_height),
            egui::vec2(third_width, half_height),
        );
        let header = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, rect.min.y),
            egui::vec2(rect.width(), footer_height),
        );
        let selected_items_rect = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + third_width, rect.min.y + footer_height),
            egui::vec2(third_width, half_height),
        );
        let bottom_middle = egui::Rect::from_min_size(
            egui::pos2(
                rect.min.x + third_width,
                rect.min.y + half_height + footer_height,
            ),
            egui::vec2(third_width, half_height),
        );
        let bottom_left = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, rect.min.y + half_height + footer_height),
            egui::vec2(third_width, half_height),
        );
        let in_order_rect = egui::Rect::from_min_size(
            egui::pos2(
                rect.min.x + third_width + third_width,
                rect.min.y + footer_height,
            ),
            egui::vec2(third_width, half_height * 2.0),
        );
        let footer = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, rect.min.y + (half_height * 2.0) + footer_height),
            egui::vec2(rect.width(), footer_height),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
            ui.horizontal(|ui| {
                let title = ui.label(RichText::new("Título:").size(20.0));
                ui.add_sized(
                    [400.0, 30.0],
                    egui::TextEdit::singleline(&mut self.title)
                        .font(egui::FontId::proportional(20.0)),
                )
                .labelled_by(title.id);
                if let Some(error) = self.error.as_ref() {
                    ui.label(RichText::new(error).size(20.0).color(Color32::RED));
                }
            });
        });
        panel(ui, top_left, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("available_song_sections")
                .show(ui, |ui| {
                    let lyrics = self.song.lyrics.keys().cloned().collect::<Vec<_>>();
                    for lyric in lyrics {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(lyric.complete()).color(BLACK));

                            if ui.button(">>").on_hover_text("Agregar sección").clicked() {
                                self.song.order.push(lyric.clone());
                            }
                            if ui.button("x").on_hover_text("Eliminar sección").clicked() {
                                self.song.order.clear();
                                println!(
                                    "Removing from: {:#?}\nkey: {:#?}",
                                    self.song.lyrics, lyric
                                );
                                self.song.lyrics.remove(&lyric);
                            }
                            if let Some(lyric) = self.song.lyrics.get(&lyric) {
                                let mut parts = lyric.split("\n");
                                let mut text = String::new();
                                for i in 0..3 {
                                    if let Some(part) = parts.next() {
                                        if i != 0 {
                                            text += "\n";
                                        }
                                        text += part;
                                    }
                                }
                                if parts.next().is_some() {
                                    text += "...";
                                }
                                ui.label(RichText::new(text).color(BLACK));
                            }
                        });
                    }
                });
        });
        panel(ui, selected_items_rect, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("selected_song_sections")
                .show(ui, |ui| {
                    for i in 0..self.song.order.len() {
                        ui.horizontal(|ui| {
                            if let Some(song) = self.song.order.get(i) {
                                ui.label(RichText::new(song.complete()).color(BLACK));
                                let text = self.song.lyrics.get(song).cloned();
                                if ui.button("<<").on_hover_text("Remover sección").clicked() {
                                    self.song.order.remove(i);
                                }
                                if let Some(text) = text {
                                    ui.label(
                                        RichText::new({
                                            let mut parts = text.split("\n");
                                            let mut result = String::new();
                                            for i in 0..3 {
                                                if let Some(part) = parts.next() {
                                                    if i != 0 {
                                                        result += "\n";
                                                    }
                                                    result += part;
                                                }
                                            }
                                            if parts.next().is_some() {
                                                result += "...";
                                            }
                                            result
                                        })
                                        .color(BLACK),
                                    );
                                }
                            }
                        });
                    }
                });
        });
        panel(ui, bottom_left, |ui| {
            ui.horizontal(|ui|{
                if custom_button(ui, Id::unique("song_window_verse"), self.current_type == LyricType::Verse(0), |ui|{
                    ui.label(RichText::new("Verse").color(WHITE));
                }).clicked() {
                    self.current_type = LyricType::Verse(0);
                }
                if custom_button(ui, Id::unique("song_window_pre_chorus"), self.current_type == LyricType::PreChorus(0), |ui|{
                    ui.label(RichText::new("Pre Chorus").color(WHITE));
                }).clicked() {
                    self.current_type = LyricType::PreChorus(0);
                }
                if custom_button(ui, Id::unique("song_window_chorus"), self.current_type == LyricType::Chorus(0), |ui|{
                    ui.label(RichText::new("Chorus").color(WHITE));
                }).clicked() {
                    self.current_type = LyricType::Chorus(0);
                }
                if custom_button(ui, Id::unique("song_window_bridge"), self.current_type == LyricType::Bridge(0), |ui|{
                    ui.label(RichText::new("Bridge").color(WHITE));
                }).clicked() {
                    self.current_type = LyricType::Bridge(0);
                }
            });
            
            // ComboBox::from_label("Sección")
            //     .selected_text(self.current_type.string())
            //     .show_ui(ui, |ui| {
            //         ui.selectable_value(&mut self.current_type, LyricType::Verse(0), "Verse");
            //         ui.selectable_value(&mut self.current_type, LyricType::Chorus(0), "Chorus");
            //         ui.selectable_value(&mut self.current_type, LyricType::Bridge(0), "Bridge");
            //     });
            let input = ui.label("Lyrics:");
            ui.horizontal(|ui| {
                ui.text_edit_multiline(&mut self.input)
                    .labelled_by(input.id);
                if ui.button("+").on_hover_text("Agregar").clicked() && !self.input.is_empty() {
                    let count = self
                        .song
                        .lyrics
                        .iter()
                        .filter(|l| l.0 == &self.current_type)
                        .count() as u8;
                    // println!("current count: {}", count);
                    self.song
                        .add_lyrics(self.current_type.with(count), self.input.take());
                    // self.song.order.clear();
                    self.current_type = LyricType::Verse(0);
                }
            });
        });
        panel(ui, bottom_middle, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("scrollable_middle_lyrics")
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("All the sections:")
                                .color(BLACK)
                                .font(egui::FontId {
                                    size: 15.0,
                                    family: FontFamily::Name("noto_sans_bold".into()),
                                })
                                .strong(),
                        );
                        ui.vertical_centered(|ui| {
                            for (lyric, text) in &self.song.lyrics {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}:\n{}",
                                        lyric.string(),
                                        lyric.num() + 1,
                                        text
                                    ))
                                    .color(BLACK),
                                );
                            }
                        });
                    });
                });
        });
        panel(ui, in_order_rect, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("scrollable_lyrics")
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("In order:")
                                .color(BLACK)
                                .font(egui::FontId {
                                    size: 15.0,
                                    family: FontFamily::Name("noto_sans_bold".into()),
                                })
                                .strong(),
                        );
                        ui.vertical_centered(|ui| {
                            for id in &self.song.order {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}:\n{}",
                                        id.string(),
                                        id.num() + 1,
                                        self.song.lyrics.get(id).unwrap_or(&String::new())
                                    ))
                                    .color(BLACK),
                                );
                            }
                        });
                    });
                });
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
            if ui.button("Guardar").clicked() {
                if !self.title.is_empty() {
                    self.song.set_title(self.title.take());
                    println!(
                        "Saving song: {} with lyrics: \n{:#?}",
                        self.song.title(),
                        self.song.lyrics
                    );
                    if self.new {
                        if let Err(e) = self.pool.rt.block_on(self.song.save(&self.pool.db)) {
                            self.error = Some(e);
                        } else {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    } else {
                        if let Err(e) = self.pool.rt.block_on(self.song.update(&self.pool.db)) {
                            self.error = Some(e);
                        } else {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                } else {
                    self.error = Some(String::from("Agregar el título a la canción para guardar"));
                }
            }
            if !self.new {
                if ui.button("Eliminar").clicked() {
                    if let Err(e) = self.pool.rt.block_on(self.song.delete(&self.pool.db)) {
                        self.error = Some(e);
                    } else {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        });
    }
}

fn panel(ui: &mut egui::Ui, rect: egui::Rect, add_contents: impl FnOnce(&mut egui::Ui)) {
    let outer_margin = 10.0;
    let inner_margin = 5.0;

    let panel_rect = rect.shrink(outer_margin);

    ui.scope_builder(egui::UiBuilder::new().max_rect(panel_rect), |ui| {
        egui::Frame::new()
            .fill(egui::Color32::LIGHT_GRAY)
            .corner_radius(4)
            .inner_margin(inner_margin)
            .show(ui, |ui| {
                let inner_size =
                    panel_rect.size() - egui::vec2(inner_margin * 2.0, inner_margin * 2.0);

                ui.set_min_size(inner_size.max(egui::Vec2::ZERO));

                add_contents(ui);
            });
    });
}
