use super::params::{clamp_params, SynthParams};
use rand::Rng;

fn jitter(rng: &mut impl Rng, value: f32, amount: f32) -> f32 {
    value + rng.gen_range(-1.0..1.0) * amount
}

/// Nudges every numeric parameter by a small random delta, for the "Mutate"
/// button. `amount` scales the jitter magnitude (e.g. 0.08 is subtle).
/// Waveform and master volume are left untouched so a mutation stays a
/// variation on the current sound rather than a different one.
pub fn mutate(params: &SynthParams, amount: f32, rng: &mut impl Rng) -> SynthParams {
    let p = *params;
    let m = SynthParams {
        wave_type: p.wave_type,
        env_attack: jitter(rng, p.env_attack, amount),
        env_sustain: jitter(rng, p.env_sustain, amount),
        env_punch: jitter(rng, p.env_punch, amount),
        env_decay: jitter(rng, p.env_decay, amount),
        base_freq: jitter(rng, p.base_freq, amount),
        freq_limit: jitter(rng, p.freq_limit, amount),
        freq_ramp: jitter(rng, p.freq_ramp, amount),
        freq_dramp: jitter(rng, p.freq_dramp, amount),
        vib_strength: jitter(rng, p.vib_strength, amount),
        vib_speed: jitter(rng, p.vib_speed, amount),
        arp_mod: jitter(rng, p.arp_mod, amount),
        arp_speed: jitter(rng, p.arp_speed, amount),
        duty: jitter(rng, p.duty, amount),
        duty_ramp: jitter(rng, p.duty_ramp, amount),
        repeat_speed: jitter(rng, p.repeat_speed, amount),
        pha_offset: jitter(rng, p.pha_offset, amount),
        pha_ramp: jitter(rng, p.pha_ramp, amount),
        lpf_freq: jitter(rng, p.lpf_freq, amount),
        lpf_ramp: jitter(rng, p.lpf_ramp, amount),
        lpf_resonance: jitter(rng, p.lpf_resonance, amount),
        hpf_freq: jitter(rng, p.hpf_freq, amount),
        hpf_ramp: jitter(rng, p.hpf_ramp, amount),
        sound_vol: p.sound_vol,
        duration_scale: p.duration_scale,
    };
    clamp_params(&m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::params::Waveform;

    #[test]
    fn preserves_waveform_and_volume() {
        let mut rng = rand::thread_rng();
        let p = SynthParams {
            wave_type: Waveform::Sine,
            sound_vol: 0.42,
            ..SynthParams::default()
        };
        let m = mutate(&p, 0.1, &mut rng);
        assert_eq!(m.wave_type, Waveform::Sine);
        assert_eq!(m.sound_vol, 0.42);
    }

    #[test]
    fn stays_within_small_delta_of_original() {
        let mut rng = rand::thread_rng();
        let p = SynthParams::default();
        let m = mutate(&p, 0.05, &mut rng);
        assert!((m.base_freq - p.base_freq).abs() <= 0.05 + 1e-6);
        assert!((m.env_decay - p.env_decay).abs() <= 0.05 + 1e-6);
    }
}
