//! Animated GIF pictures (GIF89a, CompuServe 1990: the file format, its LZW image data and the
//! Netscape looping extension), so a clip plays in any browser, slide or mail without a video
//! encoder.
//!
//! One palette serves every frame: the 256 colours used most, counted at 5 bits a channel, each
//! pixel then taking the nearest of them. Result pictures are bands of a few colours on a plain
//! background, so the palette holds them whole; shading between edges comes out in the nearest
//! colours, which a clip shown at speed hides.

/// A frame: width, height, its RGBA pixels, row by row from the top, and how long it shows, in
/// hundredths of a second.
pub struct Frame<'a> {
    pub width: usize,
    pub height: usize,
    pub rgba: &'a [u8],
    pub delay: u16,
}

/// The most pixels an animation holds, all frames together (about 2 GB of frame data unpacked).
pub const MAX_PIXELS: usize = 500_000_000;

/// The GIF file of `frames`, all of the first's size, each shown for its delay, looping for ever;
/// `None` for no frames, frames of differing or oversized sizes, or too many pixels.
pub fn encode(frames: &[Frame<'_>]) -> Option<Vec<u8>> {
    let first = frames.first()?;
    let (w, h) = (first.width, first.height);
    let (gw, gh) = (u16::try_from(w).ok()?, u16::try_from(h).ok()?);
    if w == 0 || h == 0 || w.checked_mul(h)?.checked_mul(frames.len())? > MAX_PIXELS {
        return None;
    }
    if frames.iter().any(|f| f.width != w || f.height != h || f.rgba.len() != w * h * 4) {
        return None;
    }
    let palette = palette(frames);
    // Each 5-bit bin's nearest palette entry, found once.
    let mut nearest: Vec<Option<u8>> = vec![None; 1 << 15];
    let mut index_of = |px: &[u8]| -> u8 {
        let bin = bin(px);
        if let Some(Some(i)) = nearest.get(bin) {
            return *i;
        }
        let c = centre(bin);
        let best = palette
            .iter()
            .enumerate()
            .min_by_key(|(_, p)| (0..3).map(|k| (i32::from(p[k]) - i32::from(c[k])).pow(2)).sum::<i32>())
            .map_or(0, |(i, _)| u8::try_from(i).unwrap_or(0));
        if let Some(n) = nearest.get_mut(bin) {
            *n = Some(best);
        }
        best
    };
    let mut out = Vec::with_capacity(1024 + w * h * frames.len() / 2);
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&gw.to_le_bytes());
    out.extend_from_slice(&gh.to_le_bytes());
    // A global colour table of 256 entries, 8 bits a channel.
    out.extend_from_slice(&[0xF7, 0, 0]);
    for k in 0..256 {
        out.extend_from_slice(&palette.get(k).copied().unwrap_or([0, 0, 0]));
    }
    // Loop for ever (the Netscape application extension).
    out.extend_from_slice(&[0x21, 0xFF, 0x0B]);
    out.extend_from_slice(b"NETSCAPE2.0");
    out.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);
    for f in frames {
        // Graphic control: no disposal, the delay, no transparency.
        out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x00]);
        out.extend_from_slice(&f.delay.to_le_bytes());
        out.extend_from_slice(&[0x00, 0x00]);
        // The image: the whole screen, no local table.
        out.push(0x2C);
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&gw.to_le_bytes());
        out.extend_from_slice(&gh.to_le_bytes());
        out.push(0);
        let indices: Vec<u8> = f.rgba.as_chunks::<4>().0.iter().map(|px| index_of(px)).collect();
        let data = weezl::encode::Encoder::new(weezl::BitOrder::Lsb, 8).encode(&indices).ok()?;
        out.push(8);
        for block in data.chunks(255) {
            out.push(u8::try_from(block.len()).ok()?);
            out.extend_from_slice(block);
        }
        out.push(0);
    }
    out.push(0x3B);
    Some(out)
}

