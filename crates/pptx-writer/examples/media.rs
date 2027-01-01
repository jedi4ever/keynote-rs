//! Movies and sounds: a sound (one second of silence, made here) with a poster, and a
//! movie file given on the command line.
//!
//! `cargo run -p pptx-writer --example media [OUT.pptx] [MOVIE.mp4]`

#[path = "support/tiny_png.rs"]
mod tiny_png;

use pptx_writer::{Emu, Error, Image, MediaFile, Movie, Presentation, Slide, Transform};

/// One second of 8 kHz, 8-bit mono silence as a WAV file.
fn silence() -> Vec<u8> {
    let samples = 8_000u32;
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + samples).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&[1, 0, 1, 0]); // PCM, mono
    wav.extend_from_slice(&8_000u32.to_le_bytes());
    wav.extend_from_slice(&8_000u32.to_le_bytes());
    wav.extend_from_slice(&[1, 0, 8, 0]); // block align 1, 8 bits
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&samples.to_le_bytes());
    wav.extend(std::iter::repeat_n(128u8, 8_000));
    wav
}

fn main() -> Result<(), Error> {
    let pt = Emu::from_points;
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "media.pptx".into());
    let poster = Image::new(tiny_png::quadrants(
        32,
        24,
        [[40, 40, 40], [80, 80, 80], [120, 120, 120], [160, 160, 160]],
    ))?;
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));

    let mut sound = Slide::new();
    let frame = Transform::new(pt(860.0), pt(440.0), pt(200.0), pt(200.0));
    sound.push(Movie::new(frame, MediaFile::new(silence(), "wav")?, poster.clone()).description("silence"));
    deck.push(sound);

    if let Some(path) = args.next() {
        let ext = path.rsplit('.').next().unwrap_or_default().to_owned();
        let mut movie = Slide::new();
        let frame = Transform::new(pt(400.0), pt(200.0), pt(960.0), pt(720.0));
        movie.push(Movie::new(
            frame,
            MediaFile::new(std::fs::read(&path)?, &ext)?,
            poster,
        ));
        deck.push(movie);
    }

    deck.write(std::fs::File::create(&out)?)?;
    println!("{out}: {} slides", deck.slides.len());
    Ok(())
}
