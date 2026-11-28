use eframe::egui::{self, ComboBox, TextBuffer};

use crate::{
    libs::Pool,
    model::{LyricType, Song},
};
// #[derive(Default)]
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
        ui.horizontal(|ui| {
            let title = ui.label("Title:");

            ui.text_edit_singleline(&mut self.title)
                .labelled_by(title.id);
        });
        let rect = ui.available_rect_before_wrap();
        let third_width = rect.width() / 3.0;
        let footer_height = 50.0;
        let half_height = (rect.height() - footer_height) / 2.0;
        let top_left = egui::Rect::from_min_size(rect.min, egui::vec2(third_width, half_height));

        let top_right = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + third_width, rect.min.y),
            egui::vec2(third_width * 2.0, half_height),
        );

        let bottom_left = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, rect.min.y + half_height),
            egui::vec2(third_width, half_height),
        );

        let bottom_right = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + third_width, rect.min.y + half_height),
            egui::vec2(third_width * 2.0, half_height),
        );
        let footer = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, rect.min.y + (half_height * 2.0)),
            egui::vec2(rect.width(), footer_height),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(top_left), |ui| {
            // ui.label("Top Left");
            ui.vertical(|ui| {
                for (lyric, _) in &self.song.lyrics {
                    ui.horizontal(|ui| {
                        ui.label(lyric.complete());
                        if ui.button(">>").clicked() {
                            self.song.order.push(lyric.clone());
                        }
                    });
                }
            });
        });

        ui.scope_builder(egui::UiBuilder::new().max_rect(top_right), |ui| {
            // ui.label("Top Right");
            ui.vertical(|ui| {
                for lyric in &self.song.order {
                    ui.label(lyric.complete());
                }
            });
        });

        ui.scope_builder(egui::UiBuilder::new().max_rect(bottom_left), |ui| {
            // ui.label("Bottom Left");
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
                if ui.button("+").clicked() && !self.input.is_empty() {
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

        ui.scope_builder(egui::UiBuilder::new().max_rect(bottom_right), |ui| {
            // ui.label("Bottom Right");

            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("scrollable_lyrics")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label("All the sections:");
                            for (lyric, text) in &self.song.lyrics {
                                ui.label(format!(
                                    "{} {}:\n{}",
                                    lyric.string(),
                                    lyric.num() + 1,
                                    text
                                ));
                            }
                        });
                        ui.vertical(|ui| {
                            ui.label("In order:");
                            for id in &self.song.order {
                                ui.label(format!(
                                    "{} {}:\n{}",
                                    id.string(),
                                    id.num() + 1,
                                    self.song.lyrics[id]
                                ));
                            }
                        });
                    });
                });
            ui.separator();
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
            if ui.button("Save").clicked() && !self.title.is_empty() {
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
