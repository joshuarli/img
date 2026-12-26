mod common;
mod native_avif {
    use std::{fs, process::Command};
    fn decode_planes(bytes: &[u8], grain: bool) -> (Vec<u8>, usize, usize, usize, bool) {
        let scratch = super::common::Scratch::new("native-avif");
        let input = scratch.0.join("input.obu"); let output = scratch.0.join("output.yuv"); let helper = scratch.0.join("native");
        fs::write(&input, super::avif_raw::primary_data(bytes)).unwrap();
        let flags = Command::new("pkg-config").args(["--cflags", "--libs", "dav1d"]).output().unwrap();
        assert!(flags.status.success(), "{}", String::from_utf8_lossy(&flags.stderr));
        let mut cc = Command::new("cc"); cc.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/benchmarks/codecs/avif/test-native.c"));
        cc.args(std::str::from_utf8(&flags.stdout).unwrap().split_whitespace()).arg("-o").arg(&helper);
        let build = cc.output().unwrap(); assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
        let run = Command::new(helper).arg(input).arg(&output).arg(if grain { "1" } else { "0" }).output().unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let data = fs::read(output).unwrap();
        let number = |at| u32::from_ne_bytes(data[at..at+4].try_into().unwrap()) as usize;
        let (w,h,layout,full) = (number(0),number(4),number(8),number(12)!=0);
        (data[16..].to_vec(),w,h,layout,full)
    }
    fn rgb(bytes: &[u8], grain: bool, matrix: yuvutils_rs::YuvStandardMatrix) -> Vec<u8> {
        let (data,w,h,layout,full) = decode_planes(bytes,grain);
        let cw=if layout==3 {w} else {w.div_ceil(2)}; let ch=if layout==1 {h.div_ceil(2)} else {h};
        let (y,uv)=data.split_at(w*h); let (u,v)=uv.split_at(cw*ch);
        let image=yuvutils_rs::YuvPlanarImage {y_plane:y,y_stride:w as u32,u_plane:u,u_stride:cw as u32,v_plane:v,v_stride:cw as u32,width:w as u32,height:h as u32};
        let range=if full {yuvutils_rs::YuvRange::Full} else {yuvutils_rs::YuvRange::Limited};
        let mut rgb=vec![0;w*h*3];
        match layout {1=>yuvutils_rs::yuv420_to_rgb(&image,&mut rgb,(w*3) as u32,range,matrix),2=>yuvutils_rs::yuv422_to_rgb(&image,&mut rgb,(w*3) as u32,range,matrix),3=>yuvutils_rs::yuv444_to_rgb(&image,&mut rgb,(w*3) as u32,range,matrix),_=>panic!("unsupported layout")}.unwrap();
        rgb
    }
    pub fn decode(bytes: &[u8]) -> Vec<u8> { rgb(bytes,true,yuvutils_rs::YuvStandardMatrix::Bt601) }
    pub fn grain_fixture(bytes: &[u8], grain: bool) -> Vec<u8> { rgb(bytes,grain,yuvutils_rs::YuvStandardMatrix::Bt709) }
}
#[path="support/avif_raw.rs"] mod avif_raw;

use img::still::{Effort, EncodingMode, Format, Quality, SampleLayout, StillImage};

fn mode() -> EncodingMode { EncodingMode::Quality(Quality::new(80.0).unwrap()) }

#[test]
fn avif_still_is_eight_bit_and_has_independent_native_decoder_proof() {
    let image = StillImage::from_rgb8(48, 32, common::pixels(48, 32)).unwrap();
    for quality in [0.0, 80.0, 100.0] {
        let bytes = image.encode(Format::Avif, EncodingMode::Quality(Quality::new(quality).unwrap()), Effort::Fast).unwrap();
        check_native(&bytes);
    }
}

fn check_native(bytes: &[u8]) {
    let header = img::still::describe(bytes).unwrap();
    assert_eq!(header.bit_depth, Some(8));
    assert!(!header.grid); assert!(!header.animation);
    let decoded = StillImage::decode(bytes).unwrap();
    assert_eq!(decoded.dimensions(), (48, 32));
    assert_eq!(decoded.bit_depth(), 8);
    let reference=native_avif::decode(bytes);
    let pixels = decoded.samples();
    assert_eq!(reference.len(), pixels.len());
    assert!(reference.iter().zip(pixels).all(|(&a, b)| a.abs_diff(b) <= 3));
}

#[test]
fn film_grain_is_in_displayed_samples_and_lossless_output() {
    let bytes=include_bytes!("files/generated/film-grain.avif");
    let displayed=native_avif::grain_fixture(bytes,true);let ungrained=native_avif::grain_fixture(bytes,false);
    assert!(displayed.iter().zip(&ungrained).filter(|(a,b)|a!=b).count()>1000);
    let decoded=StillImage::decode(bytes).unwrap().samples();
    assert!(displayed.iter().zip(&decoded).all(|(a,b)|a.abs_diff(*b)<=3));
    let output=img::optimizer::process(bytes,img::optimizer::Request {operation:img::optimizer::Operation::Convert(Format::Webp),fidelity:img::optimizer::Fidelity::Lossless,effort:Effort::Fast,..Default::default()}).unwrap();
    assert_eq!(StillImage::decode(&output.bytes).unwrap().samples(),decoded);
}

#[test]
fn yuv_avif_to_png_signals_full_range_rgb() {
    let bytes=include_bytes!("files/generated/film-grain.avif");
    let source=StillImage::decode(bytes).unwrap();
    let output=img::optimizer::process(bytes,img::optimizer::Request {operation:img::optimizer::Operation::Convert(Format::Png),fidelity:img::optimizer::Fidelity::Lossless,effort:Effort::Fast,..Default::default()}).unwrap();
    let header=img::still::describe(&output.bytes).unwrap();assert_eq!(header.cicp,Some([1,13,0,1]));
    let decoded=StillImage::decode(&output.bytes).unwrap();assert_eq!(decoded.samples(),source.samples());decoded.prepare().unwrap();
}

#[test]
fn unverified_alpha_lossless_precision_and_gray_are_explicitly_refused() {
    let rgba: Vec<_> = (0..32 * 24).flat_map(|i| [80, 120, 160, (i % 256) as u8]).collect();
    let image = StillImage::from_samples(32, 24, SampleLayout::Rgba8, rgba).unwrap();
    assert!(image.encode(Format::Avif, mode(), Effort::Fast).unwrap_err().to_string().contains("alpha"));
    assert!(image.encode(Format::Avif, EncodingMode::Lossless, Effort::Fast).is_err());
    for layout in [SampleLayout::Gray8, SampleLayout::Gray16] {
        let samples = vec![0; if layout == SampleLayout::Gray8 { 64 } else { 128 }];
        let image = StillImage::from_samples(8, 8, layout, samples).unwrap();
        assert!(image.encode(Format::Avif, mode(), Effort::Fast).is_err());
    }
    let rgb16: Vec<_> = (0..8 * 8 * 3).flat_map(|i| (i as u16).to_ne_bytes()).collect();
    let image = StillImage::from_samples(8, 8, SampleLayout::Rgb16, rgb16).unwrap();
    let error = image.encode(Format::Avif, mode(), Effort::Fast).err().unwrap();
    assert_eq!(error.kind(), img::still::ErrorKind::Unsupported);
    assert!(error.to_string().contains("eight-bit"), "{error}");
}

#[test]
fn high_depth_and_animation_are_refused_from_real_containers() {
    let ten_bit = include_bytes!("files/generated/ten-bit.avif");
    let error = StillImage::decode(ten_bit).err().unwrap();
    assert!(error.to_string().contains("eight-bit"), "{error}");
    let animation = include_bytes!("files/generated/animation.avif");
    let error = StillImage::decode(animation).err().unwrap();
    assert!(error.to_string().contains("animation"), "{error}");
}

