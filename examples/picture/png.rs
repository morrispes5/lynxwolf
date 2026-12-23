//! A PNG file from RGB pixels, packed just enough for pixel art (repeats of the pixel before
//! and of the row above), so the site's pictures stay small without a new dependency.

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
    chunk(&mut out, b"IDAT", &zlib(&raw, row + 1));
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

/// `raw` as one deflate block with the fixed Huffman codes; `stride` is the bytes of a row.
fn zlib(raw: &[u8], stride: usize) -> Vec<u8> {
    let mut bits = Bits::default();
    bits.put(0b011, 3); // the last block, fixed codes
    let mut at = 0;
    while at < raw.len() {
        let run = |back: usize| match at.checked_sub(back) {
            Some(from) => (0..258.min(raw.len() - at))
                .take_while(|i| raw[from + i] == raw[at + i])
                .count(),
            None => 0,
        };
        // A pixel to the left is three bytes back, a pixel above one row back.
        let back = if run(3) >= run(stride) { 3 } else { stride };
        let len = run(back);
        if len < 3 {
            bits.symbol(u32::from(raw[at]));
            at += 1;
            continue;
        }
        bits.length(len as u32);
        bits.distance(back as u32);
        at += len;
    }
    bits.symbol(256);
    let mut out = vec![0x78, 0x01];
    out.extend(bits.finish());
    let (mut a, mut b) = (1u32, 0u32);
    for byte in raw {
        a = (a + u32::from(*byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    out.extend(((b << 16) | a).to_be_bytes());
    out
}

/// A deflate bit stream, filled from the low bit of each byte.
#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    held: u32,
    count: u32,
}

impl Bits {
    fn put(&mut self, value: u32, width: u32) {
        self.held |= value << self.count;
        self.count += width;
        while self.count >= 8 {
            self.out.push(self.held as u8);
            self.held >>= 8;
            self.count -= 8;
        }
    }

    /// Huffman codes go in from their high bit.
    fn code(&mut self, code: u32, width: u32) {
        self.put(code.reverse_bits() >> (32 - width), width);
    }

    /// A literal byte, the end mark (256) or a length code (257 to 285).
    fn symbol(&mut self, symbol: u32) {
        match symbol {
            0..=143 => self.code(0x30 + symbol, 8),
            144..=255 => self.code(0x190 + symbol - 144, 9),
            256..=279 => self.code(symbol - 256, 7),
            _ => self.code(0xc0 + symbol - 280, 8),
        }
    }

    /// A repeat of 3 to 258 bytes: codes come in groups of four that share their extra bits.
    fn length(&mut self, len: u32) {
        if len == 258 {
            self.symbol(285);
        } else if len <= 10 {
            self.symbol(254 + len);
        } else {
            let rest = len - 3;
            let extra = rest.ilog2() - 2;
            self.symbol(261 + 4 * extra + ((rest >> extra) & 3));
            self.put(rest & ((1 << extra) - 1), extra);
        }
    }

    /// How far back (1 to 32768): codes come in pairs that share their extra bits.
    fn distance(&mut self, back: u32) {
        let rest = back - 1;
        if rest < 4 {
            self.code(rest, 5);
        } else {
            let extra = rest.ilog2() - 1;
            self.code(2 * extra + 2 + ((rest >> extra) & 1), 5);
            self.put(rest & ((1 << extra) - 1), extra);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        self.put(0, 7);
        self.out
    }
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
