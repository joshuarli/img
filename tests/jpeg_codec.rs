mod common;

use img::still::{Effort, EncodingMode, ErrorKind, Format, Quality, SampleLayout, StillImage};
use zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
use zune_image::{codecs::jpeg::JpegDecoder, image::Image};

fn mode(quality: f32) -> EncodingMode { EncodingMode::Quality(Quality::new(quality).unwrap()) }

#[test]
fn sequential_fast_and_progressive_rgb_and_gray_have_independent_decode_proof() {
    for (layout, effort) in [SampleLayout::Rgb8, SampleLayout::Gray8].into_iter().flat_map(|layout| [Effort::Fast, Effort::Balanced, Effort::Best].map(|effort| (layout, effort))) {
        let samples = if layout == SampleLayout::Rgb8 { common::pixels(48, 32) } else { vec![137; 48 * 32] };
        let image = StillImage::from_samples(48, 32, layout, samples).unwrap();
        let bytes = image.encode(Format::Jpeg, mode(90.0), effort).unwrap();
        let progressive = bytes.windows(2).any(|pair| pair == [0xff, 0xc2]);
        assert_eq!(progressive, effort != Effort::Fast, "{effort:?}");
        assert_eq!(bytes.windows(2).any(|pair| pair == [0xff, 0xc0]), effort == Effort::Fast, "{effort:?}");
        if layout == SampleLayout::Gray8 {
            let mut probe = zune_jpeg::JpegDecoder::new(ZCursor::new(&bytes));
            probe.decode_headers().unwrap();
            assert_eq!(probe.info().unwrap().components, 1);
        }
        let decoded = StillImage::decode(&bytes).unwrap();
        assert_eq!(decoded.dimensions(), (48, 32));
        let options = DecoderOptions::default().jpeg_set_out_colorspace(if layout == SampleLayout::Gray8 { ColorSpace::Luma } else { ColorSpace::RGB });
        let independent = Image::from_decoder(JpegDecoder::new_with_options(ZCursor::new(&bytes), options)).unwrap();
        assert_eq!(independent.dimensions(), (48, 32));
        if layout == SampleLayout::Gray8 {
            assert!(decoded.is_grayscale());
            assert_eq!(independent.colorspace(), ColorSpace::Luma);
            assert!(independent.flatten_frames::<u8>()[0].iter().all(|&value| value.abs_diff(137) <= 1));
            assert!(decoded.samples().iter().all(|&value| value.abs_diff(137) <= 1));
        }
    }
}

#[test]
fn invalid_quality_alpha_precision_and_corruption_are_named_errors() {
    for value in [f32::NAN, f32::INFINITY, -0.1, 100.1] { assert!(Quality::new(value).is_err()); }
    assert!(Quality::new(0.0).is_ok()); assert!(Quality::new(100.0).is_ok());
    let rgba = StillImage::from_samples(8, 8, SampleLayout::Rgba8, [90, 40, 20, 0].repeat(64)).unwrap();
    assert_eq!(rgba.encode(Format::Jpeg, mode(80.0), Effort::Fast).unwrap_err().kind(), ErrorKind::Unsupported);
    let opaque = StillImage::from_samples(8, 8, SampleLayout::Rgba8, [90, 40, 20, 255].repeat(64)).unwrap();
    assert!(opaque.encode(Format::Jpeg, mode(80.0), Effort::Fast).is_ok());
    let deep = StillImage::from_samples(8, 8, SampleLayout::Gray16, vec![0; 128]).unwrap();
    assert_eq!(deep.encode(Format::Jpeg, mode(80.0), Effort::Fast).unwrap_err().kind(), ErrorKind::Unsupported);
    assert!(opaque.encode(Format::Jpeg, EncodingMode::Lossless, Effort::Fast).is_err());
    let bytes = opaque.encode(Format::Jpeg, mode(80.0), Effort::Fast).unwrap();
    for end in [2, 16, bytes.len() / 2] { assert!(StillImage::decode(&bytes[..end]).is_err()); }
}

