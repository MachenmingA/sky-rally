//! Modern sans-serif HD bitmaps (32x32 YaHei Bold + 16x24 Segoe UI Bold)
//! with a compact 12x12 sans-serif + 5x7 fallback for the Lite profile.
use crate::{color::*, draw::*};
include!("chars.rs");

#[cfg(not(hd))]
fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [15, 16, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'+' => [0, 4, 4, 31, 4, 4, 0],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b':' => [0, 4, 4, 0, 4, 4, 0],
        b'.' => [0, 0, 0, 0, 0, 12, 12],
        b'%' => [17, 2, 2, 4, 8, 8, 17],
        b'>' => [8, 4, 2, 1, 2, 4, 8],
        b'<' => [2, 4, 8, 16, 8, 4, 2],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        _ => [0; 7],
    }
}

#[inline]
pub fn length(s: &str) -> i32 {
    s.chars()
        .map(|c| if c.is_ascii() { 6 } else { 13 })
        .sum::<i32>()
        - 1
}

#[cfg(hd)]
#[inline]
fn blit_row_32(g: &mut Canvas, px: i32, py: i32, mut bits: u32, s: i32, c: Ink) {
    while bits != 0 {
        let start = bits.trailing_zeros() as i32;
        let shifted = bits >> start;
        let run = shifted.trailing_ones() as i32;
        let x0 = px + start * s;
        let x1 = x0 + run * s;
        for dy in 0..s {
            g.fine_span(x0, x1, py + dy, c);
        }
        if start + run >= 32 {
            break;
        }
        bits &= !(((1u32 << run) - 1) << start);
    }
}

#[cfg(hd)]
#[inline]
fn blit_row_16(g: &mut Canvas, px: i32, py: i32, mut bits: u16, s: i32, c: Ink) {
    while bits != 0 {
        let start = bits.trailing_zeros() as i32;
        let shifted = bits >> start;
        let run = shifted.trailing_ones() as i32;
        let x0 = px + start * s;
        let x1 = x0 + run * s;
        for dy in 0..s {
            g.fine_span(x0, x1, py + dy, c);
        }
        if start + run >= 16 {
            break;
        }
        bits &= !(((1u16 << run) - 1) << start);
    }
}

impl Canvas {
    #[cfg(hd)]
    pub fn letter(&mut self, x: i32, y: i32, code: u8, scale: i32, c: Ink) {
        if !(32..=126).contains(&code) {
            return;
        }
        let y_top = y * SS as i32 - 2 * scale;
        let y_bot = y_top + 24 * scale;
        let sy0 = self.top * SS as i32;
        let sy1 = sy0 + (ROWS * SS) as i32;
        if y_bot + scale <= sy0 || y_top >= sy1 {
            return;
        }
        let ptr = (code as usize - 32) * 48;
        let px = x * SS as i32 + scale;
        if c != INK && c != NAVY {
            for j in 0..24 {
                let q = ptr + j * 2;
                let bits = u16::from_le_bytes([ASCII_HD[q], ASCII_HD[q + 1]]);
                if bits != 0 {
                    blit_row_16(self, px + scale, y_top + j as i32 * scale + scale, bits, scale, INK);
                }
            }
        }
        for j in 0..24 {
            let q = ptr + j * 2;
            let bits = u16::from_le_bytes([ASCII_HD[q], ASCII_HD[q + 1]]);
            if bits != 0 {
                blit_row_16(self, px, y_top + j as i32 * scale, bits, scale, c);
            }
        }
    }

    #[cfg(not(hd))]
    pub fn letter(&mut self, x: i32, y: i32, code: u8, scale: i32, c: Ink) {
        for (j, row) in glyph(code).iter().enumerate() {
            for i in 0..5 {
                if row & (16 >> i) != 0 {
                    self.rect(x + i * scale, y + j as i32 * scale, scale, scale, c);
                }
            }
        }
    }

    pub fn spaced(&mut self, x: i32, y: i32, label: &str, gap: i32, c: Ink) {
        for (i, b) in label.bytes().enumerate() {
            self.letter(x + i as i32 * (5 + gap), y, b, 1, c)
        }
    }

