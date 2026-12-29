use super::{Error, ErrorKind, Format, SampleLayout, StillImage, MAX_METADATA_BYTES};
#[cfg(feature = "native-codecs")]
use super::{Effort, EncodingMode, Quality};
#[cfg(feature = "native-codecs")]
use std::borrow::Cow;

type Decoder<'a> = image_webp::WebPDecoder<std::io::Cursor<&'a [u8]>>;

pub(super) fn open(bytes: &[u8]) -> Result<Decoder<'_>, Error> {
    let mut decoder = Decoder::new(std::io::Cursor::new(bytes)).map_err(|e| Error::caused(ErrorKind::Invalid, e))?;
    // image-webp allocates a metadata chunk's declared size, up to 4 GiB, before it reads the chunk.
    decoder.set_memory_limit(bytes.len());
    Ok(decoder)
}

/// Whether the file holds alpha that its VP8X header does not declare. image-webp would drop it unmentioned, where
/// libwebp and browsers show it.
pub(super) fn undeclared_alpha(decoder: &Decoder<'_>, bytes: &[u8]) -> bool {
    if decoder.has_alpha() { return false; }
    let Ok(chunks) = webpkit::chunks(bytes) else { return false };
    chunks.map_while(Result::ok).find_map(|chunk| match &chunk.fourcc() {
        b"ALPH" => Some(true),
        b"VP8L" => Some(chunk.payload().get(4).is_some_and(|flags| flags & 0x10 != 0)),
        b"VP8 " => Some(false),
        _ => None,
    }).unwrap_or(false)
}

pub(super) fn decode(bytes: &[u8], stop: &crate::cancellation::Cancellation) -> Result<StillImage, Error> {
    if stop.is_cancelled() { return Err(Error::new(ErrorKind::Invalid, "operation cancelled")); }
    let mut decoder = open(bytes)?;
    if decoder.is_animated() { return Err(Error::new(ErrorKind::Unsupported, "WebP animation is unsupported")); }
    let (width, height, vp8l_edge) = dimensions(&decoder, bytes)?;
    super::check_dimensions(width, height)?;
    let metadata = read_metadata(&mut decoder)?;
    let has_alpha = decoder.has_alpha();
    if undeclared_alpha(&decoder, bytes) { return Err(Error::new(ErrorKind::Unsupported, "WebP alpha is missing from the file's VP8X header")); }
    // image-webp ignores a frame chunk's missing end when the pixels happen not to need it.
    #[cfg_attr(not(target_arch = "x86_64"), allow(unused_variables))]
    let frame = frame_payload(bytes, if decoder.is_lossy() { *b"VP8 " } else { *b"VP8L" })?;
    if has_alpha && decoder.is_lossy() { frame_payload(bytes, *b"ALPH")?; }
    let layout = if has_alpha { SampleLayout::Rgba8 } else { SampleLayout::Rgb8 };
    let size = width as usize * height as usize * if has_alpha { 4 } else { 3 };
    let mut buffer = vec![0; size];
    #[cfg(target_arch = "x86_64")]
    let native = !has_alpha && decoder.is_lossy();
    #[cfg(not(target_arch = "x86_64"))]
    let native = false;
    if let Some(chunk) = vp8l_edge {
        img_libwebp_sys::decode_vp8l(chunk, width, height, &mut buffer, has_alpha)
            .map_err(|status| Error::new(ErrorKind::Invalid, format!("libwebp VP8L decode failed (status {status})")))?;
    } else if native {
        #[cfg(target_arch = "x86_64")]
        img_libwebp_sys::decode_vp8(frame, width, height, &mut buffer)
            .map_err(|status| Error::new(ErrorKind::Invalid, format!("libwebp VP8 decode failed (status {status})")))?;
    } else {
        decoder.read_image(&mut buffer).map_err(|e| Error::caused(ErrorKind::Invalid, e))?;
    }
    let mut image = StillImage::from_samples(width, height, layout, buffer)?;
    image.format = Format::Webp;
    image.info.format = zencodec::ImageFormat::WebP;
    image.info.has_alpha = has_alpha;
    image.info.source_color.bit_depth = Some(8);
    image.info.orientation = metadata.orientation;
    image.metadata = metadata;
    Ok(image)
}

