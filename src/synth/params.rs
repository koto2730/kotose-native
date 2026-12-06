use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Waveform {
    Square,
    Sawtooth,
    Sine,
    Triangle,
    Noise,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SynthParams {
    pub wave_type: Waveform,

    // Envelope (0..1)
    pub env_attack: f32,
    pub env_sustain: f32,
    pub env_punch: f32,
    pub env_decay: f32,

    // Frequency (base/limit 0..1, ramp/dramp -1..1)
    pub base_freq: f32,
    pub freq_limit: f32,
    pub freq_ramp: f32,
    pub freq_dramp: f32,

    // Vibrato (0..1)
    pub vib_strength: f32,
    pub vib_speed: f32,

    // Arpeggio (mod -1..1, speed 0..1)
    pub arp_mod: f32,
    pub arp_speed: f32,

    // Square duty (0..1, ramp -1..1)
    pub duty: f32,
    pub duty_ramp: f32,

    // Retrigger (0..1)
    pub repeat_speed: f32,

    // Phaser/flanger (-1..1)
    pub pha_offset: f32,
    pub pha_ramp: f32,

    // Low-pass filter (freq/resonance 0..1, ramp -1..1)
    pub lpf_freq: f32,
    pub lpf_ramp: f32,
    pub lpf_resonance: f32,

    // High-pass filter (freq 0..1, ramp -1..1)
    pub hpf_freq: f32,
    pub hpf_ramp: f32,

    // Master volume (0..1)
    pub sound_vol: f32,

    // Time scale multiplier (0.05..3.0, default 1.0)
    pub duration_scale: f32,
}

impl SynthParams {
    /// Calculate estimated total sound duration in seconds
    pub fn total_duration_seconds(&self) -> f32 {
        let scale = self.duration_scale as f64;
        let attack = (self.env_attack as f64).powi(2) * 100000.0 * scale;
        let sustain = (self.env_sustain as f64).powi(2) * 100000.0 * scale;
        let decay = (self.env_decay as f64).powi(2) * 100000.0 * scale;
        let total_samples = attack + sustain + decay;
        (total_samples / 44100.0) as f32
    }
}

impl Default for SynthParams {
    fn default() -> Self {
        SynthParams {
            wave_type: Waveform::Square,
            env_attack: 0.0,
            env_sustain: 0.3,
            env_punch: 0.0,
            env_decay: 0.4,
            base_freq: 0.3,
            freq_limit: 0.0,
            freq_ramp: 0.0,
            freq_dramp: 0.0,
            vib_strength: 0.0,
            vib_speed: 0.0,
            arp_mod: 0.0,
            arp_speed: 0.0,
            duty: 0.5,
            duty_ramp: 0.0,
            repeat_speed: 0.0,
            pha_offset: 0.0,
            pha_ramp: 0.0,
            lpf_freq: 1.0,
            lpf_ramp: 0.0,
            lpf_resonance: 0.0,
            hpf_freq: 0.0,
            hpf_ramp: 0.0,
            sound_vol: 0.5,
            duration_scale: 1.0,
        }
    }
}

/// Clamp every field into the domain the generator assumes. Params can arrive
/// from the frontend over IPC with arbitrary values, so this is enforced at
/// the Rust boundary rather than trusted from the UI sliders.
pub fn clamp_params(p: &SynthParams) -> SynthParams {
    let mut c = *p;
    c.env_attack = c.env_attack.clamp(0.0, 1.0);
    c.env_sustain = c.env_sustain.clamp(0.0, 1.0);
    c.env_punch = c.env_punch.clamp(0.0, 1.0);
    c.env_decay = c.env_decay.clamp(0.0, 1.0);
    c.base_freq = c.base_freq.clamp(0.0, 1.0);
    c.freq_limit = c.freq_limit.clamp(0.0, 1.0);
    c.freq_ramp = c.freq_ramp.clamp(-1.0, 1.0);
    c.freq_dramp = c.freq_dramp.clamp(-1.0, 1.0);
    c.vib_strength = c.vib_strength.clamp(0.0, 1.0);
    c.vib_speed = c.vib_speed.clamp(0.0, 1.0);
    c.arp_mod = c.arp_mod.clamp(-1.0, 1.0);
    c.arp_speed = c.arp_speed.clamp(0.0, 1.0);
    c.duty = c.duty.clamp(0.0, 1.0);
    c.duty_ramp = c.duty_ramp.clamp(-1.0, 1.0);
    c.repeat_speed = c.repeat_speed.clamp(0.0, 1.0);
    c.pha_offset = c.pha_offset.clamp(-1.0, 1.0);
    c.pha_ramp = c.pha_ramp.clamp(-1.0, 1.0);
    c.lpf_freq = c.lpf_freq.clamp(0.0, 1.0);
    c.lpf_ramp = c.lpf_ramp.clamp(-1.0, 1.0);
    c.lpf_resonance = c.lpf_resonance.clamp(0.0, 1.0);
    c.hpf_freq = c.hpf_freq.clamp(0.0, 1.0);
    c.hpf_ramp = c.hpf_ramp.clamp(-1.0, 1.0);
    c.sound_vol = c.sound_vol.clamp(0.0, 1.0);
    c.duration_scale = c.duration_scale.clamp(0.05, 3.0);
    c
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetCategory {
    Coin,
    Laser,
    Explosion,
    Powerup,
    Hit,
    Jump,
    Blip,
    Cancel,
    LevelUp,
    Bad,
    Good,
    Fantastic,
}
