use rodio::buffer::SamplesBuffer;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::num::NonZeroU16;
use std::num::NonZeroU32;

/// Owns the default output device handle and a single `Player`. Playing a
/// new sound always cuts off whatever is currently playing, so rapid preset/
/// slider changes never stack up overlapping playback (the bug hit in the
/// Tauri prototype).
pub struct AudioPlayer {
    _sink_handle: MixerDeviceSink,
    player: Player,
}

impl AudioPlayer {
    pub fn new() -> Result<Self, String> {
        let sink_handle = DeviceSinkBuilder::open_default_sink().map_err(|e| e.to_string())?;
        let player = Player::connect_new(sink_handle.mixer());
        Ok(Self {
            _sink_handle: sink_handle,
            player,
        })
    }

    pub fn play_samples(&self, samples: &[f32], sample_rate: u32) {
        let channels = NonZeroU16::new(1).expect("channel count is nonzero");
        let rate = NonZeroU32::new(sample_rate).expect("sample rate is nonzero");
        let buffer = SamplesBuffer::new(channels, rate, samples.to_vec());
        self.player.stop();
        self.player.append(buffer);
    }
}
