use std::{marker::PhantomData, mem::MaybeUninit, ptr::NonNull, slice};

use img::still::MAX_PIXELS;
use libwebp_sys::{
    VP8StatusCode, WEBP_CSP_MODE, WEBP_ENCODER_ABI_VERSION, WEBP_MUX_ABI_VERSION, WebPConfig,
    WebPConfigInitInternal, WebPConfigLosslessPreset, WebPData, WebPDecode, WebPDecoderConfig,
    WebPEncCSP, WebPEncode, WebPFree, WebPFreeDecBuffer, WebPGetEncoderVersion, WebPGetFeatures,
    WebPMemoryWrite, WebPMemoryWriter, WebPMemoryWriterClear, WebPMemoryWriterInit, WebPMux,
    WebPMuxAssemble, WebPMuxCreateInternal, WebPMuxDelete, WebPMuxError, WebPMuxGetChunk,
    WebPMuxSetChunk, WebPPicture, WebPPictureAlloc, WebPPictureFree, WebPPictureInitInternal,
    WebPPreset, WebPRGBABuffer, WebPValidateConfig, WebPYUVABuffer,
};

#[derive(Clone, Copy, Debug)]
pub(super) enum Setting {
    Lossy(u8),
    Lossless(u8),
}

#[derive(Clone, Copy)]
pub(super) enum Threading {
    Single,
    Default,
}

pub(super) fn check_version() -> Result<(), &'static str> {
    // SAFETY: The version query has no arguments or mutable state.
    if unsafe { WebPGetEncoderVersion() } == 0x010600 {
        Ok(())
    } else {
        Err("expected libwebp 1.6.0")
    }
}

pub(super) fn encode(
    input: &[u8],
    setting: Setting,
    threading: Threading,
    metadata: &webpkit::Metadata,
) -> Result<Vec<u8>, &'static str> {
    let config = config(setting, threading)?;
    let mut picture = read_picture(input, &config)?;
    let mut writer = MaybeUninit::uninit();
    // SAFETY: libwebp initializes the writer. Its address remains valid until WebPEncode returns.
    let bytes = unsafe {
        WebPMemoryWriterInit(writer.as_mut_ptr());
        let mut writer = Writer(writer.assume_init());
        picture.0.writer = Some(WebPMemoryWrite);
        picture.0.custom_ptr = (&mut writer.0 as *mut WebPMemoryWriter).cast();
        if WebPEncode(&config, &mut picture.0) == 0 || writer.0.mem.is_null() {
            return Err("libwebp encode failed");
        }
        slice::from_raw_parts(writer.0.mem, writer.0.size).to_vec()
    };
    if *metadata == webpkit::Metadata::none() {
        Ok(bytes)
    } else {
        copy_metadata(input, &bytes)
    }
}

fn config(setting: Setting, threading: Threading) -> Result<WebPConfig, &'static str> {
    let mut config = MaybeUninit::uninit();
    // SAFETY: The config is read only after successful initialization.
    unsafe {
        if WebPConfigInitInternal(
            config.as_mut_ptr(),
            WebPPreset::WEBP_PRESET_DEFAULT,
            75.0,
            WEBP_ENCODER_ABI_VERSION as _,
        ) == 0
        {
            return Err("libwebp encoder ABI mismatch");
        }
        let mut config = config.assume_init();
        match setting {
            Setting::Lossy(quality) => {
                config.method = 4;
                config.quality = f32::from(quality);
                config.alpha_quality = 100;
            }
            Setting::Lossless(level) => {
                if WebPConfigLosslessPreset(&mut config, i32::from(level)) == 0 {
                    return Err("invalid libwebp lossless level");
                }
            }
        }
        config.exact = 1;
        config.thread_level = i32::from(matches!(threading, Threading::Default));
        if WebPValidateConfig(&config) == 0 {
            return Err("invalid libwebp config");
        }
        Ok(config)
    }
}

