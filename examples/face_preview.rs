//! Render one loop to raw RGBA video at 25 fps. See README for the FFmpeg command.
use ekza_bevy_sdk::face::{FaceAnimation, MAX_BYTES};
use std::io::{self, IsTerminal, Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    io::stdin()
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let animation = FaceAnimation::from_json(&bytes)?;
    let mut output = io::stdout().lock();
    if output.is_terminal() {
        return Err("Pipe stdout to a video encoder or a file".into());
    }
    let mut cached = None;
    let mut pixels = Vec::new();
    for ms in (0..animation.duration_ms()).step_by(40) {
        let i = animation.frame_index(ms);
        if cached != Some(i) {
            pixels = animation.rgba(i).expect("validated frame");
            cached = Some(i);
        }
        output.write_all(&pixels)?;
    }
    Ok(())
}
