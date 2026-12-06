use crate::synth::SynthParams;
use egui::{epaint::PathShape, pos2, vec2, Color32, PointerButton, Pos2, Rect, Sense, Stroke, Ui, Vec2};

/// Renders waveform background combined with interactive control nodes for Envelope and Pitch Ramp.
/// Returns `true` if any parameter was modified by mouse dragging.
pub fn interactive_graph(ui: &mut Ui, params: &mut SynthParams, samples: &[f32]) -> bool {
    let mut changed = false;

    let available_width = ui.available_width().min(750.0);
    let desired_size = Vec2::new(available_width, 160.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

    let painter = ui.painter_at(rect);

    // Background
    painter.rect_filled(rect, 6.0, Color32::from_rgb(0x19, 0x19, 0x24));
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, Color32::from_rgb(0x35, 0x35, 0x48)),
        egui::StrokeKind::Outside,
    );

    // Draw background waveform
    if !samples.is_empty() {
        let mid_y = rect.center().y;
        let width = rect.width();
        let height = rect.height();
        let step = (samples.len() as f32 / width).max(1.0);

        let points: Vec<Pos2> = (0..width as usize)
            .map(|x| {
                let idx = ((x as f32 * step) as usize).min(samples.len() - 1);
                let s = samples[idx].clamp(-1.0, 1.0);
                let y = mid_y - s * (height * 0.35);
                pos2(rect.left() + x as f32, y)
            })
            .collect();

        painter.add(PathShape::line(
            points,
            Stroke::new(1.2, Color32::from_rgba_unmultiplied(100, 110, 180, 70)),
        ));
    }

    // Grid lines / Center axis
    let mid_y = rect.center().y;
    painter.line_segment(
        [pos2(rect.left(), mid_y), pos2(rect.right(), mid_y)],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
    );

    let padding = 16.0;
    let inner_rect = Rect::from_min_max(
        pos2(rect.left() + padding, rect.top() + padding),
        pos2(rect.right() - padding, rect.bottom() - padding),
    );
    let graph_w = inner_rect.width();
    let graph_h = inner_rect.height();

    // -----------------------------------------------------------------
    // 1. Envelope Nodes Calculation
    // -----------------------------------------------------------------
    // Attack point (P1)
    let p1_x = inner_rect.left() + (params.env_attack * 0.25 * graph_w);
    let p1_y = inner_rect.bottom() - ((0.7 + params.env_punch * 0.3) * graph_h);
    let node_attack = pos2(p1_x, p1_y);

    // Sustain point (P2)
    let p2_x = p1_x + (params.env_sustain * 0.45 * graph_w);
    let p2_y = inner_rect.bottom() - (params.env_sustain * 0.85 * graph_h).max(4.0);
    let node_sustain = pos2(p2_x, p2_y);

    // Decay point (P3)
    let p3_x = (p2_x + (params.env_decay * 0.30 * graph_w)).min(inner_rect.right());
    let p3_y = inner_rect.bottom();
    let node_decay = pos2(p3_x, p3_y);

    let start_pos = pos2(inner_rect.left(), inner_rect.bottom());

    // Draw envelope area & line
    let env_points = vec![start_pos, node_attack, node_sustain, node_decay];
    painter.add(PathShape::line(
        env_points,
        Stroke::new(2.5, Color32::from_rgb(0x40, 0xc0, 0xff)),
    ));

    // -----------------------------------------------------------------
    // 2. Pitch Ramp Line Calculation
    // -----------------------------------------------------------------
    let pitch_start_y = inner_rect.bottom() - (params.base_freq * graph_h);
    let pitch_ramp_delta = params.freq_ramp * graph_h * 0.5;
    let pitch_end_y = (pitch_start_y - pitch_ramp_delta).clamp(inner_rect.top(), inner_rect.bottom());

    let pitch_start = pos2(inner_rect.left(), pitch_start_y);
    let pitch_end = pos2(inner_rect.right(), pitch_end_y);
    let node_pitch_handle = pos2(inner_rect.center().x, (pitch_start_y + pitch_end_y) * 0.5);

    // Draw pitch ramp line
    painter.line_segment(
        [pitch_start, pitch_end],
        Stroke::new(2.0, Color32::from_rgb(0xff, 0xaa, 0x30)),
    );

    // Legend label inside graph
    painter.text(
        pos2(inner_rect.left() + 6.0, inner_rect.top() + 4.0),
        egui::Align2::LEFT_TOP,
        "音量エンベロープ (Volume Envelope)",
        egui::FontId::proportional(11.0),
        Color32::from_rgb(0x40, 0xc0, 0xff),
    );
    painter.text(
        pos2(inner_rect.left() + 220.0, inner_rect.top() + 4.0),
        egui::Align2::LEFT_TOP,
        "周波数スウィープ/傾き (Pitch Ramp)",
        egui::FontId::proportional(11.0),
        Color32::from_rgb(0xff, 0xaa, 0x30),
    );

    // -----------------------------------------------------------------
    // Interactive Handle Dragging Logic
    // -----------------------------------------------------------------
    let pointer_pos = response.hover_pos();
    let is_dragging = response.dragged_by(PointerButton::Primary);

    // Draw control nodes
    let handles = [
        (node_attack, Color32::from_rgb(0x40, 0xc0, 0xff), "Attack/Punch"),
        (node_sustain, Color32::from_rgb(0x40, 0xc0, 0xff), "Sustain"),
        (node_decay, Color32::from_rgb(0x40, 0xc0, 0xff), "Decay"),
        (pitch_start, Color32::from_rgb(0xff, 0xaa, 0x30), "Base Freq"),
        (node_pitch_handle, Color32::from_rgb(0xff, 0xaa, 0x30), "Freq Ramp"),
    ];

    for (pos, color, _name) in handles {
        let is_hovered = pointer_pos.map_or(false, |p| p.distance(pos) < 12.0);
        let radius = if is_hovered { 7.0 } else { 5.0 };
        painter.circle_filled(pos, radius, color);
        painter.circle_stroke(pos, radius + 1.5, Stroke::new(1.5, Color32::WHITE));
    }

    if is_dragging {
        if let Some(delta) = ui.input(|i| Some(i.pointer.delta())) {
            if delta != vec2(0.0, 0.0) {
                if let Some(drag_start) = ui.input(|i| i.pointer.press_origin()) {
                    // Check which node is closest to drag origin
                    if drag_start.distance(node_attack) < 20.0 {
                        params.env_attack = (params.env_attack + delta.x / (0.25 * graph_w)).clamp(0.0, 1.0);
                        params.env_punch = (params.env_punch - delta.y / (0.3 * graph_h)).clamp(0.0, 1.0);
                        changed = true;
                    } else if drag_start.distance(node_sustain) < 20.0 {
                        params.env_sustain = (params.env_sustain - delta.y / (0.85 * graph_h)).clamp(0.0, 1.0);
                        changed = true;
                    } else if drag_start.distance(node_decay) < 20.0 {
                        params.env_decay = (params.env_decay + delta.x / (0.3 * graph_w)).clamp(0.0, 1.0);
                        changed = true;
                    } else if drag_start.distance(pitch_start) < 20.0 {
                        params.base_freq = (params.base_freq - delta.y / graph_h).clamp(0.0, 1.0);
                        changed = true;
                    } else if drag_start.distance(node_pitch_handle) < 20.0 {
                        params.freq_ramp = (params.freq_ramp - delta.y / (0.5 * graph_h)).clamp(-1.0, 1.0);
                        changed = true;
                    }
                }
            }
        }
    }

    changed
}
