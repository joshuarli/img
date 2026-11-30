use super::{Effort, EncodingMode, Error, ErrorKind, Format, Quality, SampleLayout, StillImage, MAX_METADATA_BYTES};
use std::borrow::Cow;

pub(super) fn decode(bytes: &[u8], stop: &crate::cancellation::Cancellation) -> Result<StillImage, Error> {
    if stop.is_cancelled() { return Err(Error::new(ErrorKind::Invalid, "operation cancelled")); }
    let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes))
        .map_err(|e| Error::caused(ErrorKind::Invalid, e))?;
    if decoder.is_animated() { return Err(Error::new(ErrorKind::Unsupported, "WebP animation is unsupported")); }
    let (width, height) = decoder.dimensions();
    super::check_dimensions(width, height)?;
    decoder.set_memory_limit(super::IMAGE_MEMORY_BYTES as usize);
    let metadata = read_metadata(&mut decoder)?;
    let has_alpha = decoder.has_alpha();
    let layout = if has_alpha { SampleLayout::Rgba8 } else { SampleLayout::Rgb8 };
    let size = decoder.output_buffer_size().ok_or_else(|| Error::new(ErrorKind::Limit, "WebP output size overflow"))?;
    let mut buffer = vec![0; size];
    #[cfg(target_arch = "x86_64")]
    let native = !has_alpha && decoder.is_lossy();
    #[cfg(not(target_arch = "x86_64"))]
    let native = false;
    if native {
        #[cfg(target_arch = "x86_64")]
        img_libwebp_sys::decode_vp8(vp8_payload(bytes)?, width, height, &mut buffer)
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

#[cfg(target_arch = "x86_64")]
fn vp8_payload(bytes: &[u8]) -> Result<&[u8], Error> {
    let invalid = |e| Error::caused(ErrorKind::Invalid, e);
    for chunk in webpkit::chunks(bytes).map_err(invalid)? {
        let chunk = chunk.map_err(invalid)?;
        if chunk.fourcc() == *b"VP8 " {
            return Ok(chunk.payload());
        }
    }
    Err(Error::new(ErrorKind::Invalid, "missing VP8 chunk"))
}

fn read_metadata(decoder: &mut image_webp::WebPDecoder<std::io::Cursor<&[u8]>>) -> Result<zencodec::Metadata, Error> {
    let icc = decoder.icc_profile().map_err(|e| Error::caused(ErrorKind::Invalid, e))?;
    let exif = decoder.exif_metadata().map_err(|e| Error::caused(ErrorKind::Invalid, e))?;
    let xmp = decoder.xmp_metadata().map_err(|e| Error::caused(ErrorKind::Invalid, e))?;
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

pub(crate) fn inspect_source(bytes: &[u8]) -> Result<(u32, u32, zencodec::Metadata), Error> {
    let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes))
        .map_err(|e| Error::caused(ErrorKind::Invalid, e))?;
    if decoder.is_animated() { return Err(Error::new(ErrorKind::Unsupported, "WebP animation is unsupported")); }
    let (width, height) = decoder.dimensions();
    super::check_dimensions(width, height)?;
    let metadata = read_metadata(&mut decoder)?;
    Ok((width, height, metadata))
}

fn encode_samples(image: &StillImage) -> (Cow<'_, [u8]>, usize) {
    let samples = image.sample_bytes();
    match (image.is_grayscale(), image.has_alpha()) {
        (false, true) => (samples, 4),
        (false, false) => (samples, 3),
        (true, true) => (Cow::Owned(samples.chunks_exact(2).flat_map(|px| [px[0], px[0], px[0], px[1]]).collect()), 4),
        (true, false) => (Cow::Owned(samples.iter().flat_map(|&g| [g, g, g]).collect()), 3),
    }
}

fn webkit_metadata(image: &StillImage) -> webpkit::Metadata {
    webpkit::Metadata::none()
        .with_icc_profile(image.metadata.icc_profile.as_deref().map(<[u8]>::to_vec))
        .with_exif(image.metadata.exif.as_deref().map(<[u8]>::to_vec))
        .with_xmp(image.metadata.xmp.as_deref().map(<[u8]>::to_vec))
}