#[test]
fn exif_orientation_is_preserved_without_changing_stored_dimensions() {
    let image = StillImage::from_rgb8(24, 16, common::pixels(24, 16)).unwrap();
    let bytes = image.encode(Format::Jpeg, mode(90.0), Effort::Fast).unwrap();
    let exif = b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    let mut tagged = bytes[..2].to_vec();
    tagged.extend_from_slice(&[0xff, 0xe1]);
    tagged.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
    tagged.extend_from_slice(exif); tagged.extend_from_slice(&bytes[2..]);
    let icc = include_bytes!("files/icc/tinysrgb.icc");
    let mut segment = b"ICC_PROFILE\0\x01\x01".to_vec(); segment.extend_from_slice(icc);
    let mut profiled = tagged[..2].to_vec(); profiled.extend_from_slice(&[0xff, 0xe2]);
    profiled.extend_from_slice(&((segment.len() + 2) as u16).to_be_bytes());
    profiled.extend_from_slice(&segment); profiled.extend_from_slice(&tagged[2..]);
    tagged = profiled;
    let decoded = StillImage::decode(&tagged).unwrap();
    assert_eq!(decoded.dimensions(), (24, 16));
    let output = decoded.encode(Format::Jpeg, mode(90.0), Effort::Fast).unwrap();
    assert!(output.windows(exif.len()).any(|part| part == exif));
    assert!(output.windows(icc.len()).any(|part| part == icc));
    assert_eq!(StillImage::decode(&output).unwrap().dimensions(), (24, 16));
}

#[test]
fn fixed_seed_dimension_cases_stay_within_the_boundary() {
    let mut seed = 0x6543_210fu32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let (w, h) = (1 + seed % 31, 1 + (seed >> 16) % 31);
        let image = StillImage::from_rgb8(w, h, common::pixels(w, h)).unwrap();
        let bytes = image.encode(Format::Jpeg, mode(75.0), Effort::Fast).unwrap();
        assert_eq!(StillImage::decode(&bytes).unwrap().dimensions(), (w, h));
    }
}

#[test]
fn four_component_jpeg_is_refused_before_implicit_cmyk_conversion() {
    let image=StillImage::from_rgb8(8,8,common::pixels(8,8)).unwrap();let mut bytes=image.encode(Format::Jpeg,mode(80.0),Effort::Balanced).unwrap();
    let at=bytes.windows(2).position(|p|p==[255,194]).unwrap();let length=u16::from_be_bytes([bytes[at+2],bytes[at+3]]) as usize;
    bytes[at+9]=4;bytes[at+2..at+4].copy_from_slice(&((length+3) as u16).to_be_bytes());bytes.splice(at+2+length..at+2+length,[4,17,0]);
    let mut probe=zune_jpeg::JpegDecoder::new(ZCursor::new(&bytes));probe.decode_headers().unwrap();
    assert_eq!(probe.info().unwrap().components,4);
    let error=StillImage::decode(&bytes).err().unwrap();assert_eq!(error.kind(),ErrorKind::Unsupported);assert!(error.to_string().contains("components"));
}

#[test]
fn jpeg_auxiliary_images_cannot_be_silently_extracted_as_a_single_frame() {
    let pixels=common::pixels(24,16);
    let base=StillImage::from_rgb8(24,16,pixels).unwrap().encode(Format::Jpeg,mode(80.0),Effort::Fast).unwrap();
    let mut concatenated=base.clone();concatenated.extend_from_slice(&base);
    assert_eq!(StillImage::decode(&concatenated).err().unwrap().kind(),ErrorKind::Unsupported);
    let payload=b"MPF\0fixture";
    let mut jpeg=base[..2].to_vec();
    jpeg.extend_from_slice(&[0xff,0xe2]);
    jpeg.extend_from_slice(&((payload.len()+2) as u16).to_be_bytes());
    jpeg.extend_from_slice(payload);
    jpeg.extend_from_slice(&base[2..]);
    assert!(jpeg.windows(4).any(|value|value==b"MPF\0"));
    let header=img::still::describe(&jpeg).unwrap();assert_eq!((header.width,header.height),(24,16));assert!(header.animation);
    assert!(StillImage::decode(&jpeg).is_err(),"MPF auxiliary payloads must not disappear through base-image decoding");
}

