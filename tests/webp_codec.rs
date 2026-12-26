mod common;

use img::optimizer::{self, Fidelity, Operation, Request};
use img::still::{Effort, EncodingMode, Format, Quality, SampleLayout, StillImage};

unsafe extern "C" {
    fn WebPGetDecoderVersion() -> i32;
    fn WebPGetMuxVersion() -> i32;
}

/// Another crate that brings its own libwebp would give that copy to img too, unnoticed.
#[test]
fn these_tests_run_on_the_vendored_libwebp() {
    // SAFETY: the version queries have no arguments or mutable state.
    let (decoder, mux) = unsafe { (WebPGetDecoderVersion(), WebPGetMuxVersion()) };
    assert_eq!([img_libwebp_sys::encoder_version(), decoder, mux], [0x01_06_00; 3]);
}

/// Webpkit shares no code with libwebp, which encodes here, or with image-webp, which decodes here.
fn independent_decode(bytes: &[u8]) -> ((u32, u32), Vec<u8>) {
    let (size, samples) = webpkit::decode_rgba(bytes).unwrap();
    ((size.width(), size.height()), samples)
}

fn transparent() -> Vec<u8> {
    (0..32 * 24).flat_map(|i| [(i * 13) as u8, (i * 7) as u8, (i * 3) as u8, (i % 256) as u8]).collect()
}

#[test]
fn exact_webp_preserves_hidden_rgb_and_alpha_with_independent_decode() {
    let samples = transparent();
    let image = StillImage::from_samples(32, 24, SampleLayout::Rgba8, samples.clone()).unwrap();
    let bytes = image.encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
    let output = StillImage::decode(&bytes).unwrap();
    assert_eq!(output.dimensions(), (32, 24));
    assert_eq!(output.samples(), samples);
    let packed = output.sample_bytes();
    assert!(matches!(packed, std::borrow::Cow::Borrowed(_)));
    assert_eq!(packed.as_ref(), samples);
    assert_eq!(independent_decode(&bytes), ((32, 24), samples));
}

#[test]
fn lossy_webp_preserves_actual_alpha_and_refuses_precision_reduction() {
    let samples = transparent();
    let image = StillImage::from_samples(32, 24, SampleLayout::Rgba8, samples.clone()).unwrap();
    let bytes = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap();
    let decoded = StillImage::decode(&bytes).unwrap();
    let (size, independent) = independent_decode(&bytes);
    assert_eq!((decoded.dimensions(), size), ((32, 24), (32, 24)));
    assert_eq!(decoded.samples(), independent);
    for output in [decoded.samples(), independent] {
        assert_eq!(output.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>(), samples.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>());
    }
    for width in [8, 16_384] {
        let deep = StillImage::from_samples(width, 1, SampleLayout::Gray16, vec![0; width as usize * 2]).unwrap();
        let error = deep.encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap_err();
        assert_eq!(error.kind(), img::still::ErrorKind::Unsupported);
    }
    for end in [12, 20, bytes.len() / 2] { assert!(StillImage::decode(&bytes[..end]).is_err()); }
}

#[test]
fn lossy_webp_uses_declared_alpha_after_the_vp8_chunk() {
    let samples = transparent();
    let image = StillImage::from_samples(32, 24, SampleLayout::Rgba8, samples.clone()).unwrap();
    let mut bytes = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap();
    assert_eq!(&bytes[12..16], b"VP8X");
    assert_ne!(bytes[20] & 0x10, 0);
    assert_eq!(&bytes[30..34], b"ALPH");
    let alpha_size = u32::from_le_bytes(bytes[34..38].try_into().unwrap()) as usize;
    let alpha_end = 38 + alpha_size + (alpha_size & 1);
    assert_eq!(&bytes[alpha_end..alpha_end + 4], b"VP8 ");
    bytes[30..].rotate_left(alpha_end - 30);

    let decoded = StillImage::decode(&bytes).unwrap();
    assert_eq!(decoded.samples().chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>(), samples.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>());
    for end in bytes.len() - 6..bytes.len() - 1 { assert!(StillImage::decode(&bytes[..end]).is_err(), "cut to {end} of {}", bytes.len()); }

    bytes.truncate(bytes.len() - (alpha_end - 30));
    let size = (bytes.len() - 8) as u32;
    bytes[4..8].copy_from_slice(&size.to_le_bytes());
    assert!(StillImage::decode(&bytes).is_err());
}

