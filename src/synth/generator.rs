use super::params::{clamp_params, SynthParams, Waveform};
use rand::Rng;

pub const SAMPLE_RATE: u32 = 44100;

/// Ported from the classic sfxr/jsfxr synthesis algorithm (DrPetter's sfxr,
/// public domain): phase-accumulated oscillator, frequency envelope with
/// vibrato/arpeggio, duty-cycle sweep, retrigger, a short delay-line
/// phaser, and low/high-pass filtering, shaped by an attack/sustain/decay
/// envelope with punch. Filter math here is a stable state-variable design
/// rather than a byte-exact port of the original filter coefficients.
pub fn generate_samples(params: &SynthParams) -> Vec<f32> {
    let p = clamp_params(params);
    let mut rng = rand::thread_rng();

    let mut fperiod = 100.0 / (p.base_freq as f64 * p.base_freq as f64 + 0.001);
    let fmaxperiod = 100.0 / (p.freq_limit as f64 * p.freq_limit as f64 + 0.001);
    let mut fslide = 1.0 - (p.freq_ramp as f64).powi(3) * 0.01;
    let fdslide = -(p.freq_dramp as f64).powi(3) * 0.000001;

    let mut square_duty = 0.5 - p.duty as f64 * 0.5;
    let square_slide = -(p.duty_ramp as f64) * 0.00005;

    let arp_mod = if p.arp_mod as f64 >= 0.0 {
        1.0 - (p.arp_mod as f64).powi(2) * 0.9
    } else {
        1.0 + (p.arp_mod as f64).powi(2) * 10.0
    };
    let mut arp_time: u32 = 0;
    let arp_limit = if p.arp_speed >= 1.0 {
        0
    } else {
        (((1.0 - p.arp_speed as f64).powi(2)) * 20000.0 + 32.0).floor() as u32
    };
    let mut arp_applied = false;

    let scale = p.duration_scale as f64;
    let env_length: [u32; 3] = [
        ((p.env_attack as f64).powi(2) * 100000.0 * scale).floor() as u32,
        ((p.env_sustain as f64).powi(2) * 100000.0 * scale).floor() as u32,
        ((p.env_decay as f64).powi(2) * 100000.0 * scale).floor() as u32,
    ];
    let mut env_stage: usize = 0;
    let mut env_time: u32 = 0;

    let mut fphase = (p.pha_offset as f64).powi(2) * 1020.0;
    if p.pha_offset < 0.0 {
        fphase = -fphase;
    }
    let fdphase = if p.pha_ramp < 0.0 {
        -(p.pha_ramp as f64).powi(2)
    } else {
        (p.pha_ramp as f64).powi(2)
    };
    // Recomputed at the top of every loop iteration before use, so no
    // meaningful initial value is needed here.
    let mut iphase: usize;
    let mut phaser_buffer = [0.0f64; 1024];
    let mut ipp: usize = 0;

    let mut noise_buffer = [0.0f64; 32];
    for n in noise_buffer.iter_mut() {
        *n = rng.gen_range(-1.0..1.0);
    }

    // Low-pass: Chamberlin state-variable filter.
    let mut lp_low = 0.0f64;
    let mut lp_band = 0.0f64;
    let mut lpf_freq_param = p.lpf_freq as f64;
    let lpf_ramp_rate = 1.0 + p.lpf_ramp as f64 * 0.0001;
    // Damping coefficient: higher resonance -> lower q -> closer to
    // self-oscillation. Clamped on both ends: `.min` guards the
    // high-resonance/low-damping side (the classic instability risk), but
    // empirically even the low-resonance default (q=2.0) combined with a
    // high cutoff was enough to blow up over a few seconds of samples, so
    // the top end is tightened from the naive 2.0 down to 1.2 as well.
    let lpf_q = (1.0 / (0.5 + p.lpf_resonance as f64 * 10.0)).clamp(0.3, 1.2);

    // High-pass: one-pole.
    let mut hp_prev_in = 0.0f64;
    let mut hp_prev_out = 0.0f64;
    let mut hpf_freq_param = p.hpf_freq as f64;
    let hpf_ramp_rate = 1.0 + p.hpf_ramp as f64 * 0.0003;

    let mut vib_phase = 0.0f64;
    let vib_speed = (p.vib_speed as f64).powi(2) * 0.01;
    let vib_amp = p.vib_strength as f64 * 0.5;

    let mut rep_time: u32 = 0;
    let rep_limit = if p.repeat_speed <= 0.0 {
        0
    } else {
        (((1.0 - p.repeat_speed as f64).powi(2)) * 20000.0 + 32.0).floor() as u32
    };

    let mut phase: u32 = 0;
    let master_vol = p.sound_vol as f64;

    // With repeat_speed active, retriggering resets the envelope before it
    // ever reaches its natural end, so this cap is the actual terminating
    // condition for retriggered sounds (e.g. sirens/alarms), not just a
    // rare-case backstop. 3s keeps that bounded to something reasonable for
    // short game SFX rather than letting a note buzz on indefinitely.
    let max_samples = (SAMPLE_RATE as usize) * 3;
    let mut samples: Vec<f32> = Vec::with_capacity(4096);

    'generate_loop: loop {
        if samples.len() >= max_samples {
            break;
        }

        rep_time += 1;
        if rep_limit != 0 && rep_time >= rep_limit {
            rep_time = 0;
            fperiod = 100.0 / (p.base_freq as f64 * p.base_freq as f64 + 0.001);
            fslide = 1.0 - (p.freq_ramp as f64).powi(3) * 0.01;
            square_duty = 0.5 - p.duty as f64 * 0.5;
            env_stage = 0;
            env_time = 0;
            fphase = (p.pha_offset as f64).powi(2) * 1020.0;
            if p.pha_offset < 0.0 {
                fphase = -fphase;
            }
        }

        arp_time += 1;
        if arp_limit != 0 && arp_time >= arp_limit && !arp_applied {
            arp_applied = true;
            fperiod *= arp_mod;
        }

        fslide += fdslide;
        fperiod *= fslide;
        if fperiod > fmaxperiod {
            fperiod = fmaxperiod;
            if p.freq_limit > 0.0 {
                break 'generate_loop;
            }
        }

        let mut rfperiod = fperiod;
        if vib_amp > 0.0 {
            vib_phase += vib_speed;
            rfperiod = fperiod * (1.0 + vib_phase.sin() * vib_amp);
        }

        let mut iperiod_i = rfperiod.floor() as i64;
        if iperiod_i < 8 {
            iperiod_i = 8;
        }
        let iperiod = iperiod_i as u32;

        square_duty = (square_duty + square_slide).clamp(0.0, 0.5);

        env_time += 1;
        if env_time > env_length[env_stage] {
            env_time = 0;
            env_stage += 1;
            if env_stage == 3 {
                break 'generate_loop;
            }
        }
        let env_vol: f64 = match env_stage {
            0 => {
                if env_length[0] == 0 {
                    1.0
                } else {
                    env_time as f64 / env_length[0] as f64
                }
            }
            1 => {
                let s = if env_length[1] == 0 {
                    1.0
                } else {
                    env_time as f64 / env_length[1] as f64
                };
                1.0 + (1.0 - s) * 2.0 * p.env_punch as f64
            }
            _ => {
                if env_length[2] == 0 {
                    0.0
                } else {
                    1.0 - env_time as f64 / env_length[2] as f64
                }
            }
        };

        fphase += fdphase;
        iphase = (fphase.abs().floor() as usize).min(1023);

        if hpf_ramp_rate != 1.0 {
            hpf_freq_param = (hpf_freq_param * hpf_ramp_rate).clamp(0.0, 1.0);
        }
        if lpf_ramp_rate != 1.0 {
            lpf_freq_param = (lpf_freq_param * lpf_ramp_rate).clamp(0.0, 1.0);
        }

        phase += 1;
        if phase >= iperiod {
            phase %= iperiod;
            if p.wave_type == Waveform::Noise {
                for n in noise_buffer.iter_mut() {
                    *n = rng.gen_range(-1.0..1.0);
                }
            }
        }
        let fp = phase as f64 / iperiod as f64;

        let mut ssample: f64 = match p.wave_type {
            Waveform::Square => {
                if fp < square_duty {
                    0.5
                } else {
                    -0.5
                }
            }
            Waveform::Sawtooth => 1.0 - fp * 2.0,
            Waveform::Sine => (fp * std::f64::consts::TAU).sin(),
            Waveform::Triangle => {
                if fp < 0.5 {
                    -1.0 + 4.0 * fp
                } else {
                    3.0 - 4.0 * fp
                }
            }
            Waveform::Noise => noise_buffer[((fp * 32.0).floor() as usize).min(31)],
        };

        // Phaser: mix in a short delayed copy of the signal.
        phaser_buffer[ipp % 1024] = ssample;
        let delay_index = (ipp + 1024 - iphase) % 1024;
        ssample += phaser_buffer[delay_index] * 0.5;
        ipp = (ipp + 1) % 1024;

        // Low-pass (bypassed when fully open, lpf_freq == 1.0). Cutoff is
        // capped well below Nyquist (fs/6, the standard bound for a
        // Chamberlin state-variable filter) so it stays stable even at
        // high resonance; without this cap `f` approaches 2 near Nyquist
        // and the filter's feedback loop blows up to Inf/NaN.
        if lpf_freq_param < 0.9999 {
            let max_cutoff_hz = SAMPLE_RATE as f64 / 6.0;
            let cutoff_hz = 20.0 + lpf_freq_param.powi(2) * (max_cutoff_hz - 20.0);
            let f = (2.0 * (std::f64::consts::PI * cutoff_hz / SAMPLE_RATE as f64).sin())
                .clamp(0.0, 1.0);
            lp_low += f * lp_band;
            let lp_high = ssample - lp_low - lpf_q * lp_band;
            lp_band += f * lp_high;
            // Hard bound on the filter's internal state: coefficient
            // tuning alone wasn't reliably enough to rule out slow
            // exponential drift over thousands of samples at some corners
            // of the parameter space, so this is a numerical backstop
            // rather than the primary stability mechanism.
            lp_low = lp_low.clamp(-16.0, 16.0);
            lp_band = lp_band.clamp(-16.0, 16.0);
            ssample = lp_low;
        }

        // High-pass (bypassed when fully closed, hpf_freq == 0.0).
        if hpf_freq_param > 0.0001 {
            let cutoff_hz = 20.0 + hpf_freq_param.powi(2) * (SAMPLE_RATE as f64 / 2.0 - 20.0);
            let rc = 1.0 / (std::f64::consts::TAU * cutoff_hz);
            let dt = 1.0 / SAMPLE_RATE as f64;
            let alpha = rc / (rc + dt);
            let hp_out = alpha * (hp_prev_out + ssample - hp_prev_in);
            hp_prev_in = ssample;
            hp_prev_out = hp_out;
            ssample = hp_out;
        }

        ssample *= env_vol * master_vol;
        samples.push(ssample.clamp(-1.0, 1.0) as f32);
    }

    samples
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::params::PresetCategory;

    fn base_params() -> SynthParams {
        SynthParams {
            wave_type: Waveform::Square,
            env_attack: 0.05,
            env_sustain: 0.1,
            env_punch: 0.2,
            env_decay: 0.1,
            base_freq: 0.4,
            ..SynthParams::default()
        }
    }

    #[test]
    fn silence_when_volume_zero() {
        let mut p = base_params();
        p.sound_vol = 0.0;
        let samples = generate_samples(&p);
        assert!(!samples.is_empty());
        assert!(samples.iter().all(|&s| s == 0.0));
    }

    #[test]
    fn output_length_matches_envelope_formula() {
        let p = base_params();
        let expected_attack = (p.env_attack.powi(2) * 100000.0).floor() as usize;
        let expected_sustain = (p.env_sustain.powi(2) * 100000.0).floor() as usize;
        let expected_decay = (p.env_decay.powi(2) * 100000.0).floor() as usize;
        let expected_total = expected_attack + expected_sustain + expected_decay;

        let samples = generate_samples(&p);
        // Envelope-driven termination should land within a sample or two of
        // the formula (off-by-one from the per-stage boundary check).
        assert!(
            (samples.len() as i64 - expected_total as i64).abs() <= 2,
            "got {} samples, expected ~{}",
            samples.len(),
            expected_total
        );
    }

    #[test]
    fn no_nan_or_inf_across_random_params() {
        let mut rng = rand::thread_rng();
        for _ in 0..200 {
            let p = SynthParams {
                wave_type: match rng.gen_range(0..5) {
                    0 => Waveform::Square,
                    1 => Waveform::Sawtooth,
                    2 => Waveform::Sine,
                    3 => Waveform::Triangle,
                    _ => Waveform::Noise,
                },
                env_attack: rng.gen_range(0.0..1.0),
                env_sustain: rng.gen_range(0.0..1.0),
                env_punch: rng.gen_range(0.0..1.0),
                env_decay: rng.gen_range(0.0..1.0),
                base_freq: rng.gen_range(0.0..1.0),
                freq_limit: rng.gen_range(0.0..1.0),
                freq_ramp: rng.gen_range(-1.0..1.0),
                freq_dramp: rng.gen_range(-1.0..1.0),
                vib_strength: rng.gen_range(0.0..1.0),
                vib_speed: rng.gen_range(0.0..1.0),
                arp_mod: rng.gen_range(-1.0..1.0),
                arp_speed: rng.gen_range(0.0..1.0),
                duty: rng.gen_range(0.0..1.0),
                duty_ramp: rng.gen_range(-1.0..1.0),
                repeat_speed: rng.gen_range(0.0..1.0),
                pha_offset: rng.gen_range(-1.0..1.0),
                pha_ramp: rng.gen_range(-1.0..1.0),
                lpf_freq: rng.gen_range(0.0..1.0),
                lpf_ramp: rng.gen_range(-1.0..1.0),
                lpf_resonance: rng.gen_range(0.0..1.0),
                hpf_freq: rng.gen_range(0.0..1.0),
                hpf_ramp: rng.gen_range(-1.0..1.0),
                sound_vol: rng.gen_range(0.0..1.0),
                duration_scale: rng.gen_range(0.05..3.0),
            };
            let samples = generate_samples(&p);
            for &s in &samples {
                assert!(s.is_finite(), "non-finite sample for params {:?}", p);
                assert!((-1.0..=1.0).contains(&s), "sample out of range: {s}");
            }
        }
    }

    #[test]
    fn out_of_range_params_are_clamped_not_pathological() {
        let mut p = base_params();
        p.env_sustain = 1000.0;
        p.base_freq = -50.0;
        let samples = generate_samples(&p);
        assert!(samples.len() <= (SAMPLE_RATE as usize) * 3);
        assert!(samples.iter().all(|s| s.is_finite()));
    }

    #[test]
    fn square_duty_ratio_matches_parameter() {
        let mut p = SynthParams {
            wave_type: Waveform::Square,
            env_attack: 0.0,
            env_sustain: 1.0,
            env_decay: 0.0,
            env_punch: 0.0,
            base_freq: 0.5,
            duty: 0.2, // -> square_duty = 0.5 - 0.2*0.5 = 0.4 (40% high)
            sound_vol: 1.0,
            ..SynthParams::default()
        };
        p.lpf_freq = 1.0; // keep filters bypassed for a clean duty measurement
        p.hpf_freq = 0.0;
        let samples = generate_samples(&p);
        let positive = samples.iter().filter(|&&s| s > 0.0).count();
        let ratio = positive as f64 / samples.len() as f64;
        assert!(
            (ratio - 0.4).abs() < 0.05,
            "expected ~40% positive samples, got {:.2}%",
            ratio * 100.0
        );
    }

    #[test]
    fn preset_category_round_trips_through_serde() {
        let json = serde_json::to_string(&PresetCategory::Coin).unwrap();
        assert_eq!(json, "\"coin\"");
    }
}
