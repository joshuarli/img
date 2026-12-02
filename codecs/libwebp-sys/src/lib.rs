//! Ownership-safe bindings to the vendored libwebp encoder.

use std::{error::Error, ffi::{c_float, c_int, c_void}, fmt};

#[repr(C)]
struct ImgWebPChunk {
    data: *const u8,
    size: usize,
}

impl ImgWebPChunk {
    fn new(data: Option<&[u8]>) -> Self {
        match data {
            Some(data) => Self { data: data.as_ptr(), size: data.len() },
            None => Self { data: std::ptr::null(), size: 0 },
        }
    }
}

type ProgressCallback = unsafe extern "C" fn(c_int, *mut c_void) -> c_int;

#[repr(C)]
struct ImgWebPEncodeRequest {
    samples: *const u8,
    samples_size: usize,
    width: c_int,
    height: c_int,
    stride: c_int,
    channels: c_int,
    lossless: c_int,
    quality: c_float,
    method: c_int,
    lossless_level: c_int,
    exact: c_int,
    thread_level: c_int,
    alpha_quality: c_int,
    progress: Option<ProgressCallback>,
    progress_user_data: *mut c_void,
    icc: ImgWebPChunk,
    exif: ImgWebPChunk,
    xmp: ImgWebPChunk,
}

#[repr(C)]
struct ImgWebPSourceEncodeRequest {
    input: *const u8,
    input_size: usize,
    quality: c_float,
    method: c_int,
    exact: c_int,
    thread_level: c_int,
    alpha_quality: c_int,
    progress: Option<ProgressCallback>,
    progress_user_data: *mut c_void,
    icc: ImgWebPChunk,
    exif: ImgWebPChunk,
    xmp: ImgWebPChunk,
}

#[repr(C)]
struct ImgWebPBuffer {
    bytes: *mut u8,
    size: usize,
}

impl Default for ImgWebPBuffer {
    fn default() -> Self { Self { bytes: std::ptr::null_mut(), size: 0 } }
}

impl Drop for ImgWebPBuffer {
    fn drop(&mut self) {
        // SAFETY: the shim allocated any live pointer with WebPFree-compatible ownership.
        unsafe { img_webp_buffer_free(self) };
    }
}

unsafe extern "C" {
    fn img_webp_encoder_version() -> c_int;
    fn img_webp_decode_frame(input: *const u8, input_size: usize, output: *mut u8, output_size: usize, width: c_int, height: c_int, format: c_int, alpha: c_int) -> c_int;
    fn img_webp_encode(request: *const ImgWebPEncodeRequest, output: *mut ImgWebPBuffer) -> c_int;
    fn img_webp_encode_webp_lossy(request: *const ImgWebPSourceEncodeRequest, output: *mut ImgWebPBuffer) -> c_int;
    fn img_webp_buffer_free(buffer: *mut ImgWebPBuffer);
}

const IMG_WEBP_OK: c_int = 0;
const IMG_WEBP_INVALID_ARGUMENT: c_int = 1;
const IMG_WEBP_ABI_MISMATCH: c_int = 2;
const IMG_WEBP_INVALID_CONFIG: c_int = 3;
const IMG_WEBP_IMPORT_FAILED: c_int = 4;
const IMG_WEBP_ENCODE_FAILED: c_int = 5;
const IMG_WEBP_METADATA_FAILED: c_int = 6;
const IMG_WEBP_CANCELLED: c_int = 7;

/// Encoder operating point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Exact VP8L compression at a libwebp effort level from 0 through 9.
    Lossless { level: u8 },
    /// VP8 compression with a libwebp quality and method.
    Lossy { quality: f32, method: u8 },
}

/// Lossy operating point and encoder-wide controls for direct WebP input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LossySettings {
    /// libwebp quality factor in the inclusive range 0 through 100.
    pub quality: f32,
    /// libwebp search method in the inclusive range 0 through 6.
    pub method: u8,
    /// Preserve hidden RGB values under transparent pixels.
    pub exact: bool,
    /// Let libwebp use its internal worker threads.
    pub threaded: bool,
}

