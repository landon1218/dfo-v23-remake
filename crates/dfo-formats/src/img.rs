//! `Neople Image File` version 1: a list of frames whose pixels follow each
//! frame's header. A frame can also be a link to an earlier one.

use crate::{Error, Result, bytes::Reader};
use std::io::Read;

const MAGIC: &[u8] = b"Neople Image File\0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Argb1555,
    Argb4444,
    Argb8888,
}

impl PixelFormat {
    fn bytes(self) -> usize {
        if self == Self::Argb8888 { 4 } else { 2 }
    }
}

#[derive(Debug, Clone)]
pub struct Picture {
    pub format: PixelFormat,
    pub width: u32,
    pub height: u32,
    /// Where the trimmed picture sits inside its full canvas.
    pub x: i32,
    pub y: i32,
    pub canvas_width: u32,
    pub canvas_height: u32,
    compressed: bool,
    data: std::ops::Range<usize>,
}

#[derive(Debug, Clone)]
pub enum Frame {
    Picture(Picture),
    Link(usize),
}

pub struct Img<'a> {
    data: &'a [u8],
    pub frames: Vec<Frame>,
}

impl<'a> Img<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        let mut r = Reader::new(data, "IMG");
        if r.take(MAGIC.len())? != MAGIC {
            return Err(Error::Invalid { what: "IMG", detail: "wrong signature".into() });
        }
        r.take(6)?;
        let version = r.u32()?;
        if version != 1 {
            return Err(Error::Invalid { what: "IMG", detail: format!("version {version}") });
        }
        let count = r.len()?;
        let mut frames = Vec::with_capacity(count.min(r.remaining() / 8));
        for _ in 0..count {
            let format = match r.u32()? {
                0x0e => PixelFormat::Argb1555,
                0x0f => PixelFormat::Argb4444,
                0x10 => PixelFormat::Argb8888,
                0x11 => {
                    frames.push(Frame::Link(r.len()?));
                    continue;
                }
                other => return Err(Error::Invalid { what: "IMG", detail: format!("pixel format {other:#x}") }),
            };
            let compression = r.u32()?;
            let (width, height, stored) = (r.u32()?, r.u32()?, r.len()?);
            let (x, y) = (r.i32()?, r.i32()?);
            let (canvas_width, canvas_height) = (r.u32()?, r.u32()?);
            let raw = width as usize * height as usize * format.bytes();
            // Uncompressed frames record the size they would have as 32-bit pixels.
            let (compressed, len) = match compression {
                5 => (false, raw),
                6 => (true, stored),
                other => return Err(Error::Invalid { what: "IMG", detail: format!("compression {other}") }),
            };
            let start = r.pos;
            r.take(len)?;
            frames.push(Frame::Picture(Picture {
                format,
                width,
                height,
                x,
                y,
                canvas_width,
                canvas_height,
                compressed,
                data: start..start + len,
            }));
        }
        if r.remaining() != 0 {
            return Err(Error::Invalid { what: "IMG", detail: format!("{} trailing bytes", r.remaining()) });
        }
        Ok(Self { data, frames })
    }

    /// Follow links to the picture a frame shows.
    pub fn picture(&self, index: usize) -> Option<&Picture> {
        let mut at = index;
        for _ in 0..=self.frames.len() {
            match self.frames.get(at)? {
                Frame::Picture(p) => return Some(p),
                Frame::Link(next) => at = *next,
            }
        }
        None
    }

    /// Decode to RGBA, 8 bits per channel, `width * height * 4` bytes.
    pub fn rgba(&self, picture: &Picture) -> Result<Vec<u8>> {
        let stored = &self.data[picture.data.clone()];
        let pixels = picture.width as usize * picture.height as usize;
        let expected = pixels * picture.format.bytes();
        let mut inflated = Vec::new();
        let raw = if picture.compressed {
            inflated.reserve_exact(expected);
            flate2::read::ZlibDecoder::new(stored)
                .take(expected as u64 + 1)
                .read_to_end(&mut inflated)
                .map_err(|e| Error::Invalid { what: "IMG pixels", detail: e.to_string() })?;
            &inflated[..]
        } else {
            stored
        };
        if raw.len() != expected {
            let detail = format!("{} bytes, expected {expected}", raw.len());
            return Err(Error::Invalid { what: "IMG pixels", detail });
        }
        let five = |v: u16| ((v << 3) | (v >> 2)) as u8;
        let mut out = Vec::with_capacity(pixels * 4);
        match picture.format {
            PixelFormat::Argb8888 => {
                for p in raw.chunks_exact(4) {
                    out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
                }
            }
            PixelFormat::Argb1555 => {
                for p in raw.chunks_exact(2) {
                    let v = u16::from_le_bytes([p[0], p[1]]);
                    let alpha = if v & 0x8000 != 0 { 255 } else { 0 };
                    out.extend_from_slice(&[five(v >> 10 & 31), five(v >> 5 & 31), five(v & 31), alpha]);
                }
            }
            PixelFormat::Argb4444 => {
                for p in raw.chunks_exact(2) {
                    let v = u16::from_le_bytes([p[0], p[1]]);
                    let four = |shift: u32| ((v >> shift & 15) * 17) as u8;
                    out.extend_from_slice(&[four(8), four(4), four(0), four(12)]);
                }
            }
        }
        Ok(out)
    }
}
