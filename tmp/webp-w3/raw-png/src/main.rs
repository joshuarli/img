use std::{env, fs::File, io::{self, BufReader, Write}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut decoder = png::Decoder::new(BufReader::new(File::open(env::args_os().nth(1).ok_or("expected PNG input")?)?));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info()?;
    let mut samples = vec![0; reader.output_buffer_size().ok_or("image dimensions overflow")?];
    let info = reader.next_frame(&mut samples)?;
    if info.bit_depth != png::BitDepth::Eight {
        return Err("expected eight-bit PNG samples".into());
    }
    let samples = &samples[..info.buffer_size()];
    let mut output = io::stdout().lock();
    output.write_all(&info.width.to_be_bytes())?;
    output.write_all(&info.height.to_be_bytes())?;
    let mut rgba = Vec::with_capacity(info.width as usize * info.height as usize * 4);
    match info.color_type {
        png::ColorType::Rgba => output.write_all(samples)?,
        png::ColorType::Rgb => {
            for pixel in samples.chunks_exact(3) {
                rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for pixel in samples.chunks_exact(2) {
                rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]);
            }
        }
        png::ColorType::Grayscale => {
            for &y in samples {
                rgba.extend_from_slice(&[y, y, y, 255]);
            }
        }
        png::ColorType::Indexed => return Err("palette expansion did not produce direct samples".into()),
    };
    output.write_all(&rgba)?;
    Ok(())
}
