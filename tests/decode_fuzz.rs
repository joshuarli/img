//! Bounded, repeatable fuzzing of `StillImage::decode`, `still::describe` and the color code behind them.
//!
//! Every case is a pure function of a format, a seed and a case number, so a failure is reproduced from those
//! three on the same target; encoders may round differently on another. The images that cases start from are the
//! checked-in fixtures and some encoded here with the crate itself. Use no crate in this file
//! that brings its own libwebp: the linker would also give that copy to the code under test. See `docs/DEVELOPMENT.md` for the
//! variables that make a run longer, move it to another seed or replay one case.
//!
//! Cases run in a child process, because a native codec that crashes, hangs or runs out of memory takes its
//! process along. The parent names the case that did it and starts the next child after it.
mod common;
#[path = "support/avif_raw.rs"] mod avif_raw;

use img::still::{describe, Effort, EncodingMode, ErrorKind, Format, Quality, SampleLayout, StillImage};
use std::{ops::Range, path::Path, process::{Command, Stdio}, time::{Duration, Instant}};

/// Cases per format in an ordinary test run.
const CASES: u64 = 10_000;
/// A case still running after this long is a hang. The slowest honest case takes a fraction of a second.
const CASE_DEADLINE: Duration = Duration::from_secs(20);
/// Address space a child may use: ample for the largest image the seeds can be turned into (16 Mi pixels), and
/// far below what a 32-bit length taken from a file unchecked would ask for.
const CHILD_ADDRESS_SPACE: u64 = 3 << 30;
/// Findings after which a run stops.
const MAX_FINDINGS: usize = 10;

/// SplitMix64.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// A number below `n`, which must not be zero.
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn one_in(&mut self, n: usize) -> bool { self.below(n) == 0 }
    fn pick<'a, T>(&mut self, values: &'a [T]) -> &'a T { &values[self.below(values.len())] }
    fn range(&mut self, len: usize, longest: usize) -> Range<usize> {
        let start = self.below(len + 1);
        start..start + self.below((len - start).min(longest) + 1)
    }
}

const EXIF: &[u8] = b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
const XMP: &[u8] = b"<x:xmpmeta xmlns:x=\"adobe:ns:meta/\" />";
const ICC: &[u8] = include_bytes!("files/icc/tinysrgb.icc");

fn quality(value: f32) -> EncodingMode { EncodingMode::Quality(Quality::new(value).unwrap()) }

fn jpeg_segment(marker: u8, parts: &[&[u8]]) -> Vec<u8> {
    let payload = parts.concat();
    [&[0xff, marker], ((payload.len() + 2) as u16).to_be_bytes().as_slice(), &payload].concat()
}

/// Puts `insert` right after the start-of-image marker.
fn jpeg_with(base: &[u8], insert: &[Vec<u8>]) -> Vec<u8> { [&base[..2], &insert.concat(), &base[2..]].concat() }

fn png_chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
    let mut chunk = (data.len() as u32).to_be_bytes().to_vec();
    chunk.extend_from_slice(kind);
    chunk.extend_from_slice(data);
    chunk.extend_from_slice(&crc32fast::hash(&chunk[4..]).to_be_bytes());
    chunk
}

/// A PNG of any legal color type, depth and interlacing, with samples from a counter.
fn png(width: u32, height: u32, depth: u8, color: u8, interlace: bool, ancillary: &[Vec<u8>]) -> Vec<u8> {
    let channels = [1, 0, 3, 1, 2, 0, 4][color as usize];
    let passes: &[[u32; 4]] = if interlace {
        &[[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]]
    } else { &[[0, 0, 1, 1]] };
    let mut raw = Vec::new();
    for &[x, y, step_x, step_y] in passes {
        let columns = width.saturating_sub(x).div_ceil(step_x);
        if columns == 0 { continue; }
        for row in 0..height.saturating_sub(y).div_ceil(step_y) {
            raw.push((row % 5) as u8);
            let bytes = (columns * channels * u32::from(depth)).div_ceil(8);
            raw.extend((0..bytes).map(|at| if color == 3 { 0 } else { (at * 29 + row * 7) as u8 }));
        }
    }
    let header = [&width.to_be_bytes()[..], &height.to_be_bytes(), &[depth, color, 0, 0, interlace as u8]].concat();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    out.extend(png_chunk(b"IHDR", &header));
    if color == 3 { out.extend(png_chunk(b"PLTE", &[9, 80, 160, 200, 30, 60])); }
    out.extend(ancillary.concat());
    out.extend(png_chunk(b"IDAT", &fdeflate::compress_to_vec(&raw)));
    out.extend(png_chunk(b"IEND", b""));
    out
}

