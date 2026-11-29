use img::still::StillImage;
use std::{env, fs, hint::black_box, time::{Duration, Instant}};
use webpkit::{Dimensions, Effort, Encoder, ImageRef, Metadata, PixelLayout};

fn main() {
    let args: Vec<_> = env::args().collect();
    let source = StillImage::decode(&fs::read(&args[2]).unwrap()).unwrap();
    assert_eq!(source.bit_depth(), 8);
    let (width, height) = source.dimensions();
    let samples = source.samples();
    let stride = samples.len() / (width as usize * height as usize);
    let rgba: Vec<_> = match stride {
        1 => samples.iter().flat_map(|&y| [y, y, y, 255]).collect(),
        2 => samples.chunks_exact(2).flat_map(|ya| [ya[0], ya[0], ya[0], ya[1]]).collect(),
        3 => samples.chunks_exact(3).flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 255]).collect(),
        4 => samples,
        _ => panic!("unexpected input sample layout"),
    };
    let dimensions = Dimensions::new(width, height).unwrap();
    let input = ImageRef::new(dimensions, PixelLayout::Rgba8, &rgba).unwrap();
    let encode = || match args[1].as_str() {
        level @ ("l1" | "l6" | "l9") => Encoder::lossless()
            .effort(Effort::level(level[1..].parse().unwrap()))
            .metadata(Metadata::none())
            .encode_ref(input),
        "q90" => Encoder::lossy().effort(Effort::AUTO).quality(90).metadata(Metadata::none()).encode_ref(input),
        mode => panic!("unexpected profile mode {mode}"),
    }.unwrap();
    let first = encode();
    if let Some(path) = args.get(4) {
        fs::write(path, &first).unwrap();
    }
    let seconds: u64 = args[3].parse().unwrap();
    let start = Instant::now();
    let mut iterations = 0;
    while start.elapsed() < Duration::from_secs(seconds) {
        black_box(encode());
        iterations += 1;
    }
    println!("{}x{} {} bytes={} profiled_iterations={iterations}", width, height, args[1], first.len());
}
