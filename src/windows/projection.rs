use std::sync::Arc;

use eframe::egui::{self, CentralPanel, Color32, CursorIcon, Frame};

use crate::{
    libs::Chapter,
    model::Schedule,
    windows::{Configs, ItemSection},
};

pub struct Projection<'a> {
    pub schedule: &'a Schedule,
    pub bible: &'a Vec<(String, Vec<Chapter>)>,
}

impl<'a> Projection<'a> {
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        indexes: [usize; 2],
        overlay: [f32; 2],
        logo: Option<(&str, Arc<[u8]>)>,
        configs: &Configs,
    ) {
        CentralPanel::default()
            .frame(Frame::default().fill(Color32::BLACK))
            .show(ui, |ui| {
                // ui.label("Projection");
                // if let Some(item) = self.schedule.items().get(indexes[0]).cloned() {
                let mut sect = ItemSection {
                    item: self.schedule.items().get(indexes[0]).cloned(),
                    overlay,
                    bible: self.bible,
                };
                sect.ui(ui, configs.font_size, indexes[1], logo, configs, || ());
                
            })
            .response
            .on_hover_cursor(CursorIcon::None);
    }
}

// use std::time::Duration;

// use gpui::*;

// use crate::components::{Content, ContentEvent, FadeState, Slide};

// pub struct Projection {
//     content: Entity<Content>,
//     _subscription: Subscription,
//     window_size: Size<Pixels>,
// }

// impl Render for Projection {
//     fn render(
//         &mut self,
//         window: &mut gpui::Window,
//         cx: &mut gpui::prelude::Context<Self>,
//     ) -> impl gpui::prelude::IntoElement {
//         let content = self.content.clone();
//         let content2 = self.content.clone();
//         let content3 = self.content.clone();
//         div()
//             .relative()
//             .size_full()
//             .child(match self.content.read(cx).slide() {
//                 Slide::Text(text) => div()
//                     .bg(black())
//                     .justify_center()
//                     .absolute()
//                     .inset_0()
//                     .child(
//                         div()
//                             .text_size(px((self.window_size.height.to_f64() * 0.1) as f32))
//                             .flex()
//                             .justify_center()
//                             .text_align(TextAlign::Center)
//                             .text_color(white())
//                             .child(text.to_owned())
//                             .flex()
//                             .into_any(),
//                     )
//                     .into_any_element(),
//                 Slide::Img(buf) => div()
//                     .absolute()
//                     .inset_0()
//                     .child(
//                         img(buf.to_owned())
//                             .size_full()
//                             .object_fit(ObjectFit::Contain)
//                             .with_animation(
//                                 "logo-fade-in",
//                                 Animation::new(Duration::from_millis(500)),
//                                 |image, delta| image.opacity(delta),
//                             ),
//                     )
//                     .bg(black())
//                     .into_any_element(),
//             })
//             .child(match content2.read(cx).show_curtain() {
//                 FadeState::Hidden => div().into_any_element(),
//                 FadeState::In => div()
//                     .size_full()
//                     .bg(black())
//                     .with_animation(
//                         "curtain-fade-in",
//                         Animation::new(Duration::from_millis(500)),
//                         |curtain, delta| curtain.opacity(delta),
//                     )
//                     .into_any_element(),
//                 FadeState::Out => div()
//                     .size_full()
//                     .bg(black())
//                     .with_animation(
//                         "curtain-fade-out",
//                         Animation::new(Duration::from_millis(550)).with_easing(ease_in_out),
//                         |curtain, delta| curtain.opacity(1.0 - delta),
//                     )
//                     .into_any_element(),
//             })
//             .child(match content3.read(cx).show_logo() {
//                 FadeState::Hidden => div().into_any_element(),
//                 FadeState::In => div()
//                     .absolute()
//                     .inset_0()
//                     .child(
//                         img(self.content.read(cx).logo().to_owned())
//                             .size_full()
//                             .object_fit(ObjectFit::Contain)
//                             .with_animation(
//                                 "logo-fade-in",
//                                 Animation::new(Duration::from_millis(500)),
//                                 |image, delta| image.opacity(delta),
//                             ),
//                     )
//                     .bg(black())
//                     .into_any_element(),
//                 FadeState::Out => div()
//                     .absolute()
//                     .inset_0()
//                     .child(
//                         img(self.content.read(cx).logo().to_owned())
//                             .size_full()
//                             .object_fit(ObjectFit::Contain)
//                             .with_animation(
//                                 "logo-fade-out",
//                                 Animation::new(Duration::from_millis(550)).with_easing(ease_in_out),
//                                 |image, delta| image.opacity(1.0 - delta),
//                             ),
//                     )
//                     .bg(black())
//                     .into_any_element(),
//             })
//     }
// }

// impl Projection {
//     pub fn new(
//         content: Entity<Content>,
//         cx: &mut Context<Self>,
//         window_size: Size<Pixels>,
//     ) -> Self {
//         let subscription = cx.subscribe(
//             &content,
//             |_projection, _content, event: &ContentEvent, cx| {
//                 cx.notify();
//             },
//         );
//         Self {
//             content,
//             _subscription: subscription,
//             window_size,
//         }
//     }
// }