fn frame_payload(bytes: &[u8], fourcc: [u8; 4]) -> Result<&[u8], Error> {
    let invalid = |e| Error::caused(ErrorKind::Invalid, e);
    for chunk in webpkit::chunks(bytes).map_err(invalid)? {
        let chunk = chunk.map_err(invalid)?;
        if chunk.fourcc() == fourcc {
            return Ok(chunk.payload());
        }
    }
    Err(Error::new(ErrorKind::Invalid, "missing WebP frame chunk"))
}

pub(super) fn dimensions<'a>(decoder: &Decoder<'_>, bytes: &'a [u8]) -> Result<(u32, u32, Option<&'a [u8]>), Error> {
    let (width, height) = decoder.dimensions();
    // image-webp 0.2.4 masks simple VP8L dimensions after adding one, wrapping the maximum to zero.
    if (width == 0 || height == 0) && bytes.get(12..16) == Some(b"VP8L") {
        let payload = frame_payload(bytes, *b"VP8L")?;
        if payload.len() < 5 { return Err(Error::new(ErrorKind::Invalid, "truncated VP8L frame header")); }
        let chunk = &bytes[12..20 + payload.len()];
        return Ok((if width == 0 { 16_384 } else { width }, if height == 0 { 16_384 } else { height }, Some(chunk)));
    }
    Ok((width, height, None))
}

/// The ICC, EXIF and XMP chunks.
pub(super) fn metadata_chunks(decoder: &mut Decoder<'_>) -> Result<[Option<Vec<u8>>; 3], Error> {
    let invalid = |e| match e {
        image_webp::DecodingError::MemoryLimitExceeded => Error::new(ErrorKind::Invalid, "WebP metadata chunk exceeds the file"),
        e => Error::caused(ErrorKind::Invalid, e),
    };
    Ok([decoder.icc_profile().map_err(invalid)?, decoder.exif_metadata().map_err(invalid)?.map(super::without_jpeg_prefix), decoder.xmp_metadata().map_err(invalid)?])
}

fn read_metadata(decoder: &mut Decoder<'_>) -> Result<zencodec::Metadata, Error> {
    let [icc, exif, xmp] = metadata_chunks(decoder)?;
    let metadata_bytes = [&icc, &exif, &xmp].into_iter().flatten()
        .try_fold(0usize, |n, b| n.checked_add(b.len()));
    if metadata_bytes.is_none_or(|n| n > MAX_METADATA_BYTES) {
        return Err(Error::new(ErrorKind::Limit, "decoded metadata exceeds 8 MiB"));
    }
    let mut metadata = zencodec::Metadata::none();
    if let Some(icc) = icc { metadata = metadata.with_icc(icc); }
    if let Some(orientation) = exif.as_deref().and_then(zencodec::helpers::parse_exif_orientation) {
        metadata.orientation = orientation;
    }
    if let Some(exif) = exif { metadata = metadata.with_exif(exif); }
    if let Some(xmp) = xmp { metadata = metadata.with_xmp(xmp); }
    Ok(metadata)
}

#[cfg(feature = "native-codecs")]
pub(crate) fn inspect_source(bytes: &[u8]) -> Result<(u32, u32, zencodec::Metadata), Error> {
    let mut decoder = open(bytes)?;
    if decoder.is_animated() { return Err(Error::new(ErrorKind::Unsupported, "WebP animation is unsupported")); }
    let (width, height, _) = dimensions(&decoder, bytes)?;
    super::check_dimensions(width, height)?;
    let metadata = read_metadata(&mut decoder)?;
    Ok((width, height, metadata))
}

#[cfg(feature = "native-codecs")]
fn encode_samples(image: &StillImage) -> (Cow<'_, [u8]>, usize) {
    let samples = image.sample_bytes();
    match (image.is_grayscale(), image.has_alpha()) {
        (false, true) => (samples, 4),
        (false, false) => (samples, 3),
        (true, true) => (Cow::Owned(samples.chunks_exact(2).flat_map(|px| [px[0], px[0], px[0], px[1]]).collect()), 4),
        (true, false) => (Cow::Owned(samples.iter().flat_map(|&g| [g, g, g]).collect()), 3),
    }
}

