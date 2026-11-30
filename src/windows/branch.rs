use display_info::DisplayInfo;
use eframe::egui::{
    self, CentralPanel, Color32, ComboBox, Id, Rect, RichText, Ui, ViewportBuilder, ViewportId,
    WindowLevel,
};
use epub::doc::EpubDoc;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::{
    fs::{self, File},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

use crate::{
    components::custom_button,
    libs::{
        Chapter, Pool, VerseRange, extract_chapters, load_image_paths, parse_reference,
        selection_to_string, write_json,
    },
    model::{SchItem, Schedule},
    windows::{AddSong, ImagesSection, ItemSection, Projection, SongsSection},
};

pub const WHITE: Color32 = Color32::WHITE;
const CONF_PATH: &str = "./assets/configs/conf.json";

// #[derive(Default)]
pub struct Branch {
    // name: String,
    projection: bool,
    projection_position: Option<DisplayInfo>,
    schedule: Schedule,
    indexes: [usize; 2],
    preview_indexes: [usize; 2],
    add_song: Option<AddSong>,
    songs_section: SongsSection,
    pool: Result<Pool, String>,
    fourth: FourthTab,
    images_section: ImagesSection,
    opacity: [f32; 2], //0 -> Logo. 1 -> Curtain
    show_overlay: [bool; 2],
    logo: Option<(String, Arc<[u8]>)>,
    bible: Vec<(String, Vec<Chapter>)>,
    selected_verse: [usize; 2],
    verse_selector_text: String,
    verse_selection: Option<VerseRange>,
    error_message: Option<String>,
    configs: Configs,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Configs {
    pub capitalize: bool,
    pub font_size: f32,
}
impl Default for Configs {
    fn default() -> Self {
        Self {
            capitalize: Default::default(),
            font_size: 55.0,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
enum FourthTab {
    Songs,
    Images,
    Bible,
}

impl Branch {
    pub fn new(
        project: bool,
        projection_position: Option<DisplayInfo>,
        logo_path: Option<String>,
    ) -> Self {
        let path = PathBuf::from("./assets/bible/bible.epub");
        let mut error_message = None;
        if let Some(parent) = path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                error_message = Some(e.to_string());
            }
            if let Err(e) = fs::create_dir_all("./assets/db") {
                error_message = Some(format!("couldn't create db directory {}", e.to_string()));
            }
        }
        let rt = Rc::new(tokio::runtime::Runtime::new().unwrap());
        let db = rt.block_on(async {
            let db = SqlitePool::connect("sqlite:./assets/db/db.sqlite?mode=rwc")
                .await
                .map_err(|e| e.to_string())?;

            sqlx::migrate!().run(&db).await.map_err(|e| e.to_string())?;

            Ok(db)
        });
        let pool = db.map(|db| Pool { rt, db });
        if error_message.is_none() {
            error_message = pool.as_ref().err().cloned();
        }
        let songs_section = SongsSection::new(&pool);

        let file = match File::open(CONF_PATH) {
            Ok(file) => Some(file),
            Err(_) => {
                if let Some(path) = PathBuf::from(CONF_PATH).parent()
                    && let Err(e) = fs::create_dir_all(path)
                {
                    error_message = Some(e.to_string());
                }
                None
            }
        };
        let configs: Configs = file
            .map(|f| serde_json::from_reader(f).ok())
            .flatten()
            .unwrap_or_default();

        let mut books = Vec::new();
        let mut epub = EpubDoc::new(&path);

        match &mut epub {
            Ok(epub) => {
                loop {
                    if let Some((content, _)) = epub.get_current() {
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
            }
            Err(e) => {
                if let Some(err) = &mut error_message {
                    *err += e.to_string().as_str();
                } else {
                    let path_string = path.into_string().unwrap();
                    let split = path_string.rsplit_once("/").unwrap();
                    error_message = Some(format!(
                        "{}|{:#?}|{}",
                        e.to_string(),
                        PathBuf::from(split.0).canonicalize().unwrap(),
                        split.1
                    ))
                }
            }
        }

        let images = load_image_paths();

        let schedule = Schedule::new(vec![]);

        Self {
            // name,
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
            logo: logo_path
                .map(|p| std::fs::read(&p).ok().map(|b| (p, b.into())))
                .flatten(),
            bible: books,
            fourth: FourthTab::Songs,
            selected_verse: [0, 0],
            verse_selector_text: String::new(),
            verse_selection: None,
            error_message,
            configs,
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
                bible: &self.bible,
            }
            .ui(
                ui,
                self.indexes,
                self.opacity,
                self.logo.as_ref().map(|(s, b)| (s.as_str(), b.clone())),
                &self.configs,
            );
        });
        if ui.input(|i| i.viewport().close_requested()) {
            self.projection = false;
        }
    }
}

impl eframe::App for Branch {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        let mut fonts = egui::FontDefinitions::default();
        let target = [
            if self.show_overlay[0] { 1.0 } else { 0.0 },
            if self.show_overlay[1] { 1.0 } else { 0.0 },
        ];
        let dt = ui.input(|i| i.stable_dt);
        let speed = dt / 0.5;
        if ui.input(|i| i.viewport().close_requested()) {
            if let Ok(pool) = &self.pool {
                let conf = self.configs.clone();
                pool.rt.spawn(async move {
                    if let Err(e) = write_json(CONF_PATH, &conf) {
                        println!("{:#?}", e);
                    }
                });
            }
        }

        for i in 0..self.opacity.len() {
            if self.opacity[i] < target[i] {
                self.opacity[i] = (self.opacity[i] + speed).min(target[i]);
                ui.request_repaint();
            } else if self.opacity[i] > target[i] {
                self.opacity[i] = (self.opacity[i] - speed).max(target[i]);
                ui.request_repaint();
            }
        }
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
                        self.add_song = Some(AddSong::new(self.pool.as_ref().unwrap().clone()));
                    }
                    ui.checkbox(&mut self.configs.capitalize, "Capitalize lyrics");
                    ui.add(egui::DragValue::new(&mut self.configs.font_size));
                    if let Some(error) = &self.error_message {
                        ui.label(RichText::new(error).size(15.0).color(Color32::RED));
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
                    if ui.input(|i| i.viewport().close_requested()) {
                        self.songs_section = SongsSection::new(&self.pool);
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
                    egui::ScrollArea::vertical()
                        .id_salt("schedule_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut clicked = false;
                            
                            for i in 0..self.schedule.items().len() {
                                ui.horizontal(|ui| {
                                    // let response = ui.button(format!("TEST {i}"));

                                    // println!(
                                    //     "{i}: rect={:?}, hovered={}, contains_pointer={}",
                                    //     response.rect,
                                    //     response.hovered(),
                                    //     response.contains_pointer(),
                                    // );
                                    let button = custom_button(
                                        ui,
                                        ui.make_persistent_id(("item-button-", i)),
                                        |ui| {
                                            ui.label(
                                                RichText::new(if i < self.schedule.items().len() {
                                                    match self.schedule.items()[i].clone() {
                                                        SchItem::Verse { verses } => {
                                                            selection_to_string(
                                                                &verses,
                                                                &self.bible,
                                                            )
                                                            .unwrap_or("...".to_string())
                                                        }
                                                        SchItem::Img(path, _) => {
                                                            format!("File: {}", path)
                                                        }
                                                        SchItem::Song { title, .. } => {
                                                            format!("Song: {}", title)
                                                        }
                                                    }
                                                } else {
                                                    String::from("...")
                                                })
                                                .color(WHITE),
                                            );
                                        },
                                        self.preview_indexes[0] == i,
                                    );
                                    if self.schedule.selected().map(|s| s == i).unwrap_or_default()
                                    {
                                        if custom_button(
                                            ui,
                                            ui.make_persistent_id(("up-", i)),
                                            |ui| {
                                                ui.label("▲");
                                            },
                                            false,
                                        )
                                        .clicked()
                                            && i > 0
                                        {
                                            println!(
                                                "up swap({:#?},{:#?})",
                                                self.schedule.items()[i].short(),
                                                self.schedule.items()[i - 1].short()
                                            );
                                            self.schedule.select(Some(i-1));
                                            self.schedule.items_mut().swap(i, i - 1);
                                        }
                                        if custom_button(
                                            ui,
                                            ui.make_persistent_id(("down-", i)),
                                            |ui| {
                                                ui.label("▼");
                                            },
                                            false,
                                        )
                                        .clicked()
                                            && i + 1 < self.schedule.items().len()
                                        {
                                            println!(
                                                "down swap({:#?},{:#?})",
                                                self.schedule.items()[i].short(),
                                                self.schedule.items()[i + 1].short()
                                            );
                                            self.schedule.select(Some(i+1));
                                            self.schedule.items_mut().swap(i, i + 1);
                                        }
                                    }
                                    if button.double_clicked() {
                                        self.preview_indexes[0] = i;
                                        self.preview_indexes[1] = 0;
                                    }
                                    if button.middle_clicked() {
                                        self.schedule.items_mut().remove(i);
                                    }
                                    if button.clicked() {
                                        self.schedule.select(Some(i));
                                        clicked = true;
                                    }
                                    // if button.clicked_elsewhere()
                                    //     && !clicked
                                    //     && self.schedule.selected().is_some()
                                    // {
                                    //     self.schedule.select(None);
                                    // }
                                });
                            }
                            let clicked_anywhere = ui.input(|i|i.pointer.primary_clicked());
                            if clicked_anywhere && !clicked {
                                self.schedule.select(None);
                            }
                        });
                },
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[2].shrink(padding)),
                |ui| {
                    ui.label(RichText::new("Preview Items:").size(20.0).color(WHITE));
                    let current = self.preview_indexes[0];
                    let item = &mut self.schedule.items_mut().get(current);
                    egui::ScrollArea::vertical()
                        .id_salt("preview_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if let Some(item) = item {
                                match item {
                                    SchItem::Song { title, lyrics } => {
                                        ui.label(title.as_str());
                                        ui.with_layout(
                                            egui::Layout::top_down(egui::Align::Center),
                                            |ui| {
                                                for (i, (_, text)) in lyrics.into_iter().enumerate()
                                                {
                                                    let button = custom_button(
                                                        ui,
                                                        ui.make_persistent_id(("lyric-preview-button-", i)),
                                                        |ui| {
                                                            ui.label(
                                                                RichText::new(text.as_str())
                                                                    .color(WHITE),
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
                                            },
                                        );
                                    }
                                    SchItem::Verse { verses, .. } => {
                                        ui.label(&self.bible[verses[0][0]].0);
                                        for (i, text) in verses.into_iter().enumerate() {
                                            let vec = vec![text.to_owned()];
                                            let rich_text = selection_to_string(&vec, &self.bible)
                                                .unwrap_or("...".to_string());
                                            let button = custom_button(
                                                ui,
                                                ui.make_persistent_id(("verse-preview-button-", i)),
                                                |ui| {
                                                    ui.label(RichText::new(rich_text).color(WHITE));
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
                                            ui.make_persistent_id("img-preview-button-"),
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
                            }
                        });
                    // let item = &mut self.schedule.items_mut()[current];
                },
            );

            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[3].shrink(padding)),
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Live Items:").size(20.0).color(WHITE));
                        ui.add_space(ui.available_width() - 150.0);
                        if custom_button(
                            ui,
                            ui.make_persistent_id("logo-toggle"),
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
                            ui.make_persistent_id("curtain-toggle"),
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
                    if let Some(item) = self.schedule.items_mut().get_mut(current) {
                        egui::ScrollArea::vertical()
                            .id_salt("live_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| 
                                match item {
                                SchItem::Song { title, lyrics } => {
                                    ui.label(title.as_str());
                                    ui.with_layout(
                                        egui::Layout::top_down(egui::Align::Center),
                                        |ui| {
                                            for (i, (_, text)) in lyrics.into_iter().enumerate() {
                                                if custom_button(
                                                    ui,
                                                    ui.make_persistent_id(("lyric-button", i)),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(text.as_str())
                                                                .color(WHITE),
                                                        );
                                                    },
                                                    self.indexes[1] == i,
                                                )
                                                .clicked()
                                                {
                                                    self.indexes[1] = i;
                                                }
                                            }
                                        },
                                    );
                                }
                                SchItem::Verse { verses } => {
                                    ui.label(&self.bible[verses[0][0]].0);

                                    for (i, text) in verses.into_iter().enumerate() {
                                        let vec = vec![text.to_owned()];
                                        let rich_text = selection_to_string(&vec, &self.bible)
                                            .unwrap_or("...".to_string());
                                        if custom_button(
                                            ui,
                                            ui.make_persistent_id(("verse-button", i)),
                                            |ui| {
                                                ui.label(RichText::new(rich_text).color(WHITE));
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
                            });
                    }
                },
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[4].shrink(padding)),
                |ui| {
                    ui.horizontal(|ui| {
                        if custom_button(
                            ui,
                            ui.make_persistent_id("song-tab"),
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
                            ui.make_persistent_id("images-tab"),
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
                            ui.make_persistent_id("bible-tab"),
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
                        }
                        FourthTab::Images => {
                            ui.label(RichText::new("Images:").size(20.0).color(WHITE));
                            self.images_section.ui(ui, &mut self.schedule);
                        }
                        FourthTab::Bible => {
                            ui.label(RichText::new("Bible:").size(20.0).color(WHITE));
                            ui.horizontal(|ui| {
                                ComboBox::from_label("Book")
                                    .selected_text(self.bible[self.selected_verse[0]].0.as_str())
                                    .show_ui(ui, |ui| {
                                        for i in 0..self.bible.len() {
                                            if ui
                                                .selectable_value(
                                                    &mut self.selected_verse[0],
                                                    i,
                                                    self.bible[i].0.as_str(),
                                                )
                                                .changed()
                                            {
                                                self.selected_verse[1] = 0;
                                            }
                                        }
                                    });
                                let text_edit =
                                    ui.text_edit_singleline(&mut self.verse_selector_text);
                                if text_edit.changed() {
                                    self.verse_selection = parse_reference(
                                        self.selected_verse[0],
                                        &self.verse_selector_text,
                                    );
                                    // println!("{:#?}", self.verse_selection);
                                }

                                if text_edit.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    // submit
                                    if let Some(selection) = &self.verse_selection {
                                        // let selected = selection_to_string(selection,&self.bible);
                                        self.schedule.items_mut().push(SchItem::Verse {
                                            verses: selection.clone(),
                                        });
                                        self.verse_selection = None;
                                        self.verse_selector_text.clear();
                                        text_edit.request_focus();
                                    }
                                }

                                // ComboBox::from_label("Chapter").selected_text(self.bible[self.selected_verse[0]].1[self.selected_verse[1]].number().to_string())
                                // .show_ui(ui,|ui|{
                                //     for i in 0..self.bible[self.selected_verse[0]].1.len() {
                                //         let bible_index = self.selected_verse[0];
                                //         ui.selectable_value(&mut self.selected_verse[1], i, self.bible[bible_index].1[i].number().to_string());
                                //     }
                                // });
                            });
                            if let Some(selection) = &self.verse_selection {
                                let selected = selection_to_string(selection, &self.bible);
                                if custom_button(
                                    ui,
                                    ui.make_persistent_id("selected-verse-button"),
                                    |ui| {
                                        ui.label(RichText::new(
                                            selected.unwrap_or("...".to_string()),
                                        ));
                                    },
                                    false,
                                )
                                .double_clicked()
                                {
                                    self.schedule.items_mut().push(SchItem::Verse {
                                        verses: selection.clone(),
                                    });
                                    self.verse_selection = None;
                                    self.verse_selector_text.clear();
                                }
                            }
                        }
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
                    if let Some(item) = self.schedule.items().get(self.preview_indexes[0]) {
                        let mut sect = ItemSection {
                            item,
                            overlay: [0.0, 0.0],
                            bible: &self.bible,
                        };
                        sect.ui(
                            ui,
                            self.configs.font_size / 2.8,
                            self.preview_indexes[1],
                            None,
                            &self.configs,
                        );
                    }
                },
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rects[6].shrink(padding)),
                |ui| {
                    ui.label(RichText::new("Live:").size(20.0).color(WHITE));
                    if let Some(item) = self.schedule.items().get(self.indexes[0]) {
                        let mut sect = ItemSection {
                            item,
                            overlay: self.opacity,
                            bible: &self.bible,
                        };
                        //logo: Option<(String, Arc<[u8]>)>,
                        sect.ui(
                            ui,
                            self.configs.font_size / 2.8,
                            self.indexes[1],
                            self.logo.as_ref().map(|(s, b)| (s.as_str(), b.clone())),
                            &self.configs,
                        );
                    }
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
