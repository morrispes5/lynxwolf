//! A PNG file from RGB pixels, stored without compression: enough for a tool, and no new
//! dependency.

use bevy::math::UVec2;

/// The bytes of a PNG of `size` with `rgb` pixels, row by row from the top.
pub fn encode(size: UVec2, rgb: &[u8]) -> Vec<u8> {
    let row = size.x as usize * 3;
    // Each row starts with its filter: none.
    let raw: Vec<u8> = rgb
        .chunks(row.max(1))
        .flat_map(|r| std::iter::once(0).chain(r.iter().copied()))
        .collect();
    let mut header = Vec::new();
    header.extend(size.x.to_be_bytes());
    header.extend(size.y.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &zlib(&raw));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend(kind);
    out.extend(data);
    let sum = crc32(&out[start..]);
    out.extend(sum.to_be_bytes());
}

/// `raw` in stored blocks of at most 65,535 bytes.
fn zlib(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let blocks = raw.len().div_ceil(0xffff);
    for (i, block) in raw.chunks(0xffff).enumerate() {
        out.push(u8::from(i + 1 == blocks));
        let len = block.len() as u16;
        out.extend(len.to_le_bytes());
        out.extend((!len).to_le_bytes());
        out.extend(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in raw {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    out.extend(((b << 16) | a).to_be_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}