#[test]
fn vp8_first_partition_cannot_extend_past_its_chunk() {
    let image = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap();
    let mut bytes = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap();
    assert_eq!(&bytes[12..16], b"VP8 ");
    let tag = u32::from_le_bytes([bytes[20], bytes[21], bytes[22], 0]);
    let declared_size = 10 + (tag >> 5) - 1;
    assert!(bytes.len() > 20 + declared_size as usize);
    bytes[16..20].copy_from_slice(&declared_size.to_le_bytes());
    let riff_size = 12 + declared_size + (declared_size & 1);
    bytes[4..8].copy_from_slice(&riff_size.to_le_bytes());

    let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(&bytes)).unwrap();
    assert!(decoder.read_image(&mut vec![0; decoder.output_buffer_size().unwrap()]).is_err());
    let error = StillImage::decode(&bytes).err().expect("VP8 decode must not read past the chunk");
    assert_eq!(error.kind(), img::still::ErrorKind::Invalid);

    use img::optimizer::{Fidelity, Operation, Request, process};
    let request = Request {
        operation: Operation::Convert(Format::Webp),
        fidelity: Fidelity::Quality(Quality::new(75.0).unwrap()),
        effort: Effort::Fast,
        ..Request::default()
    };
    let error = process(&bytes, request).err().expect("direct quality conversion must reject a truncated VP8 chunk");
    assert_eq!(error.kind(), img::still::ErrorKind::Invalid);
}

#[test]
#[cfg(target_arch = "x86_64")]
fn malformed_vp8_reports_the_native_decode_error() {
    let image = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap();
    let mut bytes = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap();
    assert_eq!(&bytes[12..16], b"VP8 ");
    bytes.truncate(30);
    bytes[4..8].copy_from_slice(&22u32.to_le_bytes());
    bytes[16..20].copy_from_slice(&10u32.to_le_bytes());
    assert!(image_webp::WebPDecoder::new(std::io::Cursor::new(&bytes)).is_ok());
    let error = StillImage::decode(&bytes).err().unwrap();
    assert_eq!(error.kind(), img::still::ErrorKind::Invalid);
    assert!(error.to_string().starts_with("libwebp VP8 decode failed (status "), "{error}");
}

#[test]
fn compact_vp8l_decodes_at_the_side_limit() {
    let bytes = compact_vp8l(16_384);
    let decoded = StillImage::decode(&bytes).expect("compact 16,384px VP8L must decode");
    assert_eq!(decoded.dimensions(), (16_384, 1));
    assert_eq!(decoded.sample_bytes().as_ref(), vec![0; 16_384 * 3]);
    let error = optimizer::process(&bytes, webp_quality_request()).err().expect("the lossless side limit must not be accepted for lossy conversion");
    assert!(error.to_string().contains("lossy WebP supports at most 16383 pixels per side"), "{error}");
}

#[test]
fn compact_vp8l_supports_direct_quality_conversion() {
    let bytes = compact_vp8l(1);
    assert_eq!(StillImage::decode(&bytes).unwrap().sample_bytes().as_ref(), &[0; 3]);
    let native = img_libwebp_sys::encode_webp_lossy(&bytes, img_libwebp_sys::LossySettings {
        quality: 75.0,
        method: 4,
        exact: false,
        threaded: true,
    }, img_libwebp_sys::Metadata::default(), None::<&fn(i32) -> bool>)
        .expect("direct import must accept a framed nine-byte VP8L payload");
    let outcome = optimizer::process(&bytes, webp_quality_request()).unwrap();
    assert_eq!(outcome.bytes, native);
}

fn compact_vp8l(width: u32) -> Vec<u8> {
    // Five single-symbol Huffman trees encode opaque black without per-pixel bits.
    let mut bytes = b"RIFF\x16\0\0\0WEBPVP8L\x09\0\0\0\x2f".to_vec();
    bytes.extend_from_slice(&(width - 1).to_le_bytes());
    bytes.extend_from_slice(&[0x88, 0x88, 0xfe, 0x07, 0]);
    bytes
}

