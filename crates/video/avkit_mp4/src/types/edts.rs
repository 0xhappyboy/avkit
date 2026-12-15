use super::error::Mp4Error;
use super::header::{BoxHeader, BoxType};
use super::reader::*;
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug, Clone, Default)]
pub struct EdtsBox {
    pub elst: Option<ElstBox>,
}
#[derive(Debug, Clone)]
pub struct ElstBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<ElstEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct ElstEntry {
    pub segment_duration: u64,
    pub media_time: i64,
    pub media_rate_integer: i16,
    pub media_rate_fraction: i16,
}
impl EdtsBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut edts = EdtsBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Elst => edts.elst = Some(ElstBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(edts)
    }
}
impl ElstBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            let (segment_duration, media_time) = if version == 1 { (read_u64(&mut cur)?, read_i64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_i32(&mut cur)? as i64) };
            entries.push(ElstEntry { segment_duration, media_time, media_rate_integer: read_i16(&mut cur)?, media_rate_fraction: read_i16(&mut cur)? });
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