fn image(layout: SampleLayout, width: u32, height: u32) -> StillImage {
    let channels = match layout { SampleLayout::Gray8 => 1, SampleLayout::Rgb8 => 3, _ => 4 };
    let samples = common::pixels(width, height).chunks_exact(3)
        .flat_map(|p| [p[0], p[1], p[2], p[0] ^ p[1]].into_iter().take(channels)).collect();
    StillImage::from_samples(width, height, layout, samples).unwrap()
}

/// The valid images that cases start from. Small, so that a case costs microseconds.
fn seeds(format: Format) -> Vec<Vec<u8>> {
    let (rgb, rgba) = (image(SampleLayout::Rgb8, 24, 18), image(SampleLayout::Rgba8, 20, 14));
    let tagged = |icc: bool| {
        let base = rgb.encode(Format::Jpeg, quality(80.0), Effort::Fast).unwrap();
        let mut segments = vec![jpeg_segment(0xe1, &[b"Exif\0\0", EXIF])];
        if icc { segments.extend([jpeg_segment(0xe1, &[b"http://ns.adobe.com/xap/1.0/\0", XMP]), jpeg_segment(0xe2, &[b"ICC_PROFILE\0\x01\x01", ICC])]); }
        jpeg_with(&base, &segments)
    };
    match format {
        Format::Jpeg => vec![
            include_bytes!("files/jpeg/baseline-420.jpg").to_vec(),
            include_bytes!("files/jpeg/progressive-422.jpg").to_vec(),
            rgb.encode(format, quality(90.0), Effort::Fast).unwrap(),
            rgb.encode(format, quality(60.0), Effort::Best).unwrap(),
            image(SampleLayout::Gray8, 17, 9).encode(format, quality(80.0), Effort::Balanced).unwrap(),
            tagged(true),
        ],
        Format::Png => {
            let mut out: Vec<_> = [(1, 0), (2, 0), (4, 0), (8, 0), (16, 0), (8, 2), (16, 2), (1, 3), (2, 3), (4, 3), (8, 3), (8, 4), (16, 4), (8, 6), (16, 6)]
                .into_iter().flat_map(|(depth, color)| [false, true].map(|interlace| png(13, 11, depth, color, interlace, &[]))).collect();
            let compressed = |head: &[u8], data: &[u8]| [head, &fdeflate::compress_to_vec(data)].concat();
            out.push(png(9, 7, 8, 2, false, &[png_chunk(b"cICP", &[1, 13, 0, 1]), png_chunk(b"iCCP", &compressed(b"icc\0\0", ICC)), png_chunk(b"eXIf", EXIF),
                png_chunk(b"iTXt", &[b"XML:com.adobe.xmp\0\0\0\0\0", XMP].concat())]));
            out.push(png(9, 7, 8, 2, false, &[png_chunk(b"gAMA", &45455u32.to_be_bytes()), png_chunk(b"sRGB", &[0]), png_chunk(b"tRNS", &[0, 0, 0, 29, 0, 58]),
                png_chunk(b"iTXt", &compressed(b"XML:com.adobe.xmp\0\x01\0\0\0", XMP)), png_chunk(b"zTXt", &compressed(b"Comment\0\0", b"text")), png_chunk(b"tEXt", b"Title\0text")]));
            out.push(png(9, 7, 4, 3, false, &[png_chunk(b"tRNS", &[0])]));
            out
        },
        Format::Webp => {
            let tagged = StillImage::decode(&tagged(true)).unwrap();
            vec![
                rgb.encode(format, EncodingMode::Lossless, Effort::Fast).unwrap(),
                rgba.encode(format, EncodingMode::Lossless, Effort::Best).unwrap(),
                image(SampleLayout::Gray8, 33, 5).encode(format, EncodingMode::Lossless, Effort::Balanced).unwrap(),
                rgb.encode(format, quality(75.0), Effort::Fast).unwrap(),
                rgba.encode(format, quality(75.0), Effort::Fast).unwrap(),
                tagged.encode(format, EncodingMode::Lossless, Effort::Fast).unwrap(),
                tagged.encode(format, quality(50.0), Effort::Fast).unwrap(),
            ]
        },
        Format::Avif => {
            let plain = rgb.encode(format, quality(80.0), Effort::Fast).unwrap();
            let config = avif_raw::av1c_fields(&plain);
            let own_size = avif_raw::with_own_frame_size(&avif_raw::primary_data(&plain), 5, (32, 32), rgb.dimensions());
            vec![
                include_bytes!("files/generated/film-grain.avif").to_vec(),
                include_bytes!("files/generated/ten-bit.avif").to_vec(),
                include_bytes!("files/generated/animation.avif").to_vec(),
                include_bytes!("files/generated/yuv420-full-bt601.avif").to_vec(),
                include_bytes!("files/generated/yuv422-limited-bt709.avif").to_vec(),
                include_bytes!("files/generated/rgb444-identity.avif").to_vec(),
                plain,
                zenavif_serialize::Aviffy::new().set_chroma_subsampling((config.chroma_subsampling_x, config.chroma_subsampling_y)).set_seq_profile(config.profile)
                    .to_vec(&own_size, None, 24, 18, 8),
                image(SampleLayout::Rgb8, 70, 66).encode(format, quality(30.0), Effort::Balanced).unwrap(),
                StillImage::decode(&tagged(false)).unwrap().encode(format, quality(80.0), Effort::Fast).unwrap(),
            ]
        },
    }
}

