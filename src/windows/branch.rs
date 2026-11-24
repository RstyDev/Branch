use std::collections::HashMap;

use display_info::DisplayInfo;
use eframe::egui::{
    self, CentralPanel, Color32, Id, Rect, RichText, Ui, ViewportBuilder, ViewportId, WindowLevel,
};

use crate::{
    components::custom_button,
    libs::Pool,
    model::{LyricType, SchItem, Schedule},
    windows::{AddSong, ItemSection, Projection, SongsSection},
};

// #[derive(Default)]
pub struct Branch {
    name: String,
    projection: bool,
    projection_position: Option<DisplayInfo>,
    schedule: Schedule,
    indexes: [usize;2],
    preview_indexes: [usize;2],
    add_song: Option<AddSong>,
    songs_section: SongsSection,
    pool: Pool,
}

impl Branch {
    pub fn new(
        name: String,
        project: bool,
        projection_position: Option<DisplayInfo>,
        pool: Pool,
    ) -> Self {
        let mut first_hash = vec![];
        let mut sec_hash = vec![];
        let songs_section = SongsSection::new(&pool);

        first_hash.push((
            LyricType::Verse(0),
            String::from(
                "Espíritu de Dios que muestras mi maldad
Revela tu verdad, para vivir en santidad
Transforma mi interior con tu presencia, oh Dios
Enséñame a caminar y hacer tu voluntad",
            ),
        ));
        first_hash.push((LyricType::Chorus(0),String::from("Santifícame cada día más
quiero obedecer tu palabra")));
        first_hash.push((LyricType::Verse(1),String::from("Espíritu de amor, en mi debilidad
Pon el querer como el hacer para vivir en santidad
Se mi consolador en medio del dolor
Ayúdame a perseverar y la carrera terminar")));
        sec_hash.push((
            LyricType::Chorus(0),
            String::from(
                "Santifícame cada día más
quiero obedecer tu palabra",
            ),
        ));
        let items = vec![
            SchItem::Verse {
                verses: vec![String::from("First verse"), String::from("second verse")],
            },
            SchItem::Song {
                title: String::from("first song"),
                lyrics: first_hash,
            },
            SchItem::Song {
                title: String::from("second song"),
                lyrics: sec_hash,
            },
        ];
        let schedule = Schedule::new(items);
        Self {
            name,
            projection: project,
            projection_position,
            schedule,
            add_song: None,
            pool,
            songs_section,
            preview_indexes: [0,0],
            indexes: [0,0],
        }
    }

    pub fn show_projection(&mut self, ui: &mut Ui, position: DisplayInfo) {
        let (x, y) = (position.x, position.y);
        let id = ViewportId::from_hash_of("projection");

        let builder = ViewportBuilder::default()
            .with_always_on_top()
            .with_clamp_size_to_monitor_size(true)
            .with_close_button(false)
            .with_decorations(false)
            .with_drag_and_drop(false)
            .with_fullscreen(true)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_maximized(true)
            .with_position([x as f32, y as f32]);
        ui.show_viewport_immediate(id, builder, |ui, _| {
            Projection {
                schedule: &self.schedule,
            }
            .ui(ui, self.indexes);
        });
        if ui.input(|i| i.viewport().close_requested()) {
            self.projection = false;
        }
    }
}

impl eframe::App for Branch {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        let mut fonts = egui::FontDefinitions::default();

        fonts.font_data.insert(
            "noto_sans".to_owned(),
            egui::FontData::from_static(include_bytes!(
                "../../assets/Noto_Sans/static/NotoSans-Regular.ttf"
            ))
            .into(),
        );

        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "noto_sans".to_owned());

        ui.set_fonts(fonts);
        CentralPanel::default().show(ui, |ui| {
            let rect = ui.available_rect_before_wrap();
            let header_height = rect.height() / 5.0;
            let third_width = rect.width() / 3.0;
            let half_height = (rect.height() / 5.0) * 2.0;
            let rect_size = egui::vec2(third_width, half_height);
            let padding = 10.0;
            let rects: [Rect; 7] = [
                egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), header_height)),
                egui::Rect::from_min_size(
                    egui::pos2(rect.min.x, rect.min.y + header_height),
                    rect_size,
                ),
                egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + third_width, rect.min.y + header_height),
                    rect_size,
                ),
                egui::Rect::from_min_size(
                    egui::pos2(
                        rect.min.x + third_width + third_width,
                        rect.min.y + header_height,
                    ),
                    rect_size,
                ),
                egui::Rect::from_min_size(
                    egui::pos2(rect.min.x, rect.min.y + half_height + header_height),
                    rect_size,
                ),
                egui::Rect::from_min_size(
                    egui::pos2(
                        rect.min.x + third_width,
                        rect.min.y + half_height + header_height,
                    ),
                    rect_size,
                ),
                egui::Rect::from_min_size(
                    egui::pos2(
                        rect.min.x + third_width + third_width,
                        rect.min.y + half_height + header_height,
                    ),
                    rect_size,
                ),
            ];
            for rect in &rects {
                ui.painter().rect(
                    *rect,
                    4.0,
                    egui::Color32::TRANSPARENT,
                    egui::Stroke::new(1.0, egui::Color32::DARK_GRAY),
                    egui::StrokeKind::Inside,
                );
            }

            if self.projection
                && let Some(pos) = self.projection_position.clone()
            {
                self.show_projection(ui, pos);
            }
            ui.scope_builder(egui::UiBuilder::new().max_rect(rects[0].shrink(padding)), |ui| {
                if ui.button("Add Song").clicked() {
                    self.add_song = Some(AddSong::new(self.pool.clone()));
                }
            });
            if self.add_song.is_some() {
                let id = ViewportId::from_hash_of("add-song");
                let builder = ViewportBuilder::default()
                    .with_window_level(WindowLevel::AlwaysOnTop)
                    .with_inner_size([1200.0, 900.0])
                    .with_min_inner_size([1000.0, 800.0]);
                ui.show_viewport_immediate(id, builder, |ui, _| {
                    self.add_song.as_mut().unwrap().ui(ui);
                    if ui.input(|i| i.viewport().close_requested()) {
                        self.add_song = None;
                    }
                });
                if ui.input(|i| i.viewport().close_requested()) {
                    self.add_song = None;
                }
            }
            ui.scope_builder(egui::UiBuilder::new().max_rect(rects[1].shrink(padding)), |ui| {
                ui.label(RichText::new("Schedule:").size(20.0).color(Color32::WHITE));
                ui.vertical(|ui| {
                    for i in 0..self.schedule.items().len() {
                        // println!("selected: {}, i: {}", self.schedule.current_item, i);
                        if custom_button(
                            ui,
                            Id::unique(format!("item-button-{}", i)),
                            |ui| {
                                ui.label(
                                    RichText::new(match self.schedule.items()[i].clone() {
                                        SchItem::Verse { verses, .. } => verses[0].to_owned(),
                                        SchItem::Img(path_buf) => format!(
                                            "File: {}",
                                            path_buf
                                                .file_name()
                                                .map(|s| { s.to_str() })
                                                .flatten()
                                                .unwrap_or_default()
                                        ),
                                        SchItem::Song { title, .. } => format!("Song: {}", title),
                                    })
                                    .color(Color32::WHITE),
                                );
                            },
                            self.preview_indexes[0] == i,
                        ).double_clicked() {
                            self.preview_indexes[0] = i;
                            self.preview_indexes[1] = 0;
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("<").clicked() {
                            self.indexes[0] -= 1;
                        }
                        if ui.button(">").clicked() {
                            self.indexes[0] += 1;
                        }
                    });
                });
            });

            ui.scope_builder(egui::UiBuilder::new().max_rect(rects[2].shrink(padding)), |ui| {
                ui.label(RichText::new("Preview Items:").size(20.0).color(Color32::WHITE));
                let current = self.preview_indexes[0];
                let item = &mut self.schedule.items_mut()[current];
                match item {
                    SchItem::Song {
                        title,
                        lyrics,
                    } => {
                        ui.label(title.as_str());
                        for (i, (lyric_type, text)) in lyrics.into_iter().enumerate() {
                            let button = custom_button(
                                ui,
                                Id::unique(format!("lyric-preview-button-{}", i)),
                                |ui| {
                                    ui.label(RichText::new(text.as_str()).color(Color32::WHITE));
                                },
                                self.preview_indexes[1] == i,
                            );
                            if button.clicked() {
                                self.preview_indexes[1] = i;
                            }
                            if button.double_clicked() {
                                self.indexes[0] = current;
                                self.indexes[1] = i;
                            }
                        }
                    }
                    SchItem::Verse { verses, .. } => {
                        ui.label(&verses[0]);
                        for (i, text) in verses.into_iter().enumerate() {
                            let button = custom_button(
                                ui,
                                Id::unique(format!("verse-preview-button-{}", i)),
                                |ui| {
                                    ui.label(RichText::new(text.as_str()).color(Color32::WHITE));
                                },
                                self.preview_indexes[1] == i,
                            );
                            if button.clicked() {
                                self.preview_indexes[1] = i;
                            }
                            if button.double_clicked() {
                                self.indexes[0] = current;
                                self.indexes[1] = i;
                            }
                        }
                    }
                    SchItem::Img(path_buf) => {
                        ui.label(path_buf.to_str().unwrap());
                    }
                }
            });

            ui.scope_builder(egui::UiBuilder::new().max_rect(rects[3].shrink(padding)), |ui| {
                ui.label(RichText::new("Live Items:").size(20.0).color(Color32::WHITE));
                let current = self.indexes[0];
                let item = &mut self.schedule.items_mut()[current];
                match item {
                    SchItem::Song {
                        title,
                        lyrics,
                    } => {
                        ui.label(title.as_str());
                        for (i, (lyric_type, text)) in lyrics.into_iter().enumerate() {
                            if custom_button(
                                ui,
                                Id::unique(format!("lyric-button-{}", i)),
                                |ui| {
                                    ui.label(RichText::new(text.as_str()).color(Color32::WHITE));
                                },
                                self.indexes[1] == i,
                            )
                            .clicked()
                            {
                                self.indexes[1] = i;
                            }
                        }
                    }
                    SchItem::Verse { verses } => {
                        ui.label(&verses[0]);
                        for (i, text) in verses.into_iter().enumerate() {
                            if custom_button(
                                ui,
                                Id::unique(format!("verse-button-{}", i)),
                                |ui| {
                                    ui.label(RichText::new(text.as_str()).color(Color32::WHITE));
                                },
                                self.indexes[1] == i,
                            )
                            .clicked()
                            {
                                self.indexes[1] = i;
                            }
                        }
                    }
                    SchItem::Img(path_buf) => {
                        ui.label(path_buf.to_str().unwrap());
                    }
                }
            });
            ui.scope_builder(egui::UiBuilder::new().max_rect(rects[4].shrink(padding)), |ui| {
                ui.label(RichText::new("Songs:").size(20.0).color(Color32::WHITE));
                self.songs_section.ui(ui);
            });
            ui.scope_builder(egui::UiBuilder::new().max_rect(rects[5].shrink(padding)), |ui| {
                ui.label(RichText::new("Preview:").size(20.0).color(Color32::WHITE));
                let item = &self.schedule.items()[self.preview_indexes[0]];
                let mut sect = ItemSection { item };
                sect.ui(ui, 25.0,self.preview_indexes[1]);
            });
            ui.scope_builder(egui::UiBuilder::new().max_rect(rects[6].shrink(padding)), |ui| {
                ui.label(RichText::new("Live:").size(20.0).color(Color32::WHITE));
                let item = &self.schedule.items()[self.indexes[0]];
                let mut sect = ItemSection { item };
                sect.ui(ui, 25.0,self.indexes[1]);
            });

            // let top_right = egui::Rect::from_min_size(
            //     egui::pos2(rect.min.x + half_width, rect.min.y),
            //     egui::vec2(half_width, half_height),
            // );

            // let bottom_left = egui::Rect::from_min_size(
            //     egui::pos2(rect.min.x, rect.min.y + half_height),
            //     egui::vec2(half_width, half_height),
            // );

            // let bottom_right = egui::Rect::from_min_size(
            //     egui::pos2(rect.min.x + half_width, rect.min.y + half_height),
            //     egui::vec2(half_width, half_height),
            // );
            //---------------------------------------------------------------------
        });
    }
}
