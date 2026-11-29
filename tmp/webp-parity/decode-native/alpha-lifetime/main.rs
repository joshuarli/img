use std::{env, fs, io::{BufWriter, Cursor, Write}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs: Vec<_> = env::args_os().skip(1).collect();
    let encoded = fs::read(&inputs[0])?;
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(&encoded))?;
    assert!(decoder.has_alpha() && !decoder.is_animated() && decoder.is_lossy());
    let (width, height) = decoder.dimensions();
    let mut decoded = vec![0; decoder.output_buffer_size().unwrap()];
    decoder.read_image(&mut decoded)?;
    let mut destination = BufWriter::new(fs::File::create(&inputs[1])?);
    write!(destination, "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n")?;
    destination.write_all(&decoded)?;
    destination.flush()?;
    Ok(())
}
