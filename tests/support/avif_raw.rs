pub fn primary_data(bytes: &[u8]) -> Vec<u8> {
    let mut offset = 0;
    let mut primary_item = None;
    let mut items: Vec<(u16, Vec<(u32, u32)>)> = Vec::new();
    while offset < bytes.len() {
        let size = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        let kind = &bytes[offset + 4..offset + 8];
        let payload = offset + 8;
        match kind {
            b"meta" => {
                let mut inner = payload + 4;
                while inner < offset + size {
                    let isize = u32::from_be_bytes(bytes[inner..inner + 4].try_into().unwrap()) as usize;
                    let ikind = &bytes[inner + 4..inner + 8];
                    let ipayload = inner + 8;
                    match ikind {
                        b"pitm" => { primary_item = Some(u16::from_be_bytes(bytes[ipayload + 4..ipayload + 6].try_into().unwrap())); }
                        b"iloc" => {
                            let b0 = bytes[ipayload + 4];
                            assert_eq!(b0, 0x44, "test extractor only supports 32-bit iloc offsets");
                            let count = u16::from_be_bytes(bytes[ipayload + 6..ipayload + 8].try_into().unwrap()) as usize;
                            let mut at = ipayload + 8;
                            for _ in 0..count {
                                let item_id = u16::from_be_bytes(bytes[at..at + 2].try_into().unwrap());
                                let _dri = u16::from_be_bytes(bytes[at + 2..at + 4].try_into().unwrap());
                                let extents = u16::from_be_bytes(bytes[at + 4..at + 6].try_into().unwrap()) as usize;
                                at += 6;
                                let mut extents_list = Vec::with_capacity(extents);
                                for _ in 0..extents {
                                    let offset = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
                                    let length = u32::from_be_bytes(bytes[at + 4..at + 8].try_into().unwrap());
                                    at += 8;
                                    extents_list.push((offset, length));
                                }
                                items.push((item_id, extents_list));
                            }
                        }
                        _ => {}
                    }
                    inner += isize;
                }
            }
            _ => {}
        }
        offset += size;
    }
    let primary = primary_item.expect("pitm box");
    let (_, extents) = items.into_iter().find(|(id, _)| *id == primary).expect("iloc entry for primary item");
    let mut out = Vec::new();
    for (offset, length) in extents {
        let end = offset as usize + length as usize;
        out.extend_from_slice(&bytes[offset as usize..end]);
    }
    out
}

#[allow(dead_code)]
pub struct Av1cFields {
    pub profile: u8,
    pub level: u8,
    pub tier: bool,
    pub high_bitdepth: bool,
    pub chroma_subsampling_x: bool,
    pub chroma_subsampling_y: bool,
    pub chroma_sample_position: u8,
}

#[allow(dead_code)]
pub fn av1c_fields(bytes: &[u8]) -> Av1cFields {
    let at = bytes.windows(4).position(|window| window == b"av1C").expect("av1C box");
    let payload = at + 4;
    let byte1 = bytes[payload + 1];
    let byte2 = bytes[payload + 2];
    Av1cFields {
        profile: byte1 >> 5,
        level: byte1 & 0x1f,
        tier: byte2 >> 7 != 0,
        high_bitdepth: byte2 & 0x40 != 0,
        chroma_subsampling_x: byte2 & 0x08 != 0,
        chroma_subsampling_y: byte2 & 0x04 != 0,
        chroma_sample_position: byte2 & 0x03,
    }
}

#[allow(dead_code)]
fn obu_walk<'a>(mut data: &'a [u8]) -> impl Iterator<Item = (u8, &'a [u8])> {
    std::iter::from_fn(move || {
        if data.is_empty() { return None; }
        let header = data[0];
        data = &data[1..];
        let mut extension = false;
        if header & 0x04 != 0 { data = &data[1..]; extension = true; }
        let _ = extension;
        let size = if header & 0x02 != 0 {
            let mut value = 0usize;
            let mut shift = 0;
            loop {
                let byte = data[0];
                data = &data[1..];
                value |= ((byte & 127) as usize) << shift;
                if byte & 128 == 0 { break; }
                shift += 7;
            }
            value
        } else {
            data.len()
        };
        let payload = data.get(..size)?;
        data = &data[size..];
        Some((header, payload))
    })
}

#[allow(dead_code)]
fn read_bits_msb(bytes: &[u8], mut position: usize, count: usize) -> u64 {
    let mut value = 0u64;
    for _ in 0..count {
        let bit = (bytes[position / 8] >> (7 - position % 8)) & 1;
        value = (value << 1) | u64::from(bit);
        position += 1;
    }
    value
}

#[allow(dead_code)]
pub fn still_picture(bytes: &[u8]) -> bool {
    let data = primary_data(bytes);
    for (header, payload) in obu_walk(&data) {
        if (header >> 3) & 0x0f == 1 {
            return read_bits_msb(payload, 3, 1) != 0;
        }
    }
    panic!("sequence header OBU missing");
}