fn read_picture(input: &[u8], config: &WebPConfig) -> Result<Picture, &'static str> {
    let mut decoder = WebPDecoderConfig::new().map_err(|_| "libwebp decoder ABI mismatch")?;
    let mut picture = MaybeUninit::uninit();
    // SAFETY: The decoder reads the live input slice. External planes belong to the
    // initialized picture and are sized by libwebp from the checked dimensions.
    unsafe {
        if WebPGetFeatures(input.as_ptr(), input.len(), &mut decoder.input)
            != VP8StatusCode::VP8_STATUS_OK
            || decoder.input.has_animation != 0
        {
            return Err("expected a still WebP image");
        }
        let (width, height) = (decoder.input.width, decoder.input.height);
        if !(1..=16_383).contains(&width)
            || !(1..=16_383).contains(&height)
            || width as u64 * height as u64 > MAX_PIXELS
        {
            return Err("input dimensions exceed the reference encoder's limits");
        }
        if WebPPictureInitInternal(picture.as_mut_ptr(), WEBP_ENCODER_ABI_VERSION as _) == 0 {
            return Err("libwebp picture ABI mismatch");
        }
        let mut picture = Picture(picture.assume_init());
        let p = &mut picture.0;
        let alpha = decoder.input.has_alpha != 0;
        p.width = width;
        p.height = height;
        p.use_argb = config.lossless;
        p.colorspace = if alpha { WebPEncCSP::WEBP_YUV420A } else { WebPEncCSP::WEBP_YUV420 };
        if WebPPictureAlloc(p) == 0 {
            return Err("libwebp could not allocate a picture");
        }

        let output = &mut decoder.output;
        output.is_external_memory = 1;
        if p.use_argb != 0 {
            output.colorspace = if cfg!(target_endian = "little") {
                WEBP_CSP_MODE::MODE_BGRA
            } else {
                WEBP_CSP_MODE::MODE_ARGB
            };
            output.u.RGBA = WebPRGBABuffer {
                rgba: p.argb.cast(),
                stride: p.argb_stride * 4,
                size: p.argb_stride as usize * 4 * height as usize,
            };
        } else {
            output.colorspace = if alpha { WEBP_CSP_MODE::MODE_YUVA } else { WEBP_CSP_MODE::MODE_YUV };
            let uv_size = ((height + 1) / 2) as usize * p.uv_stride as usize;
            output.u.YUVA = WebPYUVABuffer {
                y: p.y,
                u: p.u,
                v: p.v,
                a: p.a,
                y_stride: p.y_stride,
                u_stride: p.uv_stride,
                v_stride: p.uv_stride,
                a_stride: p.a_stride,
                y_size: height as usize * p.y_stride as usize,
                u_size: uv_size,
                v_size: uv_size,
                a_size: height as usize * p.a_stride as usize,
            };
        }
        let status = WebPDecode(input.as_ptr(), input.len(), &mut decoder);
        WebPFreeDecBuffer(&mut decoder.output);
        if status != VP8StatusCode::VP8_STATUS_OK {
            return Err("libwebp input decode failed");
        }
        Ok(picture)
    }
}

struct Picture(WebPPicture);

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: The owned picture was initialized once by libwebp.
        unsafe { WebPPictureFree(&mut self.0) };
    }
}

struct Writer(WebPMemoryWriter);

impl Drop for Writer {
    fn drop(&mut self) {
        // SAFETY: The owned writer was initialized once by libwebp.
        unsafe { WebPMemoryWriterClear(&mut self.0) };
    }
}

struct Mux<'a>(NonNull<WebPMux>, PhantomData<&'a [u8]>);

impl<'a> Mux<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self, &'static str> {
        let data = WebPData { bytes: bytes.as_ptr(), size: bytes.len() };
        // SAFETY: The mux borrows bytes, and its lifetime cannot exceed that slice.
        let ptr = unsafe { WebPMuxCreateInternal(&data, 0, WEBP_MUX_ABI_VERSION as _) };
        NonNull::new(ptr).map(|ptr| Self(ptr, PhantomData)).ok_or("libwebp mux creation failed")
    }
}

impl Drop for Mux<'_> {
    fn drop(&mut self) {
        // SAFETY: The mux pointer was allocated by WebPMuxCreateInternal.
        unsafe { WebPMuxDelete(self.0.as_ptr()) };
    }
}

fn copy_metadata(input: &[u8], bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    let source = Mux::new(input)?;
    let target = Mux::new(bytes)?;
    // SAFETY: The two muxes and their input slices remain live. SetChunk copies data.
    unsafe {
        for name in [c"ICCP", c"EXIF", c"XMP "] {
            let mut data = WebPData { bytes: std::ptr::null(), size: 0 };
            match WebPMuxGetChunk(source.0.as_ptr(), name.as_ptr(), &mut data) {
                WebPMuxError::WEBP_MUX_NOT_FOUND => {}
                WebPMuxError::WEBP_MUX_OK => {
                    if WebPMuxSetChunk(target.0.as_ptr(), name.as_ptr(), &data, 1)
                        != WebPMuxError::WEBP_MUX_OK
                    {
                        return Err("libwebp metadata copy failed");
                    }
                }
                _ => return Err("libwebp metadata read failed"),
            }
        }
        let mut result = WebPData { bytes: std::ptr::null(), size: 0 };
        if WebPMuxAssemble(target.0.as_ptr(), &mut result) != WebPMuxError::WEBP_MUX_OK
            || result.bytes.is_null()
        {
            return Err("libwebp metadata assembly failed");
        }
        let output = slice::from_raw_parts(result.bytes, result.size).to_vec();
        WebPFree(result.bytes.cast_mut().cast());
        Ok(output)
    }
}
