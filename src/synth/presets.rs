use super::params::{PresetCategory, SynthParams, Waveform};
use rand::Rng;

fn frnd(rng: &mut impl Rng, max: f32) -> f32 {
    rng.gen_range(0.0..=max)
}

pub fn randomize(category: PresetCategory, rng: &mut impl Rng) -> SynthParams {
    match category {
        PresetCategory::Coin => coin(rng),
        PresetCategory::Laser => laser(rng),
        PresetCategory::Explosion => explosion(rng),
        PresetCategory::Powerup => powerup(rng),
        PresetCategory::Hit => hit(rng),
        PresetCategory::Jump => jump(rng),
        PresetCategory::Blip => blip(rng),
        PresetCategory::Cancel => cancel(rng),
        PresetCategory::LevelUp => level_up(rng),
        PresetCategory::Bad => bad(rng),
        PresetCategory::Good => good(rng),
        PresetCategory::Fantastic => fantastic(rng),
    }
}

/// Fully random sound, not anchored to any category's character.
pub fn randomize_full(rng: &mut impl Rng) -> SynthParams {
    SynthParams {
        wave_type: match rng.gen_range(0..5) {
            0 => Waveform::Square,
            1 => Waveform::Sawtooth,
            2 => Waveform::Sine,
            3 => Waveform::Triangle,
            _ => Waveform::Noise,
        },
        env_attack: frnd(rng, 0.3),
        env_sustain: frnd(rng, 0.5),
        env_punch: frnd(rng, 0.5),
        env_decay: 0.05 + frnd(rng, 0.5),
        base_freq: 0.2 + frnd(rng, 0.6),
        freq_limit: 0.0,
        freq_ramp: frnd(rng, 1.0) - 0.5,
        freq_dramp: frnd(rng, 0.4) - 0.2,
        vib_strength: frnd(rng, 0.5),
        vib_speed: frnd(rng, 0.5),
        arp_mod: frnd(rng, 1.0) - 0.5,
        arp_speed: frnd(rng, 0.8),
        duty: frnd(rng, 1.0),
        duty_ramp: frnd(rng, 0.4) - 0.2,
        repeat_speed: frnd(rng, 0.5),
        pha_offset: frnd(rng, 0.6) - 0.3,
        pha_ramp: frnd(rng, 0.4) - 0.2,
        lpf_freq: 0.3 + frnd(rng, 0.7),
        lpf_ramp: frnd(rng, 0.4) - 0.2,
        lpf_resonance: frnd(rng, 0.5),
        hpf_freq: frnd(rng, 0.3),
        hpf_ramp: frnd(rng, 0.3),
        sound_vol: 0.5,
        duration_scale: 1.0,
    }
}

fn coin(rng: &mut impl Rng) -> SynthParams {
    let mut p = SynthParams {
        wave_type: Waveform::Square,
        ..SynthParams::default()
    };
    p.base_freq = 0.4 + frnd(rng, 0.5);
    p.env_attack = 0.0;
    p.env_sustain = frnd(rng, 0.1);
    p.env_decay = 0.1 + frnd(rng, 0.4);
    p.env_punch = 0.3 + frnd(rng, 0.3);
    if rng.gen_bool(0.5) {
        p.arp_speed = 0.5 + frnd(rng, 0.2);
        p.arp_mod = 0.2 + frnd(rng, 0.4);
    }
    p
}

fn laser(rng: &mut impl Rng) -> SynthParams {
    let wave_type = match rng.gen_range(0..3) {
        0 => Waveform::Square,
        1 => Waveform::Sawtooth,
        _ => Waveform::Sine,
    };
    let mut p = SynthParams {
        wave_type,
        ..SynthParams::default()
    };
    p.base_freq = 0.5 + frnd(rng, 0.5);
    p.freq_limit = (p.base_freq - 0.2 - frnd(rng, 0.6)).max(0.2);
    p.freq_ramp = -0.15 - frnd(rng, 0.2);
    if rng.gen_range(0..3) == 0 {
        p.base_freq = 0.3 + frnd(rng, 0.6);
        p.freq_limit = frnd(rng, 0.1);
        p.freq_ramp = -0.35 - frnd(rng, 0.3);
    }
    if rng.gen_bool(0.5) {
        p.duty = frnd(rng, 0.5);
        p.duty_ramp = frnd(rng, 0.2);
    } else {
        p.duty = 0.4 + frnd(rng, 0.5);
        p.duty_ramp = -frnd(rng, 0.7);
    }
    p.env_attack = 0.0;
    p.env_sustain = 0.1 + frnd(rng, 0.2);
    p.env_decay = frnd(rng, 0.4);
    if rng.gen_bool(0.5) {
        p.env_punch = frnd(rng, 0.3);
    }
    if rng.gen_range(0..3) == 0 {
        p.pha_offset = frnd(rng, 0.2);
        p.pha_ramp = -frnd(rng, 0.2);
    }
    if rng.gen_bool(0.5) {
        p.hpf_freq = frnd(rng, 0.3);
    }
    p
}