/// The stream with other color primaries and transfer in its sequence header, which has to signal sRGB with a BT.601 matrix.
#[allow(dead_code)]
pub fn with_stream_color(data: &[u8], primaries: u8, transfer: u8) -> Vec<u8> {
    let at = (0..data.len() * 8 - 24).find(|&at| read_bits_msb(data, at, 24) == 0x01_0d_06).expect("sRGB color description");
    let mut out = data.to_vec();
    for (index, value) in [primaries, transfer].into_iter().enumerate() {
        for bit in 0..8 {
            let position = at + index * 8 + bit;
            let mask = 0x80 >> (position % 8);
            if value << bit & 0x80 != 0 { out[position / 8] |= mask; } else { out[position / 8] &= !mask; }
        }
    }
    out
}

/// The OBUs of an AV1 stream that all carry a size: the header byte and the payload.
#[allow(dead_code)]
pub fn obus(mut data: &[u8]) -> Vec<(u8, &[u8])> {
    let mut out = Vec::new();
    while let [header, rest @ ..] = data {
        assert_eq!(header & 6, 2, "test reader supports only sized OBUs without an extension");
        let bytes = rest.iter().position(|byte| byte & 128 == 0).unwrap() + 1;
        let size = rest[..bytes].iter().rev().fold(0, |size, byte| size << 7 | usize::from(byte & 127));
        out.push((*header, &rest[bytes..bytes + size]));
        data = &rest[bytes + size..];
    }
    out
}

/// Rewrites a still AV1 stream with short headers as the same picture with full headers, whose sequence declares
/// `sequence` as its maximum size and whose frame states its own, `frame`. Sizes are written in `size_bits` bits, one
/// more than a multiple of four, so that the pixel data behind the frame header stays where bytes start.
#[allow(dead_code)]
pub fn with_own_frame_size(data: &[u8], size_bits: usize, sequence: (u32, u32), frame: (u32, u32)) -> Vec<u8> {
    fn put(out: &mut Vec<bool>, value: u32, count: usize) { out.extend((0..count).rev().map(|bit| value >> bit & 1 == 1)); }
    assert_eq!(size_bits % 4, 1);
    let mut stream = Vec::new();
    for (header, payload) in obus(data) {
        let bits: Vec<bool> = payload.iter().flat_map(|byte| (0..8).rev().map(move |bit| byte >> bit & 1 == 1)).collect();
        let number = |at: usize, count: usize| bits[at..at + count].iter().fold(0, |value, &bit| value << 1 | usize::from(bit));
        let mut out = Vec::new();
        match header >> 3 & 15 {
            1 => {
                assert!(bits[3] && bits[4], "needs a still picture with a reduced header");
                let level = number(5, 5);
                out.extend_from_slice(&bits[..4]);
                // Not reduced, no timing or display information, one operating point.
                put(&mut out, 0, 1 + 1 + 1 + 5 + 12);
                put(&mut out, level as u32, 5);
                if level > 7 { put(&mut out, 0, 1); }
                put(&mut out, size_bits as u32 - 1, 4);
                put(&mut out, size_bits as u32 - 1, 4);
                put(&mut out, sequence.0 - 1, size_bits);
                put(&mut out, sequence.1 - 1, size_bits);
                put(&mut out, 0, 1);
                let tools = 18 + number(10, 4) + 1 + number(14, 4) + 1;
                out.extend_from_slice(&bits[tools..tools + 3]);
                // No inter tools or order hint; each frame chooses screen content tools and integer motion.
                put(&mut out, 0b0000_0_1_1, 7);
                out.extend_from_slice(&bits[tools + 3..]);
            },
            6 => {
                let screen_content = usize::from(bits[1]);
                // A shown key frame.
                put(&mut out, 0b0001, 4);
                out.extend_from_slice(&bits[..2 + screen_content]);
                put(&mut out, 1, 1);
                put(&mut out, frame.0 - 1, size_bits);
                put(&mut out, frame.1 - 1, size_bits);
                // render_and_frame_size_different and, for screen content, allow_intrabc.
                let kept = 2 + screen_content + 1 + screen_content;
                out.extend_from_slice(&bits[2 + screen_content..kept]);
                put(&mut out, 1, 1);
                out.extend_from_slice(&bits[kept..]);
            },
            _ => out = bits,
        }
        let payload: Vec<u8> = out.chunks(8).map(|bits| bits.iter().enumerate().fold(0, |byte, (at, &bit)| byte | u8::from(bit) << (7 - at))).collect();
        stream.push(header);
        let mut size = payload.len();
        while size > 127 { stream.push(size as u8 | 128); size >>= 7; }
        stream.push(size as u8);
        stream.extend(payload);
    }
    stream
}