#[test]
fn jpeg_hdr_and_late_application_metadata_are_refused_before_pixel_changes() {
    let jpeg=StillImage::from_rgb8(24,16,common::pixels(24,16)).unwrap().encode(Format::Jpeg,mode(80.0),Effort::Balanced).unwrap();
    let hdr=b"urn:iso:std:iso:ts:21496:-1\0\0\0\0\0";
    let mut tagged=jpeg[..2].to_vec();tagged.extend_from_slice(&[255,226]);tagged.extend_from_slice(&((hdr.len()+2) as u16).to_be_bytes());tagged.extend_from_slice(hdr);tagged.extend_from_slice(&jpeg[2..]);
    assert!(img::still::describe(&tagged).unwrap().hdr_metadata);
    assert_eq!(StillImage::decode(&tagged).err().unwrap().kind(),ErrorKind::Unsupported);
    let payload=b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    let mut late=jpeg[..jpeg.len()-2].to_vec();late.extend_from_slice(&[255,225]);late.extend_from_slice(&((payload.len()+2) as u16).to_be_bytes());late.extend_from_slice(payload);late.extend_from_slice(&[255,217]);
    let header=img::still::describe(&late).unwrap();assert!(header.exif);assert_eq!(header.orientation,6);
    assert_eq!(StillImage::decode(&late).err().unwrap().kind(),ErrorKind::Unsupported);
    let mut deep=jpeg.clone();let at=deep.windows(2).position(|pair|pair==[255,194]).unwrap();deep[at+4]=12;
    assert_eq!(img::still::describe(&deep).unwrap().bit_depth,Some(12));
    assert_eq!(StillImage::decode(&deep).err().unwrap().kind(),ErrorKind::Unsupported);
}

#[test]
fn jpeg_component_sampling_and_decoder_agreement() {
    for (layout, channels) in [(SampleLayout::Rgb8, 3usize), (SampleLayout::Gray8, 1)] {
        let pixel = if channels == 3 { vec![100, 120, 140] } else { vec![120] };
        let samples = pixel.repeat(32 * 24);
        let image = StillImage::from_samples(32, 24, layout, samples.clone()).unwrap();
        for effort in [Effort::Fast, Effort::Balanced, Effort::Best] {
            let encoded = image.encode(Format::Jpeg, mode(90.0), effort).unwrap();
            let sof = encoded.windows(2).position(|p| p == [255, if effort == Effort::Fast { 192 } else { 194 }]).unwrap();
            assert_eq!(encoded[sof + 9] as usize, channels);
            for c in 0..channels { assert_eq!(encoded[sof + 11 + c * 3], 0x11); }
            let color = if channels == 1 { ColorSpace::Luma } else { ColorSpace::RGB };
            let options = DecoderOptions::default().jpeg_set_out_colorspace(color);
            let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(&encoded), options);
            let direct = decoder.decode().unwrap();
            let other = Image::from_decoder(JpegDecoder::new_with_options(ZCursor::new(&encoded), options)).unwrap().flatten_frames::<u8>().remove(0);
            assert_eq!(direct, other);
            assert!(direct.iter().zip(&samples).all(|(&a, &b)| a.abs_diff(b) <= 3));
        }
    }
}