#[cfg(feature = "native-codecs")]
fn webkit_metadata(image: &StillImage) -> webpkit::Metadata {
    webpkit::Metadata::none()
        .with_icc_profile(image.metadata.icc_profile.as_deref().map(<[u8]>::to_vec))
        .with_exif(image.metadata.exif.as_deref().map(<[u8]>::to_vec))
        .with_xmp(image.metadata.xmp.as_deref().map(<[u8]>::to_vec))
}

#[cfg(feature = "native-codecs")]
fn libwebp_mode(mode: EncodingMode, effort: Effort) -> img_libwebp_sys::Mode {
    match (mode, effort) {
        (EncodingMode::Lossless, Effort::Fast) => img_libwebp_sys::Mode::Lossless { level: 1 },
        (EncodingMode::Lossless, Effort::Balanced) => img_libwebp_sys::Mode::Lossless { level: 6 },
        (EncodingMode::Lossless, Effort::Best) => img_libwebp_sys::Mode::Lossless { level: 9 },
        (EncodingMode::Quality(quality), Effort::Fast) => img_libwebp_sys::Mode::Lossy { quality: quality.value(), method: 4 },
        (EncodingMode::Quality(quality), Effort::Balanced) => img_libwebp_sys::Mode::Lossy { quality: quality.value(), method: 5 },
        (EncodingMode::Quality(quality), Effort::Best) => img_libwebp_sys::Mode::Lossy { quality: quality.value(), method: 6 },
    }
}

#[cfg(feature = "native-codecs")]
pub(crate) fn encode_lossy_webp_source(source: &[u8], quality: Quality, effort: Effort, metadata: &zencodec::Metadata, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    if stop.is_cancelled() { return Err(Error::new(ErrorKind::Invalid, "operation cancelled")); }
    let method = match effort {
        Effort::Fast => 4,
        Effort::Balanced => 5,
        Effort::Best => 6,
    };
    let settings = img_libwebp_sys::LossySettings {
        quality: quality.value(),
        method,
        exact: false,
        threaded: true,
    };
    let chunks = img_libwebp_sys::Metadata {
        icc: metadata.icc_profile.as_deref(),
        exif: metadata.exif.as_deref(),
        xmp: metadata.xmp.as_deref(),
    };
    let progress = |_| !stop.is_cancelled();
    let bytes = img_libwebp_sys::encode_webp_lossy(source, settings, chunks, Some(&progress)).map_err(|error| {
        if error == img_libwebp_sys::EncodeError::Cancelled {
            Error::new(ErrorKind::Invalid, "operation cancelled")
        } else {
            Error::new(ErrorKind::Encode, error.to_string())
        }
    })?;
    super::limits().check_output_size(bytes.len() as u64).map_err(|e| Error::caused(ErrorKind::Limit, e))?;
    Ok(bytes)
}

#[cfg(feature = "native-codecs")]
fn encode_lossless_edge(image: &StillImage, effort: Effort, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    if stop.is_cancelled() { return Err(Error::new(ErrorKind::Invalid, "operation cancelled")); }
    if image.bit_depth() != 8 { return Err(Error::new(ErrorKind::Unsupported, "WebP encoding requires eight-bit samples")); }
    let (width, height) = image.dimensions();
    let dims = webpkit::Dimensions::new(width, height)
        .map_err(|_| Error::new(ErrorKind::Limit, "WebP dimensions are outside 1..=16384"))?;
    let level = match effort { Effort::Fast => 1, Effort::Balanced => 6, Effort::Best => 9 };
    let encoder = webpkit::Encoder::lossless().effort(webpkit::Effort::level(level)).metadata(webkit_metadata(image));
    let (samples, channels) = encode_samples(image);
    let result = if channels == 3 {
        encoder.encode_rgb_ref(dims, &samples)
    } else {
        let reference = webpkit::ImageRef::new(dims, webpkit::PixelLayout::Rgba8, &samples)
            .map_err(|e| Error::new(ErrorKind::Invalid, e.to_string()))?;
        encoder.encode_ref(reference)
    };
    result.map_err(|e| Error::new(ErrorKind::Encode, e.to_string()))
}