fn be32(bytes: &[u8], at: usize) -> Option<usize> { bytes.get(at..at + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()) as usize) }

/// The parts of a container that can be moved as one: PNG and RIFF chunks, JPEG segments (a scan header with its
/// entropy data) and ISOBMFF boxes at every level. Stops at the first part that does not fit.
fn parts(format: Format, bytes: &[u8]) -> Vec<Range<usize>> {
    fn boxes(bytes: &[u8], mut at: usize, end: usize, out: &mut Vec<Range<usize>>) {
        while let Some(size) = be32(bytes, at).filter(|&size| size >= 8 && at + size <= end) {
            out.push(at..at + size);
            let children = match &bytes[at + 4..at + 8] { b"meta" => 12, b"iprp" | b"ipco" => 8, b"iinf" => 14, _ => size };
            if children < size { boxes(bytes, at + children, at + size, out); }
            at += size;
        }
    }
    let mut out = Vec::new();
    match format {
        Format::Avif => boxes(bytes, 0, bytes.len(), &mut out),
        Format::Png => {
            let mut at = 8;
            while let Some(end) = be32(bytes, at).map(|size| at + size + 12).filter(|&end| end <= bytes.len()) { out.push(at..end); at = end; }
        },
        Format::Webp => {
            let mut at = 12;
            while let Some(size) = bytes.get(at + 4..at + 8).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize) {
                let end = at + 8 + size + size % 2;
                if end > bytes.len() { break; }
                out.push(at..end);
                at = end;
            }
        },
        Format::Jpeg => {
            let mut at = 2;
            while bytes.get(at) == Some(&0xff) && at + 4 <= bytes.len() {
                let mut end = at + 2 + u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]) as usize;
                if bytes[at + 1] == 0xda {
                    while end + 1 < bytes.len() && (bytes[end] != 0xff || matches!(bytes[end + 1], 0 | 0xd0..=0xd7)) { end += 1; }
                }
                if end > bytes.len() { break; }
                out.push(at..end);
                at = end;
            }
        },
    }
    out
}

/// Replaces a range. In an AVIF file it also corrects the sizes of the boxes around the range and the item
/// offsets behind it, so that the change is judged on its content and not as a broken size.
fn splice(format: Format, bytes: &mut Vec<u8>, range: Range<usize>, with: &[u8]) {
    if format == Format::Avif {
        let grow = |value: usize| (value + with.len()).wrapping_sub(range.len()) as u32;
        for part in parts(format, bytes) {
            if part.start + 8 <= range.start && part.end >= range.end {
                let size = grow(part.len());
                bytes[part.start..part.start + 4].copy_from_slice(&size.to_be_bytes());
            }
            // The items of a version 0 table with four-byte fields and one extent each, as the seeds have it.
            if &bytes[part.start + 4..part.start + 8] == b"iloc" && bytes[part.start + 8] == 0 {
                for at in (part.start + 16..part.end.saturating_sub(13)).step_by(14) {
                    if let Some(offset) = be32(bytes, at + 6).filter(|&offset| offset >= range.end) {
                        let offset = grow(offset);
                        bytes[at + 6..at + 10].copy_from_slice(&offset.to_be_bytes());
                    }
                }
            }
        }
    }
    bytes.splice(range, with.iter().copied());
}