#[test]
fn jpeg_large_icc_exif_and_xmp_survive_encoding() {
    let image = StillImage::from_rgb8(8, 8, [30, 80, 130].repeat(64)).unwrap();
    let base = image.encode(Format::Jpeg, mode(90.0), Effort::Fast).unwrap();
    let icc: Vec<u8> = (0..70000).map(|i| (i % 251) as u8).collect();
    let exif = b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    let xmp = b"<x:xmpmeta>fixture</x:xmpmeta>";
    let mut input = base[..2].to_vec();
    let mut add = |marker: u8, payload: &[u8]| { input.extend_from_slice(&[255, marker]); input.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes()); input.extend_from_slice(payload); };
    for (index, chunk) in icc.chunks(65519).enumerate() { let mut p = b"ICC_PROFILE\0".to_vec(); p.extend_from_slice(&[(index + 1) as u8, 2]); p.extend_from_slice(chunk); add(0xe2, &p); }
    let mut exif_marker = b"Exif\0\0".to_vec(); exif_marker.extend_from_slice(exif); add(0xe1, &exif_marker);
    let mut xmp_marker = b"http://ns.adobe.com/xap/1.0/\0".to_vec(); xmp_marker.extend_from_slice(xmp); add(0xe1, &xmp_marker);
    input.extend_from_slice(&base[2..]);
    let decoded = StillImage::decode(&input).unwrap();
    let output = decoded.encode(Format::Jpeg, mode(90.0), Effort::Balanced).unwrap();
    let info = img::still::describe(&output).unwrap(); assert!(info.icc && info.exif && info.xmp); assert_eq!(info.orientation, 6);
    let decoded = StillImage::decode(&output).unwrap();
    let output = decoded.encode(Format::Jpeg, mode(90.0), Effort::Fast).unwrap();
    let mut probe = zune_jpeg::JpegDecoder::new(ZCursor::new(&output)); probe.decode_headers().unwrap();
    assert_eq!(probe.icc_profile().unwrap(), icc);
    assert_eq!(probe.info().unwrap().exif_data.as_deref(), Some(exif.as_slice()));
    assert_eq!(probe.info().unwrap().xmp_data.as_deref(), Some(xmp.as_slice()));
    assert_eq!(output.windows(12).filter(|w| *w == b"ICC_PROFILE\0").count(), 2);
}

#[test]
fn invalid_jpeg_dimensions_return_error() {
    assert!(StillImage::from_rgb8(0, 1, Vec::new()).is_err());
    assert!(jpegli_sys::Encoder::new(0, 1, jpegli_sys::Color::Rgb, jpegli_sys::Scans::Progressive, 90.0, jpegli_sys::Quantization::Standard, 1024 * 1024, 1024 * 1024).is_err());
}

#[test]
fn jpegli_output_limit_returns_an_error() {
    let mut saw_limit = false;
    for limit in 16..128 {
        if let Ok(mut encoder) = jpegli_sys::Encoder::new(8, 8, jpegli_sys::Color::Rgb, jpegli_sys::Scans::Progressive, 90.0, jpegli_sys::Quantization::Standard, 1024 * 1024, limit)
            && encoder.app1(&[42; 100]).is_err() { saw_limit = true; }
    }
    assert!(saw_limit);
}

#[test]
fn fractional_quality_selects_an_intermediate_jpegli_distance() {
    let image = StillImage::from_samples(64, 64, SampleLayout::Rgb8, common::pixels(64, 64)).unwrap();
    let size = |quality| image.encode(Format::Jpeg, mode(quality), Effort::Fast).unwrap().len();
    let (low, middle, high) = (size(90.0), size(90.5), size(91.0));
    assert!(low < middle && middle < high, "{low} {middle} {high}");
}

fn luma_quant_table(bytes: &[u8]) -> Vec<u8> {
    let at = bytes.windows(2).position(|pair| pair == [0xff, 0xdb]).unwrap() + 4;
    assert_eq!(bytes[at], 0, "eight-bit table 0 first");
    bytes[at + 1..at + 65].to_vec()
}

#[test]
fn grayscale_uses_the_perceptual_luma_quantization_of_color_output() {
    let gray = StillImage::from_samples(32, 32, SampleLayout::Gray8, vec![90; 32 * 32]).unwrap();
    let rgb = StillImage::from_samples(32, 32, SampleLayout::Rgb8, vec![90; 32 * 32 * 3]).unwrap();
    for quality in [60.0, 90.0] {
        let encode = |image: &StillImage| luma_quant_table(&image.encode(Format::Jpeg, mode(quality), Effort::Fast).unwrap());
        assert_eq!(encode(&gray), encode(&rgb));
    }
}