    #[cfg(hd)]
    pub fn text_sized(&mut self, mut x: i32, y: i32, label: &str, s: i32, c: Ink) {
        if y + 13 * s <= self.top || y - 1 >= self.top + ROWS as i32 {
            return;
        }
        for ch in label.chars() {
            if ch.is_ascii() {
                self.letter(x, y + 2 * s, ch as u8, s, c);
                x += 6 * s;
                continue;
            }
            if let Ok(i) = CODES.binary_search(&(ch as u16)) {
                let ptr = i * 128;
                let px = x * SS as i32 + 3 * s;
                let py = y * SS as i32 + 2 * s;
                if c != INK && c != NAVY {
                    for j in 0..32 {
                        let q = ptr + j * 4;
                        let bits = u32::from_le_bytes([
                            TEXT_HD[q],
                            TEXT_HD[q + 1],
                            TEXT_HD[q + 2],
                            TEXT_HD[q + 3],
                        ]);
                        if bits != 0 {
                            blit_row_32(self, px + s, py + j as i32 * s + s, bits, s, INK);
                        }
                    }
                }
                for j in 0..32 {
                    let q = ptr + j * 4;
                    let bits = u32::from_le_bytes([
                        TEXT_HD[q],
                        TEXT_HD[q + 1],
                        TEXT_HD[q + 2],
                        TEXT_HD[q + 3],
                    ]);
                    if bits != 0 {
                        blit_row_32(self, px, py + j as i32 * s, bits, s, c);
                    }
                }
            }
            x += 13 * s;
        }
    }

    #[cfg(not(hd))]
    pub fn text_sized(&mut self, mut x: i32, y: i32, label: &str, s: i32, c: Ink) {
        if y + 12 * s <= self.top || y >= self.top + ROWS as i32 {
            return;
        }
        for ch in label.chars() {
            if ch.is_ascii() {
                self.letter(x, y + 2 * s, ch as u8, s, c);
                x += 6 * s;
                continue;
            }
            if let Ok(i) = CODES.binary_search(&(ch as u16)) {
                let ptr = i * 24;
                for j in 0..12 {
                    let q = ptr + j * 2;
                    let mut bits = u16::from_le_bytes([TEXT[q], TEXT[q + 1]]);
                    while bits != 0 {
                        let pos = bits.trailing_zeros() as i32;
                        self.rect(x + pos * s, y + j as i32 * s, s, s, c);
                        bits &= bits - 1;
                    }
                }
            }
            x += 13 * s;
        }
    }

    pub fn text(&mut self, x: i32, y: i32, label: &str, c: Ink) {
        self.text_sized(x, y, label, 1, c)
    }

    pub fn centered(&mut self, x: i32, y: i32, label: &str, c: Ink) {
        self.text(x - length(label) / 2, y, label, c)
    }

    pub fn big(&mut self, x: i32, y: i32, label: &str, c: Ink) {
        let left = x - length(label);
        self.text_sized(left, y + 2, label, 2, INK);
        self.text_sized(left, y, label, 2, c);
    }

    pub fn number(&mut self, mut x: i32, y: i32, mut value: u32, minimum: u32, scale: i32, c: Ink) {
        let mut digits = [0; 10];
        let mut n = 0;
        loop {
            digits[n] = b'0' + (value % 10) as u8;
            n += 1;
            value /= 10;
            if (value == 0 && n as u32 >= minimum) || n == 10 {
                break;
            }
        }
        for &code in digits[..n].iter().rev() {
            self.letter(x, y, code, scale, c);
            x += 6 * scale;
        }
    }

    pub fn logo(&mut self, x: i32, y: i32) {
        let pal = [0, INK, TEAL, AQUA, WHITE, PAPER];
        let mut left = 0;
        let mut row = y;
        for run in include_bytes!("title.bin") {
            let right = left + (run & 31) as i32;
            if *run >= 32 {
                self.span(x + left, x + right, row, pal[(run >> 5) as usize]);
            }
            left = right;
            if left == 174 {
                left = 0;
                row += 1;
            }
        }
    }
}
