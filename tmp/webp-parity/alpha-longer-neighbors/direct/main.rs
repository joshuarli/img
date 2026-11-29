use std::{env, fs};
use webpkit::{Dimensions, Effort, Encoder, ImageRef, LossyTuning, PixelLayout};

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
    let dims = Dimensions::new(dimension("WIDTH "), dimension("HEIGHT ")).unwrap();
    let input = ImageRef::new(dims, PixelLayout::Rgba8, &pam[end + marker.len()..]).unwrap();
    if args[4] == "vp8-only" {
        let config = webpkit::lossy::LossyConfig::new().with_effort(Effort::level(9)).with_quality(args[2].parse().unwrap());
        let (_, payload) = webpkit::lossy::encode_vp8(input, &config).unwrap();
        fs::write(&args[3], payload).unwrap();
        return;
    }
    let defaults = LossyTuning::new();
    let tuning = match args[4].as_str() {
        "default" | "best" => defaults,
        "best-none" => defaults.with_alpha_filter(webpkit::AlphaFilterMode::None),
        "best-fast" => defaults.with_alpha_filter(webpkit::AlphaFilterMode::Fast),
        "sharp" => defaults.with_sharp_yuv(true),
        "smooth" => defaults.with_smooth_segments(true),
        "unfiltered" => defaults.with_filter_strength(0),
        "frequency" => defaults.with_freq_sharpen(true),
        "refined" => defaults.with_pass(2),
        "sharp-unfiltered" => defaults.with_sharp_yuv(true).with_filter_strength(0),
        "best-rate" => defaults.with_sns_strength(0).with_segments(3)
            .with_filter_strength(env::var("WEBP_TRIAL_FILTER").ok().map(|value| value.parse().unwrap()).unwrap_or(100))
            .with_filter_sharpness(env::var("WEBP_TRIAL_SHARPNESS").ok().map(|value| value.parse().unwrap()).unwrap_or(0))
            .with_alpha_filter(webpkit::AlphaFilterMode::Fast),
        _ => panic!("unknown tuning"),
    };
    let effort = if args[4].starts_with("best") { Effort::level(9) } else { Effort::AUTO };
    let output = Encoder::lossy().effort(effort).quality(args[2].parse().unwrap())
        .tuning(tuning).encode_ref(input).unwrap();
    fs::write(&args[3], output).unwrap();
}
