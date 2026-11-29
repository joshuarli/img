mod codec;

use std::{env, fs::File, io::Read, path::Path};

use img::{
    optimizer::samples_equal,
    perceptual::{PerceptualReference, ScoreTarget},
    publication::{Destination, publish},
    still::{Format, MAX_INPUT_BYTES, StillImage},
};

use codec::{Setting, Threading};

const SETTINGS: [Setting; 9] = [
    Setting::Lossy(0),
    Setting::Lossy(25),
    Setting::Lossy(50),
    Setting::Lossy(75),
    Setting::Lossy(95),
    Setting::Lossy(100),
    Setting::Lossless(1),
    Setting::Lossless(6),
    Setting::Lossless(9),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let (Some(input), Some(score), Some(mode), Some(output), None) =
        (args.next(), args.next(), args.next(), args.next(), args.next())
    else {
        return Err("usage: webp-in-process-reference INPUT.webp SCORE single|default OUTPUT.webp".into());
    };
    let target = ScoreTarget::new(score.to_str().ok_or("score must be UTF-8")?.parse()?)?;
    let threads = match mode.to_str() {
        Some("single") => Threading::Single,
        Some("default") => Threading::Default,
        _ => return Err("expected single or default threading".into()),
    };
    codec::check_version()?;
    if matches!(threads, Threading::Single) {
        rayon::ThreadPoolBuilder::new().num_threads(1).build_global()?;
    }

    let mut source = Vec::new();
    File::open(input)?.take(MAX_INPUT_BYTES + 1).read_to_end(&mut source)?;
    if source.len() as u64 > MAX_INPUT_BYTES || Format::sniff(&source)? != Format::Webp {
        return Err("expected a bounded WebP source".into());
    }
    let image = StillImage::decode(&source)?;
    let metadata = webpkit::read_metadata(&source)?;
    let reference = PerceptualReference::new(&image)?;
    let mut winner: Option<Vec<u8>> = None;
    let mut encoded_any = false;
    for setting in SETTINGS {
        let encoded = match codec::encode(&source, setting, threads, &metadata) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("{setting:?}: {error}");
                continue;
            }
        };
        encoded_any = true;
        if encoded.len() >= source.len()
            || !webpkit::read_metadata(&encoded).is_ok_and(|candidate| candidate == metadata)
        {
            continue;
        }
        if matches!(setting, Setting::Lossless(_))
            && !StillImage::decode(&encoded).is_ok_and(|candidate| samples_equal(&image, &candidate))
        {
            continue;
        }
        if reference.score_encoded(&encoded).is_ok_and(|score| score >= target.value())
            && winner.as_ref().is_none_or(|incumbent| encoded.len() < incumbent.len())
        {
            winner = Some(encoded);
        }
    }
    if !encoded_any {
        return Err("no libwebp candidate encoded successfully".into());
    }
    publish(winner.as_deref().unwrap_or(&source), Destination::New(Path::new(&output)), None)?;
    Ok(())
}
