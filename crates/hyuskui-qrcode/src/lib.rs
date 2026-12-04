//! A QR code encoder (Model 2, ISO/IEC 18004) with no dependencies and no `unsafe`.
//!
//! It exists so that a QR code for a receive address comes from code you can read end to end:
//! mode selection, Reed–Solomon error correction, module placement and masking are all in this
//! one file.
//!
//! ```
//! use hyuskui_qrcode::{Ecc, QrCode};
//!
//! let qr = QrCode::encode_text("HELLO WORLD", Ecc::Quartile).unwrap();
//! assert_eq!(qr.version(), 1);
//! assert_eq!(qr.size(), 21);
//!
//! // Draw it: one square per dark module, plus a light quiet zone around the symbol.
//! for y in 0..qr.size() {
//!     for x in 0..qr.size() {
//!         let _dark = qr.module(x, y);
//!     }
//! }
//! ```
//!
//! The input is encoded in a single segment using the densest mode that covers all of it:
//! numeric (`0`–`9`), alphanumeric (`0`–`9`, `A`–`Z`, space and `$%*+-./:`), or bytes. URI schemes
//! are case-insensitive, so uppercasing an address URI where its format allows it (for example
//! `BITCOIN:BC1Q...`) lets it use the alphanumeric mode and a smaller symbol.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

/// How much of the symbol can be damaged and still be read: about 7%, 15%, 25% or 30%.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ecc {
    Low,
    Medium,
    Quartile,
    High,
}

impl Ecc {
    const ALL: [Ecc; 4] = [Ecc::Low, Ecc::Medium, Ecc::Quartile, Ecc::High];

    fn index(self) -> usize {
        self as usize
    }

    /// The two bits the format information uses, which are not in order of strength.
    fn format_bits(self) -> u32 {
        match self {
            Ecc::Low => 1,
            Ecc::Medium => 0,
            Ecc::Quartile => 3,
            Ecc::High => 2,
        }
    }
}

/// How the data is packed into bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// `0`–`9`, 10 bits per 3 digits.
    Numeric,
    /// `0`–`9`, `A`–`Z`, space and `$%*+-./:`, 11 bits per 2 characters.
    Alphanumeric,
    /// Any bytes, 8 bits each.
    Byte,
}

impl Mode {
    /// The densest single mode that can hold all of `data`.
    pub fn for_data(data: &[u8]) -> Mode {
        if data.iter().all(u8::is_ascii_digit) {
            Mode::Numeric
        } else if data.iter().all(|&b| alphanumeric_value(b).is_some()) {
            Mode::Alphanumeric
        } else {
            Mode::Byte
        }
    }

    fn indicator(self) -> u32 {
        match self {
            Mode::Numeric => 0b0001,
            Mode::Alphanumeric => 0b0010,
            Mode::Byte => 0b0100,
        }
    }

    fn char_count_bits(self, version: u8) -> usize {
        let band = match version {
            1..=9 => 0,
            10..=26 => 1,
            _ => 2,
        };
        match self {
            Mode::Numeric => [10, 12, 14][band],
            Mode::Alphanumeric => [9, 11, 13][band],
            Mode::Byte => [8, 16, 16][band],
        }
    }

    fn data_bits(self, len: usize) -> usize {
        match self {
            Mode::Numeric => len / 3 * 10 + [0, 4, 7][len % 3],
            Mode::Alphanumeric => len / 2 * 11 + (len % 2) * 6,
            Mode::Byte => len * 8,
        }
    }
}

const ALPHANUMERIC: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

fn alphanumeric_value(b: u8) -> Option<u32> {
    ALPHANUMERIC.iter().position(|&c| c == b).map(|i| i as u32)
}

/// One of the eight XOR patterns applied to the data area so it doesn't form shapes a scanner
/// could mistake for finder patterns, or large blocks of one color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mask(u8);

impl Mask {
    /// Mask pattern `0`–`7`. Panics on anything larger.
    pub const fn new(pattern: u8) -> Mask {
        assert!(pattern < 8, "QR mask patterns are 0 to 7");
        Mask(pattern)
    }

    pub const fn value(self) -> u8 {
        self.0
    }