/// Rewrites a PNG's checksums or a WebP's outer size, which would otherwise hide every other change.
fn repair(format: Format, bytes: &mut [u8]) {
    match format {
        Format::Png => for part in parts(format, bytes) {
            let crc = crc32fast::hash(&bytes[part.start + 4..part.end - 4]);
            bytes[part.end - 4..part.end].copy_from_slice(&crc.to_be_bytes());
        },
        Format::Webp if bytes.len() >= 12 => {
            let size = (bytes.len() - 8) as u32;
            bytes[4..8].copy_from_slice(&size.to_le_bytes());
        },
        _ => {},
    }
}

/// Overwrites one field with a value that tends to matter to a parser.
fn set_field(rng: &mut Rng, bytes: &mut [u8], within: Range<usize>) {
    if within.is_empty() { return; }
    let at = within.start + rng.below(within.len());
    let width = (*rng.pick(&[1usize, 1, 2, 4, 8])).min(bytes.len() - at);
    let field = &mut bytes[at..at + width];
    let old = field.iter().fold(0u64, |value, &byte| value << 8 | u64::from(byte));
    let top = 1u64 << (width * 8 - 1);
    let value = match rng.below(9) {
        0 => 0,
        1 => u64::MAX,
        2 => top,
        3 => top - 1,
        4 => old.wrapping_add(1),
        5 => old.wrapping_sub(1),
        6 => 1 << rng.below(width * 8),
        7 => old ^ 1 << rng.below(width * 8),
        _ => rng.next(),
    };
    let value = if rng.one_in(3) { value.swap_bytes() >> (64 - width * 8) } else { value };
    for (index, byte) in field.iter_mut().enumerate() { *byte = (value >> ((width - 1 - index) * 8)) as u8; }
}

fn mutate_once(rng: &mut Rng, format: Format, bytes: &mut Vec<u8>, seeds: &[Vec<u8>]) {
    let parts = parts(format, bytes);
    match rng.below(12) {
        0..=2 => { let len = bytes.len(); set_field(rng, bytes, 0..len) },
        // A small part is as likely as the pixel data, which most positions fall into.
        3..=5 if !parts.is_empty() => { let part = rng.pick(&parts).clone(); set_field(rng, bytes, part) },
        6 => { let range = rng.range(bytes.len(), 16); splice(format, bytes, range, &[]) },
        7 => {
            let range = rng.range(bytes.len(), 16);
            let copy = bytes[range.clone()].repeat(1 + rng.below(3));
            splice(format, bytes, range, &copy)
        },
        8 if !parts.is_empty() => { let part = rng.pick(&parts).clone(); splice(format, bytes, part, &[]) },
        9 if !parts.is_empty() => {
            let at = rng.pick(&parts).start;
            let copy = bytes[rng.pick(&parts).clone()].to_vec();
            splice(format, bytes, at..at, &copy)
        },
        10 if !parts.is_empty() => {
            let other = rng.pick(seeds);
            let theirs = rng.pick(&self::parts(format, other)).clone();
            let mut at = rng.pick(&parts).clone();
            if rng.one_in(2) { at.end = at.start; }
            splice(format, bytes, at, &other[theirs])
        },
        11 if format == Format::Png => {
            // Change what the compressed rows say, not the compressed stream.
            let Some(part) = parts.iter().find(|part| &bytes[part.start + 4..part.start + 8] == b"IDAT") else { return };
            let Ok(mut raw) = fdeflate::decompress_to_vec_bounded(&bytes[part.start + 8..part.end - 4], 1 << 20) else { return };
            if rng.one_in(3) { raw.truncate(rng.below(raw.len() + 1)); }
            let len = raw.len();
            set_field(rng, &mut raw, 0..len);
            let chunk = png_chunk(b"IDAT", &fdeflate::compress_to_vec(&raw));
            splice(format, bytes, part.clone(), &chunk)
        },
        _ => bytes.truncate(rng.below(bytes.len() + 1)),
    }
}