/// Encoder-wide controls shared by lossy and lossless operation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Compression mode.
    pub mode: Mode,
    /// Preserve hidden RGB values under transparent pixels.
    pub exact: bool,
    /// Let libwebp use its internal worker threads.
    pub threaded: bool,
}

/// Packed eight-bit input samples.
#[derive(Clone, Copy, Debug)]
pub enum Samples<'a> {
    /// Tightly packed RGB rows.
    Rgb(&'a [u8]),
    /// Tightly packed RGBA rows.
    Rgba(&'a [u8]),
}

impl<'a> Samples<'a> {
    fn channels(self) -> usize {
        match self { Self::Rgb(_) => 3, Self::Rgba(_) => 4 }
    }
    fn bytes(self) -> &'a [u8] {
        match self { Self::Rgb(bytes) | Self::Rgba(bytes) => bytes }
    }
}

/// Metadata chunks to embed in the output container.
#[derive(Clone, Copy, Debug, Default)]
pub struct Metadata<'a> {
    /// ICC profile bytes.
    pub icc: Option<&'a [u8]>,
    /// EXIF payload bytes.
    pub exif: Option<&'a [u8]>,
    /// XMP payload bytes.
    pub xmp: Option<&'a [u8]>,
}

/// Why encoding failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EncodeError {
    /// Input dimensions, stride or buffer length are invalid.
    InvalidInput,
    /// The vendored library ABI does not match its headers.
    AbiMismatch,
    /// The requested operating point is outside libwebp's accepted range.
    InvalidSettings,
    /// libwebp could not import or allocate its picture planes.
    ImportFailed,
    /// libwebp failed during entropy or bitstream encoding.
    EncodeFailed,
    /// libwebp could not attach the requested metadata chunks.
    MetadataFailed,
    /// The progress predicate requested cancellation.
    Cancelled,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "invalid libwebp input",
            Self::AbiMismatch => "libwebp encoder ABI mismatch",
            Self::InvalidSettings => "invalid libwebp encoder settings",
            Self::ImportFailed => "libwebp picture import failed",
            Self::EncodeFailed => "libwebp encode failed",
            Self::MetadataFailed => "libwebp metadata assembly failed",
            Self::Cancelled => "libwebp encode cancelled",
        })
    }
}

impl Error for EncodeError {}

/// Return the vendored libwebp version as its packed upstream integer.
pub fn encoder_version() -> i32 {
    // SAFETY: the version query has no arguments or mutable state.
    unsafe { img_webp_encoder_version() }
}

unsafe extern "C" fn progress<F: Fn(i32) -> bool + Sync>(percent: c_int, context: *mut c_void) -> c_int {
    // SAFETY: `context` is the `&F` that `encode` keeps alive for the whole call.
    let callback = unsafe { &*(context as *const F) };
    c_int::from(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| callback(percent))).unwrap_or_else(|_| std::process::abort()))
}

#[cfg(target_arch = "x86_64")]
pub fn decode_vp8(input: &[u8], width: u32, height: u32, output: &mut [u8]) -> Result<(), c_int> {
    decode_frame(input, width, height, output, 1, false)
}

/// Decode a VP8L chunk (header and payload) into a packed RGB or RGBA buffer.
///
/// # Errors
/// Returns a libwebp decoder status if the bitstream, dimensions, or buffer
/// do not match the requested output layout.
pub fn decode_vp8l(input: &[u8], width: u32, height: u32, output: &mut [u8], alpha: bool) -> Result<(), c_int> {
    decode_frame(input, width, height, output, 2, alpha)
}

