pub mod codec;
pub mod sgpd;
pub mod stco;
pub mod stsc;
pub mod stsd;
pub mod stts;
use super::error::Mp4Error;
use super::header::{BoxHeader, BoxType};
pub use codec::*;
pub use sgpd::*;
pub use stco::*;
use std::io::{Read, Seek, SeekFrom};
pub use stsc::*;
pub use stsd::*;
pub use stts::*;
#[derive(Debug, Clone, Default)]
pub struct StblBox {
    pub stsd: Option<StsdBox>,
    pub stts: Option<SttsBox>,
    pub ctts: Option<CttsBox>,
    pub stss: Option<StssBox>,
    pub stsc: Option<StscBox>,
    pub stsz: Option<StszBox>,
    pub stz2: Option<Stz2Box>,
    pub stco: Option<StcoBox>,
    pub co64: Option<Co64Box>,
    pub sgpd: Vec<SgpdBox>,
    pub sbgp: Vec<SbgpBox>,
    pub saiz: Vec<SaizBox>,
    pub saio: Vec<SaioBox>,
}
impl StblBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut stbl = StblBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Stsd => stbl.stsd = Some(StsdBox::read(reader, content_size)?),
                BoxType::Stts => stbl.stts = Some(SttsBox::read(reader, content_size)?),
                BoxType::Ctts => stbl.ctts = Some(CttsBox::read(reader, content_size)?),
                BoxType::Stss => stbl.stss = Some(StssBox::read(reader, content_size)?),
                BoxType::Stsc => stbl.stsc = Some(StscBox::read(reader, content_size)?),
                BoxType::Stsz => stbl.stsz = Some(StszBox::read(reader, content_size)?),
                BoxType::Stz2 => stbl.stz2 = Some(Stz2Box::read(reader, content_size)?),
                BoxType::Stco => stbl.stco = Some(StcoBox::read(reader, content_size)?),
                BoxType::Co64 => stbl.co64 = Some(Co64Box::read(reader, content_size)?),
                BoxType::Sgpd => stbl.sgpd.push(SgpdBox::read(reader, content_size)?),
                BoxType::Sbgp => stbl.sbgp.push(SbgpBox::read(reader, content_size)?),
                BoxType::Saiz => stbl.saiz.push(SaizBox::read(reader, content_size)?),
                BoxType::Saio => stbl.saio.push(SaioBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(stbl)
    }
}
