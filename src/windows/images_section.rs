use std::sync::Arc;

use eframe::egui;

use crate::{
    components::selectable_text,
    model::{SchItem, Schedule},
};

pub struct ImagesSection {
    images: Vec<(String, Arc<[u8]>)>,
}

impl ImagesSection {
    pub fn new(images: Vec<(String, Arc<[u8]>)>) -> Self {
        Self { images }
    }
    // pub fn images(&self) -> &Vec<(String, Arc<[u8]>)> {
    //     &self.images
    // }
    pub fn add(&mut self, mut images: Vec<(String, Arc<[u8]>)>) {
        self.images.reserve(images.len());
        self.images.append(&mut images);
    }
    pub fn ui(&mut self, ui: &mut egui::Ui, schedule: &mut Schedule) {
        for (i, (img, bytes)) in self.images.iter().enumerate() {
            if selectable_text(ui, ui.make_persistent_id(("selectable_img_{}", i)), |ui| {
                ui.label(
                    match img
                        .split("/")
                        .last()
                        .map(|s| s.split("\\").last())
                        .flatten()
                    {
                        Some(s) => s,
                        None => img.as_str(),
                    },
                );
            })
            .on_hover_text("Doble click para agregar")
            .double_clicked()
            {
                schedule
                    .items_mut()
                    .push(SchItem::Img(img.to_owned(), bytes.clone()));
            }
            // println!("{}",img);
            // ui.label(
            //     RichText::new(
            //         match img
            //             .split("/")
            //             .last()
            //             .map(|s| s.split("\\").last())
            //             .flatten()
            //         {
            //             Some(s) => s,
            //             None => img.as_str(),
            //         },
            //     )
            //     .color(WHITE),
            // );
        }
    }
}