fn case_input(format: Format, seeds: &[Vec<u8>], seed: u64, case: u64) -> Vec<u8> {
    let mut rng = Rng(seed ^ case.wrapping_mul(0xd6e8_feb8_6659_fd93) ^ (format as u64) << 56);
    let mut bytes = rng.pick(seeds).clone();
    for _ in 0..1 + rng.below(4) { mutate_once(&mut rng, format, &mut bytes, seeds); }
    if !rng.one_in(8) { repair(format, &mut bytes); }
    bytes
}

/// Fills and releases blocks of the sizes a decoder is about to ask for, so that a plane it leaves unwritten
/// holds different bytes each time.
fn dirty_heap(byte: u8, len: usize) {
    let blocks: Vec<Vec<u8>> = [len / 2, len, len, len * 2].into_iter().map(|size| vec![byte; size + 64]).collect();
    std::hint::black_box(blocks);
}

/// The samples as RGBA, so that an encoder may drop a channel that says nothing.
fn rgba(image: &StillImage) -> Vec<[u16; 4]> {
    let samples: Vec<u16> = if image.bit_depth() == 8 { image.samples().into_iter().map(|value| u16::from(value) * 257).collect() }
        else { image.samples().as_chunks::<2>().0.iter().map(|&pair| u16::from_ne_bytes(pair)).collect() };
    let channels = if image.is_grayscale() { 1 } else { 3 } + usize::from(image.has_alpha());
    samples.chunks_exact(channels).map(|p| match *p { [v] => [v, v, v, u16::MAX], [v, a] => [v, v, v, a], [r, g, b] => [r, g, b, u16::MAX], _ => [p[0], p[1], p[2], p[3]] }).collect()
}

/// What must hold for any bytes at all. Returns the first rule they break.
fn check(bytes: &[u8]) -> Result<(), String> {
    let header = describe(bytes);
    let image = match StillImage::decode(bytes) { Ok(image) => image, Err(_) => return Ok(()) };
    let header = header.map_err(|error| format!("decoded an image that describe refuses: {error}"))?;
    let (width, height) = image.dimensions();
    let samples = image.samples();
    let seen = (image.format(), width, height, image.has_alpha(), if image.bit_depth() > 8 { 16 } else { 8 });
    let said = (header.format, header.width, header.height, header.alpha, if header.bit_depth.is_some_and(|depth| depth > 8) { 16 } else { 8 });
    if seen != said { return Err(format!("decoded {seen:?}, described {said:?} (format, width, height, alpha, depth)")); }
    if header.grayscale.is_some_and(|gray| gray != image.is_grayscale()) { return Err(format!("decoded grayscale {}, described {:?}", image.is_grayscale(), header.grayscale)); }
    if header.animation || header.grid || header.hdr_metadata { return Err(format!("decoded what describe calls an animation, a grid or HDR: {header:?}")); }
    dirty_heap(0x55, samples.len());
    let again = StillImage::decode(bytes).map_err(|error| format!("decoded once, then refused: {error}"))?;
    dirty_heap(0xaa, samples.len());
    let third = StillImage::decode(bytes).map_err(|error| format!("decoded twice, then refused: {error}"))?;
    if samples != again.samples() || samples != third.samples() { return Err("two decodes of the same bytes differ".into()); }
    // Color profiles are only read here, after decoding. Most damaged ones are refused, and that is fine.
    if samples.len() <= 1 << 16 {
        if image.prepare().is_ok_and(|prepared| prepared.linear_rgb().iter().flatten().any(|value| !value.is_finite())) { return Err("prepared colors are not finite".into()); }
        let _ = image.resize_to_fit(std::num::NonZeroU32::new(7).unwrap());
    }
    // Metadata the image carries is visible from outside only in what it encodes to.
    if samples.len() <= 1 << 16 && let Ok(png) = image.encode(Format::Png, EncodingMode::Lossless, Effort::Fast) {
        let written = describe(&png).map_err(|error| format!("lossless PNG output is refused: {error}"))?;
        let (was, is) = ((header.icc, header.exif, header.xmp, header.orientation), (written.icc, written.exif, written.xmp, written.orientation));
        if was != is { return Err(format!("described {was:?}, the decoded image holds {is:?} (ICC, EXIF, XMP, orientation)")); }
        let decoded = StillImage::decode(&png).map_err(|error| format!("lossless PNG output does not decode: {error}"))?;
        if rgba(&decoded) != rgba(&image) { return Err("lossless PNG output has other samples".into()); }
    }
    Ok(())
}

