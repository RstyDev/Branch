use std::sync::Arc;

use eframe::egui::{self, FontFamily, RichText};

use crate::{
    libs::Chapter,
    model::SchItem,
    windows::{Configs, WHITE},
};

pub struct ItemSection<'a> {
    pub item: &'a SchItem,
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
    ) {
        // println!("{:#?}",self.item);
        // ui.heading("Item Section");
        ui.centered_and_justified(|ui| {
            // if let Some((path, bytes)) = logo.clone() {
            //     let alpha = (self.overlay[0] * 255.0) as u8;
            //     // println!("overlay: {:#?}",self.overlay);
            //     ui.add(
            //         egui::Image::from_bytes(path.to_owned(), bytes.clone())
            //             .fit_to_exact_size(ui.max_rect().size())
            //             .tint(egui::Color32::from_white_alpha(alpha)),
            //     );
            // }
            if let SchItem::Img(path, bytes) = self.item {
                let bytes = bytes.clone();
                ui.add(
                    egui::Image::from_bytes(path.to_owned(), bytes).max_size(ui.available_size()),
                );
            } else {
                if text_size > 0.0 {
                    ui.label(
                        RichText::new(match self.item {
                            SchItem::Verse { verses } => {
                                let verse = verses[current];
                                self.bible[verse[0]].1[verse[1]].verses()[verse[2]]
                                    .text()
                                    .to_owned()
                                // book.0.as_str()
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
                        })
                        .line_height(Some(text_size * 1.5))
                        .font(egui::FontId {
                            size: text_size,
                            family: FontFamily::Proportional,
                        })
                        .strong()
                        .color(WHITE),
                    );
                }
            }
        });
        let painter = ui.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::unique("curtain"),
        ));
        // let other_painter = ui.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("logo")));

        painter.rect_filled(
            ui.max_rect(),
            0.0,
            egui::Color32::from_black_alpha((self.overlay[1] * 255.0) as u8),
        );
        if let Some((path, bytes)) = logo {
            let alpha = (self.overlay[0].clamp(0.0, 1.0) * 255.0) as u8;
            let screen_rect = ui.max_rect();

            egui::Area::new(egui::Id::unique("logo_overlay"))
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
