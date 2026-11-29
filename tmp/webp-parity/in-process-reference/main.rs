use libwebp_sys::*;
use std::{env, fs, mem::MaybeUninit, path::Path, ptr, slice};

fn main() {
    let args: Vec<_> = env::args().collect();
    if args[1] == "optimize" {
        let source = fs::read(&args[2]).unwrap();
        let target: f64 = args[3].parse().unwrap();
        let winner = optimize(&source, target, args[4] == "default");
        img::publication::publish(&winner,
            img::publication::Destination::New(Path::new(&args[5])), None).unwrap();
        return;
    }
    let input = fs::read(&args[1]).unwrap();
    let encoded = encode(&input, &args[2], args[3] == "default", args.get(5).is_some_and(|value| value == "metadata"));
    fs::write(&args[4], encoded).unwrap();
}

fn optimize(source: &[u8], target: f64, multithreaded: bool) -> Vec<u8> {
    let image = img::still::StillImage::decode(source).unwrap();
    let metadata = webpkit::read_metadata(source).unwrap();
    let reference = img::perceptual::PerceptualReference::new(&image).unwrap();
    let mut winner: Option<Vec<u8>> = None;
    for setting in ["q0", "q25", "q50", "q75", "q95", "q100", "z1", "z6", "z9"] {
        let encoded = encode(source, setting, multithreaded, true);
        if encoded.len() >= source.len()
            || !webpkit::read_metadata(&encoded).is_ok_and(|candidate| candidate == metadata) {
            continue;
        }
        if setting.starts_with('z') && !img::still::StillImage::decode(&encoded).is_ok_and(|candidate| {
            img::optimizer::samples_equal(&image, &candidate)
        }) {
            continue;
        }
        if !reference.score_encoded(&encoded).is_ok_and(|score| score >= target) {
            continue;
        }
        if winner.as_ref().is_none_or(|current| encoded.len() < current.len()) {
            winner = Some(encoded);
        }
    }
    winner.unwrap_or_else(|| source.to_vec())
}

