use std::{borrow::Cow, num::NonZeroU32};

use img::still::DisplayImage;

#[test]
fn png_display_applies_exif_orientation_and_bounds_both_sides() {
    let mut info = png::Info::default();
    info.width = 3;
    info.height = 2;
    info.color_type = png::ColorType::Grayscale;
    info.bit_depth = png::BitDepth::Eight;
    let mut exif = b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x01\0\0\0\0\0\0\0".to_vec();
    exif[18] = 6;
    info.exif_metadata = Some(Cow::Owned(exif));
    let mut bytes = Vec::new();
    png::Encoder::with_info(&mut bytes, info).unwrap().write_header().unwrap().write_image_data(&[255, 0, 0, 255, 0, 0]).unwrap();

    let image = DisplayImage::decode(&bytes, NonZeroU32::new(2).unwrap(), NonZeroU32::new(2).unwrap()).unwrap();
    assert_eq!(image.dimensions(), (1, 2));
    assert_eq!(image.rgba().len(), 8);
    assert_eq!(image.rgba().chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>(), [255, 255]);
    assert_eq!(image.into_rgba().len(), 8);
}

#[test]
fn webp_display_decodes_alpha_and_fits_a_rectangle() {
    let image = DisplayImage::decode(include_bytes!("files/generated/lossy-alpha.webp"), NonZeroU32::new(12).unwrap(), NonZeroU32::new(9).unwrap()).unwrap();
    assert_eq!(image.dimensions(), (11, 9));
    assert_eq!(image.rgba().len(), 11 * 9 * 4);
    assert!(image.rgba().chunks_exact(4).any(|pixel| pixel[3] < 255));
}

#[test]
fn jpeg_display_decodes_baseline_and_progressive_images() {
    for bytes in [
        &include_bytes!("files/jpeg/baseline-420.jpg")[..],
        &include_bytes!("files/jpeg/progressive-422.jpg")[..],
    ] {
        let image = DisplayImage::decode(bytes, NonZeroU32::new(32).unwrap(), NonZeroU32::new(32).unwrap()).unwrap();
        let (width, height) = image.dimensions();
        assert!(width > 0 && height > 0 && width <= 32 && height <= 32);
        assert_eq!(image.rgba().len(), width as usize * height as usize * 4);
        assert!(image.rgba().chunks_exact(4).any(|pixel| pixel[0] != 0 || pixel[1] != 0 || pixel[2] != 0));
    }
}

#[test]
fn avif_display_decodes_into_the_requested_bounds() {
    let image = DisplayImage::decode(include_bytes!("files/generated/film-grain.avif"), NonZeroU32::new(12).unwrap(), NonZeroU32::new(9).unwrap()).unwrap();
    let (width, height) = image.dimensions();
    assert!(width <= 12 && height <= 9);
    assert_eq!(image.rgba().len(), width as usize * height as usize * 4);
}

#[test]
fn display_converts_icc_tagged_png_to_srgb() {
    let mut info = png::Info::default();
    info.width = 1;
    info.height = 1;
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = png::BitDepth::Eight;
    info.icc_profile = Some(Cow::Owned(moxcms::ColorProfile::new_display_p3().encode().unwrap()));
    let mut bytes = Vec::new();
    png::Encoder::with_info(&mut bytes, info).unwrap().write_header().unwrap().write_image_data(&[128, 64, 32]).unwrap();

    let image = DisplayImage::decode(&bytes, NonZeroU32::new(1).unwrap(), NonZeroU32::new(1).unwrap()).unwrap();
    assert_eq!(image.dimensions(), (1, 1));
    assert_eq!(image.rgba()[3], 255);
    assert_ne!(&image.rgba()[..3], &[128, 64, 32]);
}