#[test]
fn real_grid_container_is_refused_without_decoding_tiles() {
    let image = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap();
    let bytes = image.encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let tile = avif_raw::primary_data(&bytes);
    let av1 = avif_raw::av1c_fields(&bytes);
    let mut grid = zenavif_serialize::grid::GridImage::new();
    let mut config = zenavif_serialize::Av1CBox::default();
    config.seq_profile = av1.profile; config.seq_level_idx_0 = av1.level; config.seq_tier_0 = av1.tier;
    config.chroma_subsampling_x = av1.chroma_subsampling_x; config.chroma_subsampling_y = av1.chroma_subsampling_y;
    config.chroma_sample_position = av1.chroma_sample_position;
    grid.set_color_config(config);
    let bytes = grid.serialize(1, 2, 32, 16, 16, 16, &[&tile, &tile], None).unwrap();
    assert!(StillImage::decode(&bytes).err().unwrap().to_string().contains("grid"));
    let header=img::still::describe(&bytes).unwrap();assert_eq!((header.width,header.height),(32,16));
}

#[test]
fn multiple_still_temporal_units_are_not_silently_truncated() {
    let image=StillImage::from_rgb8(16,16,common::pixels(16,16)).unwrap();let bytes=image.encode(Format::Avif,mode(),Effort::Fast).unwrap();let data=avif_raw::primary_data(&bytes);
    let mut combined=data.clone();combined.extend_from_slice(&data);let config=avif_raw::av1c_fields(&bytes);
    let mut serializer=zenavif_serialize::Aviffy::new();serializer.set_chroma_subsampling((config.chroma_subsampling_x,config.chroma_subsampling_y)).set_seq_profile(config.profile);
    let bytes=serializer.to_vec(&combined,None,16,16,8);let header=img::still::describe(&bytes).unwrap();assert!(!header.animation);assert!(avif_raw::still_picture(&bytes));
    assert!(StillImage::decode(&bytes).is_err(),"multiple temporal units must not return only the first frame");
}

#[test]
fn header_inspection_exposes_transforms_and_unvalidated_hdr_is_refused() {
    let image=StillImage::from_rgb8(16,16,common::pixels(16,16)).unwrap();let original=image.encode(Format::Avif,mode(),Effort::Fast).unwrap();let data=avif_raw::primary_data(&original);let config=avif_raw::av1c_fields(&original);
    for kind in 0..3 {
        let mut serializer=zenavif_serialize::Aviffy::new();serializer.set_chroma_subsampling((config.chroma_subsampling_x,config.chroma_subsampling_y)).set_seq_profile(config.profile);
        if kind==0 {serializer.set_content_light_level(1000,400);} else if kind==1 {serializer.set_pixel_aspect_ratio(2,1);} else {serializer.set_rotation(1).set_mirror(1);}
        let bytes=serializer.to_vec(&data,None,16,16,8);
        assert!(StillImage::decode(&bytes).is_err(),"unvalidated HDR, nonsquare pixels or container transforms must not lose their interpretation");
        let header=img::still::describe(&bytes).unwrap();
        match kind {0=>assert!(header.hdr_metadata),1=>assert_eq!(header.pixel_aspect_ratio,Some([2,1])),_=>{assert_eq!(header.rotation_ccw_degrees,Some(90));assert_eq!(header.mirror_axis,Some(1));}}
    }
}

#[test]
fn bitstream_and_container_hdr_metadata_are_reported_and_refused() {
    let image=StillImage::from_rgb8(16,16,common::pixels(16,16)).unwrap();let original=image.encode(Format::Avif,mode(),Effort::Fast).unwrap();
    StillImage::decode(&original).unwrap();let data=avif_raw::primary_data(&original);let config=avif_raw::av1c_fields(&original);
    let mut at=0;let insert=loop {
        let header=data[at];at+=1;if header&4!=0 {at+=1;}assert_ne!(header&2,0);
        let mut size=0usize;let mut shift=0;loop {let byte=data[at];at+=1;size|=((byte&127) as usize)<<shift;if byte&128==0 {break;}shift+=7;}
        at+=size;if (header>>3)&15==1 {break at;}
    };
    for kind in 0..4 {
        let mut stream=data.to_vec();
        if kind<2 {
            let obu=if kind==0 {vec![0x2a,6,1,3,0xe8,1,0x90,0x80]} else {let mut obu=vec![0x2a,26,2];obu.extend_from_slice(&[0;24]);obu.push(0x80);obu};
            stream.splice(insert..insert,obu);
        }
        let mut serializer=zenavif_serialize::Aviffy::new();serializer.set_chroma_subsampling((config.chroma_subsampling_x,config.chroma_subsampling_y)).set_seq_profile(config.profile);
        if kind==2 {serializer.set_content_light_level(1000,400);} else if kind==3 {serializer.set_mastering_display([(100,200);3],(100,200),10000,1);}
        let bytes=serializer.to_vec(&stream,None,16,16,8);
        assert!(img::still::describe(&bytes).unwrap().hdr_metadata,"kind {kind}");
        let error=StillImage::decode(&bytes).err().unwrap();assert!(error.to_string().contains("HDR"),"kind {kind}: {error}");
    }
}

#[test]
fn nclx_full_range_flag_is_the_high_bit_and_reserved_bits_are_ignored() {
    let bytes=include_bytes!("files/generated/film-grain.avif");
    let flags=bytes.windows(8).position(|w|w==b"colrnclx").unwrap()+14;
    for (byte,full_range) in [(0x80,1),(0xff,1),(0x7f,0),(0x00,0)] {
        let mut patched=bytes.to_vec();patched[flags]=byte;
        assert_eq!(img::still::describe(&patched).unwrap().cicp.unwrap()[3],full_range,"flags byte {byte:#04x}");
    }
}

#[test]
fn encoded_avif_signals_full_range_srgb_444_and_matches_native_at_each_effort() {
    let image = StillImage::from_rgb8(48, 32, common::pixels(48, 32)).unwrap();
    for effort in [Effort::Fast, Effort::Balanced, Effort::Best] {
        let bytes = image.encode(Format::Avif, mode(), effort).unwrap();
        assert_eq!(img::still::describe(&bytes).unwrap().cicp, Some([1, 13, 6, 1]));
        let at = bytes.windows(8).position(|w| w == b"colrnclx").unwrap();
        assert_eq!(&bytes[at + 8..at + 15], &[0, 1, 0, 13, 0, 6, 0x80]);
        let config = avif_raw::av1c_fields(&bytes);
        assert!(!config.high_bitdepth && !config.chroma_subsampling_x && !config.chroma_subsampling_y);
        check_native(&bytes);
    }
}

#[test]
fn avif_exif_round_trips_and_unrepresentable_metadata_is_refused() {
    let image = StillImage::from_rgb8(8, 8, common::pixels(8, 8)).unwrap();
    let base = image.encode(Format::Jpeg, mode(), Effort::Fast).unwrap();
    let exif = b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    for (marker, payload) in [
        (0xe1, [b"Exif\0\0".as_slice(), exif].concat()),
        (0xe1, [b"http://ns.adobe.com/xap/1.0/\0".as_slice(), b"<xmp/>"].concat()),
        (0xe2, [b"ICC_PROFILE\0\x01\x01".as_slice(), b"not srgb"].concat()),
    ] {
        let mut input = base[..2].to_vec();
        input.extend_from_slice(&[255, marker]);
        input.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
        input.extend_from_slice(&payload);
        input.extend_from_slice(&base[2..]);
        let tagged = StillImage::decode(&input).unwrap();
        let output = tagged.encode(Format::Avif, mode(), Effort::Fast);
        if marker == 0xe1 && payload.starts_with(b"Exif") {
            let output = output.unwrap();
            assert!(img::still::describe(&output).unwrap().exif);
            // The samples are turned instead, so the tag says that nothing is left to turn.
            let mut upright = exif.to_vec();
            upright[18] = 1;
            assert!(output.windows(exif.len()).any(|window| window == upright));
            let jpeg = StillImage::decode(&output).unwrap().encode(Format::Jpeg, mode(), Effort::Fast).unwrap();
            assert!(jpeg.windows(exif.len()).any(|window| window == upright));
        } else {
            assert!(output.is_err());
        }
    }
}