fn encode(input: &[u8], setting: &str, multithreaded: bool, metadata: bool) -> Vec<u8> {
    let encoded = unsafe {
        assert_eq!(WebPGetEncoderVersion(), 0x010600);
        let mut config = MaybeUninit::uninit();
        assert_ne!(WebPConfigInitInternal(config.as_mut_ptr(), WebPPreset::WEBP_PRESET_DEFAULT,
            75.0, WEBP_ENCODER_ABI_VERSION as _), 0);
        let mut config = config.assume_init();
        let (mode, setting) = setting.split_at(1);
        let setting: i32 = setting.parse().unwrap();
        match mode {
            "z" => assert_ne!(WebPConfigLosslessPreset(&mut config, setting), 0),
            "q" => {
                config.method = 4;
                config.quality = setting as f32;
                config.alpha_quality = 100;
            }
            _ => unreachable!(),
        }
        config.exact = 1;
        config.thread_level = i32::from(multithreaded);
        assert_ne!(WebPValidateConfig(&config), 0);

        let mut picture = MaybeUninit::uninit();
        assert_ne!(WebPPictureInitInternal(picture.as_mut_ptr(), WEBP_ENCODER_ABI_VERSION as _), 0);
        let mut picture = picture.assume_init();
        let mut decoder = WebPDecoderConfig::new().unwrap();
        assert_eq!(WebPGetFeatures(input.as_ptr(), input.len(), &mut decoder.input),
            VP8StatusCode::VP8_STATUS_OK);
        assert_eq!(decoder.input.has_animation, 0);
        let (width, height) = (decoder.input.width, decoder.input.height);
        assert!((1..=16_383).contains(&width) && (1..=16_383).contains(&height));
        assert!(width as u64 * height as u64 <= 16_777_216);
        let alpha = decoder.input.has_alpha != 0;
        picture.width = width;
        picture.height = height;
        picture.use_argb = config.lossless;
        picture.colorspace = if alpha { WebPEncCSP::WEBP_YUV420A } else { WebPEncCSP::WEBP_YUV420 };
        assert_ne!(WebPPictureAlloc(&mut picture), 0);

        let output = &mut decoder.output;
        output.is_external_memory = 1;
        if picture.use_argb != 0 {
            output.colorspace = if cfg!(target_endian = "little") {
                WEBP_CSP_MODE::MODE_BGRA
            } else {
                WEBP_CSP_MODE::MODE_ARGB
            };
            output.u.RGBA = WebPRGBABuffer {
                rgba: picture.argb.cast(),
                stride: picture.argb_stride * 4,
                size: picture.argb_stride as usize * 4 * height as usize,
            };
        } else {
            output.colorspace = if alpha { WEBP_CSP_MODE::MODE_YUVA } else { WEBP_CSP_MODE::MODE_YUV };
            let uv_size = ((height + 1) / 2) as usize * picture.uv_stride as usize;
            output.u.YUVA = WebPYUVABuffer {
                y: picture.y, u: picture.u, v: picture.v, a: picture.a,
                y_stride: picture.y_stride, u_stride: picture.uv_stride, v_stride: picture.uv_stride,
                a_stride: picture.a_stride, y_size: height as usize * picture.y_stride as usize,
                u_size: uv_size, v_size: uv_size, a_size: height as usize * picture.a_stride as usize,
            };
        }
        let decoded = WebPDecode(input.as_ptr(), input.len(), &mut decoder);
        WebPFreeDecBuffer(&mut decoder.output);
        assert_eq!(decoded, VP8StatusCode::VP8_STATUS_OK);
        let mut writer = MaybeUninit::uninit();
        WebPMemoryWriterInit(writer.as_mut_ptr());
        let mut writer = writer.assume_init();
        picture.writer = Some(WebPMemoryWrite);
        picture.custom_ptr = (&mut writer as *mut WebPMemoryWriter).cast();
        let success = WebPEncode(&config, &mut picture);
        WebPPictureFree(&mut picture);
        assert_ne!(success, 0, "{:?}", picture.error_code);
        let encoded = slice::from_raw_parts(writer.mem, writer.size).to_vec();
        WebPMemoryWriterClear(&mut writer);
        encoded
    };
    if metadata {
        copy_metadata(input, encoded)
    } else {
        encoded
    }
}

fn copy_metadata(input: &[u8], bytes: Vec<u8>) -> Vec<u8> {
    unsafe {
        let input = WebPData { bytes: input.as_ptr(), size: input.len() };
        let output = WebPData { bytes: bytes.as_ptr(), size: bytes.len() };
        let source = WebPMuxCreateInternal(&input, 0, WEBP_MUX_ABI_VERSION as _);
        let target = WebPMuxCreateInternal(&output, 0, WEBP_MUX_ABI_VERSION as _);
        assert!(!source.is_null() && !target.is_null());
        let mut copied = false;
        for name in [c"ICCP", c"EXIF", c"XMP "] {
            let mut data = WebPData { bytes: ptr::null(), size: 0 };
            let status = WebPMuxGetChunk(source, name.as_ptr(), &mut data);
            match status {
                WebPMuxError::WEBP_MUX_NOT_FOUND => {}
                WebPMuxError::WEBP_MUX_OK => {
                    assert_eq!(WebPMuxSetChunk(target, name.as_ptr(), &data, 0),
                        WebPMuxError::WEBP_MUX_OK);
                    copied = true;
                }
                other => panic!("metadata chunk read failed: {other:?}"),
            }
        }
        let bytes = if copied {
            let mut assembled = WebPData { bytes: ptr::null(), size: 0 };
            assert_eq!(WebPMuxAssemble(target, &mut assembled), WebPMuxError::WEBP_MUX_OK);
            let result = slice::from_raw_parts(assembled.bytes, assembled.size).to_vec();
            WebPFree(assembled.bytes.cast_mut().cast());
            result
        } else {
            bytes
        };
        WebPMuxDelete(target);
        WebPMuxDelete(source);
        bytes
    }
}
