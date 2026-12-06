use crate::synth::{SynthParams, Waveform};
use crate::ui::HelpTopic;
use egui::Ui;

/// Renders the parameter control panels in Japanese (English) notation.
/// Returns `Some(HelpTopic)` if any parameter control is hovered or interacted with.
pub fn parameter_panel(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    let mut hovered_topic = None;

    ui.horizontal(|ui| {
        if let Some(t) = duration_group(ui, params) {
            hovered_topic = Some(t);
        }
        if let Some(t) = waveform_group(ui, params) {
            hovered_topic = Some(t);
        }
        if let Some(t) = envelope_group(ui, params) {
            hovered_topic = Some(t);
        }
    });

    ui.horizontal(|ui| {
        if let Some(t) = frequency_group(ui, params) {
            hovered_topic = Some(t);
        }
        if let Some(t) = vibrato_arpeggio_group(ui, params) {
            hovered_topic = Some(t);
        }
        if let Some(t) = duty_repeat_group(ui, params) {
            hovered_topic = Some(t);
        }
    });

    ui.horizontal(|ui| {
        if let Some(t) = filter_group(ui, params) {
            hovered_topic = Some(t);
        }
    });

    hovered_topic
}

fn group_box(
    ui: &mut Ui,
    title: &str,
    default_topic: HelpTopic,
    add_contents: impl FnOnce(&mut Ui) -> Option<HelpTopic>,
) -> Option<HelpTopic> {
    let mut inner_topic = None;
    let response = ui.group(|ui| {
        ui.set_min_width(225.0);
        ui.vertical(|ui| {
            ui.strong(title);
            inner_topic = add_contents(ui);
        });
    });

    if inner_topic.is_some() {
        inner_topic
    } else if response.response.hovered() {
        Some(default_topic)
    } else {
        None
    }
}

fn track_hover(
    response: &egui::Response,
    topic: HelpTopic,
) -> Option<HelpTopic> {
    if response.hovered() || response.dragged() {
        Some(topic)
    } else {
        None
    }
}

fn duration_group(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    group_box(ui, "音の長さ / 秒数 (Duration)", HelpTopic::Duration, |ui| {
        let mut hovered = None;
        let sec = params.total_duration_seconds();
        ui.label(format!("推定再生時間: {:.2} 秒 ({:.0} ms)", sec, sec * 1000.0));

        let res = ui.add(
            egui::Slider::new(&mut params.duration_scale, 0.05..=3.0)
                .text("時間倍率 (Time Scale)"),
        );
        if let Some(t) = track_hover(&res, HelpTopic::Duration) {
            hovered = Some(t);
        }

        ui.horizontal_wrapped(|ui| {
            if ui.button("短め (~0.15s)").clicked() {
                params.duration_scale = 0.3;
                hovered = Some(HelpTopic::Duration);
            }
            if ui.button("標準 (~0.50s)").clicked() {
                params.duration_scale = 1.0;
                hovered = Some(HelpTopic::Duration);
            }
            if ui.button("長め (~1.50s)").clicked() {
                params.duration_scale = 2.2;
                hovered = Some(HelpTopic::Duration);
            }
        });
        hovered
    })
}

fn waveform_group(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    group_box(ui, "波形の種類 (Waveform)", HelpTopic::Waveform, |ui| {
        let mut hovered = None;
        ui.horizontal_wrapped(|ui| {
            for (label, wt) in [
                ("矩形波 (Square)", Waveform::Square),
                ("ノコギリ波 (Sawtooth)", Waveform::Sawtooth),
                ("サイン波 (Sine)", Waveform::Sine),
                ("三角波 (Triangle)", Waveform::Triangle),
                ("ノイズ (Noise)", Waveform::Noise),
            ] {
                let res = ui.selectable_label(params.wave_type == wt, label);
                if res.clicked() {
                    params.wave_type = wt;
                }
                if let Some(t) = track_hover(&res, HelpTopic::Waveform) {
                    hovered = Some(t);
                }
            }
        });
        hovered
    })
}

fn envelope_group(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    group_box(ui, "エンベロープ (Envelope)", HelpTopic::Attack, |ui| {
        let mut hovered = None;

        let r1 = ui.add(egui::Slider::new(&mut params.env_attack, 0.0..=1.0).text("アタック (Attack)"));
        if let Some(t) = track_hover(&r1, HelpTopic::Attack) { hovered = Some(t); }

        let r2 = ui.add(egui::Slider::new(&mut params.env_sustain, 0.0..=1.0).text("サステイン (Sustain)"));
        if let Some(t) = track_hover(&r2, HelpTopic::Sustain) { hovered = Some(t); }

        let r3 = ui.add(egui::Slider::new(&mut params.env_punch, 0.0..=1.0).text("パンチ (Punch)"));
        if let Some(t) = track_hover(&r3, HelpTopic::Punch) { hovered = Some(t); }

        let r4 = ui.add(egui::Slider::new(&mut params.env_decay, 0.0..=1.0).text("ディケイ (Decay)"));
        if let Some(t) = track_hover(&r4, HelpTopic::Decay) { hovered = Some(t); }

        hovered
    })
}