    fn applies(self, x: usize, y: usize) -> bool {
        match self.0 {
            0 => (x + y).is_multiple_of(2),
            1 => y.is_multiple_of(2),
            2 => x.is_multiple_of(3),
            3 => (x + y).is_multiple_of(3),
            4 => (x / 3 + y / 2).is_multiple_of(2),
            5 => x * y % 2 + x * y % 3 == 0,
            6 => (x * y % 2 + x * y % 3).is_multiple_of(2),
            _ => ((x + y) % 2 + x * y % 3).is_multiple_of(2),
        }
    }
}

/// The data doesn't fit in the largest allowed version at the requested error correction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataTooLong;

impl fmt::Display for DataTooLong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("data too long for a QR code at this error correction level")
    }
}

impl core::error::Error for DataTooLong {}

/// Settings for [`QrCode::encode_with`]. `Options::new(ecc)` gives the defaults [`QrCode::encode`]
/// uses: any version from 1 to 40, no ECC boost, the mask with the lowest penalty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub ecc: Ecc,
    /// Raise the error correction level as far as it goes without needing a larger version.
    /// Off by default so the level you ask for is the level you get.
    pub boost_ecc: bool,
    /// Use this mask instead of scoring all eight.
    pub mask: Option<Mask>,
    /// The smallest version to use, 1–40.
    pub min_version: u8,
    /// The largest version to use, 1–40. Data that doesn't fit is a [`DataTooLong`].
    pub max_version: u8,
}

impl Options {
    pub const fn new(ecc: Ecc) -> Options {
        Options {
            ecc,
            boost_ecc: false,
            mask: None,
            min_version: 1,
            max_version: 40,
        }
    }
}

/// An encoded QR code symbol: a square grid of dark and light modules, without the quiet zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrCode {
    version: u8,
    size: usize,
    ecc: Ecc,
    mask: Mask,
    mode: Mode,
    modules: Vec<bool>,
}

impl QrCode {
    /// Encodes `data` in the smallest version that fits, at error correction level `ecc`.
    pub fn encode(data: &[u8], ecc: Ecc) -> Result<QrCode, DataTooLong> {
        QrCode::encode_with(data, Options::new(ecc))
    }

    /// Encodes the UTF-8 bytes of `text`. Same as [`QrCode::encode`].
    pub fn encode_text(text: &str, ecc: Ecc) -> Result<QrCode, DataTooLong> {
        QrCode::encode(text.as_bytes(), ecc)
    }

    /// Encodes `data` with explicit [`Options`].
    ///
    /// Panics if `min_version` or `max_version` is outside 1–40 or `min_version > max_version`.
    pub fn encode_with(data: &[u8], options: Options) -> Result<QrCode, DataTooLong> {
        let Options {
            mut ecc,
            boost_ecc,
            mask,
            min_version,
            max_version,
        } = options;
        assert!(
            (1..=40).contains(&min_version) && min_version <= max_version && max_version <= 40,
            "QR versions are 1 to 40"
        );
        let mode = Mode::for_data(data);

        let mut version = min_version;
        let bits = loop {
            if let Some(bits) = segment_bits(mode, data.len(), version)
                && bits <= data_codewords(version, ecc) * 8
            {
                break bits;
            }
            if version == max_version {
                return Err(DataTooLong);
            }
            version += 1;
        };
        if boost_ecc {
            let requested = ecc;
            for stronger in Ecc::ALL.into_iter().filter(|&e| e > requested) {
                if bits <= data_codewords(version, stronger) * 8 {
                    ecc = stronger;
                }
            }
        }

        let codewords = add_ecc_and_interleave(&data_codewords_for(data, mode, version, ecc), version, ecc);
        Ok(QrCode::from_codewords(version, ecc, mode, &codewords, mask))
    }

    /// Modules per side, `17 + 4 * version`. Leave a light quiet zone around it when drawing.
    pub fn size(&self) -> usize {
        self.size
    }

    /// `true` for a dark module. `(0, 0)` is the top left; out-of-range coordinates are light,
    /// so a renderer can read the quiet zone through this too.
    pub fn module(&self, x: usize, y: usize) -> bool {
        x < self.size && y < self.size && self.modules[y * self.size + x]
    }

