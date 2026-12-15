use super::ftyp::FtypBox;
use super::moov::MoovBox;
#[derive(Debug, Clone, Default)]
pub struct Mp4 {
    pub ftyp: Option<FtypBox>,
    pub moov: Option<MoovBox>,
    pub mdat_offset: u64,
    pub mdat_size: u64,
}