fn frequency_group(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    group_box(ui, "周波数 / ピッチ (Frequency)", HelpTopic::BaseFreq, |ui| {
        let mut hovered = None;

        let r1 = ui.add(egui::Slider::new(&mut params.base_freq, 0.0..=1.0).text("基本周波数 (Base Freq)"));
        if let Some(t) = track_hover(&r1, HelpTopic::BaseFreq) { hovered = Some(t); }

        let r2 = ui.add(egui::Slider::new(&mut params.freq_limit, 0.0..=1.0).text("周波数下限 (Freq Limit)"));
        if let Some(t) = track_hover(&r2, HelpTopic::FreqLimit) { hovered = Some(t); }

        let r3 = ui.add(egui::Slider::new(&mut params.freq_ramp, -1.0..=1.0).text("周波数変化 (Freq Ramp)"));
        if let Some(t) = track_hover(&r3, HelpTopic::FreqRamp) { hovered = Some(t); }

        let r4 = ui.add(egui::Slider::new(&mut params.freq_dramp, -1.0..=1.0).text("スウィープ加速度 (Delta Ramp)"));
        if let Some(t) = track_hover(&r4, HelpTopic::FreqDramp) { hovered = Some(t); }

        hovered
    })
}

fn vibrato_arpeggio_group(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    group_box(ui, "ビブラート / アルペジオ (Vibrato / Arp)", HelpTopic::VibStrength, |ui| {
        let mut hovered = None;

        let r1 = ui.add(egui::Slider::new(&mut params.vib_strength, 0.0..=1.0).text("ビブラート深さ (Vib Strength)"));
        if let Some(t) = track_hover(&r1, HelpTopic::VibStrength) { hovered = Some(t); }

        let r2 = ui.add(egui::Slider::new(&mut params.vib_speed, 0.0..=1.0).text("ビブラート速度 (Vib Speed)"));
        if let Some(t) = track_hover(&r2, HelpTopic::VibSpeed) { hovered = Some(t); }

        let r3 = ui.add(egui::Slider::new(&mut params.arp_mod, -1.0..=1.0).text("アルペジオ変化幅 (Arp Mod)"));
        if let Some(t) = track_hover(&r3, HelpTopic::ArpMod) { hovered = Some(t); }

        let r4 = ui.add(egui::Slider::new(&mut params.arp_speed, 0.0..=1.0).text("アルペジオ速度 (Arp Speed)"));
        if let Some(t) = track_hover(&r4, HelpTopic::ArpSpeed) { hovered = Some(t); }

        hovered
    })
}

fn duty_repeat_group(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    group_box(ui, "デューティ比 / リピート (Duty / Repeat)", HelpTopic::Duty, |ui| {
        let mut hovered = None;

        let r1 = ui.add(egui::Slider::new(&mut params.duty, 0.0..=1.0).text("デューティ比 (Duty)"));
        if let Some(t) = track_hover(&r1, HelpTopic::Duty) { hovered = Some(t); }

        let r2 = ui.add(egui::Slider::new(&mut params.duty_ramp, -1.0..=1.0).text("デューティ変化 (Duty Ramp)"));
        if let Some(t) = track_hover(&r2, HelpTopic::DutyRamp) { hovered = Some(t); }

        let r3 = ui.add(egui::Slider::new(&mut params.repeat_speed, 0.0..=1.0).text("リピート速度 (Repeat Speed)"));
        if let Some(t) = track_hover(&r3, HelpTopic::RepeatSpeed) { hovered = Some(t); }

        hovered
    })
}

fn filter_group(ui: &mut Ui, params: &mut SynthParams) -> Option<HelpTopic> {
    group_box(ui, "フェイザー / フィルター (Phaser / Filters)", HelpTopic::PhaserOffset, |ui| {
        let mut hovered = None;

        let r1 = ui.add(egui::Slider::new(&mut params.pha_offset, -1.0..=1.0).text("フェイザー移動 (Phaser Offset)"));
        if let Some(t) = track_hover(&r1, HelpTopic::PhaserOffset) { hovered = Some(t); }

        let r2 = ui.add(egui::Slider::new(&mut params.pha_ramp, -1.0..=1.0).text("フェイザースウィープ (Phaser Ramp)"));
        if let Some(t) = track_hover(&r2, HelpTopic::PhaserRamp) { hovered = Some(t); }

        let r3 = ui.add(egui::Slider::new(&mut params.lpf_freq, 0.0..=1.0).text("ローパス遮断 (LPF Cutoff)"));
        if let Some(t) = track_hover(&r3, HelpTopic::LpfFreq) { hovered = Some(t); }

        let r4 = ui.add(egui::Slider::new(&mut params.lpf_ramp, -1.0..=1.0).text("ローパス変化 (LPF Ramp)"));
        if let Some(t) = track_hover(&r4, HelpTopic::LpfRamp) { hovered = Some(t); }

        let r5 = ui.add(egui::Slider::new(&mut params.lpf_resonance, 0.0..=1.0).text("レゾナンス (LPF Resonance)"));
        if let Some(t) = track_hover(&r5, HelpTopic::LpfResonance) { hovered = Some(t); }

        let r6 = ui.add(egui::Slider::new(&mut params.hpf_freq, 0.0..=1.0).text("ハイパス遮断 (HPF Cutoff)"));
        if let Some(t) = track_hover(&r6, HelpTopic::HpfFreq) { hovered = Some(t); }

        let r7 = ui.add(egui::Slider::new(&mut params.hpf_ramp, -1.0..=1.0).text("ハイパス変化 (HPF Ramp)"));
        if let Some(t) = track_hover(&r7, HelpTopic::HpfRamp) { hovered = Some(t); }

        hovered
    })
}