/// AVIF readers ignore the orientation in EXIF, so the samples themselves have to be the picture as it is shown.
#[test]
fn a_turned_photo_is_upright_in_avif_for_readers_that_ignore_exif() {
    use img::optimizer::{process, Fidelity, MetadataPolicy, Operation, Request};
    // Red, green, blue and white quarters, so that every orientation shows a different picture.
    let corner = |x: u32, y: u32| match (x < 24, y < 16) { (true, true) => [230u8, 20, 20], (false, true) => [20, 200, 20], (true, false) => [20, 20, 230], (false, false) => [240; 3] };
    let pixels: Vec<u8> = (0..32).flat_map(|y| (0..48).flat_map(move |x| corner(x, y))).collect();
    let jpeg = StillImage::from_rgb8(48, 32, pixels).unwrap().encode(Format::Jpeg, mode(), Effort::Fast).unwrap();
    // The stored corner (top left, top right, bottom left, bottom right as 0 to 3) that is shown in each corner.
    let shown = [[0, 1, 2, 3], [1, 0, 3, 2], [3, 2, 1, 0], [2, 3, 0, 1], [0, 2, 1, 3], [2, 0, 3, 1], [3, 1, 2, 0], [1, 3, 0, 2]];
    let colors = [corner(0, 0), corner(47, 0), corner(0, 31), corner(47, 31)];
    for orientation in 1..=8u8 {
        let mut exif = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\0\0\0\0\0\0\0".to_vec();
        exif[25] = orientation;
        let source = [&jpeg[..2], &[0xff, 0xe1, 0, exif.len() as u8 + 2], &exif, &jpeg[2..]].concat();
        let request = Request { effort: Effort::Fast, ..Request::default() };
        for request in [
            Request { operation: Operation::Convert(Format::Avif), fidelity: Fidelity::Quality(Quality::new(90.0).unwrap()), ..request },
            Request { operation: Operation::Convert(Format::Avif), ..request },
            Request { operation: Operation::Convert(Format::Avif), metadata: MetadataPolicy::Strip, ..request },
        ] {
            let output = process(&source, request).unwrap();
            let header = img::still::describe(&output.bytes).unwrap();
            assert_eq!((output.format, header.orientation, header.exif), (Format::Avif, 1, request.metadata == MetadataPolicy::Keep), "{orientation}");
            let decoded = StillImage::decode(&output.bytes).unwrap();
            let (width, height) = decoded.dimensions();
            assert_eq!((width, height), if orientation >= 5 { (32, 48) } else { (48, 32) }, "{orientation}");
            let samples = decoded.samples();
            for (at, stored) in [(2, 2), (width - 3, 2), (2, height - 3), (width - 3, height - 3)].into_iter().zip(shown[orientation as usize - 1]) {
                let pixel = &samples[((at.1 * width + at.0) * 3) as usize..][..3];
                assert!(pixel.iter().zip(colors[stored]).all(|(&a, b)| a.abs_diff(b) < 40), "{orientation} at {at:?}: {pixel:?}");
            }
        }
    }
}

#[test]
fn libavif_invalid_metadata_returns_error() {
    let result = libavif_sys::encode(8, 8, &common::pixels(8, 8), 8, 80, 1, Some(b"not exif"));
    assert!(result.is_err());
}

#[test]
fn fractional_quality_reaches_quantizers_between_integer_qualities() {
    let image=StillImage::from_rgb8(64,48,common::pixels(64,48)).unwrap();
    let encode=|q:f32|image.encode(Format::Avif,EncodingMode::Quality(Quality::new(q).unwrap()),Effort::Fast).unwrap();
    let (low,middle,high)=(encode(90.0),encode(90.5),encode(91.0));
    assert_ne!(middle,low); assert_ne!(middle,high);
    assert!(low.len()<=middle.len() && middle.len()<=high.len());
    assert_eq!(encode(90.1),low);
}

#[test]
fn libaom_row_threads_encode_identically_for_every_count_above_one() {
    let (width, height) = (640, 448);
    let pixels = common::pixels(width, height);
    let encode = |threads| libavif_sys::encode(width, height, &pixels, 8, 60, threads, None).unwrap();
    let two = encode(2);
    assert_eq!(encode(3), two);
    assert_eq!(encode(4), two);
}

/// Rewrites the primary item's `iloc` entry as `extents` copies of (offset 0, whole file) and pads the file
/// with a `free` box to `file_len`, so every extent fits the file but their sum is `extents * file_len`.
fn overlapping_extents(valid: &[u8], extents: usize, file_len: usize) -> Vec<u8> {
    let be32 = |at: usize| u32::from_be_bytes(valid[at..at + 4].try_into().unwrap()) as usize;
    let mut top = 0;
    while &valid[top + 4..top + 8] != b"meta" { top += be32(top); }
    let meta_end = top + be32(top);
    let mut child = top + 12;
    while &valid[child + 4..child + 8] != b"iloc" { child += be32(child); }
    let item_id = &valid[child + 16..child + 18];
    let iloc_end = child + be32(child);
    let mut iloc = Vec::new();
    iloc.extend_from_slice(b"\0\0\0\0iloc\0\0\0\0\x44\0\0\x01");
    iloc.extend_from_slice(item_id);
    iloc.extend_from_slice(&[0, 0]);
    iloc.extend_from_slice(&(extents as u16).to_be_bytes());
    for _ in 0..extents { iloc.extend_from_slice(&[0; 4]); iloc.extend_from_slice(&(file_len as u32).to_be_bytes()); }
    let iloc_len = iloc.len() as u32;
    iloc[..4].copy_from_slice(&iloc_len.to_be_bytes());
    let mut out = valid[..child].to_vec();
    out.extend_from_slice(&iloc);
    out.extend_from_slice(&valid[iloc_end..]);
    let meta_len = (meta_end - top - (iloc_end - child) + iloc.len()) as u32;
    out[top..top + 4].copy_from_slice(&meta_len.to_be_bytes());
    assert!(out.len() + 8 <= file_len, "file_len must leave room for a free box");
    out.extend_from_slice(&((file_len - out.len()) as u32).to_be_bytes());
    out.extend_from_slice(b"free");
    out.resize(file_len, 0);
    out
}

#[test]
fn overlapping_item_extents_larger_than_the_file_are_refused_before_any_allocation() {
    let image = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap();
    let valid = image.encode(Format::Avif, mode(), Effort::Fast).unwrap();
    assert!(img::still::describe(&valid).is_ok());
    // 1,000 extents of the whole 100,000-byte file: each fits, together they claim 100 MB.
    let bomb = overlapping_extents(&valid, 1000, 100_000);
    assert_eq!(bomb.len(), 100_000);
    for error in [img::still::describe(&bomb).err().unwrap(), StillImage::decode(&bomb).err().unwrap()] {
        assert!(error.to_string().contains("item extents exceed the file size"), "{error}");
    }
    // One extent of the whole file stays legal at the container level.
    let single = overlapping_extents(&valid, 1, 100_000);
    let error = img::still::describe(&single).map(|_| ()).err().map(|e| e.to_string());
    assert!(!error.unwrap_or_default().contains("exceed the file size"));
}