fn webp_quality_request() -> Request {
    Request {
        operation: Operation::Convert(Format::Webp),
        fidelity: Fidelity::Quality(Quality::new(75.0).unwrap()),
        effort: Effort::Fast,
        ..Request::default()
    }
}

#[test]
fn vp8l_round_trips_at_the_still_image_side_limit() {
    for (width, height) in [(16_384, 1), (1, 16_384)] {
        let rgb = common::pixels(width, height);
        let (layout, samples) = if height == 1 { (SampleLayout::Rgb8, rgb) } else {
            (SampleLayout::Rgba8, rgb.as_chunks::<3>().0.iter().enumerate().flat_map(|(i, &[r, g, b])| [r, g, b, i as u8]).collect())
        };
        let image = StillImage::from_samples(width, height, layout, samples.clone()).unwrap();
        let bytes = image.encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
        let description = img::still::describe(&bytes).unwrap();
        assert_eq!((description.width, description.height), (width, height));
        let decoded = StillImage::decode(&bytes).unwrap();
        assert_eq!(decoded.dimensions(), (width, height));
        assert_eq!(decoded.sample_bytes().as_ref(), samples);
        use img::optimizer::{Fidelity, Operation, Request, process};
        let outcome = process(&bytes, Request {
            operation: Operation::Convert(Format::Webp),
            fidelity: Fidelity::Lossless,
            effort: Effort::Fast,
            ..Request::default()
        }).unwrap();
        assert_eq!(StillImage::decode(&outcome.bytes).unwrap().sample_bytes().as_ref(), samples);
        let error = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap_err();
        assert_eq!(error.kind(), img::still::ErrorKind::Limit);
        assert!(error.to_string().contains("lossy WebP supports at most 16383 pixels per side"));
    }
}

#[test]
fn lossy_webp_reaches_its_own_side_limit() {
    for (width, height) in [(16_383, 1), (1, 16_383)] {
        let image = StillImage::from_rgb8(width, height, common::pixels(width, height)).unwrap();
        let bytes = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap();
        assert_eq!(StillImage::decode(&bytes).unwrap().dimensions(), (width, height));
    }
}

#[test]
fn animated_webp_is_rejected_before_frame_extraction() {
    let mut bytes = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x02\0\0\0\x01\0\0\x01\0\0ANIM\x06\0\0\0\0\0\0\0\0\0".to_vec();
    let still = StillImage::from_rgb8(2, 2, vec![127; 12]).unwrap().encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
    assert_eq!(&still[12..16], b"VP8L");
    let mut frame = vec![0; 16]; frame[6] = 1; frame[9] = 1; frame[12] = 1;
    frame.extend_from_slice(&still[12..]);
    bytes.extend_from_slice(b"ANMF"); bytes.extend_from_slice(&(frame.len() as u32).to_le_bytes()); bytes.extend_from_slice(&frame);
    let len = (bytes.len() - 8) as u32; bytes[4..8].copy_from_slice(&len.to_le_bytes());
    // Converting WebP to lossy WebP hands libwebp the source without decoding it here first.
    for error in [StillImage::decode(&bytes).err().unwrap(), optimizer::process(&bytes, webp_quality_request()).err().unwrap()] {
        assert!(error.to_string().contains("animation"), "{error}");
    }
}

#[test]
fn rgb_and_explicit_gray_conversion_are_exact() {
    for layout in [SampleLayout::Rgb8, SampleLayout::Gray8] {
        let samples = if layout == SampleLayout::Rgb8 { common::pixels(16, 16) } else { (0..=255u8).collect() };
        let image = StillImage::from_samples(16, 16, layout, samples.clone()).unwrap();
        let bytes = image.encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
        let output = StillImage::decode(&bytes).unwrap();
        let expected = if layout == SampleLayout::Gray8 { samples.into_iter().flat_map(|v| [v, v, v]).collect() } else { samples };
        assert_eq!(output.samples(), expected);
    }
}

