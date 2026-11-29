use std::{env, fs};
use webpkit::{Dimensions, Effort, Encoder, ImageRef, PixelLayout};

fn main() {
    let args: Vec<_> = env::args().collect();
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
    webpkit::work_count::reset();
    let output = Encoder::lossless()
        .effort(Effort::level(args[2].parse().unwrap()))
        .encode_ref(input).unwrap();
    let work = webpkit::work_count::snapshot();
    for (name, value) in webpkit::work_count::field_names().iter().zip(work) {
        if value != 0 { println!("{name} {value}"); }
    }
    fs::write(&args[3], output).unwrap();
}
