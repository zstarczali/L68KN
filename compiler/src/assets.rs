//! Converts PNG and WAV files to the data the runtime expects (runtime/gfx.s
//! and io.s describe the formats).
use std::collections::HashMap;
use std::path::Path;

pub const IMAGE: i32 = 1;
pub const SPRITE: i32 = 2;
pub const SAMPLE: i32 = 3;

pub fn convert(kind: i32, path: &Path) -> Result<Vec<u8>, String> {
    // a file converted before (`l68knc --convert`) is used as it is
    let data = std::fs::read(path).map_err(|_| "cannot read the file".to_string())?;
    let mut out = match kind {
        IMAGE => image(&data)?,
        SPRITE => sprite(&data)?,
        _ => sample(&data)?,
    };
    out.resize(out.len().next_multiple_of(2), 0);
    Ok(out)
}

struct Picture {
    w: usize,
    h: usize,
    /// RGB and alpha of each pixel
    px: Vec<[u8; 4]>,
    /// Palette indexes, when the file has a palette of its own
    indexes: Option<(Vec<u8>, Vec<[u8; 3]>)>,
}

fn read_png(data: &[u8]) -> Result<Picture, String> {
    let bad = |e: png::DecodingError| format!("not a usable PNG ({e})");
    let mut d = png::Decoder::new(data);
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().map_err(bad)?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).map_err(bad)?;
    let (w, h) = (info.width as usize, info.height as usize);
    let px: Vec<[u8; 4]> = match info.color_type {
        png::ColorType::Rgba => buf.chunks(4).take(w * h).map(|c| [c[0], c[1], c[2], c[3]]).collect(),
        png::ColorType::GrayscaleAlpha => buf.chunks(2).take(w * h).map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        t => return Err(format!("unexpected pixel format {t:?}")),
    };
    let mut indexes = None;
    if let (png::ColorType::Indexed, Some(pal)) = (r.info().color_type, r.info().palette.as_ref()) {
        let pal: Vec<[u8; 3]> = pal.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
        let mut d = png::Decoder::new(data);
        d.set_transformations(png::Transformations::IDENTITY);
        let mut r = d.read_info().map_err(bad)?;
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).map_err(bad)?;
        let bits = info.bit_depth as usize;
        let ix = (0..w * h).map(|i| {
            let (x, y) = (i % w * bits, i / w);
            buf[y * info.line_size + x / 8] >> (8 - bits - x % 8) & (0xffu16 >> (8 - bits)) as u8
        });
        indexes = Some((ix.collect(), pal));
    }
    Ok(Picture { w, h, px, indexes })
}

/// At most `max` colours, by median cut.
fn reduce(colours: &HashMap<[u8; 3], usize>, max: usize) -> Vec<[u8; 3]> {
    let mut all: Vec<([u8; 3], usize)> = colours.iter().map(|(c, n)| (*c, *n)).collect();
    all.sort();
    let mut boxes = vec![all];
    while boxes.len() < max {
        let spread = |b: &Vec<([u8; 3], usize)>| {
            (0..3)
                .map(|k| {
                    let v = b.iter().map(|c| c.0[k]);
                    (v.clone().max().unwrap() - v.min().unwrap(), k)
                })
                .max()
                .unwrap()
        };
        let Some((i, (_, k))) = boxes.iter().enumerate().filter(|b| b.1.len() > 1).map(|(i, b)| (i, spread(b))).max_by_key(|b| b.1.0) else {
            break;
        };
        let mut b = boxes.swap_remove(i);
        b.sort_by_key(|c| c.0[k]);
        let half = b.iter().map(|c| c.1).sum::<usize>() / 2;
        let mut sum = 0;
        let cut = b.iter().position(|c| {
            sum += c.1;
            sum > half
        });
        let cut = cut.unwrap_or(1).clamp(1, b.len() - 1);
        let rest = b.split_off(cut);
        boxes.push(b);
        boxes.push(rest);
    }
    let mut v: Vec<[u8; 3]> = boxes
        .iter()
        .map(|b| {
            let n: usize = b.iter().map(|c| c.1).sum();
            [0, 1, 2].map(|k| (b.iter().map(|c| c.0[k] as usize * c.1).sum::<usize>() / n) as u8)
        })
        .collect();
    v.sort();
    v
}

fn nearest(pal: &[[u8; 3]], c: [u8; 4]) -> usize {
    let d = |p: &[u8; 3]| (0..3).map(|k| (p[k] as i32 - c[k] as i32).pow(2)).sum::<i32>();
    (0..pal.len()).min_by_key(|i| d(&pal[*i])).unwrap_or(0)
}