#[test]
fn a_frame_that_states_its_own_size_is_described_and_decoded_at_that_size() {
    let image = StillImage::from_rgb8(24, 18, common::pixels(24, 18)).unwrap();
    let plain = image.encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let (data, config) = (avif_raw::primary_data(&plain), avif_raw::av1c_fields(&plain));
    let wrap = |stream: &[u8]| {
        let mut serializer = zenavif_serialize::Aviffy::new();
        serializer.set_chroma_subsampling((config.chroma_subsampling_x, config.chroma_subsampling_y)).set_seq_profile(config.profile);
        serializer.to_vec(stream, None, 24, 18, 8)
    };
    // A frame may be smaller than the sequence's maximum. It may not be larger, but the decoder does not check, and
    // work is admitted by the described size, so that has to be the size the frame really has either way.
    for sequence in [(32, 32), (8, 8)] {
        let bytes = wrap(&avif_raw::with_own_frame_size(&data, 5, sequence, (24, 18)));
        let header = img::still::describe(&bytes).unwrap();
        assert_eq!((header.width, header.height), (24, 18), "{sequence:?}");
        let decoded = StillImage::decode(&bytes).unwrap();
        assert_eq!(decoded.dimensions(), (24, 18), "{sequence:?}");
        assert_eq!(decoded.samples(), StillImage::decode(&plain).unwrap().samples(), "{sequence:?}");
    }
    let beyond = wrap(&avif_raw::with_own_frame_size(&data, 13, (24, 18), (4096, 4097)));
    assert_eq!(StillImage::decode(&beyond).err().unwrap().kind(), img::still::ErrorKind::Limit);
}

/// Four flat areas, checked away from their borders, where encoding and chroma upsampling may blend them.
fn assert_quadrants(bytes: &[u8], split: usize, expected: [[f32; 3]; 4]) {
    let image = StillImage::decode(bytes).unwrap();
    let width = image.dimensions().0 as usize;
    let samples = image.samples();
    let mut checked = 0;
    for (at, pixel) in samples.chunks_exact(3).enumerate() {
        let (x, y) = (at % width, at / width);
        if x.abs_diff(split) < 4 || y.abs_diff(8) < 4 { continue; }
        let expected = expected[usize::from(x >= split) + 2 * usize::from(y >= 8)];
        assert!(pixel.iter().zip(expected).all(|(&value, expected)| (f32::from(value) - expected).abs() <= 3.0), "{x},{y}: {pixel:?} {expected:?}");
        checked += 1;
    }
    assert!(checked > 300);
}

// Made with ffmpeg and libaom from planes that hold the values below, at 35x21 so that the chroma planes round up:
// ffmpeg -f rawvideo -pix_fmt yuv420p -s 35x21 -i planes -c:v libaom-av1 -still-picture 1 -crf 4 with -color_range,
// -colorspace, -color_primaries bt709 and -color_trc iec61966-2-1.
#[test]
fn subsampled_chroma_decodes_with_the_signaled_matrix_and_range() {
    let planes = [[90.0f32, 100.0, 170.0], [170.0, 150.0, 110.0], [60.0, 140.0, 128.0], [200.0, 120.0, 120.0]];
    let rgb = |[y, u, v]: [f32; 3], red: f32, blue: f32, full: bool| {
        let (y, u, v) = if full { (y, u - 128.0, v - 128.0) } else { ((y - 16.0) * 255.0 / 219.0, (u - 128.0) * 255.0 / 224.0, (v - 128.0) * 255.0 / 224.0) };
        let (r, b) = (y + 2.0 * (1.0 - red) * v, y + 2.0 * (1.0 - blue) * u);
        [r, (y - red * r - blue * b) / (1.0 - red - blue), b]
    };
    assert_quadrants(include_bytes!("files/generated/yuv420-full-bt601.avif"), 16, planes.map(|p| rgb(p, 0.299, 0.114, true)));
    assert_quadrants(include_bytes!("files/generated/yuv422-limited-bt709.avif"), 16, planes.map(|p| rgb(p, 0.2126, 0.0722, false)));
}

#[test]
fn an_identity_matrix_needs_full_range_and_full_chroma() {
    // As above with -pix_fmt gbrp -s 128x21 -colorspace rgb: a row of 128 fills the decoder's stride.
    let identity = include_bytes!("files/generated/rgb444-identity.avif");
    assert_quadrants(identity, 64, [[30.0, 90.0, 160.0], [120.0, 200.0, 60.0], [180.0, 40.0, 220.0], [240.0, 130.0, 90.0]]);
    let color = |bytes: &[u8]| bytes.windows(8).position(|window| window == b"colrnclx").unwrap() + 8;
    let mut limited = identity.to_vec();
    let at = color(&limited) + 6;
    assert_eq!(limited[at], 0x80);
    limited[at] = 0;
    let mut subsampled = include_bytes!("files/generated/yuv420-full-bt601.avif").to_vec();
    let at = color(&subsampled) + 5;
    assert_eq!(subsampled[at], 6);
    subsampled[at] = 0;
    for bytes in [limited, subsampled] {
        assert_eq!(StillImage::decode(&bytes).err().unwrap().to_string(), "AVIF identity matrix requires full-range 4:4:4");
    }
}

/// The stream of a small encoded image, and a function that puts a stream into a container set up by the caller.
fn stream_and_container() -> (Vec<u8>, impl Fn(&[u8], &dyn Fn(&mut zenavif_serialize::Aviffy)) -> Vec<u8>) {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let config = avif_raw::av1c_fields(&encoded);
    (avif_raw::primary_data(&encoded), move |stream, change| {
        let mut container = zenavif_serialize::Aviffy::new();
        container.set_chroma_subsampling((config.chroma_subsampling_x, config.chroma_subsampling_y)).set_seq_profile(config.profile);
        change(&mut container);
        container.to_vec(stream, None, 16, 16, 8)
    })
}

#[test]
fn a_stream_with_other_colors_than_its_container_declares_is_refused() {
    let (stream, container) = stream_and_container();
    assert_eq!(avif_raw::with_stream_color(&stream, 1, 13), stream);
    StillImage::decode(&container(&stream, &|_| {})).unwrap();
    for (primaries, transfer) in [(9, 13), (1, 16), (9, 16)] {
        let bytes = container(&avif_raw::with_stream_color(&stream, primaries, transfer), &|_| {});
        let error = StillImage::decode(&bytes).err().unwrap();
        assert_eq!(error.to_string(), "AVIF bitstream requires validated SDR sRGB color signaling");
    }
}

#[test]
fn an_alpha_image_is_described_and_refused() {
    let (stream, _) = stream_and_container();
    let mut container = zenavif_serialize::Aviffy::new();
    container.set_chroma_subsampling((false, false)).set_seq_profile(1);
    let bytes = container.to_vec(&stream, Some(&stream), 16, 16, 8);
    assert!(img::still::describe(&bytes).unwrap().alpha);
    let error = StillImage::decode(&bytes).err().expect("alpha must not be dropped");
    assert_eq!(error.kind(), img::still::ErrorKind::Unsupported);
    assert!(error.to_string().contains("alpha"), "{error}");
}

#[test]
fn square_pixels_are_accepted_and_all_others_refused() {
    let (stream, container) = stream_and_container();
    for (horizontal, vertical, square) in [(1, 1, true), (72, 72, true), (0, 0, false), (0, 1, false), (1, 0, false), (2, 1, false), (1, 2, false)] {
        let bytes = container(&stream, &|container| { container.set_pixel_aspect_ratio(horizontal, vertical); });
        assert_eq!(StillImage::decode(&bytes).is_ok(), square, "{horizontal}:{vertical}");
    }
}

#[test]
fn hdr_metadata_is_found_in_units_with_an_extension_or_without_a_size() {
    let (stream, container) = stream_and_container();
    let light = [1, 3, 0xe8, 1, 0x90, 0x80];
    let extended = [&[0x2e, 0, 6][..], &light].concat();
    let unsized_unit = [&[0x28][..], &light].concat();
    for bytes in [[&stream[..], &extended].concat(), [&stream[..], &unsized_unit].concat()] {
        let bytes = container(&bytes, &|_| {});
        assert!(img::still::describe(&bytes).unwrap().hdr_metadata);
        assert!(StillImage::decode(&bytes).err().unwrap().to_string().contains("HDR"));
    }
}

