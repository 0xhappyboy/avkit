use std::fmt;
#[derive(Debug)]
pub enum Mp4Error {
    Io(std::io::Error),
    InvalidBox,
    MissingMoov,
    MissingStbl,
    UnsupportedCodec,
    InvalidData,
}
impl fmt::Display for Mp4Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mp4Error::Io(e) => write!(f, "IO error: {e}"),
            Mp4Error::InvalidBox => write!(f, "invalid MP4 box"),
            Mp4Error::MissingMoov => write!(f, "missing moov box"),
            Mp4Error::MissingStbl => write!(f, "missing stbl box"),
            Mp4Error::UnsupportedCodec => write!(f, "unsupported codec"),
            Mp4Error::InvalidData => write!(f, "invalid data"),
        }
    }
}
impl std::error::Error for Mp4Error {}
impl From<std::io::Error> for Mp4Error {
    fn from(e: std::io::Error) -> Self {
        Mp4Error::Io(e)
    }
}
