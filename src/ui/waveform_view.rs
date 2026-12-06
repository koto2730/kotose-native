use egui::{Color32, Stroke, Ui, Vec2};

/// Draws the waveform straight from the just-generated sample buffer (no
/// WAV encode/decode round-trip needed, unlike the browser-based prototype).
pub fn waveform_view(ui: &mut Ui, samples: &[f32]) {
    let desired_size = Vec2::new(ui.available_width().min(700.0), 130.0);
    let (rect, _response) = ui.allocate_exact_size(desired_size, egui::Sense::hover());

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, Color32::from_rgb(0x1f, 0x1f, 0x28));

    let mid_y = rect.center().y;
    painter.line_segment(
        [egui::pos2(rect.left(), mid_y), egui::pos2(rect.right(), mid_y)],
        Stroke::new(1.0, Color32::from_rgb(0x3a, 0x3a, 0x4d)),
    );

    if samples.is_empty() {
        return;
    }

    let width = rect.width();
    let height = rect.height();
    let step = (samples.len() as f32 / width).max(1.0);

    let points: Vec<egui::Pos2> = (0..width as usize)
        .map(|x| {
            let idx = ((x as f32 * step) as usize).min(samples.len() - 1);
            let s = samples[idx].clamp(-1.0, 1.0);
            let y = mid_y - s * (height / 2.0 - 6.0);
            egui::pos2(rect.left() + x as f32, y)
        })
        .collect();

    painter.add(egui::Shape::line(
        points,
        Stroke::new(1.5, Color32::from_rgb(0x7c, 0x7c, 0xf0)),
    ));
}