#[test]
fn a_color_profile_may_fill_the_metadata_limit_and_no_more() {
    const LIMIT: usize = 8 << 20;
    let (stream, container) = stream_and_container();
    let with_profile = |length: usize| container(&stream, &|container| { container.set_icc_profile(vec![7; length]); });
    assert!(StillImage::decode(&with_profile(LIMIT)).is_ok());
    let error = StillImage::decode(&with_profile(LIMIT + 1)).err().unwrap();
    assert_eq!((error.kind(), error.to_string().as_str()), (img::still::ErrorKind::Limit, "decoded metadata exceeds 8 MiB"));
}

/// The choices ISO 14496-12 leaves to whoever writes the boxes that lead to the same items, how many of the last
/// properties belong to none of them, and whether the others are marked as essential.
#[derive(Clone, Copy, Debug)]
struct Boxes { iloc: u8, offset: u8, length: u8, base: u8, index: u8, idat: bool, wide_ids: bool, wide_properties: bool, large_sizes: bool, unlinked: usize, essential: bool }

const PLAIN_BOXES: Boxes = Boxes { iloc: 0, offset: 4, length: 4, base: 0, index: 0, idat: false, wide_ids: false, wide_properties: false, large_sizes: false, unlinked: 0, essential: false };

fn put(out: &mut Vec<u8>, size: u8, value: usize) { out.extend_from_slice(&(value as u64).to_be_bytes()[8 - size as usize..]); }

fn full_box(kind: &[u8; 4], version: u8, flags: u8, payload: &[u8]) -> Vec<u8> { iso_box(kind, &[&[version, 0, 0, flags], payload].concat()) }

fn iso_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> { [&(payload.len() as u32 + 8).to_be_bytes()[..], kind, payload].concat() }

/// Items of a type, a name, what `infe` holds after the name, and data, the first being the primary one.
fn container_of(items: &[([u8; 4], &[u8], &[u8], &[u8])], properties: &[&[u8]], boxes: Boxes) -> Vec<u8> {
    let id_size = if boxes.wide_ids { 4 } else { 2 };
    let build = |start: usize| {
        let mut iloc = Vec::new();
        iloc.extend([boxes.offset << 4 | boxes.length, boxes.base << 4 | boxes.index]);
        put(&mut iloc, if boxes.iloc == 2 { 4 } else { 2 }, items.len());
        let mut infe = Vec::new();
        put(&mut infe, if boxes.wide_ids { 4 } else { 2 }, items.len());
        let mut at = start;
        for (index, (kind, name, tail, data)) in items.iter().enumerate() {
            let id = index + 1;
            put(&mut iloc, if boxes.iloc == 2 { 4 } else { 2 }, id);
            if boxes.iloc > 0 { put(&mut iloc, 2, usize::from(boxes.idat)); }
            put(&mut iloc, 2, 0);
            let base = if boxes.base > 0 { at } else { 0 };
            put(&mut iloc, boxes.base, base);
            // Two extents, stored one after the other.
            let extents = [data.len() / 3, data.len() - data.len() / 3];
            put(&mut iloc, 2, extents.len());
            for (extent, length) in extents.into_iter().enumerate() {
                if boxes.iloc > 0 { put(&mut iloc, boxes.index, extent + 1); }
                put(&mut iloc, boxes.offset, at - base);
                put(&mut iloc, boxes.length, length);
                at += length;
            }
            let mut info = Vec::new();
            put(&mut info, id_size, id);
            info.extend_from_slice(&[0, 0]);
            info.extend_from_slice(kind);
            info.extend_from_slice(name);
            info.push(0);
            info.extend_from_slice(tail);
            infe.extend(full_box(b"infe", if boxes.wide_ids { 3 } else { 2 }, 0, &info));
        }
        let mut pitm = Vec::new();
        put(&mut pitm, id_size, 1);
        let mut iref = Vec::new();
        for id in 2..=items.len() {
            let mut reference = Vec::new();
            for value in [(id_size, id), (2, 1), (id_size, 1)] { put(&mut reference, value.0, value.1); }
            iref.extend(iso_box(b"cdsc", &reference));
        }
        let mut ipma = vec![0, 0, 0, 1];
        put(&mut ipma, id_size, 1);
        let linked = properties.len() - boxes.unlinked;
        // One association more, with index zero, which stands for no property.
        ipma.push(linked as u8 + 1);
        let essential = match (boxes.essential, boxes.wide_properties) { (false, _) => 0, (true, false) => 0x80, (true, true) => 0x8000 };
        for index in 0..=linked { put(&mut ipma, if boxes.wide_properties { 2 } else { 1 }, if index > 0 { index | essential } else { 0 }); }
        let data: Vec<u8> = items.iter().flat_map(|item| item.3).copied().collect();
        let iprp = [iso_box(b"ipco", &properties.concat()), full_box(b"ipma", id_size / 2 - 1, u8::from(boxes.wide_properties), &ipma)].concat();
        let wide = u8::from(boxes.wide_ids);
        let mut meta = [full_box(b"hdlr", 0, 0, b"\0\0\0\0pict\0\0\0\0\0\0\0\0\0\0\0\0\0"), full_box(b"pitm", wide, 0, &pitm), full_box(b"iloc", boxes.iloc, 0, &iloc),
            full_box(b"iinf", wide, 0, &infe), full_box(b"iref", wide, 0, &iref), iso_box(b"iprp", &iprp)].concat();
        if boxes.idat { meta.extend(iso_box(b"idat", &data)); }
        let head = |kind: &[u8; 4], length: usize| {
            if boxes.large_sizes { [&1u32.to_be_bytes()[..], kind, &(length as u64 + 16).to_be_bytes()].concat() } else { [&(length as u32 + 8).to_be_bytes()[..], kind].concat() }
        };
        let mut out = [iso_box(b"ftyp", b"avif\0\0\0\0avifmif1"), head(b"meta", meta.len() + 4), vec![0; 4], meta].concat();
        if boxes.idat { return (out, 0); }
        out.extend(head(b"mdat", data.len()));
        let start = out.len();
        out.extend(data);
        (out, start)
    };
    // The size of the boxes does not depend on the offsets in them.
    build(build(0).1).0
}

fn find_box<'a>(bytes: &'a [u8], kind: &[u8; 4]) -> &'a [u8] {
    let at = box_start(bytes, kind);
    &bytes[at..at + u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize]
}

#[test]
fn every_legal_way_to_write_the_boxes_leads_to_the_same_image() {
    const EXIF: &[u8] = b"\0\0\0\x06Exif\0\0II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    const XMP: &[u8] = b"<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"/>";
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let expected = StillImage::decode(&encoded).unwrap().samples();
    let stream = avif_raw::primary_data(&encoded);
    let items = [(*b"av01", &b"Color"[..], &b""[..], &stream[..]), (*b"Exif", b"", b"", EXIF), (*b"mime", b"XMP", b"application/rdf+xml\0", XMP)];
    // The size and the depth of the samples may be marked as essential, and are taken from the stream.
    let (extents, depths) = (full_box(b"ispe", 0, 0, &[0, 0, 0, 16, 0, 0, 0, 16]), full_box(b"pixi", 0, 0, &[3, 8, 8, 8]));
    let properties = [find_box(&encoded, b"av1C"), find_box(&encoded, b"colr"), &extents, &depths];
    let p = PLAIN_BOXES;
    let mut layouts = vec![p, Boxes { offset: 8, ..p }, Boxes { length: 8, ..p }, Boxes { base: 4, ..p }, Boxes { base: 8, offset: 8, length: 8, ..p },
        Boxes { wide_ids: true, iloc: 2, ..p }, Boxes { wide_properties: true, ..p }, Boxes { large_sizes: true, ..p }, Boxes { essential: true, ..p }];
    for iloc in [1, 2] {
        for idat in [false, true] {
            for (base, index) in [(0, 0), (0, 4), (4, 8), (8, 4)] { layouts.push(Boxes { iloc, idat, base, index, ..p }); }
        }
    }
    let mut files: Vec<_> = layouts.into_iter().map(|boxes| (format!("{boxes:?}"), container_of(&items, &properties, boxes))).collect();
    let plain = files[0].1.clone();
    let mut open_ended = plain.clone();
    let at = open_ended.windows(4).position(|window| window == b"mdat").unwrap() - 4;
    open_ended[at..at + 4].fill(0);
    let mut other_brand = plain;
    other_brand[8..12].copy_from_slice(b"mif1");
    files.extend([("last box without a size".into(), open_ended), ("avif as a compatible brand".into(), other_brand)]);
    for (boxes, bytes) in files {
        let header = img::still::describe(&bytes).unwrap_or_else(|error| panic!("{boxes}: {error}"));
        assert_eq!((header.width, header.height, header.exif, header.xmp, header.orientation), (16, 16, true, true, 6), "{boxes}");
        assert!(!header.alpha && !header.animation && !header.grid && !header.hdr_metadata, "{boxes}");
        let image = StillImage::decode(&bytes).unwrap_or_else(|error| panic!("{boxes}: {error}"));
        assert!(image.samples() == expected, "{boxes}");
        let webp = image.encode(Format::Webp, EncodingMode::Lossless, Effort::Fast).unwrap();
        for metadata in [&EXIF[10..], XMP] { assert!(webp.windows(metadata.len()).any(|part| part == metadata), "{boxes}"); }
    }
}

