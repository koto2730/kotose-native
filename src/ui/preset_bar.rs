use crate::synth::params::PresetCategory;
use crate::synth::{mutate, presets, SynthParams};
use egui::Ui;
use rand::thread_rng;

const CATEGORIES: [(PresetCategory, &str); 12] = [
    (PresetCategory::Coin, "コイン (Coin)"),
    (PresetCategory::Laser, "レーザー (Laser)"),
    (PresetCategory::Explosion, "爆発 (Explosion)"),
    (PresetCategory::Powerup, "パワーアップ (Powerup)"),
    (PresetCategory::Hit, "被弾 (Hit)"),
    (PresetCategory::Jump, "ジャンプ (Jump)"),
    (PresetCategory::Blip, "セレクト (Blip)"),
    (PresetCategory::Cancel, "キャンセル (Cancel)"),
    (PresetCategory::LevelUp, "レベルアップ (LevelUp)"),
    (PresetCategory::Bad, "バッド (Bad)"),
    (PresetCategory::Good, "グッド (Good)"),
    (PresetCategory::Fantastic, "ファンタスティック (Fantastic)"),
];

const MUTATE_AMOUNT: f32 = 0.08;

/// Returns `Some(new_params)` if a preset/random/mutate button was clicked.
pub fn preset_bar(ui: &mut Ui, current: &SynthParams) -> Option<SynthParams> {
    let mut result = None;
    let mut rng = thread_rng();

    ui.horizontal_wrapped(|ui| {
        for (category, label) in CATEGORIES {
            if ui.button(label).clicked() {
                result = Some(presets::randomize(category, &mut rng));
            }
        }
        if ui.button("🎲 おまかせ (Random)").clicked() {
            result = Some(presets::randomize_full(&mut rng));
        }
        if ui.button("🧬 微変異 (Mutate)").clicked() {
            result = Some(mutate::mutate(current, MUTATE_AMOUNT, &mut rng));
        }
    });

    result
}