fn decode_frame(input: &[u8], width: u32, height: u32, output: &mut [u8], format: c_int, alpha: bool) -> Result<(), c_int> {
    const VP8_STATUS_INVALID_PARAM: c_int = 2;
    let side = if format == 1 { 16_383 } else { 16_384 };
    if width == 0 || height == 0 || width > side || height > side
        || output.len() != width as usize * height as usize * if alpha { 4 } else { 3 } {
        return Err(VP8_STATUS_INVALID_PARAM);
    }
    // SAFETY: the slices remain live and the output length matches the validated layout.
    let status = unsafe {
        img_webp_decode_frame(input.as_ptr(), input.len(), output.as_mut_ptr(), output.len(),
            width as c_int, height as c_int, format, c_int::from(alpha))
    };
    if status == 0 { Ok(()) } else { Err(status) }
}

fn invalid<T>() -> Result<T, EncodeError> { Err(EncodeError::InvalidInput) }

fn output_result(status: c_int, output: ImgWebPBuffer) -> Result<Vec<u8>, EncodeError> {
    match status {
        IMG_WEBP_OK => {
            debug_assert!(!output.bytes.is_null());
            // SAFETY: the shim reports ownership and length of a contiguous encoded buffer.
            let bytes = unsafe { std::slice::from_raw_parts(output.bytes, output.size) }.to_vec();
            Ok(bytes)
        },
        IMG_WEBP_INVALID_ARGUMENT => Err(EncodeError::InvalidInput),
        IMG_WEBP_ABI_MISMATCH => Err(EncodeError::AbiMismatch),
        IMG_WEBP_INVALID_CONFIG => Err(EncodeError::InvalidSettings),
        IMG_WEBP_IMPORT_FAILED => Err(EncodeError::ImportFailed),
        IMG_WEBP_METADATA_FAILED => Err(EncodeError::MetadataFailed),
        IMG_WEBP_CANCELLED => Err(EncodeError::Cancelled),
        IMG_WEBP_ENCODE_FAILED => Err(EncodeError::EncodeFailed),
        _ => Err(EncodeError::EncodeFailed),
    }
}

/// Encode one still image. The input rows must be tightly packed.
///
/// # Errors
///
/// Returns [`EncodeError`] when the input shape, operating point, encoding or
/// metadata assembly fails, or when the progress predicate requests cancellation.
pub fn encode<F: Fn(i32) -> bool + Sync>(width: u32, height: u32, samples: Samples<'_>, settings: Settings, metadata: Metadata<'_>, progress_callback: Option<&F>) -> Result<Vec<u8>, EncodeError> {
    if width == 0 || height == 0 || width > 16_383 || height > 16_383 { return invalid(); }
    let channels = samples.channels();
    let pixels = usize::try_from(width).ok().and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)));
    let expected = pixels.and_then(|n| n.checked_mul(channels));
    if expected != Some(samples.bytes().len()) { return invalid(); }
    let (lossless, quality, method, lossless_level) = match settings.mode {
        Mode::Lossless { level } if level <= 9 => (1, 75.0, 4, c_int::from(level)),
        Mode::Lossy { quality, method } if quality.is_finite() && (0.0..=100.0).contains(&quality) && method <= 6 => (0, quality, c_int::from(method), 0),
        _ => return Err(EncodeError::InvalidSettings),
    };
    let mut raw = ImgWebPEncodeRequest {
        samples: samples.bytes().as_ptr(),
        samples_size: samples.bytes().len(),
        width: width as c_int,
        height: height as c_int,
        stride: (width as usize * channels) as c_int,
        channels: channels as c_int,
        lossless,
        quality,
        method,
        lossless_level,
        exact: c_int::from(settings.exact),
        thread_level: c_int::from(settings.threaded),
        alpha_quality: 100,
        progress: None,
        progress_user_data: std::ptr::null_mut(),
        icc: ImgWebPChunk::new(metadata.icc),
        exif: ImgWebPChunk::new(metadata.exif),
        xmp: ImgWebPChunk::new(metadata.xmp),
    };
    if let Some(callback) = progress_callback {
        raw.progress = Some(progress::<F>);
        raw.progress_user_data = (callback as *const F).cast_mut().cast();
    }
    let mut output = ImgWebPBuffer::default();
    // SAFETY: `samples` and metadata outlive this synchronous call, the request and output
    // pointers are valid, and the shim retains no pointers after returning.
    let status = unsafe { img_webp_encode(&raw, &mut output) };
    output_result(status, output)
}

