use std::{fmt::format, sync::Arc};

use chrono::Local;
use eframe::egui::{self, FontFamily, RichText};

use crate::{
    libs::{Chapter, selection_to_string},
    model::SchItem,
    windows::{Configs, WHITE},
};

pub struct ItemSection<'a> {
    pub item: Option<SchItem>,
    pub bible: &'a Vec<(String, Vec<Chapter>)>,
    pub overlay: [f32; 2],
}

impl<'a> ItemSection<'a> {
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        text_size: f32,
        current: usize,
        logo: Option<(&str, Arc<[u8]>)>,
        configs: &Configs,
        mut implement: impl FnMut() -> (),
    ) {
        ui.ctx().request_repaint();
        egui::Frame::new().inner_margin(text_size).show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                if let Some(item) = &self.item {
                    if let SchItem::Img(path, bytes) = item {
                        let bytes = bytes.clone();
                        ui.add(
                            egui::Image::from_bytes(path.to_owned(), bytes).max_size(ui.available_size()),
                        );
                    } else {
                        if text_size > 0.0 {
                            let mut bold = false;
                            ui.label(
                                RichText::new(match item {
                                    SchItem::Verse { verses, .. } => {
                                        let verse = verses[current].indexes;
                                        bold = verses[current].bold;
                                        self.bible[verse[0]].1[verse[1]].verses()[verse[2]]
                                            .text()
                                            .to_owned()
                                    }
                                    SchItem::Song { lyrics, .. } => {
                                        let text = lyrics[current].1.as_str();
                                        if configs.capitalize {
                                            text.to_uppercase()
                                        } else {
                                            text.to_owned()
                                        }
                                    }
                                    SchItem::Img(_, _) => unreachable!(),
                                    SchItem::Timer{ time, previous_text, next_text} => {
                                        let now = Local::now().time();
                                        let remaining = time.signed_duration_since(now).num_seconds();
                                        // // Si la hora ya pasó, considerar el día siguiente
                                        // if remaining < 0 {
                                        //     remaining += 24 * 60 * 60;
                                        // }
                                        let hours = remaining / 3600;
                                        let minutes = (remaining % 3600) / 60;
                                        let seconds = remaining % 60;
                                        if hours == 0 && minutes == 0 && seconds == 0 {
                                            implement();
                                        }
                                        if hours == 0 {
                                            format!("{previous_text}\n{minutes}:{seconds:02}\n{next_text}")
                                        } else {
                                            format!("{previous_text}\n{hours}:{minutes:02}:{seconds:02}\n{next_text}")
                                        }
                                    },
                                })
                                .line_height(Some(text_size * 1.5))
                                .font(egui::FontId {
                                    size: text_size,
                                    family: FontFamily::Name(match bold {
                                        true => "noto_sans_bold".into(),
                                        false => "noto_sans".into(),
                                    }),
                                })
                                .strong()
                                .color(WHITE),
                            );
                        }
                    }

                    if let SchItem::Verse { verses, .. } = item {
                        let text = selection_to_string(
                            &verses.iter().map(|v| v.indexes).collect::<Vec<_>>(),
                            &self.bible,
                        )
                        .map(|s| format!("{} (NBLA)", s))
                        .unwrap_or("...".to_string());
                    let rect = ui.max_rect().shrink(20.0);
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(rect)
                                .layout(egui::Layout::bottom_up(egui::Align::RIGHT)),
                            |ui| {
                                ui.label(
                                    RichText::new(text)
                                        .font(egui::FontId {
                                            size: text_size * 0.45,
                                            family: FontFamily::Name("noto_sans_italic".into()),
                                        })
                                        .color(WHITE),
                                );
                            },
                        );
                    }
                }
            });
        });
        let painter = ui.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            ui.make_persistent_id("curtain"),
        ));
        painter.rect_filled(
            ui.max_rect(),
            0.0,
            egui::Color32::from_black_alpha((self.overlay[1] * 255.0) as u8),
        );
        if let Some((path, bytes)) = logo {
            let alpha = (self.overlay[0].clamp(0.0, 1.0) * 255.0) as u8;
            let screen_rect = ui.max_rect();

            egui::Area::new(ui.make_persistent_id("logo_overlay"))
                .order(egui::Order::Foreground)
                .fixed_pos(screen_rect.min)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    ui.set_min_size(screen_rect.size());

                    ui.centered_and_justified(|ui| {
                        ui.add(
                            egui::Image::from_bytes(path.to_owned(), bytes.clone())
                                .max_size(ui.available_size())
                                .tint(egui::Color32::from_white_alpha(alpha)),
                        );
                    });
                });
        }
    }
}