#[test]
fn jpegli_rgb420_halves_chroma_and_rgb_keeps_it_full() {
    let pixels = common::pixels(32, 32);
    let luma_sampling = |color| {
        let mut encoder = jpegli_sys::Encoder::new(32, 32, color, jpegli_sys::Scans::Progressive, 90.0, jpegli_sys::Quantization::Standard, 1 << 20, 1 << 20).unwrap();
        encoder.rows(&pixels, 32).unwrap();
        let bytes = encoder.finish().unwrap();
        let sof = bytes.windows(2).position(|pair| pair == [0xff, 0xc2]).unwrap();
        assert_eq!(bytes[sof + 9], 3);
        assert!(StillImage::decode(&bytes).is_ok());
        bytes[sof + 11]
    };
    assert_eq!(luma_sampling(jpegli_sys::Color::Rgb), 0x11);
    assert_eq!(luma_sampling(jpegli_sys::Color::Rgb420), 0x22);
}

/// A legal gray progressive JPEG: one DC scan of zero differences, then `scans` more repeated AC scans that each
/// code one end-of-band run per 16,384 blocks. `side` must be a multiple of 1,024.
fn scan_bomb(side: usize, scans: usize) -> Vec<u8> {
    let blocks = (side / 8) * (side / 8);
    let mut out = vec![0xff, 0xd8, 0xff, 0xdb, 0, 67, 0];
    out.extend_from_slice(&[1; 64]);
    out.extend_from_slice(&[0xff, 0xc2, 0, 11, 8]);
    out.extend_from_slice(&(side as u16).to_be_bytes());
    out.extend_from_slice(&(side as u16).to_be_bytes());
    out.extend_from_slice(&[1, 1, 0x11, 0]);
    // DC table: category 0 is the one-bit code 0. AC table: symbol 0xe0 (EOB run of 2^14 + 14 bits) is the code 0.
    out.extend_from_slice(&[0xff, 0xc4, 0, 20, 0x00, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x00]);
    out.extend_from_slice(&[0xff, 0xc4, 0, 20, 0x10, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xe0]);
    out.extend_from_slice(&[0xff, 0xda, 0, 8, 1, 1, 0x00, 0, 0, 0x00]);
    out.resize(out.len() + blocks / 8, 0);
    for _ in 0..scans {
        out.extend_from_slice(&[0xff, 0xda, 0, 8, 1, 1, 0x00, 1, 63, 0x00]);
        out.resize(out.len() + (blocks / 16384 * 15).div_ceil(8), 0);
    }
    out.extend_from_slice(&[0xff, 0xd9]);
    out
}

#[test]
fn scan_count_is_bounded_before_any_decode() {
    let started = std::time::Instant::now();
    let at_limit = scan_bomb(1024, 255);
    assert_eq!(StillImage::decode(&at_limit).unwrap().dimensions(), (1024, 1024));
    for bomb in [scan_bomb(1024, 256), scan_bomb(4096, 20_000)] {
        for error in [StillImage::decode(&bomb).err().unwrap(), img::still::describe(&bomb).err().unwrap()] {
            assert_eq!(error.kind(), ErrorKind::Limit);
            assert!(error.to_string().contains("more than 256 scans"), "{error}");
        }
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());
}

#[test]
fn cancellation_interrupts_a_running_progressive_decode() {
    // 256 scans in all (the DC scan and 255 AC scans) over 16 MP is under the scan bound but takes far longer than the cancel delay to decode.
    let bomb = scan_bomb(4096, 255);
    let stop = img::cancellation::Cancellation::default();
    let started = std::time::Instant::now();
    let canceller = stop.clone();
    let result = std::thread::scope(|scope| {
        scope.spawn(move || { std::thread::sleep(std::time::Duration::from_millis(2)); canceller.cancel(); });
        StillImage::decode_cancellable(&bomb, &stop)
    });
    let error = result.err().expect("a decode cancelled 2 ms in must not return pixels");
    assert_eq!(error.to_string(), "operation cancelled");
    assert!(started.elapsed() < std::time::Duration::from_secs(1), "{:?}", started.elapsed());
}

