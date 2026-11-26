use std::{collections::HashMap, path::PathBuf, sync::Arc};

use display_info::DisplayInfo;
use eframe::egui::{
    self, CentralPanel, Color32, ComboBox, Id, Rect, RichText, Ui, ViewportBuilder, ViewportId, WindowLevel,
};
use epub::doc::EpubDoc;

use crate::{
    components::custom_button, libs::{Chapter, Pool, extract_chapters, extract_verses, load_image_paths, load_logo_path}, model::{LyricType, SchItem, Schedule}, windows::{AddSong, ImagesSection, ItemSection, Projection, SongsSection},
};

pub const WHITE: Color32 = Color32::WHITE;

// #[derive(Default)]
pub struct Branch {
    name: String,
    projection: bool,
    projection_position: Option<DisplayInfo>,
    schedule: Schedule,
    indexes: [usize; 2],
    preview_indexes: [usize; 2],
    add_song: Option<AddSong>,
    songs_section: SongsSection,
    pool: Pool,
    fourth: FourthTab,
    images_section: ImagesSection,
    opacity: [f32; 2], //0 -> Logo. 1 -> Curtain
    show_overlay: [bool; 2],
    logo: Option<(String, Arc<[u8]>)>,
    bible: Vec<(String, Vec<Chapter>)>,
    selected_verse: [usize;2],
}

#[derive(Debug, Clone, PartialEq)]
enum FourthTab {
    Songs,
    Images,
    Bible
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
        let path = PathBuf::from("./assets/bible/bible.epub");

        let mut epub = EpubDoc::new(&path)
            .expect("Failed to open EPUB");

        // println!("EPUB loaded successfully");

        // Metadata
        // if let Some(title) = epub.mdata("title") {
        //     println!("Title: {:#?}", title);
        // }

        // Leer el recurso/capítulo actual
        // if let Some((content, mime)) = epub.get_current() {
        //     println!("MIME: {}", mime);

        //     if let Ok(html) = String::from_utf8(content) {
        //         println!("{}", html);
        //     }
        // }
        let mut books = Vec::new();
        loop {
            if let Some((content, mime)) = epub.get_current() {
                if let Ok(html) = String::from_utf8(content) {
                    // println!("{:#?}",html);
                    extract_chapters(&html, &mut books);
                    // println!("len: {}\nverses: {:#?}",verses.len(),verses[0]);
                }
            }
            
            if !epub.go_next() {
                break;
            }
        }
        // for (book,chapters) in &books {
        //     println!("{} with len {}\n{:#?}",book,book.len(),chapters.into_iter().map(|c|c.number()).collect::<Vec<_>>());
        // }
        let images = load_image_paths();
        // println!("Images: {:#?}",images);

        first_hash.push((
            LyricType::Verse(0),
            String::from(
                "Espíritu de Dios que muestras mi maldad
Revela tu verdad, para vivir en santidad
Transforma mi interior con tu presencia, oh Dios
Enséñame a caminar y hacer tu voluntad",
            ),
        ));
        first_hash.push((
            LyricType::Chorus(0),
            String::from(
                "Santifícame cada día más
quiero obedecer tu palabra",
            ),
        ));
        first_hash.push((
            LyricType::Verse(1),
            String::from(
                "Espíritu de amor, en mi debilidad
Pon el querer como el hacer para vivir en santidad
Se mi consolador en medio del dolor
Ayúdame a perseverar y la carrera terminar",
            ),
        ));
        sec_hash.push((
            LyricType::Chorus(0),
            String::from(
                "Santifícame cada día más
quiero obedecer tu palabra",
            ),
        ));
        // let path = std::fs::canonicalize("./assets/Proof.png").unwrap();
        // let path = format_pathbuf(path);
        let path = "./assets/Proof.png".to_string();
        let bytes = std::fs::read(&path).expect("couldn't read").into();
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
            SchItem::Img(path, bytes),
        ];
        let schedule = Schedule::new(items);
        let path = load_logo_path();
        // let bytes = std::fs::read(&path).expect("couldn't read").into();
        Self {
            name,
            projection: project,
            projection_position,
            schedule,
            add_song: None,
            pool,
            songs_section,
            preview_indexes: [0, 0],
            indexes: [0, 0],
            images_section: ImagesSection::new(images),
            opacity: [0.0, 0.0],
            show_overlay: [false, false],
            logo: path.map(|p| {
                let b = std::fs::read(&p).expect("couldn't read").into();
                (p, b)
            }),
            bible: books,
            fourth: FourthTab::Songs,
            selected_verse: [0,0],
        }
    }

    pub fn show_projection(&mut self, ui: &mut Ui, position: DisplayInfo) {
        let (x, y) = (position.x, position.y);
        let id = ViewportId::from_hash_of("projection");
        //

        //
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
            .ui(
                ui,
                self.indexes,
                self.opacity,
                self.logo.as_ref().map(|(s, b)| (s.as_str(), b.clone())),
            );
        });
        if ui.input(|i| i.viewport().close_requested()) {
            self.projection = false;
        }
    }
}