/// The process's peak resident size since the last call, where the kernel reports and resets it.
#[cfg(target_os = "linux")]
fn take_peak_memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let peak = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?.trim().strip_suffix(" kB")?.parse::<u64>().ok()?;
    std::fs::write("/proc/self/clear_refs", "5").ok()?;
    Some(peak << 10)
}
#[cfg(not(target_os = "linux"))]
fn take_peak_memory() -> Option<u64> { None }

/// Checks one input against the memory its described size allows: the crate's own 256 bytes per pixel, with room
/// for the metadata ceiling, the input and the process itself.
fn check_bounded(bytes: &[u8]) -> Result<(), String> {
    take_peak_memory();
    check(bytes)?;
    let pixels = describe(bytes).map_or(0, |header| u64::from(header.width) * u64::from(header.height)).min(img::still::MAX_PIXELS);
    let allowed = (128 << 20) + pixels * 256 + bytes.len() as u64 * 8;
    match take_peak_memory() {
        Some(peak) if peak > allowed => Err(format!("used {} MiB, {} MiB allowed for {pixels} pixels", peak >> 20, allowed >> 20)),
        _ => Ok(()),
    }
}

fn variable(name: &str) -> Option<u64> {
    std::env::var(name).ok().map(|value| value.parse().unwrap_or_else(|_| panic!("{name} must be a number, not {value:?}")))
}

/// The child: runs its cases, writing each number down before it starts.
fn work(format: Format, seed: u64, progress: &Path, cases: Range<u64>) {
    use std::os::unix::fs::FileExt;
    let limit = libc::rlimit { rlim_cur: CHILD_ADDRESS_SPACE as libc::rlim_t, rlim_max: CHILD_ADDRESS_SPACE as libc::rlim_t };
    // SAFETY: the pointer is to a live value and the call changes only this process.
    unsafe { libc::setrlimit(libc::RLIMIT_AS, &limit) };
    let progress = std::fs::File::create(progress).unwrap();
    let seeds = seeds(format);
    for case in cases {
        progress.write_all_at(&case.to_le_bytes(), 0).unwrap();
        if let Err(broken) = check_bounded(&case_input(format, &seeds, seed, case)) { panic!("{broken}"); }
    }
}

fn fuzz(name: &str, format: Format) {
    let seed = variable("IMG_FUZZ_SEED").unwrap_or(1);
    if let Some(progress) = std::env::var_os("IMG_FUZZ_CHILD") {
        return work(format, seed, Path::new(&progress), variable("IMG_FUZZ_FROM").unwrap()..variable("IMG_FUZZ_CASES").unwrap());
    }
    if let Some(case) = variable("IMG_FUZZ_CASE") {
        if let Err(broken) = check_bounded(&case_input(format, &seeds(format), seed, case)) { panic!("{broken}"); }
        return;
    }
    let cases = variable("IMG_FUZZ_CASES").unwrap_or(CASES);
    let scratch = common::Scratch::new(name);
    let (progress, output) = (scratch.0.join("case"), scratch.0.join("output"));
    let mut findings = Vec::new();
    let mut from = 0;
    while from < cases && findings.len() < MAX_FINDINGS {
        let _ = std::fs::remove_file(&progress);
        let log = std::fs::File::create(&output).unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap()).args(["--exact", name, "--nocapture", "--test-threads=1"])
            .env("IMG_FUZZ_CHILD", &progress).env("IMG_FUZZ_SEED", seed.to_string()).env("IMG_FUZZ_FROM", from.to_string()).env("IMG_FUZZ_CASES", cases.to_string())
            .stdout(log.try_clone().unwrap()).stderr(log).stdin(Stdio::null()).spawn().unwrap();
        let current = || std::fs::read(&progress).ok().and_then(|bytes| bytes.try_into().ok()).map_or(from, u64::from_le_bytes);
        let (mut case, mut since, mut hung) = (from, Instant::now(), false);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() { break status; }
            if current() != case { (case, since) = (current(), Instant::now()); }
            if since.elapsed() > CASE_DEADLINE { hung = true; child.kill().unwrap(); }
            std::thread::sleep(Duration::from_millis(5));
        };
        if status.success() { break; }
        let case = current();
        let input = case_input(format, &seeds(format), seed, case);
        let kept = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(".work/fuzz/{name}-{seed}-{case}"));
        std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
        std::fs::write(&kept, &input).unwrap();
        let output = String::from_utf8_lossy(&std::fs::read(&output).unwrap()).into_owned();
        let said = output.lines().skip_while(|line| !line.contains("panicked at") && !line.contains("memory allocation")).take(2).collect::<Vec<_>>().join(" ");
        let what = if hung { "still running at the deadline".into() } else { format!("{status}: {said}") };
        findings.push(format!("IMG_FUZZ_SEED={seed} IMG_FUZZ_CASE={case} ({} bytes, {}): {what}", input.len(), kept.display()));
        from = case + 1;
    }
    assert!(findings.is_empty(), "{} finding(s) in {cases} cases:\n{}", findings.len(), findings.join("\n"));
}

