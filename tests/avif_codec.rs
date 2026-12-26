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
            assert!(output.windows(exif.len()).any(|window| window == exif));
            let jpeg = StillImage::decode(&output).unwrap().encode(Format::Jpeg, mode(), Effort::Fast).unwrap();
            assert!(jpeg.windows(exif.len()).any(|window| window == exif));
        } else {
            assert!(output.is_err());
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

fn box_start(bytes: &[u8], kind: &[u8; 4]) -> usize { bytes.windows(4).position(|window| window == kind).unwrap() - 4 }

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
