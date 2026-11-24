use eframe::egui;

pub fn load_image(ctx: &egui::Context, path: &str) -> egui::TextureHandle {
    let image = image::open(path).expect("Failed to load image").to_rgba8();

    let size = [image.width() as usize, image.height() as usize];

    let pixels = image.into_raw();

    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);

    ctx.load_texture(path, color_image, egui::TextureOptions::LINEAR)
}