    /// 1–40.
    pub fn version(&self) -> u8 {
        self.version
    }

    /// The error correction level actually used, which can be higher than requested with
    /// [`Options::boost_ecc`].
    pub fn ecc(&self) -> Ecc {
        self.ecc
    }

    pub fn mask(&self) -> Mask {
        self.mask
    }

    /// The mode the data was packed in.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    fn from_codewords(version: u8, ecc: Ecc, mode: Mode, codewords: &[u8], mask: Option<Mask>) -> QrCode {
        let size = version as usize * 4 + 17;
        let mut grid = Grid {
            size,
            modules: vec![false; size * size],
            function: vec![false; size * size],
        };
        grid.draw_function_patterns(version);
        grid.draw_codewords(codewords);

        let mask = mask.unwrap_or_else(|| {
            let mut best = (u32::MAX, Mask(0));
            for pattern in 0..8 {
                let mask = Mask(pattern);
                grid.apply_mask(mask);
                grid.draw_format(ecc, mask);
                let penalty = grid.penalty();
                if penalty < best.0 {
                    best = (penalty, mask);
                }
                // XOR again to undo it.
                grid.apply_mask(mask);
            }
            best.1
        });
        grid.apply_mask(mask);
        grid.draw_format(ecc, mask);

        QrCode {
            version,
            size,
            ecc,
            mask,
            mode,
            modules: grid.modules,
        }
    }
}

/// Header plus data bits for one segment, or `None` if the length doesn't fit the count field.
fn segment_bits(mode: Mode, len: usize, version: u8) -> Option<usize> {
    let count_bits = mode.char_count_bits(version);
    (len < 1 << count_bits).then(|| 4 + count_bits + mode.data_bits(len))
}

struct BitBuffer {
    bytes: Vec<u8>,
    len: usize,
}

impl BitBuffer {
    fn push(&mut self, value: u32, bits: usize) {
        for i in (0..bits).rev() {
            if self.len.is_multiple_of(8) {
                self.bytes.push(0);
            }
            if (value >> i) & 1 != 0 {
                *self.bytes.last_mut().unwrap() |= 0x80 >> (self.len % 8);
            }
            self.len += 1;
        }
    }
}

/// The data codewords for a version and level: mode, count, data, terminator and padding.
fn data_codewords_for(data: &[u8], mode: Mode, version: u8, ecc: Ecc) -> Vec<u8> {
    let capacity = data_codewords(version, ecc);
    let mut buf = BitBuffer {
        bytes: Vec::with_capacity(capacity),
        len: 0,
    };
    buf.push(mode.indicator(), 4);
    buf.push(data.len() as u32, mode.char_count_bits(version));
    match mode {
        Mode::Numeric => {
            for chunk in data.chunks(3) {
                let value = chunk.iter().fold(0, |acc, &d| acc * 10 + u32::from(d - b'0'));
                buf.push(value, chunk.len() * 3 + 1);
            }
        }
        Mode::Alphanumeric => {
            for chunk in data.chunks(2) {
                let value = chunk
                    .iter()
                    .fold(0, |acc, &c| acc * 45 + alphanumeric_value(c).unwrap());
                buf.push(value, chunk.len() * 5 + 1);
            }
        }
        Mode::Byte => {
            for &b in data {
                buf.push(u32::from(b), 8);
            }
        }
    }
    // Terminator of up to four zero bits, then zeros to the byte boundary (push(0, n) only
    // extends the length; new bytes start at zero).
    let terminator = (capacity * 8 - buf.len).min(4);
    buf.push(0, terminator);
    buf.push(0, (8 - buf.len % 8) % 8);
    for pad in [0xEC, 0x11].into_iter().cycle() {
        if buf.bytes.len() == capacity {
            break;
        }
        buf.bytes.push(pad);
    }
    buf.bytes
}