/// libavif leaves the colors of the stream and of the coded values open when a profile gives them, as in every AVIF made
/// from a photo with a profile.
#[test]
fn a_profile_gives_the_color_of_an_avif_and_nothing_overrides_it() {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let expected = StillImage::decode(&encoded).unwrap();
    let stream = avif_raw::primary_data(&encoded);
    let profile = moxcms::ColorProfile::new_display_p3().encode().unwrap();
    let icc = iso_box(b"colr", &[b"prof", &profile[..]].concat());
    let nclx = |primaries: u8, transfer: u8| iso_box(b"colr", &[b"nclx".as_slice(), &[0, primaries, 0, transfer, 0, 6, 0x80]].concat());
    let (open, srgb) = (nclx(2, 2), nclx(1, 13));
    let file = |color: (u8, u8), boxes: &[&[u8]]| {
        let stream = avif_raw::with_stream_color(&stream, color.0, color.1);
        container_of(&[(*b"av01", b"Color", b"", &stream)], &[&[find_box(&encoded, b"av1C")], boxes].concat(), PLAIN_BOXES)
    };
    for color in [(2, 2), (1, 13)] {
        for boxes in [vec![&icc[..], &open], vec![&open, &icc], vec![&icc], vec![&srgb, &icc]] {
            let bytes = file(color, &boxes);
            let header = img::still::describe(&bytes).unwrap();
            assert_eq!((header.icc, header.cicp), (true, None));
            let image = StillImage::decode(&bytes).unwrap_or_else(|error| panic!("{color:?}, {} boxes: {error}", boxes.len()));
            assert!(image.samples() == expected.samples());
            let png = image.encode(Format::Png, EncodingMode::Lossless, Effort::Fast).unwrap();
            let png = img::still::describe(&png).unwrap();
            assert_eq!((png.icc, png.cicp), (true, None), "readers would use the coded values and not the profile");
            // The same samples are other colors under the profile.
            assert_ne!(image.prepare().unwrap().linear_rgb(), expected.prepare().unwrap().linear_rgb());
        }
        assert!(StillImage::decode(&file(color, &[&srgb])).unwrap().samples() == expected.samples());
    }
    for (color, boxes) in [((2, 2), vec![]), ((2, 2), vec![&open[..]]), ((9, 16), vec![&icc[..], &open]), ((2, 16), vec![&srgb[..]])] {
        assert!(StillImage::decode(&file(color, &boxes)).err().unwrap().to_string().contains("color signaling"), "{color:?}");
    }
}

#[test]
fn only_properties_of_the_primary_item_describe_it() {
    let (stream, _) = stream_and_container();
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let (rotation, spacing) = (iso_box(b"irot", &[1]), iso_box(b"pasp", &[0, 0, 0, 2, 0, 0, 0, 1]));
    let (mirror, aperture) = (iso_box(b"imir", &[1]), iso_box(b"clap", &[1; 32]));
    let items = [(*b"av01", &b""[..], &b""[..], &stream[..])];
    for property in [&rotation, &spacing, &mirror, &aperture] {
        let properties = [find_box(&encoded, b"av1C"), find_box(&encoded, b"colr"), property];
        let linked = container_of(&items, &properties, PLAIN_BOXES);
        let unlinked = container_of(&items, &properties, Boxes { unlinked: 1, ..PLAIN_BOXES });
        assert_eq!(StillImage::decode(&linked).err().unwrap().kind(), img::still::ErrorKind::Unsupported);
        StillImage::decode(&unlinked).unwrap();
        let header = img::still::describe(&unlinked).unwrap();
        assert_eq!((header.rotation_ccw_degrees, header.mirror_axis, header.pixel_aspect_ratio), (None, None, None));
    }
}

#[test]
fn malformed_properties_are_invalid_and_unknown_color_types_ignored() {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let stream = avif_raw::primary_data(&encoded);
    let items = [(*b"av01", &b""[..], &b""[..], &stream[..])];
    let (config, color) = (find_box(&encoded, b"av1C"), find_box(&encoded, b"colr"));
    let changed_config = |at: usize, value: u8| { let mut config = config.to_vec(); config[8 + at] = value; config };
    for malformed in [
        iso_box(b"pasp", &[0; 7]), iso_box(b"pasp", &[0; 9]), iso_box(b"irot", &[0; 2]), iso_box(b"imir", &[0; 2]), iso_box(b"clap", &[0; 31]),
        iso_box(b"clli", &[0; 3]), iso_box(b"mdcv", &[0; 23]), iso_box(b"colr", b"nclx\0\x01\0\x0d\0\x06"), iso_box(b"av1C", &[0x81, 0, 0]),
        // Without the marker bit, with another version, and with a profile that does not exist.
        changed_config(0, 1), changed_config(0, 0x82), changed_config(1, 3 << 5),
    ] {
        let bytes = container_of(&items, &[config, color, &malformed], Boxes { unlinked: 1, ..PLAIN_BOXES });
        for error in [StillImage::decode(&bytes).err(), img::still::describe(&bytes).err()] {
            assert_eq!(error.map(|error| error.kind()), Some(img::still::ErrorKind::Invalid), "{}", malformed.escape_ascii());
        }
    }
    let with_color = |color: &[u8]| {
        let bytes = container_of(&items, &[config, color], PLAIN_BOXES);
        let header = img::still::describe(&bytes).unwrap();
        (StillImage::decode(&bytes).unwrap().samples(), header.icc, header.cicp)
    };
    // The stream's own signaling stands in for color information that the container lacks.
    let expected = StillImage::decode(&encoded).unwrap().samples();
    assert_eq!(with_color(&iso_box(b"colr", b"what\0\0\0\0\0\0\0")), (expected.clone(), false, None));
    assert_eq!(with_color(&iso_box(b"colr", b"")), (expected.clone(), false, None));
    for kind in [b"prof", b"rICC"] { assert_eq!(with_color(&iso_box(b"colr", &[&kind[..], b"profile"].concat())), (expected.clone(), true, None)); }
}

/// What an AV1 sequence header may hold ahead of the fields that `describe` needs.
#[derive(Clone, Copy, Debug)]
struct Sequence { profile: u32, deep: Option<bool>, monochrome: bool, ticks: Option<Option<u32>>, decoder_model: bool, display_delay: bool,
    points: u32, level: u32, frame_ids: bool, order_hint: bool, screen_content: Option<bool>, integer_mv: Option<bool>, own_size: bool }

