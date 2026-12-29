# Display decoding

The `display` Cargo feature provides `still::DisplayImage` without enabling
img's encoding and optimization APIs. It enables the decoder, color handling,
orientation, and resize dependencies.

```rust
use std::num::NonZeroU32;
use img::still::DisplayImage;

let pixels = DisplayImage::decode(&encoded, NonZeroU32::new(144).unwrap(), NonZeroU32::new(88).unwrap())?;
let (width, height) = pixels.dimensions();
let rgba = pixels.into_rgba();
```

The returned buffer is tightly packed, straight-alpha, sRGB RGBA. ICC profiles
and PNG gamma are applied before conversion. EXIF orientation is applied once.
Colors outside the sRGB gamut are clipped for display. Resizing works in linear
light with premultiplied alpha, preserves aspect ratio, and never enlarges.
Use `rgba()` to borrow the buffer or `into_rgba()` to take ownership without
copying it.

The width and height are a maximum bounding box. The decoded source remains
subject to the shared 128 MiB compressed input, 16 megapixel, 16,384 side, and
decoder memory limits. Only supported eight-bit SDR still images are returned.
Animated images, unsupported HDR signaling, AVIF grids, and unsupported AVIF
container transforms return an error.

This feature selects dav1d's portable C implementation and does not require
NASM. The default `native-codecs` feature retains the optimized dav1d build.