/// Splits the data into blocks, appends each block's Reed–Solomon codewords, and interleaves
/// them: first byte of every block, second byte of every block, and so on, then the same for
/// the error correction bytes.
fn add_ecc_and_interleave(data: &[u8], version: u8, ecc: Ecc) -> Vec<u8> {
    let num_blocks = NUM_BLOCKS[ecc.index()][version as usize] as usize;
    let ecc_len = ECC_PER_BLOCK[ecc.index()][version as usize] as usize;
    let raw = raw_data_modules(version) / 8;
    let num_short = num_blocks - raw % num_blocks;
    let short_data_len = raw / num_blocks - ecc_len;

    let generator = rs_generator(ecc_len);
    let mut blocks: Vec<(&[u8], Vec<u8>)> = Vec::with_capacity(num_blocks);
    let mut rest = data;
    for i in 0..num_blocks {
        let len = short_data_len + usize::from(i >= num_short);
        let (block, tail) = rest.split_at(len);
        rest = tail;
        blocks.push((block, rs_remainder(block, &generator)));
    }

    let mut out = Vec::with_capacity(raw);
    for i in 0..=short_data_len {
        for (block, _) in &blocks {
            if let Some(&b) = block.get(i) {
                out.push(b);
            }
        }
    }
    for i in 0..ecc_len {
        for (_, ecc) in &blocks {
            out.push(ecc[i]);
        }
    }
    out
}

/// Multiplication in GF(2^8) modulo the QR polynomial x^8 + x^4 + x^3 + x^2 + 1.
fn gf_mul(x: u8, y: u8) -> u8 {
    let mut z: u8 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * 0x1D);
        z ^= ((y >> i) & 1) * x;
    }
    z
}

/// Coefficients of the generator polynomial (x - α^0)(x - α^1)...(x - α^(degree-1)), highest
/// power first, with the leading 1 left out.
fn rs_generator(degree: usize) -> Vec<u8> {
    let mut result = vec![0u8; degree];
    result[degree - 1] = 1;
    let mut root: u8 = 1;
    for _ in 0..degree {
        for j in 0..degree {
            result[j] = gf_mul(result[j], root);
            if j + 1 < degree {
                result[j] ^= result[j + 1];
            }
        }
        root = gf_mul(root, 0x02);
    }
    result
}

/// The remainder of `data * x^degree` divided by the generator: the error correction codewords.
fn rs_remainder(data: &[u8], generator: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; generator.len()];
    for &b in data {
        let factor = b ^ result.remove(0);
        result.push(0);
        for (r, &g) in result.iter_mut().zip(generator) {
            *r ^= gf_mul(g, factor);
        }
    }
    result
}

/// Modules left for data and error correction once the function patterns are drawn, including
/// the 0–7 remainder bits.
fn raw_data_modules(version: u8) -> usize {
    let v = version as usize;
    let mut result = (16 * v + 128) * v + 64;
    if v >= 2 {
        let num_align = v / 7 + 2;
        result -= (25 * num_align - 10) * num_align - 55;
        if v >= 7 {
            result -= 36;
        }
    }
    result
}

fn data_codewords(version: u8, ecc: Ecc) -> usize {
    let v = version as usize;
    raw_data_modules(version) / 8 - ECC_PER_BLOCK[ecc.index()][v] as usize * NUM_BLOCKS[ecc.index()][v] as usize
}

/// Centers of the alignment patterns along one axis.
fn alignment_positions(version: u8) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let v = version as usize;
    let count = v / 7 + 2;
    let step = if v == 32 {
        26
    } else {
        (v * 4 + count * 2 + 1) / (count * 2 - 2) * 2
    };
    let size = v * 4 + 17;
    let mut result: Vec<usize> = (0..count - 1).map(|i| size - 7 - i * step).collect();
    result.push(6);
    result.reverse();
    result
}

/// The 15 format bits: level and mask, a BCH(15,5) code, XORed with 101010000010010.
fn format_bits(ecc: Ecc, mask: Mask) -> u32 {
    let data = ecc.format_bits() << 3 | u32::from(mask.0);
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ ((rem >> 9) * 0x537);
    }
    (data << 10 | rem) ^ 0x5412
}

/// The 18 version bits for versions 7 and up: the version and a BCH(18,6) code.
fn version_bits(version: u8) -> u32 {
    let mut rem = u32::from(version);
    for _ in 0..12 {
        rem = (rem << 1) ^ ((rem >> 11) * 0x1F25);
    }
    u32::from(version) << 12 | rem
}