/// A stream that is a sequence header with a maximum of 300x200 and the start of a frame header, both with every field that
/// the AV1 specification puts there, and other values in the fields that are not looked at.
fn headers_of(s: Sequence) -> Vec<u8> {
    fn bits(out: &mut Vec<bool>, value: u32, count: usize) { out.extend((0..count).rev().map(|bit| value >> bit & 1 == 1)); }
    let (mut sequence, mut frame) = (Vec::new(), Vec::new());
    let q = &mut sequence;
    bits(q, s.profile, 3);
    bits(q, 0b10, 2); // still_picture, not reduced
    bits(q, u32::from(s.ticks.is_some()), 1);
    if let Some(ticks) = s.ticks {
        bits(q, 1001, 32);
        bits(q, 30_000, 32);
        bits(q, u32::from(ticks.is_some()), 1);
        if let Some(value) = ticks { let size = (value + 1).ilog2() as usize; bits(q, 0, size); bits(q, value + 1, size + 1); }
        bits(q, u32::from(s.decoder_model), 1);
        if s.decoder_model { bits(q, 9, 5); bits(q, u32::MAX, 32); bits(q, 7, 5); bits(q, 6, 5); }
    }
    bits(q, u32::from(s.display_delay), 1);
    bits(q, s.points - 1, 5);
    for point in 0..s.points {
        bits(q, 0x101, 12);
        bits(q, s.level, 5);
        if s.level > 7 { bits(q, 1, 1); }
        if s.decoder_model { bits(q, point & 1 ^ 1, 1); if point & 1 == 0 { bits(q, 0x2aa, 10); bits(q, 0x155, 10); bits(q, 1, 1); } }
        if s.display_delay { bits(q, point & 1 ^ 1, 1); if point & 1 == 0 { bits(q, 5, 4); } }
    }
    bits(q, 9, 4); // ten bits of width, nine of height
    bits(q, 8, 4);
    bits(q, 299, 10);
    bits(q, 199, 9);
    bits(q, u32::from(s.frame_ids), 1);
    if s.frame_ids { bits(q, 3, 4); bits(q, 2, 3); }
    bits(q, 0b010, 3);
    bits(q, 0b1010, 4);
    bits(q, u32::from(s.order_hint), 1);
    if s.order_hint { bits(q, 0b01, 2); }
    bits(q, u32::from(s.screen_content.is_none()), 1);
    if let Some(forced) = s.screen_content { bits(q, u32::from(forced), 1); }
    if s.screen_content != Some(false) {
        bits(q, u32::from(s.integer_mv.is_none()), 1);
        if let Some(forced) = s.integer_mv { bits(q, u32::from(forced), 1); }
    }
    if s.order_hint { bits(q, 6, 3); }
    bits(q, 0b010, 3);
    bits(q, u32::from(s.deep.is_some()), 1);
    if s.profile == 2 && let Some(twelve) = s.deep { bits(q, u32::from(twelve), 1); }
    if s.profile != 1 { bits(q, u32::from(s.monochrome), 1); }
    bits(q, 0b1, 1);

    let f = &mut frame;
    bits(f, 0b0001, 4); // a shown key frame
    bits(f, 0, 1);
    if s.screen_content.is_none() { bits(f, 1, 1); }
    if s.screen_content != Some(false) && s.integer_mv.is_none() { bits(f, 1, 1); }
    if s.frame_ids { bits(f, 0xaa, 8); }
    bits(f, u32::from(s.own_size), 1);
    if s.order_hint { bits(f, 0x2a, 7); }
    if s.own_size { bits(f, 249, 10); bits(f, 99, 9); }
    bits(f, 0, 8);
    [(0x0a, sequence), (0x1a, frame)].into_iter().flat_map(|(header, bits)| {
        let bytes: Vec<u8> = bits.chunks(8).map(|bits| bits.iter().enumerate().fold(0, |byte, (at, &bit)| byte | u8::from(bit) << (7 - at))).collect();
        [vec![header, bytes.len() as u8], bytes].concat()
    }).collect()
}

#[test]
fn sizes_and_depths_are_found_behind_every_optional_header_field() {
    let plain = Sequence { profile: 0, deep: None, monochrome: false, ticks: None, decoder_model: false, display_delay: false, points: 1, level: 5,
        frame_ids: false, order_hint: false, screen_content: None, integer_mv: None, own_size: true };
    let full = Sequence { ticks: Some(Some(6)), display_delay: true, points: 3, level: 9, frame_ids: true, order_hint: true, ..plain };
    for (s, depth) in [
        (plain, 8), (Sequence { own_size: false, ..plain }, 8), (Sequence { profile: 1, ..plain }, 8), (Sequence { monochrome: true, ..plain }, 8),
        (Sequence { deep: Some(false), ..plain }, 10), (Sequence { profile: 2, ..plain }, 8), (Sequence { profile: 2, deep: Some(false), ..plain }, 10),
        (Sequence { profile: 2, deep: Some(true), monochrome: true, ..plain }, 12),
        (Sequence { ticks: Some(None), ..plain }, 8), (Sequence { ticks: Some(Some(0)), ..plain }, 8), (Sequence { ticks: Some(Some(6)), ..plain }, 8),
        (Sequence { display_delay: true, points: 2, ..plain }, 8), (Sequence { points: 32, level: 8, ..plain }, 8), (Sequence { level: 7, ..plain }, 8),
        (Sequence { frame_ids: true, ..plain }, 8), (Sequence { order_hint: true, ..plain }, 8),
        (Sequence { screen_content: Some(false), ..plain }, 8), (Sequence { screen_content: Some(true), ..plain }, 8),
        (Sequence { integer_mv: Some(true), ..plain }, 8), (Sequence { screen_content: Some(true), integer_mv: Some(false), ..plain }, 8),
        (full, 8), (Sequence { decoder_model: true, own_size: false, ..full }, 8),
    ] {
        let sized = headers_of(s);
        // The same units with an extension byte, and the last one without a size.
        let units = avif_raw::obus(&sized);
        let extended = units.iter().flat_map(|(header, payload)| [&[header | 4, 0, payload.len() as u8], *payload].concat()).collect();
        let open_ended = [&sized[..sized.len() - units[1].1.len() - 2], &[units[1].0 & !2], units[1].1].concat();
        for stream in [&sized, &extended, &open_ended] {
            // The container claims the opposite depth and color, which the stream overrules.
            let config = iso_box(b"av1C", &[0x81, 0, if depth == 8 { 0x40 } else { 0 } | if s.monochrome { 0 } else { 0x10 }, 0]);
            let bytes = container_of(&[(*b"av01", b"", b"", stream)], &[&config], PLAIN_BOXES);
            let header = img::still::describe(&bytes).unwrap_or_else(|error| panic!("{s:?}: {error}"));
            let size = if s.own_size { (250, 100) } else { (300, 200) };
            assert_eq!((header.width, header.height, header.bit_depth, header.grayscale), (size.0, size.1, Some(depth), Some(s.monochrome)), "{s:?}");
        }
    }
}

#[test]
fn an_unknown_property_is_ignored_unless_it_is_essential() {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let stream = avif_raw::primary_data(&encoded);
    let unknown = iso_box(b"what", &[1]);
    let properties = [find_box(&encoded, b"av1C"), find_box(&encoded, b"colr"), &unknown];
    for wide_properties in [false, true] {
        let decode = |essential, unlinked| StillImage::decode(&container_of(&[(*b"av01", b"", b"", &stream)], &properties, Boxes { wide_properties, essential, unlinked, ..PLAIN_BOXES }));
        decode(false, 0).unwrap();
        decode(true, 1).unwrap();
        let error = decode(true, 0).err().unwrap();
        assert_eq!((error.kind(), error.to_string().as_str()), (img::still::ErrorKind::Unsupported, "AVIF marks an unsupported property as essential"));
    }
}

fn box_start(bytes: &[u8], kind: &[u8; 4]) -> usize { bytes.windows(4).position(|window| window == kind).unwrap() - 4 }

