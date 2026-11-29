use std::{env, fs, io::{BufWriter, Write}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let input = fs::read(&args[0])?;
    let info = webpkit::probe(&input)?;
    assert!(!info.is_animated);
    let options = webpkit::DecodeOptions::new().max_pixels(16_777_216);
    let decoded = webpkit::decode_with(&input, &options)?;
    let (width, height) = (decoded.width(), decoded.height());
    let mut output = BufWriter::new(fs::File::create(&args[1])?);
    write!(output, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")?;
    output.write_all(decoded.as_bytes())?;
    output.flush()?;
    Ok(())
}
