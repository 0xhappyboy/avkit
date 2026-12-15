use super::super::error::Mp4Error;
use super::super::reader::*;
use std::io::Read;
#[derive(Debug, Clone)]
pub struct SgpdBox {
    pub version: u8,
    pub flags: u32,
    pub grouping_type: [u8; 4],
    pub default_length: Option<u32>,
    pub default_sample_description_index: Option<u32>,
    pub entries: Vec<Vec<u8>>,
}
impl SgpdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let mut grouping_type = [0u8; 4];
        cur.read_exact(&mut grouping_type).map_err(Mp4Error::Io)?;
        let default_length = if version >= 1 { Some(read_u32(&mut cur)?) } else { None };
        let default_sample_description_index = if version >= 2 { Some(read_u32(&mut cur)?) } else { None };
        let mut entries = Vec::new();
        let remaining = buf.len().saturating_sub(cur.position() as usize);
        if let Some(dl) = default_length {
            if dl == 0 {
                while (cur.position() as usize) < buf.len() {
                    let l = read_u32(&mut cur)?;
                    let mut d = vec![0u8; l as usize];
                    cur.read_exact(&mut d).map_err(Mp4Error::Io)?;
                    entries.push(d);
                }
            } else {
                let count = remaining / dl as usize;
                for _ in 0..count {
                    let mut d = vec![0u8; dl as usize];
                    cur.read_exact(&mut d).map_err(Mp4Error::Io)?;
                    entries.push(d);
                }
            }
        }
        Ok(Self { version, flags, grouping_type, default_length, default_sample_description_index, entries })
    }
}
#[derive(Debug, Clone)]
pub struct SbgpBox {
    pub version: u8,
    pub flags: u32,
    pub grouping_type: [u8; 4],
    pub grouping_type_parameter: Option<u32>,
    pub entry_count: u32,
    pub entries: Vec<SbgpEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct SbgpEntry {
    pub sample_count: u32,
    pub group_description_index: u32,
}
impl SbgpBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let mut grouping_type = [0u8; 4];
        cur.read_exact(&mut grouping_type).map_err(Mp4Error::Io)?;
        let grouping_type_parameter = if version == 1 { Some(read_u32(&mut cur)?) } else { None };
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            entries.push(SbgpEntry { sample_count: read_u32(&mut cur)?, group_description_index: read_u32(&mut cur)? });
        }
        Ok(Self { version, flags, grouping_type, grouping_type_parameter, entry_count, entries })
    }
}
#[derive(Debug, Clone)]
pub struct SaizBox {
    pub version: u8,
    pub flags: u32,
    pub aux_info_type: Option<([u8; 4], u32)>,
    pub default_sample_info_size: u8,
    pub sample_count: u32,
    pub sample_info_sizes: Vec<u8>,
}
impl SaizBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let aux_info_type = if flags & 0x1 != 0 {
            let mut t = [0u8; 4];
            cur.read_exact(&mut t).map_err(Mp4Error::Io)?;
            let idx = read_u32(&mut cur)?;
            Some((t, idx))
        } else {
            None
        };
        let default_sample_info_size = read_u8(&mut cur)?;
        let sample_count = read_u32(&mut cur)?;
        let mut sample_info_sizes = Vec::new();
        if default_sample_info_size == 0 {
            for _ in 0..sample_count {
                sample_info_sizes.push(read_u8(&mut cur)?);
            }
        }
        Ok(Self { version, flags, aux_info_type, default_sample_info_size, sample_count, sample_info_sizes })
    }
}
#[derive(Debug, Clone)]
pub struct SaioBox {
    pub version: u8,
    pub flags: u32,
    pub aux_info_type: Option<([u8; 4], u32)>,
    pub entry_count: u32,
    pub offsets: Vec<u64>,
}
impl SaioBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let aux_info_type = if flags & 0x1 != 0 {
            let mut t = [0u8; 4];
            cur.read_exact(&mut t).map_err(Mp4Error::Io)?;
            let idx = read_u32(&mut cur)?;
            Some((t, idx))
        } else {
            None
        };
        let entry_count = read_u32(&mut cur)?;
        let mut offsets = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            if version == 0 {
                offsets.push(read_u32(&mut cur)? as u64);
            } else {
                offsets.push(read_u64(&mut cur)?);
            }
        }
        Ok(Self { version, flags, aux_info_type, entry_count, offsets })
    }
}