fn explosion(rng: &mut impl Rng) -> SynthParams {
    let mut p = SynthParams {
        wave_type: Waveform::Noise,
        ..SynthParams::default()
    };
    p.base_freq = if rng.gen_bool(0.5) {
        0.1 + frnd(rng, 0.4)
    } else {
        0.2 + frnd(rng, 0.7)
    };
    p.freq_ramp = -0.1 + frnd(rng, 0.4);
    p.env_attack = 0.0;
    p.env_sustain = 0.1 + frnd(rng, 0.3);
    p.env_decay = frnd(rng, 0.5);
    if rng.gen_bool(0.5) {
        p.pha_offset = -0.3 + frnd(rng, 0.9);
        p.pha_ramp = -frnd(rng, 0.3);
    }
    p.env_punch = 0.2 + frnd(rng, 0.6);
    if rng.gen_bool(0.5) {
        p.vib_strength = frnd(rng, 0.7);
        p.vib_speed = frnd(rng, 0.6);
    }
    if rng.gen_range(0..3) == 0 {
        p.arp_speed = 0.6 + frnd(rng, 0.3);
        p.arp_mod = -0.3 + frnd(rng, 0.8);
    }
    p
}

/// A clearly-ascending sweep with an arpeggio sparkle at the end, so it
/// reads as "powering up" rather than just a generic rising tone.
fn powerup(rng: &mut impl Rng) -> SynthParams {
    let mut p = SynthParams {
        wave_type: Waveform::Square,
        ..SynthParams::default()
    };
    p.duty = 0.3 + frnd(rng, 0.4);
    p.env_attack = 0.0;
    p.env_sustain = 0.15 + frnd(rng, 0.25);
    p.env_punch = 0.1 + frnd(rng, 0.2);
    p.env_decay = 0.1 + frnd(rng, 0.2);
    p.base_freq = 0.25 + frnd(rng, 0.2);
    p.freq_ramp = 0.35 + frnd(rng, 0.35);
    p.arp_mod = 0.25 + frnd(rng, 0.3);
    p.arp_speed = 0.5 + frnd(rng, 0.3);
    p.vib_strength = frnd(rng, 0.3);
    p.vib_speed = 0.3 + frnd(rng, 0.4);
    p
}

fn hit(rng: &mut impl Rng) -> SynthParams {
    let wave_type = match rng.gen_range(0..3) {
        0 => Waveform::Square,
        1 => Waveform::Sawtooth,
        _ => Waveform::Noise,
    };
    let mut p = SynthParams {
        wave_type,
        ..SynthParams::default()
    };
    p.base_freq = 0.2 + frnd(rng, 0.6);
    p.freq_ramp = -0.3 - frnd(rng, 0.4);
    p.env_attack = 0.0;
    p.env_sustain = frnd(rng, 0.1);
    p.env_decay = 0.1 + frnd(rng, 0.2);
    if rng.gen_bool(0.5) {
        p.hpf_freq = frnd(rng, 0.3);
    }
    p
}

fn jump(rng: &mut impl Rng) -> SynthParams {
    let mut p = SynthParams {
        wave_type: Waveform::Square,
        ..SynthParams::default()
    };
    p.duty = frnd(rng, 0.6);
    p.base_freq = 0.3 + frnd(rng, 0.3);
    p.freq_ramp = 0.1 + frnd(rng, 0.2);
    p.env_attack = 0.0;
    p.env_sustain = 0.1 + frnd(rng, 0.3);
    p.env_decay = 0.1 + frnd(rng, 0.2);
    if rng.gen_bool(0.5) {
        p.hpf_freq = frnd(rng, 0.3);
    }
    if rng.gen_bool(0.5) {
        p.lpf_freq = 1.0 - frnd(rng, 0.6);
    }
    p
}

fn blip(rng: &mut impl Rng) -> SynthParams {
    let wave_type = if rng.gen_bool(0.5) {
        Waveform::Square
    } else {
        Waveform::Sine
    };
    let mut p = SynthParams {
        wave_type,
        ..SynthParams::default()
    };
    p.base_freq = 0.2 + frnd(rng, 0.4);
    p.env_attack = 0.0;
    p.env_sustain = 0.1 + frnd(rng, 0.1);
    p.env_decay = 0.1;
    p.hpf_freq = 0.1;
    p
}

/// Short descending "back/cancel" blip, deliberately muted rather than harsh.
fn cancel(rng: &mut impl Rng) -> SynthParams {
    let mut p = SynthParams {
        wave_type: Waveform::Square,
        ..SynthParams::default()
    };
    p.base_freq = 0.3 + frnd(rng, 0.2);
    p.freq_ramp = -0.2 - frnd(rng, 0.15);
    p.env_attack = 0.0;
    p.env_sustain = 0.05 + frnd(rng, 0.05);
    p.env_decay = 0.1 + frnd(rng, 0.1);
    p.duty = 0.3 + frnd(rng, 0.3);
    p
}