impl eframe::App for Branch {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        let mut fonts = egui::FontDefinitions::default();
        let target = [
            if self.show_overlay[0] { 1.0 } else { 0.0 },
            if self.show_overlay[1] { 1.0 } else { 0.0 },
        ];
        let dt = ui.input(|i| i.stable_dt);
        let speed = dt / 0.5;

        for i in 0..self.opacity.len() {
            if self.opacity[i] < target[i] {
                self.opacity[i] = (self.opacity[i] + speed).min(target[i]);
                ui.request_repaint();
            } else if self.opacity[i] > target[i] {
                self.opacity[i] = (self.opacity[i] - speed).max(target[i]);
                ui.request_repaint();
            }
        }
        // for opacity in &mut self.opacity {
        //     if *opacity < target {

        //     }
        // }
        println!("selected verse: {:#?}",self.selected_verse);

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
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[0].shrink(padding)),
                |ui| {
                    if ui.button("Add Song").clicked() {
                        self.add_song = Some(AddSong::new(self.pool.clone()));
                    }
                },
            );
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
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[1].shrink(padding)),
                |ui| {
                    ui.label(RichText::new("Schedule:").size(20.0).color(WHITE));
                    ui.vertical(|ui| {
                        for i in 0..self.schedule.items().len() {
                            // println!("selected: {}, i: {}", self.schedule.current_item, i);
                            let button = custom_button(
                                ui,
                                Id::unique(format!("item-button-{}", i)),
                                |ui| {
                                    ui.label(
                                        RichText::new(if i < self.schedule.items().len() {match self.schedule.items()[i].clone() {
                                            SchItem::Verse { verses, .. } => verses[0].to_owned(),
                                            SchItem::Img(path, _) => format!("File: {}", path),
                                            SchItem::Song { title, .. } => {
                                                format!("Song: {}", title)
                                            }
                                        }} else {
                                            String::from("...")
                                        })
                                        .color(WHITE),
                                    );
                                },
                                self.preview_indexes[0] == i,
                            );
                            if button.double_clicked() {
                                self.preview_indexes[0] = i;
                                self.preview_indexes[1] = 0;
                            }
                            if button.middle_clicked() {
                                self.schedule.items_mut().remove(i);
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
                },
            );

            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[2].shrink(padding)),
                |ui| {
                    ui.label(
                        RichText::new("Preview Items:")
                            .size(20.0)
                            .color(WHITE),
                    );
                    let current = self.preview_indexes[0];
                    let item = &mut self.schedule.items_mut()[current];
                    match item {
                        SchItem::Song { title, lyrics } => {
                            ui.label(title.as_str());
                            for (i, (lyric_type, text)) in lyrics.into_iter().enumerate() {
                                let button = custom_button(
                                    ui,
                                    Id::unique(format!("lyric-preview-button-{}", i)),
                                    |ui| {
                                        ui.label(
                                            RichText::new(text.as_str()).color(WHITE),
                                        );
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
                                        ui.label(
                                            RichText::new(text.as_str()).color(WHITE),
                                        );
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
                        SchItem::Img(path_buf, _) => {
                            let button = custom_button(
                                ui,
                                Id::unique(String::from("img-preview-button")),
                                |ui| {
                                    ui.label(
                                        RichText::new(
                                            match path_buf
                                                .split("/")
                                                .last()
                                                .map(|s| s.split("\\").last())
                                                .flatten()
                                            {
                                                Some(s) => s,
                                                None => path_buf.as_str(),
                                            },
                                        )
                                        .color(WHITE),
                                    );
                                },
                                true,
                            );
                            if button.double_clicked() {
                                self.indexes[0] = current;
                                self.indexes[1] = 0;
                            }
                            // ui.label(match path_buf.split("/").last().map(|s|s.split("\\").last()).flatten(){
                            //     Some(s) => s,
                            //     None => path_buf.as_str(),
                            // });
                        }
                    }
                },
            );

            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[3].shrink(padding)),
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Live Items:")
                                .size(20.0)
                                .color(WHITE),
                        );
                        ui.add_space(ui.available_width() - 150.0);
                        if custom_button(
                            ui,
                            Id::unique("logo-toggle"),
                            |ui| {
                                ui.label(RichText::new("Logo").color(WHITE));
                            },
                            self.show_overlay[0] && self.logo.is_some(),
                        )
                        .clicked()
                        {
                            // println!("toggle");
                            // println!("{:#?}",self.logo.as_ref().map(|(s,a)|{s}));
                            self.show_overlay[0] = !self.show_overlay[0];
                        }
                        if custom_button(
                            ui,
                            Id::unique("curtain-toggle"),
                            |ui| {
                                ui.label(RichText::new("Curtain").color(WHITE));
                            },
                            self.show_overlay[1],
                        )
                        .clicked()
                        {
                            self.show_overlay[1] = !self.show_overlay[1];
                        }
                        // if ui.button("Logo").clicked() {
                        //     self.show_overlay[0] = !self.show_overlay[0];
                        // }

                        // if ui.button("Curtain").clicked() {
                        //     self.show_overlay[1] = !self.show_overlay[1];
                        // }
                    });
                    let current = self.indexes[0];
                    let item = &mut self.schedule.items_mut()[current];
                    match item {
                        SchItem::Song { title, lyrics } => {
                            ui.label(title.as_str());
                            for (i, (lyric_type, text)) in lyrics.into_iter().enumerate() {
                                if custom_button(
                                    ui,
                                    Id::unique(format!("lyric-button-{}", i)),
                                    |ui| {
                                        ui.label(
                                            RichText::new(text.as_str()).color(WHITE),
                                        );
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
                                        ui.label(
                                            RichText::new(text.as_str()).color(WHITE),
                                        );
                                    },
                                    self.indexes[1] == i,
                                )
                                .clicked()
                                {
                                    self.indexes[1] = i;
                                }
                            }
                        }
                        SchItem::Img(path_buf, _) => {
                            ui.label(
                                RichText::new(
                                    match path_buf
                                        .split("/")
                                        .last()
                                        .map(|s| s.split("\\").last())
                                        .flatten()
                                    {
                                        Some(s) => s,
                                        None => path_buf.as_str(),
                                    },
                                )
                                .color(WHITE),
                            );
                        }
                    }
                },
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[4].shrink(padding)),
                |ui| {
                    ui.horizontal(|ui| {
                        if custom_button(
                            ui,
                            Id::unique("song-tab"),
                            |ui| {
                                ui.label(RichText::new("Songs").color(WHITE));
                            },
                            self.fourth == FourthTab::Songs,
                        )
                        .clicked()
                            && self.fourth != FourthTab::Songs
                        {
                            self.fourth = FourthTab::Songs;
                        }
                        if custom_button(
                            ui,
                            Id::unique("images-tab"),
                            |ui| {
                                ui.label(RichText::new("Images").color(WHITE));
                            },
                            self.fourth == FourthTab::Images,
                        )
                        .clicked()
                            && self.fourth != FourthTab::Images
                        {
                            self.fourth = FourthTab::Images;
                        }
                        if custom_button(
                            ui,
                            Id::unique("bible-tab"),
                            |ui| {
                                ui.label(RichText::new("Bible").color(WHITE));
                            },
                            self.fourth == FourthTab::Bible,
                        )
                        .clicked()
                            && self.fourth != FourthTab::Bible
                        {
                            self.fourth = FourthTab::Bible;
                        }
                    });
                    match self.fourth {
                        FourthTab::Songs => {
                            ui.label(RichText::new("Songs:").size(20.0).color(WHITE));
                            self.songs_section.ui(ui, &mut self.schedule);
                        } ,
                        FourthTab::Images => {
                            ui.label(RichText::new("Images:").size(20.0).color(WHITE));
                            self.images_section.ui(ui, &mut self.schedule);
                        },
                        FourthTab::Bible => {
                            ui.label(RichText::new("Bible:").size(20.0).color(WHITE));
                            ui.horizontal(|ui|{
                                ComboBox::from_label("Book").selected_text(self.bible[self.selected_verse[0]].0.as_str())
                                .show_ui(ui,|ui|{
                                    for i in 0..self.bible.len() {
                                        ui.selectable_value(&mut self.selected_verse[0], i, self.bible[i].0.as_str());
                                    }
                                });
                                ComboBox::from_label("Chapter").selected_text(self.bible[self.selected_verse[0]].1[self.selected_verse[1]].number().to_string())
                                .show_ui(ui,|ui|{
                                    for i in 0..self.bible[self.selected_verse[0]].1.len() {
                                        ui.selectable_value(&mut self.selected_verse[1], i, self.bible[self.selected_verse[0]].1[i].number().to_string());
                                    }
                                });
                            });
                        },
                    }
                    // if self.showing_songs {
                    //     ui.label(RichText::new("Songs:").size(20.0).color(WHITE));
                    //     self.songs_section.ui(ui, &mut self.schedule);
                    // } else {
                    //     ui.label(RichText::new("Images:").size(20.0).color(WHITE));
                    //     self.images_section.ui(ui, &mut self.schedule);
                    // }
                },
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[5].shrink(padding)),
                |ui| {
                    ui.label(RichText::new("Preview:").size(20.0).color(WHITE));
                    let item = &self.schedule.items()[self.preview_indexes[0]];
                    let mut sect = ItemSection {
                        item,
                        overlay: [0.0, 0.0],
                    };
                    sect.ui(ui, 25.0, self.preview_indexes[1], None);
                },
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[6].shrink(padding)),
                |ui| {
                    ui.label(RichText::new("Live:").size(20.0).color(WHITE));
                    let item = &self.schedule.items()[self.indexes[0]];
                    let mut sect = ItemSection {
                        item,
                        overlay: self.opacity,
                    };
                    //logo: Option<(String, Arc<[u8]>)>,
                    sect.ui(
                        ui,
                        25.0,
                        self.indexes[1],
                        self.logo.as_ref().map(|(s, b)| (s.as_str(), b.clone())),
                    );
                },
            );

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
