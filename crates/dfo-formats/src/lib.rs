//! Readers for the original client's files: the `Script.pvf` script archive,
//! the `.npk` sprite/sound packs, the `.img` sprite container and the script
//! text grammar. Nothing here knows what the content means.

mod bytes;
pub mod img;
pub mod npk;
pub mod pvf;
pub mod script;
pub mod sprites;

pub use img::{Frame, Img, PixelFormat};
pub use npk::Npk;
pub use pvf::Pvf;
pub use script::{Script, Token};
pub use sprites::{Packs, Sprite};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{path}: {source}")]
    Io { path: String, source: std::io::Error },
    #[error("truncated {what} at byte {at}")]
    Truncated { what: &'static str, at: usize },
    #[error("bad {what}: {detail}")]
    Invalid { what: &'static str, detail: String },
    #[error("not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn map_file(path: &std::path::Path) -> Result<memmap2::Mmap> {
    let io = |source| Error::Io { path: path.display().to_string(), source };
    let file = std::fs::File::open(path).map_err(io)?;
    // SAFETY: the client files are read-only input that nothing rewrites while we run.
    unsafe { memmap2::Mmap::map(&file) }.map_err(io)
}

/// Archive paths are matched without regard to case or slash direction.
pub fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}
