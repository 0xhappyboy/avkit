use super::edts::EdtsBox;
use super::error::Mp4Error;
use super::header::{BoxHeader, BoxType};
use super::mdia::MdiaBox;
use super::reader::*;
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug, Clone)]
pub struct TkhdBox {
    pub version: u8,
    pub flags: u32,
    pub creation_time: u64,
    pub modification_time: u64,
    pub track_id: u32,
    pub reserved: u32,
    pub duration: u64,
    pub reserved2: [u32; 2],
    pub layer: i16,
    pub alternate_group: i16,
    pub volume: i16,
    pub reserved3: u16,
    pub matrix: [u32; 9],
    pub width: u32,
    pub height: u32,
}
impl TkhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let (creation_time, modification_time, track_id, reserved, duration) = if version == 1 { (read_u64(&mut cur)?, read_u64(&mut cur)?, read_u32(&mut cur)?, read_u32(&mut cur)?, read_u64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_u32(&mut cur)? as u64, read_u32(&mut cur)?, read_u32(&mut cur)?, read_u32(&mut cur)? as u64) };
        let reserved2 = [read_u32(&mut cur)?, read_u32(&mut cur)?];
        let layer = read_i16(&mut cur)?;
        let alternate_group = read_i16(&mut cur)?;
        let volume = read_i16(&mut cur)?;
        let reserved3 = read_u16(&mut cur)?;
        let mut matrix = [0u32; 9];
        for m in &mut matrix {
            *m = read_u32(&mut cur)?;
        }
        let width = read_u32(&mut cur)?;
        let height = read_u32(&mut cur)?;
        Ok(Self { version, flags, creation_time, modification_time, track_id, reserved, duration, reserved2, layer, alternate_group, volume, reserved3, matrix, width, height })
    }
}
#[derive(Debug, Clone, Default)]
pub struct TrakBox {
    pub tkhd: Option<TkhdBox>,
    pub edts: Option<EdtsBox>,
    pub mdia: Option<MdiaBox>,
    pub tref: Option<TrefBox>,
}
#[derive(Debug, Clone, Default)]
pub struct TrefBox {
    pub references: Vec<TrefReference>,
}
#[derive(Debug, Clone)]
pub struct TrefReference {
    pub reference_type: [u8; 4],
    pub track_ids: Vec<u32>,
}
impl TrefBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let mut references = Vec::new();
        while (cur.position() as usize) < buf.len() {
            let mut rtype = [0u8; 4];
            cur.read_exact(&mut rtype).map_err(Mp4Error::Io)?;
            let box_size = read_u32(&mut cur)? as usize;
            let count = (box_size.saturating_sub(8)) / 4;
            let mut track_ids = Vec::with_capacity(count);
            for _ in 0..count {
                track_ids.push(read_u32(&mut cur)?);
            }
            references.push(TrefReference { reference_type: rtype, track_ids });
        }
        Ok(Self { references })
    }
}
impl TrakBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut trak = TrakBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Tkhd => trak.tkhd = Some(TkhdBox::read(reader, content_size)?),
                BoxType::Edts => trak.edts = Some(EdtsBox::read(reader, content_size)?),
                BoxType::Mdia => trak.mdia = Some(MdiaBox::read(reader, content_size)?),
                BoxType::Tref => trak.tref = Some(TrefBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(trak)
    }
}
