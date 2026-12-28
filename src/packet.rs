//! A bounded BI_RLE8 frame. Each complete image is submitted with one GDI call.
//! On overflow the caller falls back to uncompressed strips of the same scene.
use crate::{draw::*, flight::*, Screen};
pub const LIMIT: usize = 49152;
#[repr(align(4))]
pub struct Packet {
    pub data: [u8; LIMIT],
}
impl Packet {
    pub fn encode(&mut self, s: &mut Screen, f: &Flight) -> usize {
        // Generate top down and write backwards to make a bottom-up bitmap.
        let mut n = LIMIT - 2;
        self.data[n] = 0;
        self.data[n + 1] = 1;
        for i in 0..H / ROWS {
            s.render(f, i * ROWS);
            for row in s.g.px.chunks_exact(W) {
                if n < 2 * W + 2 {
                    return 0;
                }
                n -= 2;
                self.data[n] = 0;
                self.data[n + 1] = 0;
                let mut r = W;
                while r > 0 {
                    let c = row[r - 1];
                    let mut l = r - 1;
                    let stop = r.saturating_sub(255);
                    while l > stop && row[l - 1] == c {
                        l -= 1
                    }
                    n -= 2;
                    self.data[n] = (r - l) as u8;
                    self.data[n + 1] = c;
                    r = l;
                }
            }
        }
        LIMIT - n
    }
}
