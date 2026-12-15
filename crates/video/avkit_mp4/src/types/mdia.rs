use super::error::Mp4Error;
use super::header::{BoxHeader, BoxType};
use super::minf::MinfBox;
use super::reader::*;
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug, Clone)]
pub struct MdhdBox {
    pub version: u8,
    pub flags: u32,
    pub creation_time: u64,
    pub modification_time: u64,
    pub timescale: u32,
    pub duration: u64,
    pub language: u16,
    pub pre_defined: u16,
}
impl MdhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let (creation_time, modification_time, timescale, duration) = if version == 1 { (read_u64(&mut cur)?, read_u64(&mut cur)?, read_u32(&mut cur)?, read_u64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_u32(&mut cur)? as u64, read_u32(&mut cur)?, read_u32(&mut cur)? as u64) };
        let language = read_u16(&mut cur)?;
        let pre_defined = read_u16(&mut cur)?;
        Ok(Self { version, flags, creation_time, modification_time, timescale, duration, language, pre_defined })
    }
}
#[derive(Debug, Clone)]
pub struct HdlrBox {
    pub version: u8,
    pub flags: u32,
    pub pre_defined: u32,
    pub handler_type: [u8; 4],
    pub reserved: [u32; 3],
    pub name: String,
}
impl HdlrBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let pre_defined = read_u32(&mut cur)?;
        let mut handler_type = [0u8; 4];
        cur.read_exact(&mut handler_type).map_err(Mp4Error::Io)?;
        let mut reserved = [0u32; 3];
        for r in &mut reserved {
            *r = read_u32(&mut cur)?;
        }
        let remaining = buf.len().saturating_sub(cur.position() as usize);
        let mut name_bytes = vec![0u8; remaining];
        if remaining > 0 {
            cur.read_exact(&mut name_bytes).map_err(Mp4Error::Io)?;
        }
        let name = String::from_utf8_lossy(&name_bytes).trim_end_matches('\0').to_string();
        Ok(Self { version, flags, pre_defined, handler_type, reserved, name })
    }
}
#[derive(Debug, Clone, Default)]
pub struct MdiaBox {
    pub mdhd: Option<MdhdBox>,
    pub hdlr: Option<HdlrBox>,
    pub minf: Option<MinfBox>,
}
impl MdiaBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut mdia = MdiaBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Mdhd => mdia.mdhd = Some(MdhdBox::read(reader, content_size)?),
                BoxType::Hdlr => mdia.hdlr = Some(HdlrBox::read(reader, content_size)?),
                BoxType::Minf => mdia.minf = Some(MinfBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(mdia)
    }
}
