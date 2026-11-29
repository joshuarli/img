use std::{env, fs};
use webpkit::{Dimensions, Effort, Encoder, ImageRef, PixelLayout};

fn main() {
    let args: Vec<_> = env::args().collect();
    if args[1] == "--structure" {
        for path in &args[2..] {
            let bytes = fs::read(path).unwrap();
            let pos = bytes.windows(4).position(|w| w == b"VP8L").unwrap();
            let len = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
            println!("{path}");
            webpkit::texture_stream_info(&bytes[pos + 8..pos + 8 + len]).unwrap();
        }
        return;
    }
    let pam = fs::read(&args[1]).unwrap();
    let marker = b"ENDHDR\n";
    let end = pam.windows(marker.len()).position(|window| window == marker).unwrap();
    let header = std::str::from_utf8(&pam[..end]).unwrap();
    assert!(header.starts_with("P7\n"));
    assert!(header.lines().any(|line| line == "DEPTH 4"));
    assert!(header.lines().any(|line| line == "MAXVAL 255"));
    let dimension = |key| -> u32 {
        header.lines().find_map(|line| line.strip_prefix(key)).unwrap().parse().unwrap()
    };
    let dimensions = Dimensions::new(dimension("WIDTH "), dimension("HEIGHT ")).unwrap();
    let input = ImageRef::new(dimensions, PixelLayout::Rgba8, &pam[end + marker.len()..]).unwrap();
    let output = Encoder::lossless()
        .effort(Effort::level(args[2].parse().unwrap()))
        .encode_ref(input).unwrap();
    fs::write(&args[3], output).unwrap();
}
