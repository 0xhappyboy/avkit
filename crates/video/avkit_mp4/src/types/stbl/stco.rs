use super::super::error::Mp4Error;
use super::super::reader::*;
use std::io::Read;
#[derive(Debug, Clone)]
pub struct StcoBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub chunk_offsets: Vec<u32>,
}
impl StcoBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut chunk_offsets = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            chunk_offsets.push(read_u32(&mut cur)?);
        }
        Ok(Self { version, flags, entry_count, chunk_offsets })
    }
}
#[derive(Debug, Clone)]
pub struct Co64Box {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub chunk_offsets: Vec<u64>,
}
impl Co64Box {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut chunk_offsets = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            chunk_offsets.push(read_u64(&mut cur)?);
        }
        Ok(Self { version, flags, entry_count, chunk_offsets })
    }
}