/// A pixel's 5-bit-a-channel bin.
fn bin(px: &[u8]) -> usize {
    let c = |k: usize| usize::from(px.get(k).copied().unwrap_or(0) >> 3);
    (c(0) << 10) | (c(1) << 5) | c(2)
}

/// The colour at the middle of a bin.
fn centre(bin: usize) -> [u8; 3] {
    let c = |shift: usize| u8::try_from((((bin >> shift) & 31) << 3) | 4).unwrap_or(0);
    [c(10), c(5), c(0)]
}

/// The 256 colours used most (bins counted over every frame), each the mean of its bin's pixels.
fn palette(frames: &[Frame<'_>]) -> Vec<[u8; 3]> {
    let mut count = vec![0u64; 1 << 15];
    let mut sum = vec![[0u64; 3]; 1 << 15];
    for f in frames {
        for px in f.rgba.as_chunks::<4>().0 {
            let b = bin(px);
            if let (Some(n), Some(s)) = (count.get_mut(b), sum.get_mut(b)) {
                *n += 1;
                for (total, c) in s.iter_mut().zip(px) {
                    *total += u64::from(*c);
                }
            }
        }
    }
    let mut used: Vec<usize> = (0..count.len()).filter(|b| count.get(*b).is_some_and(|n| *n > 0)).collect();
    used.sort_by(|a, b| count[*b].cmp(&count[*a]).then(a.cmp(b)));
    used.truncate(256);
    used.iter().map(|b| sum[*b].map(|s| u8::try_from(s / count[*b].max(1)).unwrap_or(u8::MAX))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two frames of a few colours: a GIF89a that loops, with two images, whose decoded first
    /// pixels are the colours drawn (LZW read back with the same codec).
    #[test]
    fn two_frames_make_a_looping_gif() {
        let (w, h) = (4usize, 3usize);
        let a: Vec<u8> = (0..w * h).flat_map(|i| if i % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }).collect();
        let b: Vec<u8> = (0..w * h).flat_map(|_| [0, 255, 0, 255]).collect();
        let gif = encode(&[Frame { width: w, height: h, rgba: &a, delay: 8 }, Frame { width: w, height: h, rgba: &b, delay: 8 }]).unwrap();
        assert_eq!(&gif[..6], b"GIF89a");
        assert_eq!(u16::from_le_bytes([gif[6], gif[7]]), 4);
        assert!(gif.windows(11).any(|x| x == b"NETSCAPE2.0"));
        assert!(gif.iter().filter(|b| **b == 0x2C).count() >= 2);
        assert_eq!(*gif.last().unwrap(), 0x3B);
        // The first image's data: after the header (13), the table (768), the loop (19) and the
        // control (8) and descriptor (10) blocks, the code size, then one sub-block.
        let at = 13 + 768 + 19 + 8 + 10;
        assert_eq!(gif[at], 8);
        let len = gif[at + 1] as usize;
        let decoded = weezl::decode::Decoder::new(weezl::BitOrder::Lsb, 8).decode(&gif[at + 2..at + 2 + len]).unwrap();
        assert_eq!(decoded.len(), w * h);
        let colour = |i: u8| [gif[13 + 3 * i as usize], gif[14 + 3 * i as usize], gif[15 + 3 * i as usize]];
        assert!(colour(decoded[0])[0] > 240 && colour(decoded[1])[2] > 240, "{:?} {:?}", colour(decoded[0]), colour(decoded[1]));
    }

    /// No frames, frames of two sizes, or pixels missing: no file.
    #[test]
    fn unfit_frames_make_no_gif() {
        let px = vec![0u8; 16];
        assert!(encode(&[]).is_none());
        assert!(encode(&[Frame { width: 2, height: 2, rgba: &px, delay: 5 }, Frame { width: 4, height: 1, rgba: &px, delay: 5 }]).is_none());
        assert!(encode(&[Frame { width: 3, height: 2, rgba: &px, delay: 5 }]).is_none());
        assert!(encode(&[Frame { width: 0, height: 2, rgba: &px, delay: 5 }]).is_none());
    }
}
