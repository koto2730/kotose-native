use crate::synth::SAMPLE_RATE;
use crate::wav;

/// Opens a native save dialog and, if the user picks a path, writes the
/// given samples there as a WAV file.
pub fn export_wav(samples: &[f32]) -> Result<bool, String> {
    let path = rfd::FileDialog::new()
        .set_title("SEを保存")
        .set_file_name("kotose-sound.wav")
        .add_filter("WAV", &["wav"])
        .save_file();

    let Some(path) = path else {
        return Ok(false);
    };

    wav::write_wav_file(&path.to_string_lossy(), samples, SAMPLE_RATE)?;
    Ok(true)
}
