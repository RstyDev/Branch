use eframe::egui::{self, *};

pub fn custom_button(
    ui: &mut Ui,
    id: Id,
    add_contents: impl FnOnce(&mut Ui),
    selected: bool,
) -> Response {
    let frame = Frame::new()
        .fill(if selected {
            Color32::from_rgb(40, 40, 120)
        } else {
            Color32::from_rgb(40, 40, 40)
        })
        .corner_radius(8.0)
        .inner_margin(12.0);

    let response = ui
        .scope(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            frame.show(ui, |ui| add_contents(ui));
        })
        .response;
    let response = ui.interact(response.rect, id, Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            response.rect,
            8.0,
            Color32::from_white_alpha(15),
        );

        ui.set_cursor_icon(CursorIcon::PointingHand);
    }
    // if selected {
    //     ui.painter().rect_filled(response.rect, 8.3, Color32::from_rgb(70, 70, 90));
    // }

    response
}

pub fn selectable_text(ui: &mut Ui, id: Id, add_contents: impl FnOnce(&mut Ui)) -> Response {
    let frame = Frame::new()
        .fill(Color32::from_rgb(40, 40, 40))
        .corner_radius(4.0)
        .inner_margin(8.0);

    let response = ui
        .scope(|ui| {
            frame.show(ui, |ui| add_contents(ui));
        })
        .response;
    let response = ui.interact(response.rect, id, Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            response.rect,
            8.0,
            Color32::from_white_alpha(15),
        );
    
        ui.set_cursor_icon(CursorIcon::PointingHand);
    }
    // if selected {
    //     ui.painter().rect_filled(response.rect, 8.3, Color32::from_rgb(70, 70, 90));
    // }

    response
}
