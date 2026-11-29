use img::still::{Format, StillImage};
use std::{env, fs};
use std::io::{BufWriter, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let (Some(input), Some(output), None) = (args.next(), args.next(), args.next()) else {
        return Err("expected INPUT.webp OUTPUT.pam".into());
    };
    let bytes = fs::read(input)?;
    if Format::sniff(&bytes)? != Format::Webp {
        return Err("expected a WebP input".into());
    }
    let image = StillImage::decode(&bytes)?;
    let (width, height) = image.dimensions();
    let samples = image.sample_bytes();
    let mut output = BufWriter::new(fs::File::create(output)?);
    write!(
        output,
        "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
    )?;
    if image.has_alpha() {
        output.write_all(samples.as_ref())?;
    } else {
        let width = usize::try_from(width)?;
        let mut row = vec![255; width * 4];
        for rgb in samples.chunks_exact(width * 3) {
            for (input, pixel) in rgb.chunks_exact(3).zip(row.chunks_exact_mut(4)) {
                pixel[..3].copy_from_slice(input);
            }
            output.write_all(&row)?;
        }
    }
    output.flush()?;
    Ok(())
}