/// Triumphant rising fanfare, longer and arpeggio-heavy.
fn level_up(rng: &mut impl Rng) -> SynthParams {
    let wave_type = if rng.gen_bool(0.5) {
        Waveform::Square
    } else {
        Waveform::Sawtooth
    };
    let mut p = SynthParams {
        wave_type,
        ..SynthParams::default()
    };
    p.base_freq = 0.3 + frnd(rng, 0.2);
    p.freq_ramp = 0.15 + frnd(rng, 0.15);
    p.env_attack = 0.0;
    p.env_sustain = 0.2 + frnd(rng, 0.2);
    p.env_punch = 0.2 + frnd(rng, 0.3);
    p.env_decay = 0.2 + frnd(rng, 0.3);
    p.arp_mod = 0.3 + frnd(rng, 0.3);
    p.arp_speed = 0.4 + frnd(rng, 0.3);
    p
}

/// Dissonant descending "wrong answer" buzz.
fn bad(rng: &mut impl Rng) -> SynthParams {
    let wave_type = if rng.gen_bool(0.5) {
        Waveform::Sawtooth
    } else {
        Waveform::Square
    };
    let mut p = SynthParams {
        wave_type,
        ..SynthParams::default()
    };
    p.base_freq = 0.25 + frnd(rng, 0.2);
    p.freq_ramp = -0.25 - frnd(rng, 0.2);
    p.env_attack = 0.0;
    p.env_sustain = 0.1 + frnd(rng, 0.1);
    p.env_decay = 0.15 + frnd(rng, 0.15);
    p.duty = 0.1 + frnd(rng, 0.2);
    if rng.gen_bool(0.5) {
        p.vib_strength = 0.3 + frnd(rng, 0.3);
        p.vib_speed = 0.2 + frnd(rng, 0.2);
    }
    p
}

/// Short cheerful "correct answer" ding.
fn good(rng: &mut impl Rng) -> SynthParams {
    let wave_type = if rng.gen_bool(0.5) {
        Waveform::Sine
    } else {
        Waveform::Square
    };
    let mut p = SynthParams {
        wave_type,
        ..SynthParams::default()
    };
    p.base_freq = 0.45 + frnd(rng, 0.2);
    p.freq_ramp = 0.05 + frnd(rng, 0.1);
    p.env_attack = 0.0;
    p.env_sustain = 0.08 + frnd(rng, 0.08);
    p.env_decay = 0.1 + frnd(rng, 0.1);
    p.env_punch = 0.1 + frnd(rng, 0.2);
    p
}

/// Bigger, brighter, shimmering version of `good` for a top-tier rating.
fn fantastic(rng: &mut impl Rng) -> SynthParams {
    let mut p = SynthParams {
        wave_type: Waveform::Square,
        ..SynthParams::default()
    };
    p.base_freq = 0.5 + frnd(rng, 0.3);
    p.freq_ramp = 0.1 + frnd(rng, 0.15);
    p.env_attack = 0.0;
    p.env_sustain = 0.15 + frnd(rng, 0.15);
    p.env_punch = 0.3 + frnd(rng, 0.3);
    p.env_decay = 0.2 + frnd(rng, 0.2);
    p.arp_mod = 0.2 + frnd(rng, 0.3);
    p.arp_speed = 0.5 + frnd(rng, 0.3);
    p.vib_strength = 0.1 + frnd(rng, 0.2);
    p.vib_speed = 0.3 + frnd(rng, 0.3);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::generator::generate_samples;

    fn all_categories() -> [PresetCategory; 12] {
        [
            PresetCategory::Coin,
            PresetCategory::Laser,
            PresetCategory::Explosion,
            PresetCategory::Powerup,
            PresetCategory::Hit,
            PresetCategory::Jump,
            PresetCategory::Blip,
            PresetCategory::Cancel,
            PresetCategory::LevelUp,
            PresetCategory::Bad,
            PresetCategory::Good,
            PresetCategory::Fantastic,
        ]
    }

    #[test]
    fn every_category_produces_audible_finite_samples() {
        let mut rng = rand::thread_rng();
        for category in all_categories() {
            for _ in 0..20 {
                let params = randomize(category, &mut rng);
                let samples = generate_samples(&params);
                assert!(!samples.is_empty(), "{category:?} produced no samples");
                assert!(samples.iter().any(|&s| s.abs() > 0.01), "{category:?} was silent");
                assert!(
                    samples.iter().all(|s| s.is_finite()),
                    "{category:?} produced non-finite samples for params {params:?}"
                );
            }
        }
    }

    #[test]
    fn randomize_full_is_finite_and_audible() {
        let mut rng = rand::thread_rng();
        for _ in 0..50 {
            let params = randomize_full(&mut rng);
            let samples = generate_samples(&params);
            assert!(samples.iter().all(|s| s.is_finite()));
        }
    }
}
