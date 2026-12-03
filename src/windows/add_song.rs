use eframe::egui::{self, ComboBox, FontFamily, RichText, TextBuffer};

use crate::{
    libs::Pool,
    model::{LyricType, Song},
    windows::BLACK,
};

pub struct AddSong {
    title: String,
    input: String,
    current_type: LyricType,
    song: Song,
    pool: Pool,
}

impl AddSong {
    pub fn new(pool: Pool) -> Self {
        Self {
            pool,
            input: String::new(),
            current_type: LyricType::default(),
            song: Song::default(),
            title: String::new(),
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
        let top_right = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + third_width, rect.min.y + footer_height),
            egui::vec2(third_width * 2.0, half_height),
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

        let bottom_right = egui::Rect::from_min_size(
            egui::pos2(
                rect.min.x + third_width + third_width,
                rect.min.y + half_height + footer_height,
            ),
            egui::vec2(third_width, half_height),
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
                ).labelled_by(title.id);
                // ui.text_edit_singleline(&mut self.title)
                //     .labelled_by(title.id);
            });
        });
        panel(ui, top_left, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("available_song_sections")
                .show(ui, |ui| {
                    for (lyric, _) in &self.song.lyrics {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(lyric.complete()).color(BLACK));

                            if ui.button(">>").on_hover_text("Agregar sección").clicked() {
                                self.song.order.push(lyric.clone());
                            }
                        });
                    }
                });
        });
        // ui.scope_builder(egui::UiBuilder::new().max_rect(top_left), |ui| {
        //     let available_size = ui.available_size();
        //     // ui.label("Top Left");
        //     egui::Frame::new().fill(LIGHT_GRAY).corner_radius(4).inner_margin(5).outer_margin(20).show(ui, |ui|{
        //         ui.set_min_size(available_size);
        //         ui.vertical(|ui| {
        //             for (lyric, _) in &self.song.lyrics {
        //                 ui.horizontal(|ui| {
        //                     ui.label(lyric.complete());
        //                     if ui.button(">>").on_hover_text("Agregar sección").clicked() {
        //                         self.song.order.push(lyric.clone());
        //                     }
        //                 });
        //             }
        //         });
        //     });
        // });
        panel(ui, top_right, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("selected_song_sections")
                .show(ui, |ui| {
                    for i in 0..self.song.order.len() {
                        ui.horizontal(|ui| {
                            if let Some(song) = self.song.order.get(i) {
                                ui.label(RichText::new(song.complete()).color(BLACK));
                                if ui.button("<<").on_hover_text("Remover sección").clicked() {
                                    self.song.order.remove(i);
                                }
                            }
                        });
                    }
                });
        });
        // ui.scope_builder(egui::UiBuilder::new().max_rect(top_right), |ui| {
        //     let available_size = ui.available_size();
        //     // ui.label("Top Left");
        //     egui::Frame::new().fill(LIGHT_GRAY).corner_radius(4).inner_margin(5).outer_margin(20).show(ui, |ui|{
        //         ui.set_min_size(available_size);
        //     });
        // });
        panel(ui, bottom_left, |ui| {
            ComboBox::from_label("Sección")
                .selected_text(self.current_type.string())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.current_type, LyricType::Verse(0), "Verse");
                    ui.selectable_value(&mut self.current_type, LyricType::Chorus(0), "Chorus");
                    ui.selectable_value(&mut self.current_type, LyricType::Bridge(0), "Bridge");
                });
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
                    self.song.order.clear();
                    self.current_type = LyricType::Verse(0);
                }
            });
        });

        // ui.scope_builder(egui::UiBuilder::new().max_rect(bottom_left), |ui| {
        //     // ui.label("Bottom Left");
        //     let available_size = ui.available_size();
        //     // ui.label("Top Left");
        //     egui::Frame::new().fill(LIGHT_GRAY).corner_radius(4).inner_margin(5).outer_margin(20).show(ui, |ui|{
        //         ui.set_min_size(available_size);
        // });
        // });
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
        panel(ui, bottom_right, |ui| {
            // ui.separator();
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
            // ui.separator();
        });

        // ui.scope_builder(egui::UiBuilder::new().max_rect(bottom_right), |ui| {
        //     // ui.label("Bottom Right");

        //     let available_size = ui.available_size();
        //     // ui.label("Top Left");
        //     egui::Frame::new().fill(LIGHT_GRAY).corner_radius(4).inner_margin(5).outer_margin(20).show(ui, |ui|{
        //         ui.set_min_size(available_size);

        //     });
        // });
        // panel(ui, footer, add_contents);
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
            if ui.button("Guardar").clicked() && !self.title.is_empty() {
                self.song.set_title(self.title.take());
                println!(
                    "Saving song: {} with lyrics: \n{:#?}",
                    self.song.title(),
                    self.song.lyrics
                );
                if let Err(e) = self.pool.rt.block_on(self.song.save(&self.pool.db)) {
                    println!("{}", e);
                } else {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        });
        // ui.horizontal(|ui|{
        //     ui.vertical(|ui|{

        //         ui.separator();

        //         // let type_ = ui.label("lyric-block-type");

        //         // ui.label(format!("{:#?}",self.song));

        //     });

        // });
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
// use crate::components::{SongInput, TextInput};
// use gpui::*;
// pub struct AddSong {
//     pub text_input: Entity<SongInput>,
// }

// impl Render for AddSong {
//     fn render(
//         &mut self,
//         window: &mut gpui::Window,
//         cx: &mut gpui::prelude::Context<Self>,
//     ) -> impl gpui::prelude::IntoElement {
//         // let handle = text_input.focus_handle(cx);
//         // window.handle_input(&handle, ElementInputHandler::new(Bounds { origin: Point { x: px(5.0), y: px(5.0) }, size: Size { width: px(80.0), height: px(10.0) } }, text_input.clone()), cx);
//         div()
//             .cursor(CursorStyle::IBeam)
//             .child("ADD SONG")
//             .child(self.text_input.clone())
//             .into_any_element()
//     }
// }
