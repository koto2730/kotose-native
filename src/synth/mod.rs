pub mod generator;
pub mod mutate;
pub mod params;
pub mod presets;

pub use generator::{generate_samples, SAMPLE_RATE};
#[allow(unused_imports)]
pub use params::{PresetCategory, SynthParams, Waveform};