/// Headers only: a start of image, one frame header, one scan header with no entropy data, and the end of image.
fn header_only_jpeg(width: u16, height: u16) -> Vec<u8> {
    let mut out = vec![0xff, 0xd8, 0xff, 0xc0, 0, 11, 8];
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&[1, 1, 0x11, 0]);
    out.extend_from_slice(&[0xff, 0xda, 0, 8, 1, 1, 0x00, 0, 63, 0x00]);
    out.extend_from_slice(&[0xff, 0xd9]);
    out
}

#[test]
fn oversized_frame_headers_are_refused_as_limits_before_any_decode_allocation() {
    for (width, height, expected) in [(8192, 8192, "pixel count"), (16_384, 16_384, "pixel count"), (65_500, 65_500, "")] {
        let error = StillImage::decode(&header_only_jpeg(width, height)).err().expect("oversized frame");
        assert_eq!(error.kind(), ErrorKind::Limit, "{width}x{height}: {error}");
        assert!(error.to_string().contains(expected), "{width}x{height}: {error}");
    }
    assert_eq!(StillImage::decode(&header_only_jpeg(0, 8)).err().unwrap().kind(), ErrorKind::Invalid);
    let described = img::still::describe(&header_only_jpeg(65_500, 65_500)).unwrap();
    assert_eq!((described.width, described.height), (65_500, 65_500));
}

#[test]
fn trellis_reduces_textured_gray_size() {
    let samples: Vec<u8> = (0..128 * 128).map(|i| {
        let x = i % 128;
        let y = i / 128;
        ((x * 7 + y * 11 + (x * y % 37) * 3) % 256) as u8
    }).collect();
    let encode = |quantization| {
        let mut encoder = jpegli_sys::Encoder::new(128, 128, jpegli_sys::Color::Gray, jpegli_sys::Scans::Progressive, 90.0, quantization, 1 << 20, 1 << 20).unwrap();
        encoder.rows(&samples, 128).unwrap();
        encoder.finish().unwrap()
    };
    let standard = encode(jpegli_sys::Quantization::Standard);
    let trellis = encode(jpegli_sys::Quantization::Trellis);
    assert!(trellis.len() < standard.len(), "trellis={} standard={}", trellis.len(), standard.len());
    for bytes in [standard, trellis] {
        let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::Luma);
        let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(&bytes), options);
        let decoded = decoder.decode().unwrap();
        assert_eq!(decoded.len(), samples.len());
        let error: u64 = decoded.iter().zip(&samples).map(|(&a, &b)| u64::from(a.abs_diff(b))).sum();
        assert!(error < samples.len() as u64 * 20, "error={error} size={}", bytes.len());
    }
}

#[test]
fn described_metadata_is_what_the_decoded_image_carries() {
    let base = StillImage::from_rgb8(8, 8, common::pixels(8, 8)).unwrap().encode(Format::Jpeg, mode(80.0), Effort::Fast).unwrap();
    let exif = |orientation: u8| [b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".as_slice(), &[orientation, 0, 0, 0, 0, 0, 0, 0]].concat();
    let unreadable = b"Exif\0\0II\x2a\0\x08\0\0\0\0\0\0\0\0\0".to_vec();
    for (segments, expected) in [
        (vec![exif(6)], (true, false, 6)),
        // The first EXIF segment counts, whatever is in it.
        (vec![exif(6), exif(3)], (true, false, 6)),
        (vec![unreadable, exif(6)], (true, false, 1)),
        // Only the name, with no metadata behind it.
        (vec![b"Exif\0\0".to_vec(), b"http://ns.adobe.com/xap/1.0/\0".to_vec()], (false, false, 1)),
        // The least that counts as metadata.
        (vec![b"Exif\0\0I".to_vec(), b"http://ns.adobe.com/xap/1.0/\0<".to_vec()], (true, true, 1)),
    ] {
        let mut bytes = base[..2].to_vec();
        for segment in &segments {
            bytes.extend_from_slice(&[0xff, 0xe1]);
            bytes.extend_from_slice(&((segment.len() + 2) as u16).to_be_bytes());
            bytes.extend_from_slice(segment);
        }
        bytes.extend_from_slice(&base[2..]);
        let png = StillImage::decode(&bytes).unwrap().encode(Format::Png, EncodingMode::Lossless, Effort::Fast).unwrap();
        for (which, bytes) in [("source", &bytes), ("decoded", &png)] {
            let header = img::still::describe(bytes).unwrap();
            assert_eq!((header.exif, header.xmp, header.orientation), expected, "{which}");
        }
    }
}

#[test]
fn a_jpeg_without_a_frame_is_invalid_and_not_an_empty_image() {
    for bytes in [b"\xff\xd8\xff\xd9".to_vec(), header_only_jpeg(0, 8), header_only_jpeg(8, 0)] {
        for error in [StillImage::decode(&bytes).err().unwrap(), img::still::describe(&bytes).err().unwrap()] {
            assert_eq!(error.kind(), ErrorKind::Invalid, "{error}");
        }
    }
}

fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0xff, marker];
    out.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(payload);
    out
}

