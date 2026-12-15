use super::dinf::DinfBox;
use super::error::Mp4Error;
use super::header::{BoxHeader, BoxType};
use super::reader::*;
use super::stbl::StblBox;
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug, Clone)]
pub struct VmhdBox {
    pub version: u8,
    pub flags: u32,
    pub graphics_mode: u16,
    pub op_color: [u16; 3],
}
impl VmhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let graphics_mode = read_u16(&mut cur)?;
        let op_color = [read_u16(&mut cur)?, read_u16(&mut cur)?, read_u16(&mut cur)?];
        Ok(Self { version, flags, graphics_mode, op_color })
    }
}
#[derive(Debug, Clone)]
pub struct SmhdBox {
    pub version: u8,
    pub flags: u32,
    pub balance: i16,
    pub reserved: u16,
}
impl SmhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let balance = read_i16(&mut cur)?;
        let reserved = read_u16(&mut cur)?;
        Ok(Self { version, flags, balance, reserved })
    }
}
#[derive(Debug, Clone, Default)]
pub struct MinfBox {
    pub vmhd: Option<VmhdBox>,
    pub smhd: Option<SmhdBox>,
    pub dinf: Option<DinfBox>,
    pub stbl: Option<StblBox>,
}
impl MinfBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut minf = MinfBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Vmhd => minf.vmhd = Some(VmhdBox::read(reader, content_size)?),
                BoxType::Smhd => minf.smhd = Some(SmhdBox::read(reader, content_size)?),
                BoxType::Dinf => minf.dinf = Some(DinfBox::read(reader, content_size)?),
                BoxType::Stbl => minf.stbl = Some(StblBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(minf)
    }
}