#[cfg(feature = "native-codecs")]
fn encode_libwebp(image: &StillImage, mode: EncodingMode, effort: Effort, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    if stop.is_cancelled() { return Err(Error::new(ErrorKind::Invalid, "operation cancelled")); }
    if image.bit_depth() != 8 { return Err(Error::new(ErrorKind::Unsupported, "WebP encoding requires eight-bit samples")); }
    let (samples, channels) = encode_samples(image);
    let samples = match channels {
        3 => img_libwebp_sys::Samples::Rgb(samples.as_ref()),
        _ => img_libwebp_sys::Samples::Rgba(samples.as_ref()),
    };
    let metadata = img_libwebp_sys::Metadata {
        icc: image.metadata.icc_profile.as_deref(),
        exif: image.metadata.exif.as_deref(),
        xmp: image.metadata.xmp.as_deref(),
    };
    let settings = img_libwebp_sys::Settings {
        mode: libwebp_mode(mode, effort),
        exact: mode == EncodingMode::Lossless,
        threaded: true,
    };
    encode_libwebp_settings(image, samples, metadata, settings, stop)
}

#[cfg(feature = "native-codecs")]
fn encode_libwebp_settings(image: &StillImage, samples: img_libwebp_sys::Samples<'_>, metadata: img_libwebp_sys::Metadata<'_>, settings: img_libwebp_sys::Settings, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    let (width, height) = image.dimensions();
    let progress = |_| !stop.is_cancelled();
    img_libwebp_sys::encode(width, height, samples, settings, metadata, Some(&progress)).map_err(|error| {
        if error == img_libwebp_sys::EncodeError::Cancelled {
            Error::new(ErrorKind::Invalid, "operation cancelled")
        } else {
            Error::new(ErrorKind::Encode, error.to_string())
        }
    })
}

#[cfg(feature = "native-codecs")]
pub(super) fn encode(image: &StillImage, mode: EncodingMode, effort: Effort, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    // WebP samples are always RGB. Readers ignore a gray profile on them, which shows the picture in other tones.
    if image.is_grayscale() && image.metadata.icc_profile.as_deref().and_then(|icc| icc.get(16..20)) == Some(b"GRAY") {
        return Err(Error::new(ErrorKind::Unsupported, "WebP cannot carry a gray ICC profile"));
    }
    let (width, height) = image.dimensions();
    let bytes = if width > 16_383 || height > 16_383 {
        if mode != EncodingMode::Lossless { return Err(Error::new(ErrorKind::Limit, "lossy WebP supports at most 16383 pixels per side")); }
        encode_lossless_edge(image, effort, stop)?
    } else {
        encode_libwebp(image, mode, effort, stop)?
    };
    super::limits().check_output_size(bytes.len() as u64).map_err(|e| Error::caused(ErrorKind::Limit, e))?;
    Ok(bytes)
}

#[cfg(feature = "native-codecs")]
pub(crate) fn probe(image: &StillImage, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    let (width, height) = image.dimensions();
    if width > 16_383 || height > 16_383 {
        return encode(image, EncodingMode::Lossless, Effort::Fast, stop);
    }
    if stop.is_cancelled() { return Err(Error::new(ErrorKind::Invalid, "operation cancelled")); }
    if image.bit_depth() != 8 { return Err(Error::new(ErrorKind::Unsupported, "WebP encoding requires eight-bit samples")); }
    let (samples, channels) = encode_samples(image);
    let samples = match channels {
        3 => img_libwebp_sys::Samples::Rgb(samples.as_ref()),
        _ => img_libwebp_sys::Samples::Rgba(samples.as_ref()),
    };
    let metadata = img_libwebp_sys::Metadata {
        icc: image.metadata.icc_profile.as_deref(),
        exif: image.metadata.exif.as_deref(),
        xmp: image.metadata.xmp.as_deref(),
    };
    let settings = img_libwebp_sys::Settings {
        mode: img_libwebp_sys::Mode::Lossless { level: 0 },
        exact: true,
        threaded: true,
    };
    encode_libwebp_settings(image, samples, metadata, settings, stop)
}