/// `header_only_jpeg(8, 8)` with bytes added after the start of image and in place of the empty scan.
fn marker_stream(headers: &[u8], entropy: &[u8]) -> Vec<u8> {
    let base = header_only_jpeg(8, 8);
    [&base[..2], headers, &base[2..base.len() - 2], entropy, &base[base.len() - 2..]].concat()
}

#[test]
fn markers_without_a_length_are_stepped_over_and_damaged_ones_refused() {
    let described = |bytes: &[u8]| img::still::describe(bytes).map(|header| (header.width, header.height)).map_err(|error| error.kind());
    for (headers, entropy, why) in [
        (&[][..], &[1, 0xff, 0, 2, 0xff, 0xd0, 3, 0xff, 0xd7, 4][..], "stuffed zero, first and last restart marker"),
        (&[], &[1, 0xff, 0], "a stuffed zero straight before the end of image"),
        (&[0xff, 0x01, 0xff, 0xd0, 0xff, 0xd7], &[], "TEM and restart markers between segments"),
        (&[0xff, 0xff, 0xff, 0xfe, 0, 2], &[], "fill bytes, then a segment with no payload"),
    ] {
        assert_eq!(described(&marker_stream(headers, entropy)), Ok((8, 8)), "{why}");
    }
    assert_eq!(described(&marker_stream(&[], &[1, 0xff, 0xd8, 2])), Err(ErrorKind::Invalid), "a start of image inside a scan");
    for (headers, why) in [
        (&[0x12, 0, 2][..], "bytes between segments"),
        (&[0xff, 0, 0, 2], "a stuffed zero between segments"),
        (&[0xff, 0xd8, 0, 2], "a second start of image"),
        (&[0xff, 0xfe, 0, 0], "a length that does not cover itself"),
        (&[0xff, 0xfe, 0, 1], "a length that covers half of itself"),
    ] {
        let headers = [&segment(0xfe, b""), headers].concat();
        assert_eq!(described(&marker_stream(&headers, &[])), Err(ErrorKind::Invalid), "{why}");
    }
}

#[test]
fn only_frame_headers_set_the_described_frame() {
    for marker in 0xc0..=0xcf {
        let other = segment(marker, &[8, 0, 32, 0, 16, 1, 1, 0x11, 0]);
        let mut bytes = header_only_jpeg(8, 8);
        bytes.splice(bytes.len() - 2..bytes.len() - 2, other);
        // DHT, the reserved JPG marker and DAC share the range with the frame headers.
        let expected = if matches!(marker, 0xc4 | 0xc8 | 0xcc) { (8, 8) } else { (16, 32) };
        let header = img::still::describe(&bytes).unwrap();
        assert_eq!((header.width, header.height), expected, "marker {marker:#x}");
    }
}