#[test]
fn jpeg_cases_keep_the_decode_contract() { fuzz("jpeg_cases_keep_the_decode_contract", Format::Jpeg); }
#[test]
fn png_cases_keep_the_decode_contract() { fuzz("png_cases_keep_the_decode_contract", Format::Png); }
#[test]
fn webp_cases_keep_the_decode_contract() { fuzz("webp_cases_keep_the_decode_contract", Format::Webp); }
#[test]
fn avif_cases_keep_the_decode_contract() { fuzz("avif_cases_keep_the_decode_contract", Format::Avif); }

#[test]
fn no_prefix_of_a_valid_image_decodes() {
    for format in [Format::Jpeg, Format::Png, Format::Webp, Format::Avif] {
        for (index, seed) in seeds(format).into_iter().enumerate() {
            let whole = StillImage::decode(&seed);
            assert!(whole.is_ok() || whole.err().is_some_and(|error| error.kind() == ErrorKind::Unsupported), "{format:?} seed {index}");
            // The zero byte that pads a WebP's last chunk to an even length holds nothing.
            let padding = parts(format, &seed).last().filter(|part| format == Format::Webp && seed[part.start + 4] % 2 == 1).map_or(0, |_| 1);
            for end in 0..seed.len() - padding {
                assert!(StillImage::decode(&seed[..end]).is_err(), "{format:?} seed {index} cut to {end} of {} bytes decodes", seed.len());
            }
        }
    }
}

/// The container stays whole here and only its pixel data ends early, which is for the codecs to notice.
#[test]
fn shortened_pixel_data_never_decodes_to_other_pixels() {
    for format in [Format::Jpeg, Format::Png, Format::Webp] {
        for (index, seed) in seeds(format).into_iter().enumerate() {
            let whole = StillImage::decode(&seed).unwrap().samples();
            let kinds: &[&[u8]] = match format { Format::Jpeg => &[b"\xff\xda"], Format::Png => &[b"IDAT"], _ => &[b"VP8 ", b"VP8L"] };
            let kind_at = if format == Format::Png { 4 } else { 0 };
            let part = parts(format, &seed).into_iter().rfind(|part| kinds.iter().any(|kind| seed[part.start + kind_at..].starts_with(kind))).unwrap();
            // A scan's own header is twelve bytes at most here, and both chunk headers are eight.
            let data = part.start + if format == Format::Jpeg { 14 } else { 8 }..part.end - if format == Format::Png { 4 } else { 0 };
            let mut refused = 0;
            for end in data.clone() {
                let kept = &seed[data.start..end];
                let short = match format {
                    Format::Jpeg => seed[part.start..end].to_vec(),
                    Format::Png => png_chunk(b"IDAT", kept),
                    _ => [&seed[part.start..part.start + 4], &(kept.len() as u32).to_le_bytes(), kept, &vec![0; kept.len() % 2]].concat(),
                };
                let mut bytes = [&seed[..part.start], &short, &seed[part.end..]].concat();
                repair(format, &mut bytes);
                match StillImage::decode(&bytes) {
                    Ok(image) => assert!(image.samples() == whole, "{format:?} seed {index} with {} of {} bytes of pixel data", kept.len(), data.len()),
                    Err(_) => refused += 1,
                }
            }
            assert!(refused * 10 >= data.len() * 8, "{format:?} seed {index} refuses only {refused} of {} lengths", data.len());
        }
    }
}