struct Grid {
    size: usize,
    modules: Vec<bool>,
    /// Modules that belong to function patterns, which masking and data placement skip.
    function: Vec<bool>,
}

impl Grid {
    fn get(&self, x: usize, y: usize) -> bool {
        self.modules[y * self.size + x]
    }

    fn set_function(&mut self, x: usize, y: usize, dark: bool) {
        self.modules[y * self.size + x] = dark;
        self.function[y * self.size + x] = true;
    }

    fn draw_function_patterns(&mut self, version: u8) {
        let size = self.size;
        for i in 0..size {
            self.set_function(6, i, i % 2 == 0);
            self.set_function(i, 6, i % 2 == 0);
        }
        // Finder patterns with their separators.
        for (cx, cy) in [(3, 3), (size - 4, 3), (3, size - 4)] {
            for dy in -4isize..=4 {
                for dx in -4isize..=4 {
                    let (x, y) = (cx as isize + dx, cy as isize + dy);
                    if (0..size as isize).contains(&x) && (0..size as isize).contains(&y) {
                        let dist = dx.abs().max(dy.abs());
                        self.set_function(x as usize, y as usize, dist != 2 && dist != 4);
                    }
                }
            }
        }
        // Alignment patterns everywhere on the position grid except over the three finders.
        let positions = alignment_positions(version);
        let last = positions.len().saturating_sub(1);
        for (i, &cy) in positions.iter().enumerate() {
            for (j, &cx) in positions.iter().enumerate() {
                if (i == 0 && j == 0) || (i == 0 && j == last) || (i == last && j == 0) {
                    continue;
                }
                for dy in -2isize..=2 {
                    for dx in -2isize..=2 {
                        let dark = dx.abs().max(dy.abs()) != 1;
                        self.set_function((cx as isize + dx) as usize, (cy as isize + dy) as usize, dark);
                    }
                }
            }
        }
        // Reserve the format areas now; draw_format fills them once the mask is known.
        self.draw_format(Ecc::Medium, Mask(0));
        if version >= 7 {
            let bits = version_bits(version);
            for i in 0..18 {
                let dark = (bits >> i) & 1 != 0;
                let (a, b) = (size - 11 + i % 3, i / 3);
                self.set_function(a, b, dark);
                self.set_function(b, a, dark);
            }
        }
    }

    fn draw_format(&mut self, ecc: Ecc, mask: Mask) {
        let bits = format_bits(ecc, mask);
        let bit = |i: usize| (bits >> i) & 1 != 0;
        let size = self.size;
        // Around the top-left finder.
        for i in 0..6 {
            self.set_function(8, i, bit(i));
        }
        self.set_function(8, 7, bit(6));
        self.set_function(8, 8, bit(7));
        self.set_function(7, 8, bit(8));
        for i in 9..15 {
            self.set_function(14 - i, 8, bit(i));
        }
        // The copy split between the other two finders.
        for i in 0..8 {
            self.set_function(size - 1 - i, 8, bit(i));
        }
        for i in 8..15 {
            self.set_function(8, size - 15 + i, bit(i));
        }
        // Always dark.
        self.set_function(8, size - 8, true);
    }

    /// Places codeword bits in the two-column zigzag from the bottom right, skipping the
    /// vertical timing column. Modules past the last codeword stay light (remainder bits).
    fn draw_codewords(&mut self, codewords: &[u8]) {
        let size = self.size;
        let total_bits = codewords.len() * 8;
        let mut i = 0;
        let mut right = size - 1;
        loop {
            if right == 6 {
                right = 5;
            }
            for vert in 0..size {
                for j in 0..2 {
                    let x = right - j;
                    let upward = (right + 1) & 2 == 0;
                    let y = if upward { size - 1 - vert } else { vert };
                    if !self.function[y * size + x] && i < total_bits {
                        self.modules[y * size + x] = (codewords[i / 8] >> (7 - i % 8)) & 1 != 0;
                        i += 1;
                    }
                }
            }
            if right < 2 {
                break;
            }
            right -= 2;
        }
        debug_assert_eq!(i, total_bits);
    }