/// Pixels -> colour numbers. A PNG with a palette keeps its numbers. Otherwise
/// colour 0 is left for the background and the picture gets at most 31 colours.
fn colours(p: &Picture, max: usize) -> (Vec<u8>, Vec<[u8; 3]>) {
    if let Some((ix, pal)) = &p.indexes {
        if max > 3 {
            return (ix.clone(), pal.clone());
        }
    }
    let mut count = HashMap::new();
    for c in p.px.iter().filter(|c| c[3] >= 128) {
        *count.entry([c[0], c[1], c[2]]).or_insert(0) += 1;
    }
    let pal = if count.is_empty() { vec![] } else { reduce(&count, max) };
    let ix = p.px.iter().map(|c| if c[3] < 128 { 0 } else { nearest(&pal, *c) as u8 + 1 }).collect();
    let mut full = vec![[0, 0, 0]];
    full.extend(pal);
    (ix, full)
}

fn w16(o: &mut Vec<u8>, v: usize) {
    o.extend_from_slice(&(v as u16).to_be_bytes());
}

fn image(data: &[u8]) -> Result<Vec<u8>, String> {
    let p = read_png(data)?;
    if p.w > 1024 || p.h > 1024 {
        return Err("a picture can be at most 1024 x 1024".into());
    }
    let (ix, pal) = colours(&p, 31);
    let top = ix.iter().copied().max().unwrap_or(0) as usize;
    let planes = (1..=8).find(|d| top < 1 << d).unwrap();
    let row = p.w.div_ceil(16) * 2;
    let n = pal.len().min(1 << planes);
    let mut o = vec![];
    for v in [p.w, p.h, planes, row, n, 0] {
        w16(&mut o, v);
    }
    for c in &pal[..n] {
        o.extend_from_slice(&[0, c[0], c[1], c[2]]);
    }
    let mut plane = |bit: &dyn Fn(usize) -> bool| {
        for y in 0..p.h {
            let mut r = vec![0u8; row];
            for x in 0..p.w {
                if bit(y * p.w + x) {
                    r[x / 8] |= 0x80 >> (x % 8);
                }
            }
            o.extend_from_slice(&r);
        }
    };
    for b in 0..planes {
        plane(&|i| ix[i] >> b & 1 != 0);
    }
    plane(&|i| p.px[i][3] >= 128);
    Ok(o)
}

/// Frames of 16 pixels side by side, three colours and transparent.
fn sprite(data: &[u8]) -> Result<Vec<u8>, String> {
    let p = read_png(data)?;
    if p.w % 16 != 0 || p.h > 256 {
        return Err("a sprite picture is a row of frames 16 pixels wide, at most 256 high".into());
    }
    let (ix, mut pal) = colours(&p, 3);
    pal.resize(4, [0, 0, 0]);
    let frames = p.w / 16;
    let mut o = vec![];
    w16(&mut o, p.h);
    w16(&mut o, frames);
    for c in &pal[1..4] {
        o.extend_from_slice(&[0, c[0], c[1], c[2]]);
    }
    for f in 0..frames {
        for y in 0..p.h {
            for b in 0..2 {
                let v = (0..16).fold(0usize, |v, x| v << 1 | (ix[y * p.w + f * 16 + x] >> b & 1) as usize);
                w16(&mut o, v);
            }
        }
    }
    Ok(o)
}

/// PCM WAV -> 8-bit signed mono, at most 28000 samples a second.
fn sample(d: &[u8]) -> Result<Vec<u8>, String> {
    let bad = || "not a PCM .wav file".to_string();
    let u16_ = |p: usize| d.get(p..p + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or_else(bad);
    let u32_ = |p: usize| d.get(p..p + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or_else(bad);
    if d.get(0..4) != Some(b"RIFF") || d.get(8..12) != Some(b"WAVE") {
        return Err(bad());
    }
    let (mut p, mut fmt, mut body) = (12, None, None);
    while p + 8 <= d.len() {
        let n = u32_(p + 4)?;
        match &d[p..p + 4] {
            b"fmt " => fmt = Some((u16_(p + 8)?, u16_(p + 10)?, u32_(p + 12)?, u16_(p + 22)?)),
            b"data" => body = Some(&d[p + 8..(p + 8 + n).min(d.len())]),
            _ => {}
        }
        p += 8 + n + (n & 1);
    }
    let (Some((1, ch, rate, bits @ (8 | 16))), Some(body)) = (fmt, body) else { return Err(bad()) };
    let frame = (ch * bits / 8).max(1);
    let mono: Vec<i32> = body
        .chunks_exact(frame)
        .map(|f| {
            let s: i32 = match bits {
                8 => f.iter().map(|b| *b as i32 - 128).sum(),
                _ => f.chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32 >> 8).sum(),
            };
            s / ch as i32
        })
        .collect();
    let to = rate.clamp(4000, 28000);
    let n = (mono.len() * to / rate.max(1)).min(131070) & !1;
    if n == 0 {
        return Err("the sample is empty".into());
    }
    let mut o = vec![];
    o.extend_from_slice(&(to as u32).to_be_bytes());
    o.extend_from_slice(&(n as u32 / 2).to_be_bytes());
    o.extend((0..n).map(|i| mono[i * rate / to] as i8 as u8));
    Ok(o)
}
