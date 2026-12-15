use super::super::error::Mp4Error;
use super::super::reader::*;
use std::io::Read;
#[derive(Debug, Clone)]
pub struct StscBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<StscEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct StscEntry {
    pub first_chunk: u32,
    pub samples_per_chunk: u32,
    pub sample_description_index: u32,
}
impl StscBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            entries.push(StscEntry { first_chunk: read_u32(&mut cur)?, samples_per_chunk: read_u32(&mut cur)?, sample_description_index: read_u32(&mut cur)? });
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
#[derive(Debug, Clone)]
pub struct StszBox {
    pub version: u8,
    pub flags: u32,
    pub sample_size: u32,
    pub sample_count: u32,
    pub entry_sizes: Vec<u32>,
}
impl StszBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let sample_size = read_u32(&mut cur)?;
        let sample_count = read_u32(&mut cur)?;
        let mut entry_sizes = Vec::new();
        if sample_size == 0 {
            entry_sizes.reserve(sample_count as usize);
            for _ in 0..sample_count {
                entry_sizes.push(read_u32(&mut cur)?);
            }
        }
        Ok(Self { version, flags, sample_size, sample_count, entry_sizes })
    }
}
#[derive(Debug, Clone)]
pub struct Stz2Box {
    pub version: u8,
    pub flags: u32,
    pub field_size: u8,
    pub sample_count: u32,
    pub entry_sizes: Vec<u32>,
}
impl Stz2Box {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let _reserved = read_u24(&mut cur)?;
        let field_size = read_u8(&mut cur)?;
        let sample_count = read_u32(&mut cur)?;
        let mut entry_sizes = Vec::new();
        match field_size {
            4 => {
                let mut i = 0;
                while i < sample_count {
                    let b = read_u8(&mut cur)?;
                    entry_sizes.push((b >> 4) as u32);
                    if i + 1 < sample_count {
                        entry_sizes.push((b & 0x0F) as u32);
                    }
                    i += 2;
                }
            }
            8 => {
                for _ in 0..sample_count {
                    entry_sizes.push(read_u8(&mut cur)? as u32);
                }
            }
            16 => {
                for _ in 0..sample_count {
                    entry_sizes.push(read_u16(&mut cur)? as u32);
                }
            }
            _ => return Err(Mp4Error::InvalidData),
        }
        Ok(Self { version, flags, field_size, sample_count, entry_sizes })
    }
}