    fn apply_mask(&mut self, mask: Mask) {
        for y in 0..self.size {
            for x in 0..self.size {
                let idx = y * self.size + x;
                if !self.function[idx] && mask.applies(x, y) {
                    self.modules[idx] ^= true;
                }
            }
        }
    }

    /// The standard penalty score: runs of five or more (N1), 2x2 blocks (N2), finder-like
    /// 1:1:3:1:1 patterns with four light modules on one side (N3), and dark/light imbalance (N4).
    fn penalty(&self) -> u32 {
        const N1: u32 = 3;
        const N2: u32 = 3;
        const N3: u32 = 40;
        const N4: u32 = 10;
        let size = self.size;
        let mut result = 0;

        for horizontal in [true, false] {
            for a in 0..size {
                let mut run_color = false;
                let mut run_len = 0;
                let mut history = RunHistory { size, runs: [0; 7] };
                for b in 0..size {
                    let dark = if horizontal { self.get(b, a) } else { self.get(a, b) };
                    if dark == run_color {
                        run_len += 1;
                        if run_len == 5 {
                            result += N1;
                        } else if run_len > 5 {
                            result += 1;
                        }
                    } else {
                        history.push(run_len);
                        if !run_color {
                            result += history.finder_like() * N3;
                        }
                        run_color = dark;
                        run_len = 1;
                    }
                }
                result += history.finish(run_color, run_len) * N3;
            }
        }

        for y in 0..size - 1 {
            for x in 0..size - 1 {
                let c = self.get(x, y);
                if c == self.get(x + 1, y) && c == self.get(x, y + 1) && c == self.get(x + 1, y + 1) {
                    result += N2;
                }
            }
        }

        let total = (size * size) as i64;
        let dark = self.modules.iter().filter(|&&m| m).count() as i64;
        // Smallest k with |dark/total - 1/2| <= (k + 1) / 20.
        let k = ((dark * 20 - total * 10).abs() + total - 1) / total - 1;
        result + k as u32 * N4
    }
}

/// The last seven run lengths along a row or column, newest first, for spotting 1:1:3:1:1
/// finder-like patterns. The area outside the symbol counts as light.
struct RunHistory {
    size: usize,
    runs: [usize; 7],
}

impl RunHistory {
    fn push(&mut self, mut len: usize) {
        if self.runs[0] == 0 {
            // The first run is light and continues into the quiet zone.
            len += self.size;
        }
        self.runs.copy_within(0..6, 1);
        self.runs[0] = len;
    }

    /// 0–2: a dark-light-dark×3-light-dark core with a light run of at least 4× on either side.
    fn finder_like(&self) -> u32 {
        let h = &self.runs;
        let n = h[1];
        let core = n > 0 && h[2] == n && h[3] == n * 3 && h[4] == n && h[5] == n;
        u32::from(core && h[0] >= n * 4 && h[6] >= n) + u32::from(core && h[6] >= n * 4 && h[0] >= n)
    }

    fn finish(&mut self, run_color: bool, mut run_len: usize) -> u32 {
        if run_color {
            self.push(run_len);
            run_len = 0;
        }
        // The trailing light run extends into the quiet zone.
        self.push(run_len + self.size);
        self.finder_like()
    }
}

/// Error correction codewords per block, by level then version (index 0 unused).
const ECC_PER_BLOCK: [[u8; 41]; 4] = [
    [
        0, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        0, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28,
        28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    ],
    [
        0, 13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30, 30, 30, 28, 30,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        0, 17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30, 30, 30, 30, 30,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
];

/// Error correction blocks, by level then version (index 0 unused).
const NUM_BLOCKS: [[u8; 41]; 4] = [
    [
        0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18,
        19, 19, 20, 21, 22, 24, 25,
    ],
    [
        0, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29,
        31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
    ],
    [
        0, 1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29, 34, 34, 35, 38, 40,
        43, 45, 48, 51, 53, 56, 59, 62, 65, 68,
    ],
    [
        0, 1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35, 37, 40, 42, 45,
        48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81,
    ],
];

#[cfg(test)]
mod tests;