#[test]
fn gray_alpha_webp_expands_luminance_and_preserves_every_alpha_value() {
    let samples: Vec<u8> = (0..=255u8).flat_map(|alpha| [alpha.wrapping_mul(7), alpha]).collect();
    let expected: Vec<u8> = samples.chunks_exact(2).flat_map(|px| [px[0], px[0], px[0], px[1]]).collect();
    let image = StillImage::from_samples(16, 16, SampleLayout::GrayAlpha8, samples.clone()).unwrap();
    for mode in [EncodingMode::Lossless, EncodingMode::Quality(Quality::new(85.0).unwrap())] {
        let bytes = image.encode(Format::Webp, mode, Effort::Fast).unwrap();
        let (size, decoded) = independent_decode(&bytes);
        assert_eq!(size, (16, 16));
        assert_eq!(decoded.chunks_exact(4).map(|px| px[3]).collect::<Vec<_>>(), (0..=255u8).collect::<Vec<_>>());
        if matches!(mode, EncodingMode::Lossless) { assert_eq!(decoded, expected); }
    }
}

#[test]
fn lossless_webp_round_trips_icc_exif_orientation_and_xmp() {
    use img::still::describe;
    let mut info = png::Info::with_size(16, 16);
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = png::BitDepth::Eight;
    info.icc_profile = Some(std::borrow::Cow::Owned(moxcms::ColorProfile::new_srgb().encode().unwrap()));
    let mut png_bytes = Vec::new();
    png::Encoder::with_info(&mut png_bytes, info).unwrap()
        .write_header().unwrap()
        .write_image_data(&common::pixels(16, 16)).unwrap();
    let chunk = |kind: &[u8; 4], data: &[u8]| {
        let mut c = (data.len() as u32).to_be_bytes().to_vec();
        c.extend_from_slice(kind); c.extend_from_slice(data);
        let crc = crc32fast::hash(&c[4..]); c.extend_from_slice(&crc.to_be_bytes()); c
    };
    let tiff = [
        b'I', b'I', 42, 0, 8, 0, 0, 0,
        1, 0, 0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0,
        0, 0, 0, 0,
    ];
    let mut xmp_text = b"XML:com.adobe.xmp\0".to_vec();
    xmp_text.extend_from_slice(&[0, 0, 0, 0]);
    xmp_text.extend_from_slice(b"<x:xmpmeta>fixture</x:xmpmeta>");
    png_bytes.splice(33..33, [
        chunk(b"eXIf", &tiff),
        chunk(b"iTXt", &xmp_text),
    ].concat());
    let source = StillImage::decode(&png_bytes).unwrap();
    let webp = source.encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
    let decoded = StillImage::decode(&webp).unwrap();
    assert_eq!(decoded.samples(), source.samples());
    let description = describe(&webp).unwrap();
    assert!(description.icc && description.exif && description.xmp, "{description:?}");
    assert_eq!(description.orientation, 6);
}

/// WebP stores gray as RGB, where readers ignore a gray profile.
#[test]
fn a_gray_profile_is_refused_instead_of_being_attached_to_rgb_samples() {
    let gray = |profile: moxcms::ColorProfile| {
        let mut info = png::Info::with_size(16, 16);
        info.color_type = png::ColorType::Grayscale;
        info.bit_depth = png::BitDepth::Eight;
        info.icc_profile = Some(std::borrow::Cow::Owned(profile.encode().unwrap()));
        let mut bytes = Vec::new();
        png::Encoder::with_info(&mut bytes, info).unwrap().write_header().unwrap().write_image_data(&(0..=255).collect::<Vec<u8>>()).unwrap();
        bytes
    };
    let (dark, color) = (gray(moxcms::ColorProfile::new_gray_with_gamma(1.0)), gray(moxcms::ColorProfile::new_srgb()));
    for fidelity in [Fidelity::Lossless, webp_quality_request().fidelity] {
        let request = Request { fidelity, ..webp_quality_request() };
        let error = optimizer::process(&dark, request).err().expect("the picture would lose its tones");
        assert!(error.to_string().contains("gray ICC profile"), "{error}");
        optimizer::process(&color, request).unwrap();
    }
}

#[test]
fn decoded_untagged_png_samples_can_be_encoded_without_color_conversion() {
    let samples=transparent();
    let image=StillImage::from_samples(32,24,SampleLayout::Rgba8,samples.clone()).unwrap();
    let png=image.encode(Format::Png,EncodingMode::Lossless,Effort::Fast).unwrap();
    let decoded=StillImage::decode(&png).unwrap();
    let webp=decoded.encode(Format::Webp,EncodingMode::Lossless,Effort::Fast).unwrap();
    assert_eq!(independent_decode(&webp).1,samples);
}

