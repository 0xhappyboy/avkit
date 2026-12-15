use super::error::Mp4Error;
use super::header::{BoxHeader, BoxType};
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug, Clone)]
pub struct DrefBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<DataEntry>,
}
#[derive(Debug, Clone)]
pub enum DataEntry {
    Url { flags: u32, location: String },
    Urn { flags: u32, name: String, location: String },
    Unknown { box_type: [u8; 4], data: Vec<u8> },
}
impl DrefBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let mut head = [0u8; 8];
        reader.read_exact(&mut head).map_err(Mp4Error::Io)?;
        let version = head[0];
        let flags = ((head[1] as u32) << 16) | ((head[2] as u32) << 8) | head[3] as u32;
        let entry_count = u32::from_be_bytes([head[4], head[5], head[6], head[7]]);
        let mut entries = Vec::new();
        let end = start + size;
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let entry_size = h.size.saturating_sub(h.header_len());
            let mut data = vec![0u8; entry_size as usize];
            reader.read_exact(&mut data).map_err(Mp4Error::Io)?;
            match h.box_type {
                BoxType::Url => {
                    let mut cur = std::io::Cursor::new(&data);
                    let vf = cur.read_exact(&mut [0u8; 4]).map(|_| {
                        let mut b = [0u8; 4];
                        cur.set_position(0);
                        let _ = cur.read_exact(&mut b);
                        ((b[0] as u32) << 24) | ((b[1] as u32) << 16) | ((b[2] as u32) << 8) | b[3] as u32
                    })?;
                    let loc_bytes = &data[4..];
                    let location = String::from_utf8_lossy(loc_bytes).trim_end_matches('\0').to_string();
                    entries.push(DataEntry::Url { flags: vf, location });
                }
                BoxType::Urn => {
                    entries.push(DataEntry::Urn { flags: 0, name: String::new(), location: String::new() });
                }
                other => entries.push(DataEntry::Unknown {
                    box_type: match other {
                        BoxType::Unknown(b) => b,
                        _ => [0; 4],
                    },
                    data,
                }),
            }
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
#[derive(Debug, Clone, Default)]
pub struct DinfBox {
    pub dref: Option<DrefBox>,
}
impl DinfBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut dinf = DinfBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Dref => dinf.dref = Some(DrefBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(dinf)
    }
}