/// Puts `extra` behind the first box of a kind and makes the boxes around it longer. Offsets into the file go stale.
fn insert_after(bytes: &[u8], kind: &[u8; 4], parents: &[&[u8; 4]], extra: &[u8]) -> Vec<u8> {
    let end = box_start(bytes, kind) + find_box(bytes, kind).len();
    let mut out = bytes.to_vec();
    for parent in parents {
        let start = box_start(&out, parent);
        let size = u32::from_be_bytes(out[start..start + 4].try_into().unwrap()) + extra.len() as u32;
        out[start..start + 4].copy_from_slice(&size.to_be_bytes());
    }
    out.splice(end..end, extra.iter().copied());
    out
}

#[test]
fn a_movie_box_is_an_animation_and_no_box_may_come_twice() {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let stream = avif_raw::primary_data(&encoded);
    let bytes = container_of(&[(*b"av01", b"", b"", &stream)], &[find_box(&encoded, b"av1C"), find_box(&encoded, b"colr")], PLAIN_BOXES);
    StillImage::decode(&bytes).unwrap();
    let movie = [&bytes[..], &iso_box(b"moov", b"")].concat();
    assert!(img::still::describe(&movie).unwrap().animation);
    assert!(StillImage::decode(&movie).err().unwrap().to_string().contains("animation"));
    for (kind, parents) in [(b"ftyp", &[][..]), (b"meta", &[]), (b"pitm", &[b"meta"]), (b"iloc", &[b"meta"]), (b"iinf", &[b"meta"]), (b"iprp", &[b"meta"]),
        (b"ipco", &[b"iprp", b"meta"]), (b"ipma", &[b"iprp", b"meta"])] {
        let copy = find_box(&bytes, kind).to_vec();
        let twice = insert_after(&bytes, kind, parents, &copy);
        let error = img::still::describe(&twice).unwrap_err();
        assert_eq!(error.to_string(), format!("duplicate {} box", std::str::from_utf8(kind).unwrap()));
    }
}

#[test]
fn only_an_xmp_content_type_is_described_as_xmp() {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let stream = avif_raw::primary_data(&encoded);
    for (content_type, xmp) in [(&b"application/rdf+xml\0"[..], true), (b"Application/RDF+XML; charset=utf-8\0\0", true), (b"application/xmp+xml\0", true), (b"text/plain\0", false)] {
        let items = [(*b"av01", &b""[..], &b""[..], &stream[..]), (*b"mime", b"name", content_type, b"<xmp/>")];
        let bytes = container_of(&items, &[find_box(&encoded, b"av1C"), find_box(&encoded, b"colr")], PLAIN_BOXES);
        assert_eq!(img::still::describe(&bytes).unwrap().xmp, xmp, "{}", content_type.escape_ascii());
    }
}

#[test]
fn a_grid_is_described_at_its_declared_size_in_either_width() {
    let config = iso_box(b"av1C", &[0x81, 0, 0, 0]);
    for grid in [&[0, 0, 1, 2, 0x12, 0x34, 0x0a, 0xbc][..], &[0, 1, 1, 2, 0, 0, 0x12, 0x34, 0, 0, 0x0a, 0xbc]] {
        let bytes = container_of(&[(*b"grid", b"", b"", grid)], &[&config], PLAIN_BOXES);
        let header = img::still::describe(&bytes).unwrap();
        assert_eq!((header.grid, header.width, header.height), (true, 0x1234, 0x0abc));
        assert!(StillImage::decode(&bytes).err().unwrap().to_string().contains("grid"));
    }
}

#[test]
fn a_box_that_runs_past_its_parent_is_invalid() {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let stream = avif_raw::primary_data(&encoded);
    let items = [(*b"av01", &b""[..], &b""[..], &stream[..]), (*b"mime", b"", b"text/plain\0", b"text")];
    let bytes = container_of(&items, &[find_box(&encoded, b"av1C"), find_box(&encoded, b"colr")], PLAIN_BOXES);
    img::still::describe(&bytes).unwrap();
    // The last box in iinf, iref, ipco, iprp and meta, and the last one of all.
    for (kind, message) in [(b"infe", "item info box exceeds iinf"), (b"cdsc", "reference box exceeds iref"), (b"colr", "property exceeds ipco"),
        (b"ipma", "property box exceeds iprp"), (b"iprp", "box inside meta exceeds its parent"), (b"mdat", "box exceeds file bounds")] {
        let at = bytes.windows(4).rposition(|window| window == kind).unwrap() - 4;
        let size = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        let mut longer = bytes.clone();
        longer[at..at + 4].copy_from_slice(&(size + 1).to_be_bytes());
        let error = img::still::describe(&longer).unwrap_err();
        assert_eq!((error.kind(), error.to_string().as_str()), (img::still::ErrorKind::Invalid, message));
    }
}

#[test]
fn counts_past_the_limits_and_unsupported_field_sizes_are_refused() {
    let encoded = StillImage::from_rgb8(16, 16, common::pixels(16, 16)).unwrap().encode(Format::Avif, mode(), Effort::Fast).unwrap();
    let stream = avif_raw::primary_data(&encoded);
    let items = [(*b"av01", &b""[..], &b""[..], &stream[..]), (*b"mime", b"", b"text/plain\0", b"text")];
    let container = |boxes| container_of(&items, &[find_box(&encoded, b"av1C"), find_box(&encoded, b"colr")], boxes);
    let (plain, versioned) = (container(PLAIN_BOXES), container(Boxes { iloc: 1, ..PLAIN_BOXES }));
    let patch = |bytes: &[u8], kind: &[u8; 4], at: usize, value: &[u8]| {
        let mut out = bytes.to_vec();
        let at = box_start(bytes, kind) + at;
        out[at..at + value.len()].copy_from_slice(value);
        out
    };
    let free = |count: usize| iso_box(b"free", b"").repeat(count);
    let references = iso_box(b"cdsc", &[&[0, 1, 0x40, 1][..], &[0; 2 * 0x4001]].concat());
    // Offsets count from the start of a box, behind whose header come its version and flags.
    for (bytes, message) in [
        (patch(&plain, b"iloc", 14, &1025u16.to_be_bytes()), "too many items in iloc"),
        (patch(&plain, b"iloc", 20, &16_385u16.to_be_bytes()), "too many extents"),
        (patch(&plain, b"iloc", 20, &[0, 0]), "item without extents"),
        (patch(&plain, b"iinf", 12, &1025u16.to_be_bytes()), "too many item info entries"),
        (insert_after(&plain, b"hdlr", &[b"meta"], &free(256)), "too many boxes inside meta"),
        (insert_after(&plain, b"ipco", &[b"iprp", b"meta"], &free(256)), "too many boxes inside iprp"),
        (insert_after(&plain, b"colr", &[b"ipco", b"iprp", b"meta"], &free(4096)), "too many item properties"),
        (insert_after(&plain, b"cdsc", &[b"iref", b"meta"], &references), "too many item references"),
        (insert_after(&plain, b"mdat", &[], &free(64)), "too many top-level boxes"),
        (patch(&plain, b"iloc", 12, &[0x24]), "unsupported iloc offset size"),
        (patch(&plain, b"iloc", 12, &[0x42]), "unsupported iloc length size"),
        (patch(&plain, b"iloc", 13, &[0x20]), "unsupported iloc base offset size"),
        (patch(&versioned, b"iloc", 13, &[0x02]), "unsupported iloc index size"),
        (patch(&versioned, b"iloc", 18, &[0, 2]), "unsupported iloc construction method"),
        (patch(&plain, b"meta", 8, &[1]), "unsupported meta box version"),
        (patch(&plain, b"iloc", 8, &[3]), "unsupported iloc version"),
    ] {
        let error = img::still::describe(&bytes).unwrap_err();
        assert_eq!((error.kind(), error.to_string().as_str()), (img::still::ErrorKind::Invalid, message));
    }
}
