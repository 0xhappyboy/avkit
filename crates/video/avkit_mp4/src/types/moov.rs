use super::error::Mp4Error;
use super::header::{BoxHeader, BoxType};
use super::reader::*;
use super::trak::TrakBox;
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug, Clone)]
pub struct MvhdBox {
    pub version: u8,
    pub flags: u32,
    pub creation_time: u64,
    pub modification_time: u64,
    pub timescale: u32,
    pub duration: u64,
    pub rate: u32,
    pub volume: u16,
    pub reserved: u16,
    pub matrix: [u32; 9],
    pub pre_defined: [u32; 6],
    pub next_track_id: u32,
}
impl MvhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let (creation_time, modification_time, timescale, duration) = if version == 1 { (read_u64(&mut cur)?, read_u64(&mut cur)?, read_u32(&mut cur)?, read_u64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_u32(&mut cur)? as u64, read_u32(&mut cur)?, read_u32(&mut cur)? as u64) };
        let rate = read_u32(&mut cur)?;
        let volume = read_u16(&mut cur)?;
        let reserved = read_u16(&mut cur)?;
        let mut matrix = [0u32; 9];
        for m in &mut matrix {
            *m = read_u32(&mut cur)?;
        }
        let mut pre_defined = [0u32; 6];
        for p in &mut pre_defined {
            *p = read_u32(&mut cur)?;
        }
        let next_track_id = read_u32(&mut cur)?;
        Ok(Self { version, flags, creation_time, modification_time, timescale, duration, rate, volume, reserved, matrix, pre_defined, next_track_id })
    }
}
#[derive(Debug, Clone, Default)]
pub struct MoovBox {
    pub mvhd: Option<MvhdBox>,
    pub traks: Vec<TrakBox>,
    pub raw: Vec<u8>,
}
impl MoovBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut moov = MoovBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Mvhd => moov.mvhd = Some(MvhdBox::read(reader, content_size)?),
                BoxType::Trak => moov.traks.push(TrakBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        reader.seek(SeekFrom::Start(start)).map_err(Mp4Error::Io)?;
        let mut raw = vec![0u8; size as usize];
        reader.read_exact(&mut raw).map_err(Mp4Error::Io)?;
        moov.raw = raw;
        Ok(moov)
    }
}