#[test]
fn cancellation_interrupts_a_running_encode() {
    use img::{cancellation::Cancellation, still::{Error, ErrorKind}};
    let image = StillImage::from_rgb8(2048, 2048, common::pixels(2048, 2048)).unwrap();
    let mode = EncodingMode::Quality(Quality::new(75.0).unwrap());
    let source = image.encode(Format::Webp, mode, Effort::Fast).unwrap();
    let request = Request { effort: Effort::Best, ..webp_quality_request() };
    let runs: [&(dyn Fn(&Cancellation) -> Result<Vec<u8>, Error> + Sync); 2] = [
        &|stop| image.encode_cancellable(Format::Webp, mode, Effort::Best, stop),
        &|stop| optimizer::process_cancellable(&source, request, stop).map(|outcome| outcome.bytes),
    ];
    for run in runs {
        let stop = Cancellation::default();
        let result = std::thread::scope(|scope| {
            scope.spawn(|| { std::thread::sleep(std::time::Duration::from_millis(20)); stop.cancel(); });
            run(&stop)
        });
        assert_eq!(result.expect_err("an encode cancelled 20 ms in must not return a file").kind(), ErrorKind::Invalid);
    }
    // The encoder for the longest side does not ask again once it runs.
    let edge = StillImage::from_rgb8(16_384, 1, common::pixels(16_384, 1)).unwrap();
    let stop = Cancellation::default();
    stop.cancel();
    assert_eq!(edge.encode_cancellable(Format::Webp, EncodingMode::Lossless, Effort::Fast, &stop).unwrap_err().to_string(), "operation cancelled");
}

#[test]
fn a_webp_cut_inside_its_last_chunk_is_refused_even_when_the_pixels_do_not_need_the_rest() {
    let image = StillImage::from_samples(32, 24, SampleLayout::Rgba8, transparent()).unwrap();
    let bytes = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap();
    // The chunk may end in a padding byte, which holds nothing.
    for end in bytes.len() - 6..bytes.len() - 1 { assert!(StillImage::decode(&bytes[..end]).is_err(), "cut to {end} of {}", bytes.len()); }
}

#[test]
fn a_metadata_chunk_larger_than_the_file_is_refused_before_it_is_allocated() {
    let mut bytes = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x20\0\0\0\x07\0\0\x07\0\0".to_vec();
    let still = StillImage::from_rgb8(8, 8, common::pixels(8, 8)).unwrap().encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
    bytes.extend_from_slice(&still[12..]);
    bytes.extend_from_slice(b"ICCP\xf0\xff\xff\xffmore");
    let size = (bytes.len() - 8) as u32;
    bytes[4..8].copy_from_slice(&size.to_le_bytes());
    for error in [StillImage::decode(&bytes).err().unwrap(), img::still::describe(&bytes).err().unwrap()] {
        assert!(error.to_string().contains("exceeds the file"), "{error}");
    }
}

#[test]
fn alpha_that_the_header_does_not_declare_is_not_dropped() {
    let image = StillImage::from_samples(32, 24, SampleLayout::Rgba8, transparent()).unwrap();
    let lossy = image.encode(Format::Webp, EncodingMode::Quality(Quality::new(75.0).unwrap()), Effort::Fast).unwrap();
    assert_eq!(&lossy[12..16], b"VP8X");
    let mut undeclared = lossy.clone();
    undeclared[20] &= !0x10;
    let still = image.encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
    assert_eq!(&still[12..16], b"VP8L");
    let lossless = [&lossy[..30], &still[12..]].concat();
    let mut undeclared_lossless = lossless.clone();
    undeclared_lossless[20] &= !0x10;
    for declared in [lossy, lossless] { assert!(StillImage::decode(&declared).unwrap().has_alpha()); }
    for bytes in [undeclared, undeclared_lossless] {
        assert!(img::still::describe(&bytes).unwrap().alpha);
        let error = StillImage::decode(&bytes).err().unwrap();
        assert_eq!(error.kind(), img::still::ErrorKind::Unsupported);
        assert!(error.to_string().contains("alpha"), "{error}");
    }
}

