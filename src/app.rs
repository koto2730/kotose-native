use crate::audio::AudioPlayer;
use crate::export;
use crate::synth::{generate_samples, SynthParams, SAMPLE_RATE};
use crate::ui::{self, HelpTopic};

pub struct KotoseApp {
    params: SynthParams,
    audio: AudioPlayer,
    auto_preview: bool,
    last_played: Option<SynthParams>,
    waveform: Vec<f32>,
    export_status: Option<String>,
    active_topic: Option<HelpTopic>,
}

impl KotoseApp {
    pub fn new() -> Self {
        let audio = AudioPlayer::new().expect("failed to open default audio output device");
        let mut app = Self {
            params: SynthParams::default(),
            audio,
            auto_preview: false,
            last_played: None,
            waveform: Vec::new(),
            export_status: None,
            active_topic: None,
        };
        // Initial sample generation for waveform display
        app.waveform = generate_samples(&app.params);
        app
    }

    fn play_current(&mut self) {
        let samples = generate_samples(&self.params);
        self.audio.play_samples(&samples, SAMPLE_RATE);
        self.last_played = Some(self.params);
        self.waveform = samples;
    }

    fn export_current(&mut self) {
        let samples = generate_samples(&self.params);
        self.export_status = match export::export_wav(&samples) {
            Ok(true) => Some("WAVファイルを保存しました (Saved WAV file)".to_owned()),
            Ok(false) => None,
            Err(e) => Some(format!("保存に失敗しました (Failed to save): {e}")),
        };
    }
}

impl eframe::App for KotoseApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut hovered_topic = None;

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("kotose - レトロゲームSEジェネレーター (Retro Sound Effects Generator)");
            ui.add_space(2.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // 1. Preset Bar
                    if let Some(new_params) = ui::preset_bar(ui, &self.params) {
                        self.params = new_params;
                    }
                    ui.add_space(4.0);

                    // 2. Interactive Graph / Visualizer
                    ui.label("📈 波形 ＆ エンベロープ・ピッチ傾き微調整グラフ (Interactive Graph)");
                    let graph_changed = ui::interactive_graph(ui, &mut self.params, &self.waveform);
                    if graph_changed {
                        // Immediately regenerate samples on node drag
                        self.waveform = generate_samples(&self.params);
                    }
                    ui.add_space(4.0);

                    // 3. Parameter Panel (Japanese / English)
                    if let Some(topic) = ui::parameter_panel(ui, &mut self.params) {
                        hovered_topic = Some(topic);
                    }
                    ui.add_space(4.0);

                    // 4. Playback and Export Toolbar
                    ui.separator();
                    ui.horizontal(|ui| {
                        let vol_res = ui.add(
                            egui::Slider::new(&mut self.params.sound_vol, 0.0..=1.0)
                                .text("マスター音量 (Volume)"),
                        );
                        if vol_res.hovered() || vol_res.dragged() {
                            hovered_topic = Some(HelpTopic::Volume);
                        }

                        ui.checkbox(&mut self.auto_preview, "自動再生 (Auto Preview)");

                        if ui.button("▶ 再生 (Play)").clicked() {
                            self.play_current();
                        }
                        if ui.button("💾 WAV保存 (Export WAV)").clicked() {
                            self.export_current();
                        }
                    });

                    if let Some(status) = &self.export_status {
                        ui.label(status);
                    }

                    ui.add_space(6.0);

                    // 5. Description / Help Panel at the bottom half
                    ui.separator();
                    ui::description_panel(ui, hovered_topic.or(self.active_topic));
                });
        });

        if hovered_topic.is_some() {
            self.active_topic = hovered_topic;
        }

        if self.auto_preview && self.last_played.as_ref() != Some(&self.params) {
            self.play_current();
        }
    }
}