/// Other readers turn the picture as the first segment says.
#[test]
fn the_first_of_two_exif_segments_counts_and_the_other_is_named_as_lost() {
    use img::optimizer::{process, Fidelity, Operation, Request};
    let jpeg = StillImage::from_rgb8(16, 8, common::pixels(16, 8)).unwrap().encode(Format::Jpeg, mode(80.0), Effort::Fast).unwrap();
    let exif = |orientation: u8| segment(0xe1, &[b"Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".as_slice(), &[orientation, 0, 0, 0, 0, 0, 0, 0]].concat());
    let bytes = [&jpeg[..2], &exif(6), &exif(3), &jpeg[2..]].concat();
    assert_eq!(img::still::describe(&bytes).unwrap().orientation, 6);
    assert_eq!(StillImage::decode(&bytes).unwrap().prepare().unwrap().dimensions(), (8, 16));
    let request = Request { operation: Operation::Convert(Format::Webp), fidelity: Fidelity::Quality(Quality::new(80.0).unwrap()), effort: Effort::Fast, ..Request::default() };
    let output = process(&bytes, request).unwrap();
    assert_eq!(img::still::describe(&output.bytes).unwrap().orientation, 6);
    assert_eq!(output.warnings, ["metadata loss: JPEG second EXIF segment"]);
}

#[test]
fn repeated_and_unrelated_application_segments_do_not_hide_what_is_refused() {
    let jpeg = StillImage::from_rgb8(8, 8, common::pixels(8, 8)).unwrap().encode(Format::Jpeg, mode(80.0), Effort::Fast).unwrap();
    let gain_map = b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta xmlns:hdrgm=\"http://ns.adobe.com/hdr-gain-map/1.0/\"/>";
    let iso = b"urn:iso:std:iso:ts:21496:-1\0\0\0\0\0";
    let after = |at: usize, segments: &[Vec<u8>]| [&jpeg[..at], &segments.concat(), &jpeg[at..]].concat();
    for (segments, animation, hdr) in [
        (vec![segment(0xe2, b"MPF\0a"), segment(0xe2, b"MPF\0b")], true, false),
        (vec![segment(0xe2, iso), segment(0xe2, iso)], false, true),
        // A gain map that only the XMP names, and one in the main and in the extended XMP.
        (vec![segment(0xe1, gain_map)], false, true),
        (vec![segment(0xe1, gain_map), segment(0xe1, gain_map)], false, true),
    ] {
        let bytes = after(2, &segments);
        let header = img::still::describe(&bytes).unwrap();
        assert_eq!((header.animation, header.hdr_metadata), (animation, hdr));
        assert_eq!(StillImage::decode(&bytes).err().unwrap().kind(), ErrorKind::Unsupported);
    }
    // The first and last application marker, once and twice, between the scan and the end of image.
    for segments in [vec![segment(0xe0, b"a")], vec![segment(0xef, b"a")], vec![segment(0xe5, b"a"), segment(0xe5, b"b")]] {
        let error = StillImage::decode(&after(jpeg.len() - 2, &segments)).err().unwrap();
        assert_eq!(error.to_string(), "JPEG application metadata after scan start is unsupported");
    }
    // An APP2 segment that is something else is not a color profile.
    let bytes = after(2, &[segment(0xe2, b"FPXR\0a")]);
    assert!(!img::still::describe(&bytes).unwrap().icc);
    assert_eq!(StillImage::decode(&bytes).unwrap().samples(), StillImage::decode(&jpeg).unwrap().samples());
}

#[test]
fn a_color_profile_may_fill_the_metadata_limit_and_no_more() {
    const LIMIT: usize = 8 << 20;
    let jpeg = StillImage::from_rgb8(8, 8, common::pixels(8, 8)).unwrap().encode(Format::Jpeg, mode(80.0), Effort::Fast).unwrap();
    let with_profile = |length: usize| {
        let profile = vec![7; length];
        let parts: Vec<_> = profile.chunks(65_519).collect();
        let segments: Vec<_> = parts.iter().enumerate()
            .flat_map(|(at, part)| segment(0xe2, &[b"ICC_PROFILE\0", &[at as u8 + 1, parts.len() as u8][..], *part].concat())).collect();
        [&jpeg[..2], &segments, &jpeg[2..]].concat()
    };
    assert!(StillImage::decode(&with_profile(LIMIT)).is_ok());
    let error = StillImage::decode(&with_profile(LIMIT + 1)).err().unwrap();
    assert_eq!((error.kind(), error.to_string().as_str()), (ErrorKind::Limit, "decoded metadata exceeds 8 MiB"));
}