#[test]
fn metadata_may_fill_its_limit_and_no_more() {
    const LIMIT: usize = 8 << 20;
    let still = StillImage::from_rgb8(8, 8, common::pixels(8, 8)).unwrap().encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
    let with_metadata = |icc: usize, xmp: usize| {
        let chunk = |kind: &[u8; 4], length: usize| [&kind[..], &(length as u32).to_le_bytes(), &vec![7; length + length % 2]].concat();
        let header = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x24\0\0\0\x07\0\0\x07\0\0";
        let mut bytes = [&header[..], &chunk(b"ICCP", icc), &still[12..], &chunk(b"XMP ", xmp)].concat();
        let size = (bytes.len() - 8) as u32;
        bytes[4..8].copy_from_slice(&size.to_le_bytes());
        bytes
    };
    assert!(StillImage::decode(&with_metadata(LIMIT / 2, LIMIT / 2)).is_ok());
    let error = StillImage::decode(&with_metadata(LIMIT / 2, LIMIT / 2 + 1)).err().unwrap();
    assert_eq!((error.kind(), error.to_string().as_str()), (img::still::ErrorKind::Limit, "decoded metadata exceeds 8 MiB"));
}

// Made with ffmpeg 6.1.1: libwebp encoded 35x27 RGBA samples with -pix_fmt yuva420p -quality 60, and ffmpeg's own VP8 and
// VP8L decoders, which are not libwebp, wrote the planes with -f rawvideo.
#[test]
fn a_lossy_file_decodes_to_the_planes_that_another_decoder_reads() {
    let (width, height) = (35usize, 27usize);
    let (chroma_width, chroma_height) = (width.div_ceil(2), height.div_ceil(2));
    let bytes = include_bytes!("files/generated/lossy-alpha.webp");
    let (luma, rest) = include_bytes!("files/generated/lossy-alpha.yuva").split_at(width * height);
    let (chroma, alpha) = rest.split_at(2 * chroma_width * chroma_height);
    let (blue, red) = chroma.split_at(chroma_width * chroma_height);
    // Each pixel takes nine parts of its own chroma sample, three of either neighbor on its side and one of the diagonal.
    let near = |at: usize, end: usize| (at / 2, if at % 2 == 1 { (at / 2 + 1).min(end - 1) } else { (at / 2).saturating_sub(1) });
    let upsample = |plane: &[u8], x: usize, y: usize| {
        let ((x, across), (y, down)) = (near(x, chroma_width), near(y, chroma_height));
        let at = |x: usize, y: usize| f32::from(plane[y * chroma_width + x]);
        ((9.0 * at(x, y) + 3.0 * at(across, y) + 3.0 * at(x, down) + at(across, down)) / 16.0 - 128.0) * 255.0 / 224.0
    };
    let expected: Vec<[f32; 3]> = (0..width * height).map(|at| {
        let (u, v) = (upsample(blue, at % width, at / width), upsample(red, at % width, at / width));
        let y = (f32::from(luma[at]) - 16.0) * 255.0 / 219.0;
        [y + 1.402 * v, y - (0.114 * 1.772 * u + 0.299 * 1.402 * v) / 0.587, y + 1.772 * u].map(|value| value.clamp(0.0, 255.0))
    }).collect();
    let assert_color = |samples: &[u8], channels: usize| {
        assert_eq!(samples.len(), expected.len() * channels);
        for (at, (pixel, expected)) in samples.chunks_exact(channels).zip(&expected).enumerate() {
            assert!(pixel.iter().zip(expected).all(|(&value, expected)| (f32::from(value) - expected).abs() <= 2.0), "{at}: {pixel:?} {expected:?}");
        }
    };

    let image = StillImage::decode(bytes).unwrap();
    assert_eq!(image.dimensions(), (width as u32, height as u32));
    assert_color(&image.samples(), 4);
    assert_eq!(image.samples().chunks_exact(4).map(|pixel| pixel[3]).collect::<Vec<_>>(), alpha);

    // Without alpha another decoder reads the same frame on x86-64.
    let frame = bytes.windows(4).position(|name| name == b"VP8 ").unwrap();
    let opaque = [&b"RIFF"[..], &((bytes.len() - frame + 4) as u32).to_le_bytes(), b"WEBP", &bytes[frame..]].concat();
    let image = StillImage::decode(&opaque).unwrap();
    assert_eq!((image.dimensions(), image.has_alpha()), ((width as u32, height as u32), false));
    assert_color(&image.samples(), 3);
}