/// Re-encode a still WebP bitstream through its native YUV planes without an RGB round trip.
///
/// # Errors
///
/// Returns [`EncodeError`] when the input is not a valid still WebP image,
/// the operating point is invalid, encoding or metadata assembly fails, or
/// the progress predicate requests cancellation.
pub fn encode_webp_lossy<F: Fn(i32) -> bool + Sync>(input: &[u8], settings: LossySettings, metadata: Metadata<'_>, progress_callback: Option<&F>) -> Result<Vec<u8>, EncodeError> {
    if input.is_empty() { return invalid(); }
    if !settings.quality.is_finite() || !(0.0..=100.0).contains(&settings.quality) || settings.method > 6 {
        return Err(EncodeError::InvalidSettings);
    }
    let mut raw = ImgWebPSourceEncodeRequest {
        input: input.as_ptr(),
        input_size: input.len(),
        quality: settings.quality,
        method: c_int::from(settings.method),
        exact: c_int::from(settings.exact),
        thread_level: c_int::from(settings.threaded),
        alpha_quality: 100,
        progress: None,
        progress_user_data: std::ptr::null_mut(),
        icc: ImgWebPChunk::new(metadata.icc),
        exif: ImgWebPChunk::new(metadata.exif),
        xmp: ImgWebPChunk::new(metadata.xmp),
    };
    if let Some(callback) = progress_callback {
        raw.progress = Some(progress::<F>);
        raw.progress_user_data = (callback as *const F).cast_mut().cast();
    }
    let mut output = ImgWebPBuffer::default();
    // SAFETY: `input` and metadata outlive this synchronous call, the request and output
    // pointers are valid, and the shim retains no pointers after returning.
    let status = unsafe { img_webp_encode_webp_lossy(&raw, &mut output) };
    output_result(status, output)
}

#[cfg(test)]
mod tests {
    use super::{encode, encode_webp_lossy, encoder_version, EncodeError, LossySettings, Metadata, Mode, Samples, Settings};

    #[test]
    fn cancellation_stops_encoding() {
        let rgba = vec![128u8; 64 * 64 * 4];
        let stop = |_| false;
        let error = encode(64, 64, Samples::Rgba(&rgba), Settings { mode: Mode::Lossy { quality: 75.0, method: 4 }, exact: true, threaded: false }, Metadata::default(), Some(&stop)).unwrap_err();
        assert_eq!(error, EncodeError::Cancelled);
    }

    #[test]
    fn webp_source_reencode_is_deterministic() {
        let rgb: Vec<u8> = (0..32 * 32 * 3).map(|i| ((i * 17) % 251) as u8).collect();
        let source = encode(32, 32, Samples::Rgb(&rgb), Settings { mode: Mode::Lossy { quality: 75.0, method: 4 }, exact: false, threaded: false }, Metadata::default(), None::<&fn(i32) -> bool>).unwrap();
        let settings = LossySettings { quality: 75.0, method: 4, exact: false, threaded: false };
        let first = encode_webp_lossy(&source, settings, Metadata::default(), None::<&fn(i32) -> bool>).unwrap();
        let second = encode_webp_lossy(&source, settings, Metadata::default(), None::<&fn(i32) -> bool>).unwrap();
        assert!(!first.is_empty());
        assert_eq!(first, second);
    }

    #[test]
    fn vendored_encoder_is_libwebp_1_6() {
        assert_eq!(encoder_version(), 0x010600);
    }
}