fn webkit_effort(mode: EncodingMode, effort: Effort) -> webpkit::Effort {
    match (mode, effort) {
        (EncodingMode::Lossless, Effort::Fast) => webpkit::Effort::level(1),
        (EncodingMode::Lossless, Effort::Balanced) => webpkit::Effort::level(6),
        (EncodingMode::Lossless, Effort::Best) => webpkit::Effort::level(9),
        (EncodingMode::Quality(_), Effort::Fast) => webpkit::Effort::level(1),
        (EncodingMode::Quality(_), Effort::Balanced) => webpkit::Effort::AUTO,
        (EncodingMode::Quality(_), Effort::Best) => webpkit::Effort::level(9),
    }
}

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

fn encode_webkit(image: &StillImage, mode: EncodingMode, effort: Effort, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    if stop.is_cancelled() { return Err(Error::new(ErrorKind::Invalid, "operation cancelled")); }
    if image.bit_depth() != 8 { return Err(Error::new(ErrorKind::Unsupported, "WebP encoding requires eight-bit samples")); }
    let (width, height) = image.dimensions();
    let dims = webpkit::Dimensions::new(width, height)
        .map_err(|_| Error::new(ErrorKind::Limit, "WebP dimensions are outside 1..=16384"))?;
    let metadata = webkit_metadata(image);
    let webkit_effort = webkit_effort(mode, effort);
    let result = if mode == EncodingMode::Lossless && !image.is_grayscale() && !image.has_alpha() {
        webpkit::Encoder::lossless()
            .effort(webkit_effort)
            .metadata(metadata)
            .encode_rgb_ref(dims, &image.sample_bytes())
    } else {
        let packed = image.sample_bytes();
        let samples: Cow<'_, [u8]> = match (image.is_grayscale(), image.has_alpha()) {
            (false, true) => packed,
            (false, false) => Cow::Owned(packed.chunks_exact(3).flat_map(|px| [px[0], px[1], px[2], 255]).collect()),
            (true, true) => Cow::Owned(packed.chunks_exact(2).flat_map(|px| [px[0], px[0], px[0], px[1]]).collect()),
            (true, false) => Cow::Owned(packed.iter().flat_map(|&g| [g, g, g, 255]).collect()),
        };
        let reference = webpkit::ImageRef::new(dims, webpkit::PixelLayout::Rgba8, &samples)
            .map_err(|e| Error::new(ErrorKind::Invalid, e.to_string()))?;
        match mode {
            EncodingMode::Lossless => webpkit::Encoder::lossless()
                .effort(webkit_effort)
                .metadata(metadata)
                .encode_ref(reference),
            EncodingMode::Quality(quality) => webpkit::Encoder::lossy()
                .effort(webkit_effort)
                .quality((quality.value().round() as u8).clamp(0, 100))
                .metadata(metadata)
                .encode_ref(reference),
        }
    };
    result.map_err(|e| Error::new(ErrorKind::Encode, e.to_string()))
}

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

pub(super) fn encode(image: &StillImage, mode: EncodingMode, effort: Effort, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    let (width, height) = image.dimensions();
    let bytes = if width > 16_383 || height > 16_383 {
        encode_webkit(image, mode, effort, stop)?
    } else {
        encode_libwebp(image, mode, effort, stop)?
    };
    super::limits().check_output_size(bytes.len() as u64).map_err(|e| Error::caused(ErrorKind::Limit, e))?;
    Ok(bytes)
}

pub(crate) fn probe(image: &StillImage, stop: &crate::cancellation::Cancellation) -> Result<Vec<u8>, Error> {
    let (width, height) = image.dimensions();
    if width > 16_383 || height > 16_383 {
        return encode_webkit(image, EncodingMode::Lossless, Effort::Fast, stop);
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
