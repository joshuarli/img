use std::{env, fs, hint::black_box, io::Cursor};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let input = fs::read(&args[0]).unwrap();
    let mut first = image_webp::WebPDecoder::new(Cursor::new(&input)).unwrap();
    assert!(first.has_alpha() && first.is_lossy() && !first.is_animated());
    let mut buffer = vec![0; first.output_buffer_size().unwrap()];
    for _ in 0..320 {
        let mut decoder = image_webp::WebPDecoder::new(Cursor::new(black_box(&input))).unwrap();
        decoder.read_image(&mut buffer).unwrap();
        black_box(&buffer);
    }
}
